//! A SIP account as a provider hands it out: a username, a password and a server.
//!
//! phoned keeps one SIP address (`sip:user@server`), but providers' welcome emails,
//! and Android's own SIP settings before Android 12, give the parts separately, so
//! the apps ask for them that way and join them here.

/// The username and the server of an address (`sip:me@voip.example.net:5061;transport=tls`
/// gives `me` and `voip.example.net:5061;transport=tls`).
pub fn split(account: &str) -> (String, String) {
    let rest = account.trim();
    let rest = rest.strip_prefix("sip:").or_else(|| rest.strip_prefix("sips:")).unwrap_or(rest);
    match rest.split_once('@') {
        Some((user, server)) => (user.to_string(), server.to_string()),
        None => (rest.to_string(), String::new()),
    }
}

/// The address for a username and a server, once both are there. Either may
/// carry a `sip:`, and a whole `user@server` typed as the username is taken
/// whole, so pasting what the provider sent works too.
pub fn join(user: &str, server: &str) -> Option<String> {
    let strip = |s: &str| {
        let s = s.trim();
        s.strip_prefix("sip:").or_else(|| s.strip_prefix("sips:")).unwrap_or(s).to_string()
    };
    let (mut user, mut server) = (strip(user), strip(server));
    if let Some((u, s)) = user.clone().split_once('@') {
        user = u.to_string();
        if !s.is_empty() {
            server = s.to_string();
        }
    }
    (!user.is_empty() && !server.is_empty()).then(|| format!("sip:{user}@{server}"))
}

/// An auth username as typed (some providers call it the auth ID): no spaces, and
/// nothing that would end or add to baresip's account line (`;`, `>`, `"`), or
/// end the quoted username in the digest header (`\`).
pub fn auth_user(typed: &str) -> String {
    typed.chars().filter(|c| !c.is_whitespace() && !";>\"\\".contains(*c)).collect()
}

/// New voicemails in a provider's message-waiting notice (RFC 3842's
/// `application/simple-message-summary`): the new count from `Voice-Message:
/// new/old`, or 1 for `Messages-Waiting: yes` with no count, else 0.
pub fn new_voicemails(summary: &str) -> u32 {
    let field = |name: &str| {
        summary.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim().eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    };
    let waiting = field("Messages-Waiting").is_some_and(|v| v.eq_ignore_ascii_case("yes"));
    let count = field("Voice-Message").and_then(|v| v.split('/').next()?.trim().parse::<u32>().ok());
    match (count, waiting) {
        (Some(n), _) => n,
        (None, true) => 1,
        (None, false) => 0,
    }
}

/// Why registering failed, in words for the owner, from the SIP reply or the
/// error baresip reports.
pub fn explain(reason: &str) -> String {
    let r = reason.trim();
    let code: u16 = r.split_whitespace().next().and_then(|c| c.parse().ok()).unwrap_or(0);
    let lower = r.to_ascii_lowercase();
    match code {
        401 | 403 | 407 => "wrong username or password".into(),
        404 => "the server does not know this username".into(),
        423 => "the server wants fewer registrations".into(),
        408 | 503 | 504 => "no answer from the server".into(),
        _ if lower.contains("timed out") || lower.contains("unreachable") || lower.contains("refused") => {
            "no answer from the server".into()
        }
        _ if lower.contains("not known") || lower.contains("no such") || lower.contains("dns") => {
            "the server's name was not found".into()
        }
        _ => r.chars().take(60).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_and_back() {
        assert_eq!(split("sip:me@voip.example.net"), ("me".into(), "voip.example.net".into()));
        assert_eq!(split("sip:0291234567@sip.example.net:5061;transport=tls").1, "sip.example.net:5061;transport=tls");
        assert_eq!(split(""), (String::new(), String::new()));
        assert_eq!(join("me", "voip.example.net").as_deref(), Some("sip:me@voip.example.net"));
        assert_eq!(join(" sip:me ", "sip:voip.example.net ").as_deref(), Some("sip:me@voip.example.net"));
        assert_eq!(join("me@voip.example.net", "").as_deref(), Some("sip:me@voip.example.net"), "pasted whole");
        assert_eq!(join("me@new.example.net", "old.example.net").as_deref(), Some("sip:me@new.example.net"));
        assert_eq!(join("me", ""), None);
        assert_eq!(join("", "voip.example.net"), None);
    }

    #[test]
    fn voicemail_counts() {
        let rfc =
            "Messages-Waiting: yes\r\nMessage-Account: sip:alice@vmail.example.com\r\nVoice-Message: 2/8 (0/2)\r\n";
        assert_eq!(new_voicemails(rfc), 2);
        assert_eq!(new_voicemails("Messages-Waiting: yes\r\n"), 1, "waiting, no count");
        assert_eq!(new_voicemails("Messages-Waiting: no\r\nVoice-Message: 0/3\r\n"), 0);
        assert_eq!(new_voicemails("messages-waiting: YES\nvoice-message: 3/0\n"), 3, "any case");
        assert_eq!(new_voicemails(""), 0);
    }

    #[test]
    fn auth_usernames_stay_in_their_field() {
        assert_eq!(auth_user(" 7001 "), "7001");
        assert_eq!(auth_user("7001;regint=0>"), "7001regint=0");
        assert_eq!(auth_user("ab\\"), "ab", "a backslash would escape the digest's closing quote");
        assert_eq!(auth_user(""), "");
    }

    #[test]
    fn failures_in_words() {
        assert_eq!(explain("401 Unauthorized"), "wrong username or password");
        assert_eq!(explain("403 Forbidden"), "wrong username or password");
        assert_eq!(explain("408 Request Timeout"), "no answer from the server");
        assert_eq!(explain("Connection timed out [110]"), "no answer from the server");
        assert_eq!(explain("Name or service not known"), "the server's name was not found");
        assert_eq!(explain("423 Interval Too Brief"), "the server wants fewer registrations");
        assert_eq!(explain("488 Not Acceptable Here"), "488 Not Acceptable Here");
        assert_eq!(explain("599 Something new"), "599 Something new");
    }
}
