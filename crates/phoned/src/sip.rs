//! Calls over the internet, with SIP, through baresip.
//!
//! phoned runs its own baresip (a small, long-standing SIP client that Debian
//! packages) with a config it writes into `~/.config/dolphone/sip`, and drives it
//! over baresip's D-Bus control module: commands go in through `invoke`, and call
//! events come back as JSON on its `event` signal. A SIP call is then tracked like
//! a cellular one, so it gets the same screens, buttons, headsets, log and audio
//! routes; only the commands that move it differ.
//!
//! It pings the provider every 25 s and registers again whenever the machine's
//! route to the internet changes address or the machine wakes (see `KEEP_ALIVE`
//! and `network_moved`), so calls keep arriving behind a mobile network's shared
//! address and after moving between Wi-Fi and mobile data.
//!
//! The password lives in the accounts file there, 0600 in a 0700 directory, and is
//! never sent over D-Bus. Anything could claim baresip's bus name, so phoned
//! listens only to the connection whose process is the baresip it started.
//!
//! Texts: SIP MESSAGEs that arrive are kept as texts, from the sender's number (or
//! SIP address). Sending them is not here: baresip 1.1.0 (Debian 13's) can only
//! message its own address book's "current contact", not a given address, so a
//! text to a SIP address is refused with that reason; texts to numbers go over the
//! mobile network. What else is not here: video, and
//! emergency calls, which always go over the mobile network: a SIP provider cannot
//! be relied on to route them or to know where you are.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use zbus::proxy;

use crate::phone::Phone;

#[proxy(interface = "com.github.Baresip", default_service = "com.github.Baresip", default_path = "/baresip")]
pub trait Baresip {
    // baresip's names are lowercase; zbus would otherwise ask for "Invoke".
    #[zbus(name = "invoke")]
    fn invoke(&self, command: &str) -> zbus::Result<String>;
    #[zbus(signal, name = "event")]
    fn event(&self, class: &str, kind: &str, param: &str) -> zbus::Result<()>;
    /// An incoming SIP MESSAGE: the account, the sender, the content type, the body.
    #[zbus(signal, name = "message")]
    fn message(&self, aor: &str, peer: &str, ctype: &str, body: &str) -> zbus::Result<()>;
}

const NAME: &str = "com.github.Baresip";

pub fn dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/nonexistent"))
        .join("dolphone/sip")
}

fn password_file() -> PathBuf {
    dir().join("password")
}

/// Keep the account's password, readable only by the owner.
pub fn set_password(pw: &str) -> std::io::Result<()> {
    let d = dir();
    std::fs::create_dir_all(&d)?;
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700))?;
    let f = password_file();
    std::fs::write(&f, pw)?;
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600))
}

pub fn has_password() -> bool {
    std::fs::metadata(password_file()).is_ok_and(|m| m.len() > 0)
}

/// A SIP address an owner may give: `sip:` (or `sips:`), a user, `@`, a host and
/// an optional port, and at most a `;transport=udp|tcp|tls`. Anything else (and in
/// particular `>`, `;` other than that one, quotes or line breaks, which would
/// change baresip's account line) is refused.
pub fn valid_account(a: &str) -> bool {
    let (base, transport) = match a.split_once(";transport=") {
        Some((b, t)) => (b, Some(t)),
        None => (a, None),
    };
    if transport.is_some_and(|t| !matches!(t, "udp" | "tcp" | "tls")) {
        return false;
    }
    let Some(rest) = base.strip_prefix("sip:").or_else(|| base.strip_prefix("sips:")) else { return false };
    let Some((user, host)) = rest.split_once('@') else { return false };
    let user_ok =
        !user.is_empty() && user.chars().all(|c| c.is_ascii_alphanumeric() || "+-_.!~*'()&=$,?/%".contains(c));
    let host_ok = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c))
        && !host.starts_with('.');
    user_ok && host_ok
}

/// An outbound proxy: `sip:` and a host, an optional port, and at most a
/// `;transport=`. No user part, and nothing else.
pub fn valid_proxy(p: &str) -> bool {
    let (base, transport) = match p.split_once(";transport=") {
        Some((b, t)) => (b, Some(t)),
        None => (p, None),
    };
    if transport.is_some_and(|t| !matches!(t, "udp" | "tcp" | "tls")) {
        return false;
    }
    let Some(host) = base.strip_prefix("sip:").or_else(|| base.strip_prefix("sips:")) else { return false };
    !host.is_empty() && !host.contains('@') && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c))
}

