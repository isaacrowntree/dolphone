# Internals

## Architecture

### The pieces

| Crate | Runs as | Job |
|---|---|---|
| `phone-core` | library | numbers (canonical form, display, emergency / premium / short classes, prefixes), message text cleaning, SMS segments and one-time codes, vCard contacts (import, merge, edit), supplementary-service codes (TS 22.030), the store (SQLite, or SQLCipher when encrypted: messages with MMS parts, calls, alerts, grants, audit; behind the `db` feature, which the panel apps leave out), countries' call-progress tones, local time |
| `phone-api` | library | D-Bus names, wire types, client proxies; usable alone by scripts |
| `phone-bus` | library | a front end's worker thread: subscribes to phoned, runs calls off the UI thread, survives phoned restarting |
| `phoned` | systemd user service | ModemManager client, calls, texts, MMS (mmsd-tng), emergency alerts, confirmations, grants, call audio (with a serial PCM bridge), ringer, tones, LEDs, Bluetooth and phonebook copy, jack, SIP (baresip), KDE Connect, device profiles, modem AT setup and service codes (on its own spare AT port if any), Messages PIN, rules on texts, uplink alerts, sleep and wake, desktop notifications, the store's sealed key |
| `dolphone-gateway` | optional user service | HTTP SMS gateway on phoned's API, localhost only by default |
| `phonectl` | CLI | everything a front end can do; `phonectl fake ...` plays the far end against fake-mm |
| `fake-mm` | dev service | ModemManager stand-in, one scriptable modem: calls, texts, delivery reports, cell broadcast, SIM PIN, call waiting, conferences, AT commands as a Quectel answers them (refused without debug mode), a spare AT port as a pty, cells heard (GetCellInfo); plus `fake-mmsd`, an mmsd-tng stand-in on the session bus |
| `apps/dialer`, `apps/messages`, `apps/settings` | FlipCTL apps | panel front ends (Wayland clients on flipctl's compositor, flipctl-app's widgets) |
| `apps/panel` | library | shared by the three: the `Host` they run on (FlipCTL's panel, or a plain window elsewhere), the motor, the lent keyboard, the tick |
| `apps/desktop` | desktop app | desktop-mode front end |

### Design rules

1. **Add to FlipCTL, never replace it.** No own launcher, status bar or keyboard;
   FlipCTL's widgets, fonts, soft-key roles; apps raised with `flipctl open`; SIM, APN
   and data left to the 5G Modem app. Modem settings: only VoLTE, carrier profile,
   USB call audio, refusing 2G when asked.
2. **One owner per thing.** phoned is ModemManager's only Voice and Messaging client
   (NetworkManager and the 5G Modem app read data and signal; mmsd-tng fetches MMS
   for phoned), except PipeWire's Bluetooth hands-free support, which follows calls
   so headsets work without reimplementing HFP. Front ends talk to neither. The
   package conflicts with GNOME Calls and Chatty.
3. **Nothing waits on a UI thread or blocks phoned's async threads.** Bus calls run in
   `phone-bus`'s worker; PipeWire tools run on blocking threads with time limits (a
   synchronous `pw-dump` once froze call signals for 25 s).
4. **Untrusted input is cleaned once, on the way in.** Sender names and bodies lose
   control, bidi-override and zero-width characters and are capped before the store,
   a log or a screen.
