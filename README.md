# Dolphone

**Calls and texts for the Flipper One.** With a cellular modem in the M.2 slot, the
Flipper One rings: calls, texts, picture messages, emergency alerts, contacts and a
call log, on Bluetooth headsets, the 3.5 mm jack or the speaker. On the panel it is a
set of [FlipCTL](https://github.com/flipperdevices/flipctl-slint) apps on the
Flipper's own buttons; in desktop mode, a desktop app; from a shell, `phonectl`.

<p align="center">
  <img src="https://isaacrowntree.com/dolphone/screens/lcd/live-dialer-02-incoming.png" width="384" alt="An incoming call from Alex Example on the Flipper One's panel">
  <img src="https://isaacrowntree.com/dolphone/screens/lcd/live-dialer-03-in-call.png" width="384" alt="The call in progress, on the speaker">
</p>
<p align="center">
  <img src="https://isaacrowntree.com/dolphone/screens/lcd/dialer-keypad-t9.png" width="256" alt="The keypad matching 567 to Jordan Doe">
  <img src="https://isaacrowntree.com/dolphone/screens/lcd/live-messages-02-conversation.png" width="256" alt="A conversation with Alex Example">
  <img src="https://isaacrowntree.com/dolphone/screens/lcd/dialer-alert.png" width="256" alt="A full-screen emergency alert">
</p>

> **Unofficial**: not made or endorsed by Flipper Devices. **Not for emergencies**:
> it passes 000/112/911 to the modem and never blocks them, but it is hobby software
> on a pre-release device. Carry a real phone.

## Status

| | |
|---|---|
| Tested | Against stand-ins: **fake-mm** (a ModemManager that `mmcli` accepts), fake mmsd-tng, and a second baresip as the far end of SIP calls. 273 end-to-end checks (`scripts/e2e.sh`, also passing with every CPU core busy), 6 live UI tests (`scripts/ui-e2e.sh`), 10 KDE Connect checks against the real kdeconnectd, and the unit tests, which render every panel screen against the panel's fonts. The panel apps run in the real FlipCTL in a VM |
| Not yet | **A real call.** That needs [the bring-up test](https://isaacrowntree.com/dolphone/HARDWARE.html#bring-up-test) on a modem that can call |
| Likely | Texts and data (ModemManager's best-tested path); calls over the internet (SIP, all software) |
| Unlikely soon | Calls over the mobile network: the modem Flipper names (RM520N-GL) has no voice; the voice modems that fit put call audio where the Flipper has no sound card yet, or lack Telstra certification as an M.2 card; Australian carriers block devices that cannot make VoLTE emergency calls. See [Modems](https://isaacrowntree.com/dolphone/HARDWARE.html#modems) |

## What it does

| | |
|---|---|
| **Calls** | Dial, answer, decline, hold, swap, merge, call waiting, keypad tones, mute; speed dial (hold 2–9), voicemail (hold 1); T9 name matching; the country's busy and ringback tones; a call log |
| **Calls over the internet** | A SIP account through baresip, receiving texts over SIP too; a SIP call and a mobile call can be held and swapped. Emergency calls always go over the mobile network |
| **Texts** | Conversations, multipart texts with a live segment counter, quick replies, delivery reports, resend, search, export to Android (SMS Backup & Restore) |
| **Picture messages, group texts** | MMS through mmsd-tng; a group is one thread, and replies go to everyone |
| **Carrier services** | Call forwarding (`**21*n#`, `*#21#`, `##002#`), caller ID (`#31#`), call waiting, USSD balance codes; a check of the modem's setup for calls (USB audio, VoLTE, carrier profile), fixed with one press; the cells the modem hears (`phonectl cell`; on the panel, FlipCTL's 5G Modem app) |
| **Emergency alerts** | Cell broadcast (national, extreme, severe, Amber, test), full screen, sounding through Silent |
| **Audio** | Speaker with echo cancellation, 3.5 mm headsets, Bluetooth headsets (HFP) and speakers (A2DP), an earpiece where there is one; calls follow a headset in and out; music pauses for a call; LEDs flash for a ring |
| **Contacts** | `.vcf` files; copied from your phone over Bluetooth (no account), or imported from Google or iCloud; names and numbers only |
| **The panel** | Apps > Phone: Run answers, Escape declines, Back steps back and never declines, PTT mutes (held: the ringer), the touchpad taps the keypad, a vibration for each kind of news; FlipCTL's keyboard for numbers and searches, its row icons for calls and texts. [Buttons](https://isaacrowntree.com/dolphone/BUTTONS.html) |
| **Desktop mode** | Keyboard shortcuts, notifications with Answer / Decline / Reply, a tray icon, `tel:` and `sms:` links, Copy for one-time codes |
| **Your laptop** | KDE Connect (GSConnect on GNOME): texts and call alerts, and replies |
| **Scripts** | `phonectl --json`, a D-Bus API, standing grants, rules on incoming texts, a local SMS gateway, texts when the uplink goes down, an audit log, a skill for AI agents. [Scripting](https://isaacrowntree.com/dolphone/SCRIPTING.html) |
| **Safety** | Premium numbers and short codes always need a press on the device; programs wait for one to dial, text or change contacts, and cannot read messages, answer or change settings unless allowed; rate limits; blocked numbers; silence for unknown callers; a 2G warning and switch; a Messages PIN; an encrypted store sealed to the machine. [Security](https://isaacrowntree.com/dolphone/security.html) |
| **The phone's state** | SIM PIN on the keypad; a Today screen; stays awake for calls and catches up after sleep; follows the modem through resets; records which SIM each text and call used |

```
 FlipCTL (unchanged)    Phone · Messages · Settings    dolphone-desktop    phonectl
        │ flipctl open            │                          │                │
        └───────────────┐         │       D-Bus (session)    │                │
                        ▼         ▼                          ▼                ▼
                  ┌──────────────────────────────────────────────────────────────┐
                  │ phoned: calls, texts, alerts, call audio, contacts, the store │
                  └──────┬──────────────┬───────────────┬─────────────┬───────────┘
                         │ D-Bus        │ PipeWire      │ BlueZ       │ baresip
                    ModemManager     speaker, jack,   headsets,    SIP calls
                         │           Bluetooth, modem phonebook
                    M.2 modem
```

phoned alone talks to ModemManager's voice and messaging and routes call audio, so
the panel, the desktop and scripts never disagree. [Internals](https://isaacrowntree.com/dolphone/INTERNALS.html).

## Install

On a Flipper One (Flipper OS, Debian 13 arm64), with the `.deb` from the
[latest release](https://github.com/isaacrowntree/dolphone/releases/latest), or one
built with `scripts/package-deb.sh` on any arm64 Debian 13 machine:

```sh
sudo apt install ./dolphone_0.1.0_arm64.deb
dolphone-install-apps            # as yourself: Apps > Phone on the panel
phonectl device                  # should say Flipper One
```

| The package brings | |
|---|---|
| `phoned` | the daemon (systemd user unit, D-Bus activated) |
| `phonectl` | the command line |
| `dolphone-desktop` | the desktop app, with `tel:` and `sms:` links |
| `dolphone-install-apps` | copies Phone, Messages and Phone Settings into `~/Apps/Phone` |
| device profiles | `/usr/share/dolphone/devices/` ([Devices](https://isaacrowntree.com/dolphone/HARDWARE.html#devices)) |
| PipeWire, WirePlumber config | the speakerphone echo canceller; Bluetooth hands-free |
| udev rules | the modem may wake the board for a call or text; the `dolphone` group may flash the LEDs and (when chosen) use a spare AT port |
| `dolphone-modem-access` | ModemManager's debug mode on or off, or a spare AT port instead |
| a polkit rule | the modem's calls, texts, USSD and device control for an active local session, and for a `dolphone` member with no session (phoned on the panel); SSH is refused |

It needs ModemManager, PipeWire and WirePlumber, and conflicts with GNOME Calls and
Chatty, which would race it. It recommends `baresip-core` (SIP), `bluez` and
`bluez-obexd` (headsets, copying contacts), `mmsd-tng` (MMS), `pipewire-pulse` (SIP
audio), `alsa-utils` (profiles' mixer commands), `wl-clipboard` or `xclip` (Copy),
and suggests `espeak-ng` (spoken caller ID).

**The one question**: may Dolphone send the modem setup commands? They are AT
commands, which ModemManager passes only in debug mode; debug mode logs numbers and
texts in AT traffic, and lets any program running as you send AT commands
(`mmcli --command`) around Dolphone's confirmations. Yes by default on a Flipper One,
where call audio needs it; no elsewhere.

```sh
sudo dolphone-modem-access on        # or off, or status
sudo dpkg-reconfigure dolphone       # ask again
# Quectel RM520N-GL or RM500Q, untested on a real modem: a spare AT port instead
sudo dolphone-modem-access port on   # or port off
sudo dolphone-modem-access off
sudo adduser $USER dolphone          # then log in again
phonectl modem setup                 # says which way the commands go
```

Phone Settings > Modem shows **Turn on** when debug mode is off.

**After installing**

- **Contacts**: pair your phone in Phone Settings > Bluetooth and press View on it;
  or `phonectl contacts import contacts.vcf` (an export from contacts.google.com or
  icloud.com); or drop `.vcf` files in `~/.local/share/dolphone/contacts/`.
- **Voicemail**: Phone Settings > Calls > Voicemail number (filled in from the SIM
  for some carriers).
- **SIP**: username, password and server in Phone Settings > Calls over the internet
  or the desktop app's Settings; it switches on once username and server are in, and
  Status says Registered or what to fix. A proxy or an auth username only if the
  provider gives one.
- **Silent speaker or jack**: the profile's mixer controls do not match the board
  ([Devices](https://isaacrowntree.com/dolphone/HARDWARE.html#devices), [Audio](https://isaacrowntree.com/dolphone/INTERNALS.html#audio)).
- **Modem setup**: Phone Settings > Modem, **Set up** (or `phonectl modem setup`):
  USB audio, VoLTE, carrier profile; the modem restarts.
- **MMS**: arrives with `mmsd-tng`; otherwise the carrier's MMSC, proxy and APN go in
  `~/.mms/modemmanager/mms` (stop mmsd-tng first).
- **LEDs**: flash for a ring (`flash_on_ring`, on by default). On a Flipper One the
  package adds the panel's user to `dolphone` and `leds` (reboot once); elsewhere
  `sudo adduser $USER dolphone`.
- **Encrypted store**: `systemctl --user stop phoned`, `phoned --encrypt-store`,
  `systemctl --user start phoned`; the key is sealed by systemd to you on this
  machine; `phoned --decrypt-store` undoes it.
- **Scripts that read messages** need `phonectl set read_grants phonectl`, allowed on
  the device (grants go by program name); **scripts that text** without asking need
  `phonectl grant <numbers> <per-hour> <days>`.

**Other machines**: the same arm64 package, or amd64 for a laptop, on any Debian 13
machine with a modem; the panel apps are arm64 only and need FlipCTL. A device
profile (one TOML file) says how each machine is wired, and the panel apps meet the
machine through one `Host` interface. [Devices](https://isaacrowntree.com/dolphone/HARDWARE.html#devices).

## Try it without a Flipper One

On an Apple Silicon Mac with [OrbStack](https://orbstack.dev), or any arm64 Debian 13
machine:

```sh
scripts/dev-setup.sh                 # a Debian 13 arm64 machine, FlipCTL built, fake modem in
orb -m f1 scripts/run-dev.sh         # build, install, start; open http://f1.orb.local:8899/
orb -m f1 ~/.local/bin/phonectl fake ring 0491570156     # and watch the panel
orb -m f1 ~/.local/bin/phonectl fake sms 0491570156 "hello"
orb -m f1 ~/.local/bin/phonectl fake broadcast 4370 "Test alert"
```

## Not done

- **A real call** (above).
- **Large text, fonts beyond Latin and Cyrillic, news outside Dolphone's apps** (a
  status-bar badge, a toast): FlipCTL has none, and they belong there; a name the
  font cannot draw shows as the number.
- **Texts to a SIP address**: baresip 1.1.0 cannot; replies go over the mobile network.
- **RCS**: no route to it from Linux.

[Roadmap](https://isaacrowntree.com/dolphone/roadmap.html).

## Docs

| | |
|---|---|
| [Hardware](https://isaacrowntree.com/dolphone/HARDWARE.html) | modems and carriers, device profiles, the bring-up test |
| [Buttons](https://isaacrowntree.com/dolphone/BUTTONS.html) | every key on every screen |
| [Scripting](https://isaacrowntree.com/dolphone/SCRIPTING.html) | `phonectl`, D-Bus, grants, rules, the SMS gateway, AI agents |
| [Internals](https://isaacrowntree.com/dolphone/INTERNALS.html) | architecture, audio, FlipCTL, developing and tests |
| [Security](https://isaacrowntree.com/dolphone/security.html) | the threat model, and what to report |
| [Contributing](https://isaacrowntree.com/dolphone/contributing.html), [Changelog](https://isaacrowntree.com/dolphone/changelog.html), [Roadmap](https://isaacrowntree.com/dolphone/roadmap.html) | |

MIT licensed. The panel apps and the desktop app link Slint under the GPL, so those
builds are GPL-3.0-only.