/// The host part of an account, for dialling a number on it.
pub fn domain(account: &str) -> String {
    let base = account.split(';').next().unwrap_or("");
    base.split_once('@').map(|(_, h)| h.to_string()).unwrap_or_default()
}

/// A number from a SIP address: the user part when it is a phone number, the
/// whole address otherwise (a SIP-only contact, `sip:alex@example.com`).
pub fn number_of(uri: &str) -> String {
    let rest = uri.trim_start_matches('<').trim_end_matches('>');
    let rest = rest.strip_prefix("sip:").or_else(|| rest.strip_prefix("sips:")).unwrap_or(rest);
    let user = rest.split(['@', ';']).next().unwrap_or("");
    if !user.is_empty() && user.chars().all(|c| c.is_ascii_digit() || c == '+') {
        user.to_string()
    } else {
        format!("sip:{}", rest.split(';').next().unwrap_or(""))
    }
}

/// The host of a SIP address, without user, port or parameters.
pub fn host_of(uri: &str) -> String {
    let rest = uri.trim_start_matches('<').trim_end_matches('>');
    let rest = rest.strip_prefix("sip:").or_else(|| rest.strip_prefix("sips:")).unwrap_or(rest);
    let host = rest.split(';').next().unwrap_or("").rsplit('@').next().unwrap_or("");
    host.split(':').next().unwrap_or("").to_ascii_lowercase()
}

/// A peer's number, but only when it comes from the account's own provider (its
/// domain or proxy): the user part of a From header is whatever the sender wrote,
/// and anyone who can reach baresip directly could claim a contact's number. From
/// anywhere else the peer keeps its full SIP address, so it never lands in a
/// contact's thread or under their name.
pub fn number_from(uri: &str, account: &str, proxy: &str) -> String {
    let host = host_of(uri);
    let ours = !host.is_empty() && (host == host_of(account) || (!proxy.is_empty() && host == host_of(proxy)));
    let n = number_of(uri);
    if ours || n.starts_with("sip:") {
        n
    } else {
        format!(
            "sip:{}",
            uri.trim_start_matches('<')
                .trim_end_matches('>')
                .trim_start_matches("sip:")
                .split(';')
                .next()
                .unwrap_or("")
        )
    }
}

/// What a SIP address dialled from the keypad or a contact should be.
pub fn uri_for(target: &str, account: &str) -> String {
    if target.starts_with("sip:") || target.starts_with("sips:") {
        target.to_string()
    } else {
        format!("sip:{target}@{}", domain(account))
    }
}

/// Tests run without a sound server: a debug build with DOLPHONE_SIP_TEST_AUDIO
/// set plays calls to nowhere and sends a tone.
pub fn test_audio() -> bool {
    cfg!(debug_assertions) && std::env::var_os("DOLPHONE_SIP_TEST_AUDIO").is_some()
}

/// baresip's config, for the account and the audio devices of the moment.
pub fn config(listen: &str, voicemail_notices: bool) -> String {
    let mwi = if voicemail_notices { "module mwi.so\n" } else { "" };
    // The test's speaker is ALSA's null device, not aufile: baresip 1.1.0's
    // aufile player starts its thread before marking it running, so a player
    // freed at once (a short call, on a busy machine) is used after it is freed.
    let audio = if test_audio() {
        "module ausine.so\nmodule alsa.so\naudio_player alsa,null\naudio_source ausine,440\naudio_alert alsa,null\n"
    } else {
        "audio_player pulse,\naudio_source pulse,\naudio_alert pulse,\n"
    };
    format!(
        "# Written by phoned; changes are overwritten.\n\
         module_path /usr/lib/baresip/modules\n\
         sip_listen {listen}\n\
         module opus.so\n\
         module g722.so\n\
         module g711.so\n\
         module pulse.so\n\
         module stun.so\n\
         module ice.so\n\
         module srtp.so\n\
         module_app account.so\n\
         module_app menu.so\n\
         module_app ctrl_dbus.so\n\
         ctrl_dbus_use session\n\
         {mwi}{audio}"
    )
}