5. **Flipper One first; other machines by data.** Hardware around the modem is a
   device profile (`dist/devices/*.toml`, see [Devices](HARDWARE.md#devices)).
6. **Measured in the panel's fonts.** Every panel position is computed in Rust, text
   is wrapped and cut with the bitmap font that draws it, and screens render
   headlessly in tests (`DOLPHONE_RENDER=1 cargo test`).

### A call

1. ModemManager adds a Call object: `Voice.CallAdded`.
2. phoned checks the block list, watches `StateChanged`, emits `Calls.CallAdded`,
   starts the ringer (PipeWire, notification role), runs `flipctl open <Dialer bundle>`,
   and notifies the desktop if one is running.
3. The Dialer shows the incoming screen, ignores keys for 400 ms, and vibrates while
   ringing.
4. Run: `Calls.Answer` → phoned → `Call.Accept` (`Voice.HoldAndAccept` when another
   call is live).
5. `ACTIVE`: phoned stops the ringer, starts the route's two loopbacks
   ([Audio](#audio)), emits `CallChanged`.
6. `TERMINATED` (Run after a 1.5 s lockout, far end, or headset button): phoned logs
   it (answered, missed, declined, cancelled, blocked), tears audio down, emits
   `CallRemoved`, notifies a missed call, and deletes the Call object.

### A SIP call

phoned runs its own baresip (files in `~/.config/dolphone/sip/`), over baresip's D-Bus
control module, listening only to the process it started. `CALL_INCOMING`, `CALL_ESTABLISHED`, `CALL_CLOSED` … map onto the
cellular states: the same `Live` call, with `internet: true`. `Phone::dial` picks the
network: a SIP address always SIP, an emergency number never, otherwise the owner's
choice (always, or only with no mobile signal).

Keeping calls arriving:

- **Pings the provider every 25 s** (a SIP OPTIONS, baresip's `options` command, from
  the same SIP socket as the registration). A mobile network's shared address
  (carrier-grade NAT) forgets an idle mapping, often within a minute, after which
  incoming calls stop with no error. Registering stays at baresip's hour. The local
  test account (127.0.0.1) neither pings nor registers (`regint=0`).
- **Registers again on a new network.** Every 5 s phoned asks the kernel which local
  address reaches the internet (a connected UDP socket, no packets sent). When it
  changes (Wi-Fi to mobile data, a new address) and holds for two looks, baresip is
  restarted, unless a SIP call is ringing, live or starting (a restart ends calls;
  baresip's own check, every 60 s, re-INVITEs a live one instead). IPv4 only, as
  baresip listens on 0.0.0.0.
- **Registers again after sleep** (logind's `PrepareForSleep`): baresip is restarted,
  unless a SIP call exists. Each restart clears the voicemail count until the
  provider's next notice.
- **Voicemail waiting**, opt-in (Settings > Calls over the internet > Voicemail
  alerts, `sip_voicemail_notices`): baresip's `mwi` module subscribes to the
  provider's message-summary after registering. Off by default because in baresip
  1.1.0 a refused subscription is asked again on every registration, and one failing
  at the network can repeat at once; phoned reads the new count from `MWI_NOTIFY`
  (`Voice-Message: new/old`) into `ModemStatus.voicemail`, shown on the panel Dialer's
  home line ("1 new voicemail") and by `phonectl status`.
- **Auth username** (`sip_auth_user`) for providers that check the password against an
  ID other than the account's.

### A text

- **In:** `Messaging.Added` → wait for all parts → clean → drop if blocked → store →
  `MessageAdded`, notify → delete from the modem (a full modem stops accepting
  texts) → the owner's rules (`~/.config/dolphone/rules.json`), text as JSON on
  stdin, no shell.
- **Out:** `Messages.Send` → confirmation (or a standing grant) → Sending →
  `Messaging.Create` + `Sms.Send` → Sent or Failed. With delivery reports on, the
  modem's copy is deleted once Delivered.

### An emergency alert

CellBroadcast channels: the 3GPP alert ranges. Each `Cbm` is classed by channel
(national, extreme, severe, Amber, test, information), dropped if its class is off
(national cannot be), stored once, emitted as `Messages.AlertReceived`, sounded with
the alert tone, shown full screen on panel and desktop, deleted from the modem.

### Confirmations

A `Request` (expires in two minutes) is needed to dial or text from an outside
program (a script, `phonectl`, another app), dial any premium number or short code,
dial an emergency number from outside, or wipe the store. Only a press on the panel
(the Dialer is raised) or a click on the desktop releases it.
"Inside" is decided by the executable behind the D-Bus caller; limits in
[Security](security.md).

A **standing grant** lets one program text listed numbers (or a prefix) up to an
hourly limit until a date: requested with `Settings.RequestGrant`, allowed once on
the device, revoked in Phone Settings. Premium, short and emergency numbers cannot
be granted. Every outside request goes to the **audit log** (numbers masked), shown
in Phone Settings.

### Where things live

| What | Where |
|---|---|
| Messages, call log, alerts, grants, audit, blocks, settings | `~/.local/share/dolphone/dolphone.db` (0600) |
| MMS parts | `~/.local/share/dolphone/mms/` (0700); in the store when encrypted |
| KDE Connect certificate, paired laptops | `~/.local/share/dolphone/kdeconnect/` |
| Contacts | `~/.local/share/dolphone/contacts/*.vcf` |
| Store's sealed key (when encrypted) | `~/.config/dolphone/store-key.cred` |
| SMS gateway token | `~/.config/dolphone/gateway.token` (0600) |
| Device profiles | built in; `/usr/share/dolphone/devices/`; `~/.config/dolphone/devices/` |
| Audio overrides | `~/.config/dolphone/audio.json` |
| Rules on incoming texts | `~/.config/dolphone/rules.json` |
| SIP config, account, password | `~/.config/dolphone/sip/` (0700; accounts and password 0600) |
| Ring tones, handoff file, desktop socket, MMS parts shown from an encrypted store | `$XDG_RUNTIME_DIR/dolphone/` |
| Panel apps | `~/Apps/Phone/dolphone-*-aarch64.fap.AppImage` |

## Audio

FlipCTL pins hosted apps' sound to the panel speaker, so only phoned routes calls.

### Routes

| Route | Output | Microphone | Echo cancelled |
|---|---|---|---|
| Speaker | codec, speaker side (`dolphone_ec_sink`) | device mic (`dolphone_ec_source`) | yes, WebRTC in PipeWire |
| Headset (3.5 mm) | codec, headphone side | headset mic (TRRS) | no |
| Bluetooth | headset sink, in its hands-free profile for the call | headset mic | the headset's own |
| Earpiece (where present) | codec earpiece, via the profile's `earpiece_commands` | device mic | no |

A mobile call is two `pw-loopback`s, started when the call connects:

```
dolphone-downlink:  modem capture  ─▶ output for the route
dolphone-uplink:    mic for route  ─▶ modem playback
```

- Mute stops the uplink only. Loopbacks stop with the last call; start and stop are
  queued in order on one audio thread. Outgoing calls get audio while ringing out.
- A route change restarts only the loopback whose end moved (speaker to headset on
  the codec moves neither; only mixer commands run).
- Streams carry `node.dont-reconnect` and `node.dont-fallback`: when their device
  goes, WirePlumber ends them instead of moving them to the default
  (`linking/prepare-link.lua`). During a call phoned restarts dead loopbacks every
  couple of seconds, which also recovers from a PipeWire restart.
- **Speaker:** via the echo canceller (`dist/pipewire/dolphone-echo-cancel.conf`),
  whose streams phoned points at the profile's `codec_sink` and `mic_source` with
  `target.object` in PipeWire's default metadata (`linking/find-defined-target.lua`).
- **Bluetooth:** from A2DP (no mic) phoned switches to the highest-priority profile
  with an input route (`headset-head-unit`, HFP/HSP, as
  `device/autoswitch-bluetooth-profile.lua` picks) with
  `pw-cli set-param <device> Profile '{ index: N, save: false }'`, waits for the mic,
  then starts the loopbacks. The old profile returns when the call ends or leaves
  Bluetooth.
- **SIP:** baresip uses PipeWire itself; phoned sets `auplay` and `ausrc` on connect
  and on each route change. Mute is baresip's.

### What switches routes

- **Edit** cycles Earpiece → Speaker → Headset → Bluetooth, skipping absent ones.
  Calls start on the earpiece if the profile has one, else the speaker; the desktop
  app's route menu sets one.
- Jack: plugging in takes the call, unplugging falls back to the speaker. phoned
  reads `SW_HEADPHONE_INSERT` from any input device, watching `/dev/input` with
  inotify: a new `event*` node (or udev setting its permissions) triggers a rescan at
  once and a second later. Fallback rescans: once a minute, and when a watched device
  goes.
- Bluetooth: connecting takes the call; disconnecting falls back to jack or speaker.
- A hand-picked route stays until the call ends, unless its device disappears.

### Device wiring

The **device profile** ([Devices](HARDWARE.md#devices)) holds mixer controls, sink and
source, how to spot the modem's audio card, and call start/end commands.

- **Flipper One:** NAU8822 `Speaker Playback Switch` and `Headphone Playback Switch`
  via `amixer` (no UCM profile). The RP2350 watches the jack and headset button.
- **PinePhone:** modem wired to the codec; no loopbacks, only the UCM Voice Call verb
  in `call_start_commands`.
- `~/.config/dolphone/audio.json` (example: `dist/audio.example.json`) overrides any
  profile key.
- `dist/wireplumber/51-dolphone-bluetooth.conf` gives the modem's own sound card the
  lowest `priority.session`, so it is never the default.

### Serial PCM bridge

The SIMCom SIM7600 (uConsole 4G extension) sends mono 16-bit PCM on a serial audio
port after `AT+CPCMREG=1` (SIMCom USB AUDIO Application Note V1.03, §2).
ModemManager's SIMCom plugin (`plugins/simtech/mm-shared-simtech.c`) sends
`AT+CPCMREG=1` / `=0` at audio start and end, names the port as the call's AudioPort,
and reports 8 kHz, or 16 kHz with `AT+CPCMFRM=1`, in AudioFormat. The profile sends
nothing; no ModemManager debug mode needed.

phoned bridges the AudioPort (else the profile's `serial_pcm`) with two `pw-cat`
processes at that rate (default 8 kHz), nodes `dolphone-downlink` and
`dolphone-uplink`, flushing the port as each leg starts. Needs the `dialout` group.
Their clocks drift, so a phoned thread sits between:

```
modem port ─▶ [serial-pcm thread] ─▶ pipe ─▶ pw-cat --playback   (downlink)
modem port ◀─ [serial-pcm thread] ◀─ buffer ◀─ pw-cat --record   (uplink)
```

- Reads 20 ms frames; one uplink frame goes back per frame read, so drift collects
  only in phoned's uplink buffer. The downlink buffer is the pipe, measured with
  `FIONREAD`.
- Each buffer may range 20 to 200 ms; past either bound it returns to 60 ms by whole
  frames (dropped, or silence added). A buffer whose low point stays more than 20 ms
  above 60 ms for a second is trimmed to 60 ms. Realistic drift: a 20 ms skip or gap
  every few minutes.
- No modem data for 200 ms: the uplink runs on phoned's clock. Muted: silence.
- `pw-cat` raw mode moves 4096 bytes through stdio (256 ms at 8 kHz). Both legs run
  under coreutils' `stdbuf -i0 -o0` (so `ps` shows `pw-cat`), giving 5 to 20 ms
  moves, with `--latency 20ms`. Without `stdbuf`, the bridge estimates unplayed data
  and raises the uplink drop bound by the largest burst seen.

### Ringing and tones

Synthesised into `$XDG_RUNTIME_DIR/dolphone/` (else `~/.cache/dolphone/`; never
shared, always 0700), played with `pw-play`.

| Sound | Details |
|---|---|
| **Ring** | 400 ms on, 200 off, 400 on, 2 s off; 400+450 Hz plus some octave. Notification role, on the profile's `codec_sink`, not the default. `speaker_commands` run while ringing; after it (and after a call) the codec returns to the jack if a headset is in. Dialer runs the motor; PTT silences |
| Call-waiting pips | on the call's output |
| **Text tone** | when the ringer is on |
| **Alert tone** | Alarm role, regardless of the ringer. 853 + 960 Hz. Wireless Emergency Alerts cadence (47 CFR 10.520): 2 s, then two 1 s tones, 0.5 s gaps, all twice with 0.5 s between, 10.5 s. Same in every country, as Android outside Japan; EU-Alert (ETSI TS 102 900) leaves it to each country (`ALERT_ATTENTION` in `phone-core/src/tones.rs`) |
| **Call-progress tones** | for the SIM's country (or the owner's setting): busy, congestion, and ringback for networks silent while ringing out (Phone Settings > Calls > Ringback on this phone). ITU-T E.180 cadences in `phone-core/src/tones.rs`. On the call's output (after the call, the route's) |
| Caller's name | espeak-ng, when "Say who is calling" is on; name via stdin, not the command line (readable in `/proc`); deleted once played |

MPRIS players pause on ring and resume after the last call.

### Bluetooth headsets

`dist/wireplumber/51-dolphone-bluetooth.conf` enables the hands-free Audio Gateway
roles, PipeWire's ModemManager integration, and mSBC (16 kHz) where supported.
phoned's BlueZ agent accepts only pairings the owner started from a Dolphone screen
in the last minute, and shows the passkey there.

### Lessons kept

- PipeWire clients in a systemd **user** unit with any sandboxing (ProtectSystem,
  NoNewPrivileges, PrivateTmp) stall seconds to 25 s; phoned's unit has none.
- `pw-dump` to a pipe can take seconds, to a file milliseconds; phoned uses a file.
- Every audio command (mixer commands, `pw-cli`, `pw-dump`) has a time limit, as it
  runs with the audio state locked.
- Where RTKit cannot run (OrbStack), PipeWire clients wait out its D-Bus timeout; the
  dev setup masks `rtkit-daemon`.

## FlipCTL

FlipCTL is the Flipper's panel ([design rules](#design-rules)). It is not a stable API.

### What Dolphone relies on

As of flipctl-slint `87e062a` (2026-12-04, branch `dev`).

| What | Where in FlipCTL | Today | Dolphone |
|---|---|---|---|
| Widget library, fonts, theme, keys | `flipctl-app`, `flipper-ui` (git dependency, default branch) | Builds; nightly rebuilds against the newest commit | The three panel apps link it |
| Bundles and manifest | `tools/appimage`, `app.toml` (`name`, `wayland`, `icon`, `audio`, `folder`) | Unchanged | `scripts/bundle.sh` packs with FlipCTL's tools |
| Where apps live | `~/Apps`, one folder level | Unchanged; the App Manager also fills it from a catalogue | `dolphone-install-apps` copies to `~/Apps/Phone`; not in the catalogue |
| Raising an app | `flipctl open <bundle>`: 0 on the panel, 1 refused, 2 nothing listening | Unchanged | phoned raises the Dialer for a ring or request, one retry on 2 |
| App environment | `wl.rs`: `FLIPCTL_HOSTED=1`, `FLIPCTL_SOCKET`, a per-app `XDG_RUNTIME_DIR` | Per-app since August 2026 | Dialer-to-Messages hand-over in `/run/user/<uid>/dolphone` (`phone_bus::files::runtime_dir`); session bus from flipctl.service's `DBUS_SESSION_BUS_ADDRESS` |
| Back and Escape | Back reaches the app since 2026-11-24; on its first step the app asks for the background with `POST /leave`. Esc does what its label says | Changed | Back steps back; on the first screen calls `flipctl_app::leave()`. Never declines, ends or denies |
| Which app is in front | Wayland window activation | Unchanged, read through Slint's private API, pinned by the lock file | Dialer and Messages vibrate and buzz only when it matters |
| Status bar | `StatusSource`, asking flipctl (`GET /status`) since 2026-12-02 | Changed, rebuild only | `apply_status!` |
| Touchpad and motor | `TouchpadSource`, `Haptic`, opened by the app | flipctl grabs the buttons (2026-11-26), not touchpad or motor | Keypad taps, every vibration |
| Network LEDs | `net_leds.rs`: flipctl draws eth0, eth1, wifi and keeps **Link** dark (2026-11-26); `70-flipctl-devices.rules` opens them to `leds` | Changed | A ring flashes Link only, white, then restores its colour |
| No login session | `flipctl.service` runs as `user` outside any session (2026-11-26); the image lingers the user | Changed | Polkit rule lets a sessionless `dolphone` member use the modem; the package adds the panel's user to `dolphone` and `leds` |
| ModemManager | 5G Modem app runs MM in debug mode (`50-flipctl-debug.conf`), sends `AT+QRSRP` etc. while its Signal page is open, resets the modem on a SIM switch | New | phoned follows resets; AT commands pass regardless of Dolphone's install question |
| Fonts | Panel bitmap fonts | ASCII only, per FlipCTL | Undrawable names fall back to the number |

### How a change is noticed

| Change | Caught by |
|---|---|
| Stops building | `.github/workflows/nightly.yml`, job `upstream`: nightly rebuild and test against FlipCTL's newest commit |
| Behaves differently (all the 2026-11 changes) | job `contract`: fails, listing commits, when FlipCTL touched a file behind the table since the pin (`apps/dialer/Cargo.lock`); the previous pin would have listed 36, all four changes among them |

When `contract` fails:

1. Check the listed commits against the table; fix what moved.
2. Move the apps:
   `for a in dialer messages settings panel; do (cd apps/$a && cargo update -p flipctl-app -p flipper-ui -p flipper-tokens); done`
3. Run unit tests, `scripts/e2e.sh`, `scripts/ui-e2e.sh` ([Tests](#tests)); update the
   table's commit and rows.

Board-only checks (LEDs, session, 5G Modem app beside phoned): the
[bring-up test](HARDWARE.md#bring-up-test). A release records the upstream commit it
was built against.

### Taken from FlipCTL

| Taken | Used for |
|---|---|
| **`attach!`** | soft-key flash, chevrons, status poll, and Escape (close) and Back (background) for keys a handler leaves by returning false (models: `Quit`, the Dialer's `Leave`). Typed characters (USB keyboard, remote view) use the page's `keyed` |
| **`flipctl_app::render`** | headless screen renders in tests (`DOLPHONE_RENDER=1`) |
| **5G Modem app's Signal page** | the field test; Phone Settings' Modem page points to it (`flipctl open` starts bundles only). `phonectl cell` stays for scripts |
| **Lent keyboard** (`type_text`) | numbers, search, non-secret settings. Dolphone's own for text bodies (segment counter), SIP password and PIN (FlipCTL's shows input), and when none is lent (older flipctl, or outside one) |
| **Row icons** (`ListItem.picture`, from `flipctl_app::icon`) | calls in, out, missed; conversations read, unread (`phone_bus::icons`) |
| **Detail gauge** | signal on the Modem page |

### Not taken

| FlipCTL | Why not |
|---|---|
| Status-bar dimming under a modal (`status_scrim`) | Only on FlipCTL's canvas screen; the emergency alert is a detail screen |
| The pages framework (`App`, `Page`, `main!`) | No page keyboard and no modal over a menu, which Messages and Settings need |
| App Manager catalogue | AppImages only; Dolphone needs the `.deb` (phoned, polkit, udev, systemd units), in no apt source on the device |
| LED or notification API | None exists; `leds.rs` and the udev rule stay until one does |

Dolphone's own, with no upstream equivalent: phoned (GNOME Calls and Chatty are
desktop ModemManager clients and would race it), the serial call audio bridge,
confirmations and grants, the polkit rule.

## Developing

### The dev machine

Target: arm64 Debian 13 (trixie), Flipper OS's base.

| Host | Setup |
|---|---|
| Apple Silicon Mac | OrbStack, natively: `scripts/dev-setup.sh` |
| arm64 Debian 13 (a Raspberry Pi, a cloud VM) | `scripts/dev-setup.sh --here` |
| Intel Mac, x86 Linux | daemon, CLI, desktop app and end-to-end tests only; panel apps and bundles need arm64 |

```sh
scripts/dev-setup.sh        # creates `f1`, installs packages and Rust, builds FlipCTL
                            # (tracking its default branch, dev), swaps in fake-mm
```

- The Mac's home appears at the same path inside: edit on the Mac, build inside.
- Set `CARGO_TARGET_DIR` under `~` in the machine's shell; otherwise builds restart
  in `target/` on the slower shared folder.
- OrbStack's file sharing (virtiofs) can briefly show lengthened files cut short
  ("unclosed delimiter"). `scripts/run-dev.sh` drops the page cache first; else run
  `sync; echo 3 | sudo tee /proc/sys/vm/drop_caches`. Do not run `cargo fmt` inside
  right after a big edit on the Mac.

### Running everything

```sh
orb -m f1                     # a shell in the machine, at the same directory
scripts/run-dev.sh            # build, install to ~/.local, (re)start fake-mm, phoned, FlipCTL
```

Open `http://f1.orb.local:8899/`: FlipCTL's browser view with the device's buttons;
the apps are under Apps > Phone.

```sh
phonectl fake ring 0491570156          # the phone rings; the Dialer comes up by itself
phonectl fake sms 0491570156 "hello"
phonectl fake answer | hangup | busy   # the far end
phonectl fake broadcast 4370 "test"    # an emergency alert
phonectl fake lock on                  # the SIM asks for its PIN (1234)
phonectl fake signal 30 5G             # FlipCTL's own status bar follows
phonectl fake cell 'nr serving tac=3010 ci=1B2C physical-ci=3E7 nrarfcn=643334 rsrp=-88'
                                       # what GetCellInfo reports (fake cell default | none | unsupported)
phonectl fake atport                   # the modem's spare AT port (a pty), for phonectl set at_port
phonectl watch                         # every event phoned sends
journalctl --user -u phoned -f
```

`mmcli -m 0`, `mmcli -m 0 --voice-list-calls` and FlipCTL's status bar all read
fake-mm.

### Layout

| | Workspace | Build output (in the dev machine) |
|---|---|---|
| `crates/*`, `apps/desktop` | root `Cargo.toml` | `$CARGO_TARGET_DIR` (`~/dolphone-target` in the scripts) |
| `apps/dialer`, `apps/messages`, `apps/settings`, `apps/panel` | each its own (linking flipctl-app) | `~/dolphone-apps-target`, or `~/dolphone-target/apps` from `bundle.sh` |

Root `cargo fmt`, `clippy` and `test` miss the panel apps; run them in each
`apps/<app>` too (list in CONTRIBUTING). Updating to upstream's newest:
`cargo update -p flipctl-app -p flipper-ui` per app (full loop under
[How a change is noticed](#how-a-change-is-noticed)).

### Tests

The end-to-end scripts start their own phoned and fake-mm and refuse to run beside
another: stop the one `run-dev.sh` started (`pkill -x phoned`). They run `$CARGO_TARGET_DIR/debug`, so build first.

```sh
cargo build --workspace                      # what the scripts run
cargo test --workspace                       # core, daemon, CLI, desktop
scripts/e2e.sh                               # 273 checks: fake-mm, fake-mmsd, phoned, a SIP far end, phonectl, on real buses
scripts/ui-e2e.sh                            # the four apps driven live against phoned and fake-mmsd; screenshots in */target/render/live/
scripts/kdeconnect-e2e.sh                    # 10 checks against the real kdeconnectd (apt install kdeconnect)
cd apps/dialer && DOLPHONE_RENDER=1 cargo test  # behaviour, and every screen to target/render/
python3 tools/showcase.py                    # README pictures from the renders
```

- `scripts/e2e.sh` also: runs a second baresip on loopback as the SIP far end (if
  installed; `phonectl fake sip ...`), with a test tone as phoned's baresip mic
  (`DOLPHONE_SIP_TEST_AUDIO`, debug builds only); stands in for mmsd-tng with
  `fake-mmsd` (`phonectl fake mms ...`); encrypts and unlocks the store where
  `systemd-creds --user` works (systemd 256+, skipped in containers); sends AT
  commands through fake-mm's pty AT port; bridges serial call audio through a pty and
  the session's PipeWire if present.
- `scripts/ui-e2e.sh` runs each app's `live_*` test (ignored by plain `cargo test`):
  device build, events and keys through the app's own paths, each step rendered,
  with human waits (including the Dialer's 400 ms).
- CI: unit tests, `scripts/e2e.sh` and `scripts/ui-e2e.sh` in Debian 13 containers on
  GitHub's arm64 runners (board versions of baresip and PipeWire tools), with the
  container's own system bus for fake-mm. Nightly jobs: [How a change is
  noticed](#how-a-change-is-noticed).

### Bundles and packages

```sh
scripts/bundle.sh             # target/bundles/dolphone-*-aarch64.fap.AppImage (upstream's own tooling)
INSTALL=1 scripts/bundle.sh   # and into ~/Apps/Phone
scripts/package-deb.sh        # target/deb/dolphone_<version>_<arch>.deb (arm64 with the panel apps; amd64 without)
scripts/source-tarball.sh     # the GPL corresponding source for a release
scripts/gen-third-party-licenses.sh   # after any dependency change
```

### Conventions

The [design rules](#design-rules), plus: hardware facts in a profile cite their
source; comments explain why, in full sentences; user-facing strings say what to do,
not what went wrong inside.
