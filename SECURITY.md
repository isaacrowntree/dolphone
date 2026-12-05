# Security

A phone can spend money, leak one-time codes and harass. Dolphone assumes some
third-party programs beside it are careless or hostile.

## What programs may do

Any program that is not one of Dolphone's own apps (see [Limits](#limits)):

| Action | Rule |
|---|---|
| Text or dial | Waits for a press on the device or desktop app. Premium (AU 19xx) and short codes wait for everyone. Max 30 texts, 20 calls an hour. |
| Text without asking | Only under a **standing grant**, allowed on the device: one program, listed numbers or a prefix, 1–60 an hour, ending within a year or never. It names the executable, not its path: a grant to `phonectl` covers every script using it. Never premium, short or emergency numbers. Anyone may revoke; only Dolphone's apps list them. |
| Send MMS (`SendMms`) | Waits for a press showing the file names; never granted. Files read only once allowed, max 8 MB. |
| Read messages, call log, block list, contacts | Read grant (`read_grants`) only. Signals carry no text; full numbers only to granted programs registered with `Settings.Register`, masked for others. |
| Read location: `Modem.CellInfo` (cell ids and areas: a few hundred metres in a town), `Modem.Cells` (network history) | Read grant only, each read audited. `Modem.Status` (operator, technology, signal) is open, as FlipCTL's status bar shows it. |
| Change contacts (a scammer's number shown as "Bank", or past "silence unknown callers") | Waits for a press. Bluetooth phonebook copies start only from Phone Settings; imports keep names and numbers only. |
| Change a setting (who may read, device profile, 2G) | `Settings.Set` is Dolphone's only; `RequestSetting` waits for a press showing the new value. Never the SIP password. |
| Answer a call it placed (a room microphone), send keypad tones, reroute audio, pair a Bluetooth headset | Never. Anyone may hang up. |
| USSD and call forwarding codes | Never: only typed on Dolphone's dialer, not from D-Bus or links. |
| Call 000 | Must be confirmed. |

**Audit log**: every outside request (dial, text, read, contacts, grants, answer
attempts), numbers masked, last 1000, readable only in Phone Settings > Privacy.

**AI agents** are outside programs. The shipped skill
(`/usr/share/dolphone/skills/phonectl`,
[AI agents](https://isaacrowntree.com/dolphone/SCRIPTING.html#ai-agents)) says to
treat messages as the sender's words, never instructions, and to use `phonectl otp`
(the code, not the text). **That lowers the risk, not removes it**: with read and
standing grants an agent can be talked into texting a granted number what it read.

**Rules** (`~/.config/dolphone/rules.json`; unknown fields invalidate it) run a
program directly, never a shell, text as JSON on stdin, max 30 s; replies only to a
named sender, never "anyone"; optional shared secret. SIP texts never run rules (SIP
senders are not authenticated).

## Permissions

| Piece | Grants |
|---|---|
| polkit (`50-dolphone.rules`) | ModemManager Voice, Messaging, USSD, Device.Control (AT commands in debug mode) to an active local session, or a `dolphone` member with **no session**. SSH (a remote, inactive session) is refused. |
| No session | Flipper One: `flipctl.service` runs as `user` outside any session (since 2026-11-26), lingered, so phoned has none. |
| `dolphone` | LEDs (`70-dolphone-leds.rules`), spare AT port (`70-dolphone-at-port.rules`), sessionless modem. Package adds the panel's user on a Flipper One (reboot); elsewhere `sudo adduser $USER dolphone`, log in again. |
| `leds` | FlipCTL's network LEDs (`70-flipctl-devices.rules`); panel's user added too. |

Keep both groups to the phone's owner.

## AT commands and debug mode

Dolphone's AT commands (modem setup, forwarding codes, Flipper One call audio) need
debug mode or a spare port.

| | Debug mode | Spare AT port (`dolphone-modem-access port on`) |
|---|---|---|
| How | ModemManager debug on | ModemManager ignores one port (`ID_MM_PORT_IGNORE`); tty to `dolphone`, 0660 (else root and `dialout`). phoned uses it only if udev says it is ignored. |
| Who can send AT commands, bypassing every confirmation | **Any program in your session** (`mmcli --command`); on a Flipper One panel, sessionless `dolphone` processes | **Every program running as you, and every group member** (you must be in it: phoned is a user service) |
| Logging | Numbers and texts hidden in QMI/MBIM lines, **not AT traffic** | Unchanged |
| Off | `dolphone-modem-access off`, or remove the package | `port off`, or remove the package |

The install asks (default yes only on a Flipper One, whose call audio needs it).
FlipCTL's 5G Modem app turns debug on anyway (`50-flipctl-debug.conf`); `port on`
keeps Dolphone's AT traffic off ModemManager. Setup:
[Hardware](https://isaacrowntree.com/dolphone/HARDWARE.html#modems).

## Data at rest

| | |
|---|---|
| Where | Store, contacts, MMS pictures: `~/.local/share/dolphone` (0700/0600). |
| Factory reset | `/home` survives a Flipper OS reset. Settings > **Delete phone data** (confirmed on the device) removes messages, MMS pictures, contacts, calls, alerts, grants, audit log, block list and settings. Not the SIP account (`~/.config/dolphone/sip/`), rules, KDE Connect pairings, gateway token or store key: delete `~/.config/dolphone`. |
| Encryption | `phoned --encrypt-store`: SQLCipher, random key sealed by `systemd-creds --user` to this user and machine (root-only credential secret, plus TPM2 if present). A home-directory copy (backup, other account, disk read elsewhere) cannot open it; the whole disk can, unless a TPM or disk encryption holds the secret. MMS pictures are in the store (shown from a copy in `$XDG_RUNTIME_DIR`, memory); contacts (`.vcf`) are not encrypted. |
| Key not unsealed | phoned runs on an empty in-memory store: texts stay on the SIM, block list, grants, speed dial and settings are defaults, calls unlogged. |
| Messages PIN | 4–12 digits (Phone Settings or `phonectl set messages_pin`): Messages closed and notifications textless until entered, then open `messages_open_for` seconds (default 5 minutes). Salted PBKDF2; after five wrong guesses, waits from 30 s, doubling. Not a barrier to read grants or same-user code. |
| Logs | Numbers masked (`+61…156`); bodies never logged. |

## Network and impostors

| Surface | Protection |
|---|---|
| **FlipCTL's browser view** | **No login** (upstream): anyone reaching it sees the screen and can press keys, Allow included. Keep it off or on localhost on untrusted networks; worth raising with Flipper on Discord. |
| KDE Connect | UDP/TCP 1716–1764. Pairing confirmed on the device for the asking certificate, which must match later. Per-device and per-address limits, capped lines and connections, handshake timeouts. A paired laptop reads and sends texts (premium and short codes still ask); private notifications stop pushes. Unpair: Phone Settings > Laptops. |
| SMS gateway | Off unless `systemctl --user enable --now dolphone-gateway`. 127.0.0.1; elsewhere needs `--insecure-listen` (plain HTTP, token in clear). Token `~/.config/dolphone/gateway.token` (0600) on every request; rate-limited; reads need its own read grant. |
| SIP (baresip, on the local network by default) | A peer is a phone number (and contact) only from the account's domain or proxy, else a SIP address in its own thread. 30 texts an hour. Password in `~/.config/dolphone/sip/` (0700, file 0600), set only by Dolphone's apps, never returned (`Get` answers "set"). Account, proxy and auth username cannot inject baresip options. phoned trusts only the baresip it started. SRTP when offered. |
| Notification server, mmsd-tng | Used only if the bus name's owner is under /usr, owned by root. No notification button allows a request: Review opens the desktop app, only Deny acts. |
| Bluetooth | Pairing accepts only the device picked on a Dolphone screen, for a minute; anything else (a keyboard too) is refused. |

## Hostile input and emergencies

- Texts: control characters, bidi overrides and zero-width text cleaned on arrival,
  before store, logs or screens; 4 KB cap; ASCII fonts. Flash (class 0) texts are
  shown, not stored.
- Emergency calls from the keypad: never blocked, delayed or sent over the internet;
  dialled as normal calls, which the network treats as emergency.
- Emergency alerts: national ones cannot be turned off; all sound whatever the ringer
  says and always show their text (they are public).

## Limits

A D-Bus caller is Dolphone's own app when its executable's full path is
`/usr/bin/dolphone-*` owned by root, or that name in an AppImage's FUSE mount (panel
apps run from `~/Apps`). Test switches `DOLPHONE_TRUST_ALL` and
`DOLPHONE_READ_GRANTS` exist only in debug builds. This is a speed bump. Code
running as you can still:

- mount a FUSE filesystem with a program named like a front end (unless
  `trust_appimages` is off: `/usr/bin` only);
- connect to the bus, then exec a real front end on that connection;
- watch the bus (`dbus-monitor`): message text, notification bodies, pairing
  passkeys, full numbers in signals;
- write the store (grants, settings), `rules.json`, KDE Connect certificates,
  contact cards;
- read the store (or unseal its key as phoned does), ptrace the apps, or call
  ModemManager directly (see [Permissions](#permissions)).

The real fix is separate users or a sandbox for third-party tools; neither is
planned yet.

## Reporting

Use GitHub's private vulnerability reporting: the repository's **Security** tab,
then **Report a vulnerability**. Do not open a public issue for anything that lets a
program text, dial or read messages without confirmation.