/// How often to ping the provider. A mobile network shares one address among many
/// phones (carrier-grade NAT) and forgets an idle mapping, often within a minute,
/// after which calls to this phone stop arriving with no error; registering is
/// hourly. A SIP OPTIONS request (baresip's `options` command) goes out from the
/// same SIP socket as the registration, so it keeps that mapping open. baresip
/// 1.1.0 has no keep-alive of its own unless the provider supports SIP Outbound.
pub const KEEP_ALIVE: Duration = Duration::from_secs(25);

/// Where to send the keep-alive: the account's server (with its port and
/// transport), or None for a local test account, which has nothing to keep open.
pub fn keep_alive_target(account: &str) -> Option<String> {
    let d = domain(account);
    if d.is_empty() || d.starts_with("127.") || d.starts_with("localhost") {
        return None;
    }
    Some(format!("sip:{}", phone_core::sip::split(account).1))
}

/// The accounts line: the address, its password, and how to register. Media is
/// encrypted when the provider offers it.
pub fn account_line(account: &str, password: &str, auth_user: &str, proxy: &str, register: bool) -> String {
    let pw = password.replace(['\n', '\r', ';', '>', '"'], "");
    let mut line = format!("<{account}>;auth_pass={pw};mediaenc=srtp;answermode=manual");
    let auth_user = phone_core::sip::auth_user(auth_user);
    if !auth_user.is_empty() {
        line.push_str(&format!(";auth_user={auth_user}"));
    }
    if valid_proxy(proxy) {
        line.push_str(&format!(";outbound=\"{proxy}\""));
    }
    if !register {
        line.push_str(";regint=0");
    }
    line
}

/// The local IPv4 address this machine reaches the internet from, or None with
/// no route out. Connecting a UDP socket sends nothing; it only asks the kernel
/// which route and address it would use. A change means a new network (Wi-Fi to
/// mobile data, a new address on either), where the registration still points at
/// the old address and calls stop arriving until baresip registers again. IPv4
/// only: baresip listens on 0.0.0.0, so an IPv6 address (and its rotating privacy
/// addresses) would only restart it for nothing.
pub fn route_address() -> Option<std::net::IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("1.1.1.1:53").ok()?;
    s.local_addr().ok().map(|a| a.ip())
}

/// Whether to start baresip again for a network change: the address moved, and no
/// SIP call would be cut off (a restart ends baresip's calls; its own check, every
/// 60 s, re-INVITEs a live call to the new address instead).
pub fn should_reregister(
    registered_from: Option<std::net::IpAddr>,
    now: Option<std::net::IpAddr>,
    sip_call: bool,
) -> bool {
    now.is_some() && now != registered_from && !sip_call
}

/// One event from baresip, the parts phoned uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallEvent {
    pub kind: String,
    pub id: String,
    pub peer: String,
    pub incoming: bool,
    pub param: String,
}

pub fn parse_event(json: &str) -> Option<CallEvent> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    Some(CallEvent {
        kind: s("type"),
        id: s("id"),
        peer: s("peeruri"),
        incoming: s("direction") == "incoming",
        param: s("param"),
    })
}

/// New voicemails in an `MWI_NOTIFY` event: ctrl_dbus sends every event's details
/// as JSON, with the provider's message-summary body in "param".
pub fn voicemails_from_event(json: &str) -> u32 {
    parse_event(json).map(|e| phone_core::sip::new_voicemails(&e.param)).unwrap_or(0)
}

/// Why registering failed, in words, from a `REGISTER_FAIL` event's JSON (its
/// "param" is the SIP reply or the error).
pub fn failure_from_event(json: &str) -> String {
    phone_core::sip::explain(&parse_event(json).map(|e| e.param).unwrap_or_else(|| json.to_string()))
}

/// How a call that never connected ended, from the SIP reason baresip reports.
pub fn refusal(param: &str) -> Option<phone_core::tones::Progress> {
    use phone_core::tones::Progress;
    let code: u16 = param.split_whitespace().next().and_then(|c| c.parse().ok()).unwrap_or(0);
    match code {
        486 | 600 => Some(Progress::Busy),
        404 | 408 | 410 | 480 | 484 | 488 | 500..=599 | 604 => Some(Progress::Congestion),
        _ => None,
    }
}

/// phoned's handle on its baresip.
pub struct Sip {
    session: zbus::Connection,
    /// The bus connection of the baresip phoned started.
    owner: Mutex<Option<String>>,
    pub status: Mutex<String>,
    /// New voicemails, from the provider's last message-waiting notice.
    pub voicemail: std::sync::atomic::AtomicU32,
    child: Mutex<Option<tokio::process::Child>>,
    /// One command at a time. baresip's commands act on its current call, so
    /// "callfind <id>" and the command after it must not be split by another
    /// task's pair, or a hangup meant for one call could end the other.
    busy: tokio::sync::Mutex<()>,
}

impl Sip {
    pub fn new(session: zbus::Connection) -> Self {
        Self {
            session,
            owner: Mutex::new(None),
            status: Mutex::new(String::new()),
            voicemail: std::sync::atomic::AtomicU32::new(0),
            child: Mutex::new(None),
            busy: tokio::sync::Mutex::new(()),
        }
    }

    pub fn status(&self) -> String {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn registered(&self) -> bool {
        self.status() == "registered"
    }

    fn set_status(&self, s: &str) {
        if let Ok(mut st) = self.status.lock() {
            *st = s.to_string();
        }
    }

    async fn proxy(&self) -> zbus::Result<BaresipProxy<'static>> {
        let owner = self.owner.lock().ok().and_then(|o| o.clone()).ok_or(zbus::Error::Failure("SIP is off".into()))?;
        BaresipProxy::builder(&self.session).destination(owner).build().await
    }

    pub async fn invoke(&self, cmd: &str) -> zbus::Result<String> {
        let _one = self.busy.lock().await;
        self.send(cmd).await
    }

    async fn send(&self, cmd: &str) -> zbus::Result<String> {
        self.proxy().await?.invoke(cmd).await.map_err(|e| {
            // baresip went away before answering (it crashed, or was stopped);
            // run() starts it again. zbus reports this as a method error or as
            // the fdo error, so go by the D-Bus name either way.
            let gone = ["org.freedesktop.DBus.Error.NoReply", "org.freedesktop.DBus.Error.ServiceUnknown"];
            if gone.iter().any(|n| e.to_string().contains(n)) {
                zbus::Error::Failure("SIP stopped during the command; it is starting again, so try once more".into())
            } else {
                e
            }
        })
    }

    /// Act on one call: baresip's commands work on the current call, so the call
    /// is chosen first, and nothing else is sent in between.
    pub async fn on_call(&self, id: &str, cmd: &str) -> zbus::Result<String> {
        let _one = self.busy.lock().await;
        self.send(&format!("callfind {id}")).await?;
        self.send(cmd).await
    }

    /// Dial, and return baresip's id for the call.
    pub async fn dial(&self, uri: &str) -> zbus::Result<String> {
        let out = self.invoke(&format!("dial {uri}")).await?;
        out.lines()
            .find_map(|l| l.trim().strip_prefix("call id: "))
            .map(|s| s.trim().to_string())
            .ok_or_else(|| zbus::Error::Failure(format!("SIP did not place the call: {}", out.trim())))
    }

    pub fn stop(&self) {
        if let Ok(mut c) = self.child.lock() {
            if let Some(mut child) = c.take() {
                let _ = child.start_kill();
            }
        }
        if let Ok(mut o) = self.owner.lock() {
            *o = None;
        }
    }
}

/// Run baresip while SIP is on, restart it when it stops or the account changes,
/// and pass its events to the phone. Runs for phoned's lifetime.
pub async fn run(phone: Arc<Phone>, changed: Arc<tokio::sync::Notify>) {
    let mut failures: u32 = 0;
    loop {
        let enabled = phone.flag(phone_api::keys::SIP_ENABLED);
        let account = phone.setting(phone_api::keys::SIP_ACCOUNT);
        if !enabled || !valid_account(&account) {
            phone.sip.stop();
            let s = if enabled { "failed: needs a username and server" } else { "" };
            if phone.sip.status() != s {
                phone.sip.set_status(s);
                phone.status_changed().await;
            }
            changed.notified().await;
            continue;
        }
        let started = std::time::Instant::now();
        let from = route_address();
        match start(&phone, &account).await {
            Ok(child_pid) => {
                let settings_changed = tokio::select! {
                    _ = follow(&phone, child_pid, keep_alive_target(&account)) => {
                        tracing::warn!("baresip stopped; starting it again");
                        false
                    }
                    _ = changed.notified() => {
                        tracing::info!("SIP settings changed");
                        true
                    }
                    _ = network_moved(&phone, from) => {
                        tracing::info!("the network changed; registering SIP again");
                        true
                    }
                };
                phone.sip.stop();
                phone.sip_lost().await;
                // Straight on with new settings (or to off), and after a crash of
                // one that had been running fine; only one that keeps dying at
                // once waits below.
                if settings_changed || started.elapsed() > Duration::from_secs(30) {
                    failures = 0;
                    continue;
                }
            }
            Err(e) => {
                tracing::warn!("SIP: {e}");
                phone.sip.set_status(&format!("failed: {e}"));
                phone.status_changed().await;
            }
        }
        // Do not spin when it keeps failing: 10 s, then doubling to ten minutes.
        failures += 1;
        let wait = Duration::from_secs((10u64 << failures.min(6).saturating_sub(1)).min(600));
        let _ = tokio::time::timeout(wait, changed.notified()).await;
    }
}

async fn start(phone: &Arc<Phone>, account: &str) -> Result<u32, String> {
    let d = dir();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let _ = std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700));
    let password = std::fs::read_to_string(password_file()).unwrap_or_default();
    // A local test account (sip:me@127.0.0.1) has nothing to register with.
    let local = domain(account).starts_with("127.") || domain(account).starts_with("localhost");
    let listen = std::env::var("DOLPHONE_SIP_LISTEN").unwrap_or_else(|_| "0.0.0.0:5060".into());
    let notices = phone.flag(phone_api::keys::SIP_VOICEMAIL_NOTICES);
    std::fs::write(d.join("config"), config(&listen, notices)).map_err(|e| e.to_string())?;
    let accounts = d.join("accounts");
    let proxy = phone.setting(phone_api::keys::SIP_PROXY);
    let auth_user = phone.setting(phone_api::keys::SIP_AUTH_USER);
    std::fs::write(&accounts, account_line(account, password.trim(), &auth_user, &proxy, !local))
        .map_err(|e| e.to_string())?;
    std::fs::set_permissions(&accounts, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;

    // A new account (or a restart) starts with no count until the provider says.
    phone.sip.voicemail.store(0, std::sync::atomic::Ordering::SeqCst);

    // One left running by a phoned that crashed holds the port and the bus name.
    let _ = std::process::Command::new("pkill").arg("-f").arg(format!("^baresip -f {}$", d.display())).status();
    let child = tokio::process::Command::new("baresip")
        .arg("-f")
        .arg(&d)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "baresip is not installed".to_string())?;
    let pid = child.id().ok_or("baresip exited at once")?;
    if let Ok(mut c) = phone.sip.child.lock() {
        *c = Some(child);
    }
    phone.sip.set_status(if local { "registered" } else { "registering" });

    // Wait for it on the bus, and make sure it is ours.
    let dbus = zbus::fdo::DBusProxy::new(&phone.session).await.map_err(|e| e.to_string())?;
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let Ok(owner) = dbus.get_name_owner(NAME.try_into().expect("name")).await else { continue };
        let theirs = dbus.get_connection_unix_process_id(owner.clone().into()).await.unwrap_or(0);
        if theirs != pid {
            return Err("another program holds baresip's bus name".into());
        }
        if let Ok(mut o) = phone.sip.owner.lock() {
            *o = Some(owner.to_string());
        }
        tracing::info!(account = %account.split('@').nth(1).unwrap_or(""), "SIP running");
        phone.status_changed().await;
        return Ok(pid);
    }
    Err("baresip did not come up on the bus".into())
}

/// Wait until the machine reaches the internet from a different address than
/// `from`, at a moment no SIP call exists. Looked at every 5 s (a few socket
/// syscalls, no packets), and the new address must hold on two looks in a row: a call that
/// arrives as the network moves has been taken on by then, so it is seen.
async fn network_moved(phone: &Arc<Phone>, from: Option<std::net::IpAddr>) {
    let mut tick = tokio::time::interval(Duration::from_secs(5));
    tick.tick().await;
    let mut seen = None;
    loop {
        tick.tick().await;
        let now = route_address();
        if !should_reregister(from, now, phone.has_sip_call().await) {
            seen = None;
            continue;
        }
        if seen == Some(now) {
            return;
        }
        seen = Some(now);
    }
}

/// Pass baresip's events on until it goes away.
async fn follow(phone: &Arc<Phone>, pid: u32, ping: Option<String>) {
    let p = match phone.sip.proxy().await {
        Ok(p) => p,
        Err(e) => return tracing::warn!("SIP: no proxy for baresip: {e}"),
    };
    let mut events = match p.receive_event().await {
        Ok(ev) => ev,
        Err(e) => return tracing::warn!("SIP: could not follow baresip's events: {e}"),
    };
    tracing::debug!(dest = ?p.inner().destination(), "following baresip's events");
    let mut texts = match p.receive_message().await {
        Ok(m) => m,
        Err(e) => return tracing::warn!("SIP: could not follow baresip's messages: {e}"),
    };
    let mut alive = tokio::time::interval(Duration::from_secs(5));
    let mut pinged = std::time::Instant::now();
    loop {
        tokio::select! {
            Some(sig) = events.next() => {
                let Ok(a) = sig.args() else {
                    tracing::debug!("a baresip event that did not parse");
                    continue;
                };
                tracing::debug!(kind = a.kind, "baresip event");
                match a.kind {
                    "REGISTER_OK" => {
                        if !phone.sip.registered() {
                            phone.sip.set_status("registered");
                            phone.status_changed().await;
                        }
                    }
                    "MWI_NOTIFY" => {
                        let n = voicemails_from_event(a.param);
                        let was = phone.sip.voicemail.swap(n, std::sync::atomic::Ordering::SeqCst);
                        if was != n {
                            tracing::info!(new = n, "voicemail waiting");
                            phone.status_changed().await;
                        }
                    }
                    "REGISTER_FAIL" => {
                        phone.sip.set_status(&format!("failed: {}", failure_from_event(a.param)));
                        phone.status_changed().await;
                    }
                    _ => {
                        if let Some(e) = parse_event(a.param) {
                            phone.sip_event(e).await;
                        }
                    }
                }
            }
            Some(sig) = texts.next() => {
                if let Ok(a) = sig.args() {
                    if a.ctype.starts_with("text/plain") {
                        phone.sip_text(a.peer, a.body).await;
                    }
                }
            }
            _ = alive.tick() => {
                if let Some(target) = ping.as_ref().filter(|_| pinged.elapsed() >= KEEP_ALIVE) {
                    pinged = std::time::Instant::now();
                    // Its own task: a slow answer must not hold up call events.
                    let (phone, cmd) = (phone.clone(), format!("options {target}"));
                    tokio::spawn(async move {
                        if let Err(e) = phone.sip.invoke(&cmd).await {
                            tracing::debug!("SIP keep-alive: {e}");
                        }
                    });
                }
                // Reap it to know: a crashed baresip that nobody waits on is a
                // zombie, and a zombie still has its /proc entry.
                let gone = match phone.sip.child.lock() {
                    Ok(mut c) => match c.as_mut() {
                        Some(child) => !matches!(child.try_wait(), Ok(None)),
                        None => true,
                    },
                    Err(_) => !std::path::Path::new(&format!("/proc/{pid}")).exists(),
                };
                if gone {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_are_checked() {
        assert!(valid_account("sip:alex@sip.example.com"));
        assert!(valid_account("sip:61491570156@voip.example.net:5061;transport=tls"));
        assert!(!valid_account("sip:alex@example.com>;auth_pass=x"), "nothing that edits the account line");
        assert!(!valid_account("sip:alex@example.com;outbound=evil"));
        assert!(!valid_account("alex@example.com"));
        assert!(!valid_account("sip:@example.com"));
        assert!(!valid_account("sip:alex@exa\nmple.com"));
        assert!(valid_proxy("sip:proxy.example.net:5061;transport=tls"));
        assert!(!valid_proxy("sip:user@proxy.example.net"));
        assert!(!valid_proxy("sip:proxy\";x"));
    }

    #[test]
    fn numbers_and_uris() {
        assert_eq!(number_of("sip:+61491570156@voip.example.net"), "+61491570156");
        assert_eq!(number_of("<sip:0491570156@10.0.0.1;user=phone>"), "0491570156");
        assert_eq!(number_of("sip:alex@example.com"), "sip:alex@example.com");
        let acct = "sip:me@voip.example.net";
        assert_eq!(number_from("<sip:+61491570156@voip.example.net:5060>", acct, ""), "+61491570156");
        assert_eq!(
            number_from("sip:+61491570156@203.0.113.9", acct, ""),
            "sip:+61491570156@203.0.113.9",
            "a number claimed from elsewhere stays an address"
        );
        assert_eq!(
            number_from("sip:+61491570156@proxy.example", acct, "sip:proxy.example;transport=tls"),
            "+61491570156"
        );
        assert_eq!(
            uri_for("+61491570156", "sip:me@voip.example.net;transport=tls"),
            "sip:+61491570156@voip.example.net"
        );
        assert_eq!(uri_for("sip:alex@example.com", "sip:me@x"), "sip:alex@example.com");
    }

    #[test]
    fn events_and_refusals() {
        let e = parse_event(r#"{"type":"CALL_INCOMING","class":"call","direction":"incoming","peeruri":"sip:+61491570156@x","id":"ab12","param":"sip:+61491570156@x"}"#).unwrap();
        assert_eq!((e.kind.as_str(), e.id.as_str(), e.incoming), ("CALL_INCOMING", "ab12", true));
        use phone_core::tones::Progress;
        assert_eq!(refusal("486 Busy Here"), Some(Progress::Busy));
        assert_eq!(refusal("404 Not Found"), Some(Progress::Congestion));
        assert_eq!(refusal("Connection reset by peer"), None);
    }

    #[test]
    fn the_password_cannot_change_the_account_line() {
        let l = account_line("sip:me@x", "pw;regint=0>\nsip:evil", "", "", true);
        assert!(!l.contains('\n'));
        assert_eq!(l.matches(';').count(), 3, "only phoned's own parameters: {l}");
        assert!(!l.contains(";regint"), "a real account registers on baresip's hour: {l}");
        let l = account_line("sip:me@x", "pw", "auth id;regint=0>", "", true);
        assert!(l.ends_with(";auth_user=authidregint=0"), "the auth username cannot add parameters either: {l}");
        assert!(account_line("sip:me@127.0.0.1", "", "", "", false).ends_with(";regint=0"));
    }

    #[test]
    fn keep_alive_goes_to_the_server() {
        assert_eq!(keep_alive_target("sip:me@voip.example.net").as_deref(), Some("sip:voip.example.net"));
        assert_eq!(
            keep_alive_target("sip:me@voip.example.net:5061;transport=tls").as_deref(),
            Some("sip:voip.example.net:5061;transport=tls")
        );
        assert_eq!(keep_alive_target("sip:me@127.0.0.1:5072"), None, "the local test account");
        assert!(!config("0.0.0.0:5060", false).contains("mwi"), "voicemail notices are opt-in");
        assert!(config("0.0.0.0:5060", true).contains("module mwi.so"));
    }

    #[test]
    fn events_carry_json() {
        // As baresip 1.1.0's ctrl_dbus sends them (event_encode_dict).
        let mwi = r#"{"type":"MWI_NOTIFY","class":"mwi","accountaor":"sip:me@x","param":"Messages-Waiting: yes\r\nVoice-Message: 2/5 (0/0)\r\n"}"#;
        assert_eq!(voicemails_from_event(mwi), 2);
        assert_eq!(voicemails_from_event("not json"), 0);
        let fail = r#"{"type":"REGISTER_FAIL","class":"register","accountaor":"sip:me@x","param":"401 Unauthorized"}"#;
        assert_eq!(failure_from_event(fail), "wrong username or password");
    }

    #[test]
    fn a_new_network_registers_again_but_never_cuts_a_call() {
        let (a, b) = (Some("192.168.1.20".parse().unwrap()), Some("10.64.3.7".parse().unwrap()));
        assert!(should_reregister(a, b, false), "Wi-Fi to mobile data");
        assert!(!should_reregister(a, b, true), "not in the middle of a SIP call");
        assert!(!should_reregister(a, a, false), "the same network");
        assert!(!should_reregister(a, None, false), "no network: nothing to register with yet");
        assert!(should_reregister(None, b, false), "the network came back");
    }
}
