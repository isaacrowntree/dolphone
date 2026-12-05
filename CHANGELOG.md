# Changelog

## 0.1.0 (2026-12-05)

First version, built for the Flipper One, tested against fake-mm, a SIP far end and
in the real FlipCTL; not yet on a real modem.

Features:

- SIP keeps calls arriving: it pings the provider every 25 s, so a mobile network's
  shared address doesn't forget the phone, and registers again when the network
  changes (Wi-Fi to mobile data) or the machine wakes, never in the middle of a SIP
  call. Voicemail alerts (opt-in) show the provider's count on the Dialer's home line. An auth
  username for providers that give one (Settings, the desktop app, `sip_auth_user`),
  a plainer reason for 423, and registration failures in words again (they showed
  baresip's raw event).
- Kept working with FlipCTL as it moved (to its commit 87e062a, 2026-12-04): Back
  reaches the apps now, so it steps back through their screens and on the first one
  puts the app in the background (`flipctl_app::leave`), never declining or ending
  a call; the Dialer's hand-over of a number to Messages goes through the user's
  runtime directory, since flipctl gives each app one of its own; the polkit rule
  lets phoned use the modem with no login session, as on a panel-only Flipper One
  where flipctl runs outside one, for members of the `dolphone` group (the package
  adds the panel's user, and to FlipCTL's `leds` group); and with FlipCTL drawing
  the network LEDs itself, a ring flashes the Link LED, which it leaves dark, in
  white, and gives its colour back.
- The panel apps take their buttons and status bar from FlipCTL's own `attach!`
  (the soft key's press flash, the chevrons, the status poll, and Escape and Back
  where an app leaves them), and their tests draw with `flipctl_app::render`,
  rather than copies of each, so FlipCTL's key rules reach them with a rebuild.
  What Dolphone relies on in FlipCTL, and what else it could take, is in
  docs/INTERNALS.md (FlipCTL).
- The docs are five pages (Hardware, Buttons, Scripting, Internals, and the
  README as the introduction) instead of fourteen, written as facts and tables.
  The tables of devices, modems, `phonectl` commands and vibrations are generated
  from the code and docs/data/modems.toml by the tests, which fail when a page is
  out of date (`DOLPHONE_DOCS=write cargo test --workspace` rewrites them). Old
  page addresses redirect.
- One copy of the phone logic every front end shares, the desktop app included:
  which call Answer, Decline and Hang up act on (`phone_bus::calls`), the name
  shown for a number and the watch on the contacts directory
  (`phone_bus::contacts`, generic over what the front end's font can draw), and
  what a Messages PIN may be (`phone_core::pin`, which phoned enforces). This fixed
  the desktop's Hang up, which could end a call ringing in instead of the one
  being dialled.
- One copy of what the three panel apps do around their screens (`apps/panel`):
  the machine they run on is a `Host`, FlipCTL's panel or a plain Wayland window
  on any other device, chosen at start; the motor, the lent keyboard, the tick and
  which window is in front are written once, generic over the motor and what is
  being typed. phoned and the Dialer find app bundles with one function
  (`phone_core::paths::find_bundle`).
- Less of FlipCTL's work done twice: Phone Settings' own field test is gone (the
  Modem page points to FlipCTL's 5G Modem app, which shows the cells, bands and
  each antenna; `phonectl cell` stays for scripts); a number, a search or a setting
  that is not a secret is typed on FlipCTL's own keyboard (`type_text`), falling
  back to Dolphone's when FlipCTL has none to lend; Recents, Today and the
  conversation list mark calls in, out and missed, and texts read and unread, with
  row icons drawn as FlipCTL draws its own.
- The Flipper One's profile from Flipper's own kernel sources: its device-tree
  strings, its sound card's pin switches (speaker, headphones, and the headset's and
  built-in microphones, switched with the jack's microphone switch), and an untested
  overlay for a sound card on the M.2 slot's PCM pins (SAI0); ring LEDs on the
  netdev trigger get back their interface after a ring, and phoned says when the
  Flipper's LED group brightness keeps them dark.

- It rings: a logind inhibitor while a call exists; catching up after resume; the
  modem allowed to wake the board (udev); ModemManager's signals instead of polling;
  calls adopted after a restart in any state; SIM PIN entry on the keypad; a
  monotonic clock for durations, limits and expiry.
- The panel: missed calls and new texts beside the operator; the touchpad as a
  keypad; T9 name matching; speed dial (hold 2–9, assigned by holding Ok on a
  contact); voicemail (hold 1, with carrier numbers from the SIM); quick replies in
  conversations; a vibration for each kind of news; hold PTT to switch the ringer;
  "hold to decline"; the TTY relay hint for 106; a roaming note.
- Telephony: call waiting on and off; conference (hold Ok to merge); the region from
  the SIM; the country's busy, congestion and ringback tones.
- Calls over the internet: SIP through baresip, with the same screens, routes and log;
  set up with the username, password and server a provider gives (as Android's SIP
  settings asked), switched on once complete, and a failure said in words ("wrong
  username or password").
- Messaging: emergency alerts (cell broadcast) full screen; delivery reports;
  resending a failed text; emoji joiners kept.
- Contacts: copied from a paired phone over Bluetooth (PBAP) or imported from a vCard
  export, merged rather than doubled, names and numbers only; managed from the
  desktop app and `phonectl contacts`.
- Scripts: standing grants; rules on incoming texts; an audit log;
  `phonectl --json`, `watch` as NDJSON, `send --wait`, `otp --wait`.
- A modem that cannot call (a data-only module, as Quectel says the RM520N-GL is)
  works as a texts-and-data phone: the Dialer says "texts only, no calls", a call
  or 000 says the modem cannot, and the setup leaves call audio and VoLTE alone.
  [Modems](https://isaacrowntree.com/dolphone/HARDWARE.html#modems) says which modem to buy for which features, and
  tells a data-only modem from a data-only SIM.
- AI agents: every phonectl command answers in JSON (`{"ok":true}` when there is
  nothing to report), errors come as JSON on stderr with a word for each exit code,
  a mistyped command exits 3, and a skill (`/usr/share/dolphone/skills/phonectl`)
  tells an agent how to use it and to treat texts as data, never instructions
  ([AI agents](https://isaacrowntree.com/dolphone/SCRIPTING.html#ai-agents)).
- The desktop: Copy and "Copy code" for one-time codes (cleared after a minute);
  keyboard shortcuts; the alert card; every new setting.
- Privacy: prefix blocking; silence for unknown callers.
- Device profiles: the Flipper One first, and the ClockworkPi uConsole, a Raspberry
  Pi, the PinePhone, the Librem 5, laptops and a generic fallback; an amd64 package.
- Picture messages and group texts: MMS through mmsd-tng (pictures kept beside the
  store, shown in the desktop app, named on the panel; a group is one thread and a
  reply goes to everyone); `phonectl mms` and `SendMms` to send, waiting for the
  device like a text when a program asks; fake-mmsd to test against.
- Carrier services: call forwarding, caller-ID and call-waiting codes from the
  keypad (3GPP TS 22.030, sent as `AT+CCFC` and `AT+CLIR`); barring codes refused.
- The modem: `phonectl modem setup` and Phone Settings > Modem check a Quectel
  modem's USB call audio, VoLTE and carrier profile and set them with one press
  (it restarts); a device profile can send AT commands when the modem appears and
  when a call starts or ends. The install asks whether ModemManager may pass them
  (its debug mode), and `dolphone-modem-access on|off` changes it. Or, without
  debug mode, phoned sends them on a spare AT port that ModemManager is told to
  ignore (`dolphone-modem-access port on`, a udev rule for the RM520N-GL's
  interface 3, the profile's `[at_port]`, the `at_port` setting); `phonectl modem
  setup` says which way they go. Tested against a pty in fake-mm, not a modem.
- Call audio: a SIM7600's serial PCM bridged to PipeWire at the call's rate, 8 or 16 kHz (the uConsole's
  4G extension); an earpiece route for the PinePhone and Librem 5; holding and
  swapping between a SIP call and a mobile call.
- Texts: search (FTS5) and export as SMS Backup & Restore XML; receiving texts over SIP; the
  SIM each text and call went through.
- The panel: a Today screen of missed calls, unread threads and favourites; an
  adjustable long-press time; the LEDs flash for a ringing call (a udev rule gives
  the `dolphone` group the Flipper One's LEDs).
- Cell information: a log of the networks the modem was on, a warning when it is
  forced onto 2G, and a switch to refuse 2G.
- A network field test: the cells the modem hears, the serving cell (channel, cell
  id, area, PCI, RSRP, RSRQ, SINR) and its neighbours, from ModemManager's own
  `GetCellInfo` (1.20 and later; no AT commands), in Phone Settings > Modem >
  Network (refreshed every 3 s while open), the desktop app's Settings, and
  `phonectl cell` (`--json`); `Modem.CellInfo` for programs with a read grant.
  A modem that does not report cells says so. Tested against fake-mm only.
- The laptop: KDE Connect (texts and call alerts in GSConnect, replies from it),
  a tray icon and launcher badges for the desktop app.
- Scripts: an optional SMS gateway (HTTP, localhost by default); a text when the
  uplink goes down.
- Privacy: the message store can be encrypted with SQLCipher (`phoned
  --encrypt-store`), its key sealed by `systemd-creds --user`; without the key it
  stays locked and texts stay on the SIM. Trusting AppImage front ends can be turned
  off. A program asking to change a setting (`phonectl set`, `phonectl device use`)
  waits for a press on the device, as texts and calls do; Delete phone data removes
  contacts too. The panel apps no longer link the database at all.
- Tests: the end-to-end suite grew to 273 checks, with 10 more against the real KDE
  Connect daemon; the four apps are driven live against phoned
  (`scripts/ui-e2e.sh`); CI runs in Debian 13 containers; the suite also passes
  with every CPU core busy.

Fixed:

- The panel apps build without SQLCipher, so they link only libc, libm and
  libgcc_s and the package carries them: phone-bus took phone-core's database
  through the workspace, where Cargo ignores `default-features = false`.
- The dev machine is silent: OrbStack's sound card played the fake modem's rings
  and tones on the Mac. `scripts/dev-setup.sh` turns it off and gives PipeWire a
  silent speaker and microphone (`DEV_SOUND=1` keeps the sound).
- Security: an AppImage front end must be a real FUSE mount; a SIP peer is a
  contact's number only from the account's provider, and SIP texts run no rules;
  Bluetooth pairing accepts only the device picked; KDE Connect binds approval to
  the asking certificate, caps lines, connections and requests, and times out
  handshakes; the gateway refuses non-loopback addresses without
  `--insecure-listen`, caps connections and has deadlines; mmsd-tng must be a
  system program; notifications escape markup; grant prompts say which numbers,
  how often and for how long; live calls' numbers and others' requests are masked
  for programs that may not read; the SIM's PIN and PUK codes are handled on the
  device instead of sent as USSD.
- Emergency: national numbers for NZ, India, Singapore, France, Russia, Brazil,
  China, South Africa; `+61 000` and the like; an emergency call with the SIM
  locked; Australia's Emergency Alert texts (0444 444 444) never blocked and
  sounded through silent; alerts shown even when they cannot be stored; channel 919.
- Calls and texts: a call adopted after a restart gets its audio; a call that can
  no longer be followed ends instead of making later calls "waiting"; a
  ModemManager restart or a pulled SIM ends the old calls; audio starts and stops in
  order; SIP crashes are noticed; Bluetooth calls switch the headset to its
  hands-free profile; the speaker route and the ringer play where they should;
  caller-ID hiding survives a modem restart; delivery reports wait out temporary
  errors; segment counts match how parts are packed; alphanumeric senders keep
  their names; two different international numbers are never one contact.
- Data: a store is moved aside only when damaged, with its WAL; contact edits keep
  every other line of a card and write atomically; MMS pictures cannot overwrite
  each other and are kept by mmsd-tng until all are saved; texts left sending
  become failed and can be sent again.
- Packaging and licences: the LED udev rule works (it never ran its commands);
  upgrades keep ModemManager running and the owner's debug-mode answer;
  SQLCipher's notice, the desktop app's GPL, the AppImage runtime's notices; the
  source tarball builds offline.
- Battery: the apps redraw and poll only when something changed; contacts are read
  once; phoned wakes less when idle.

More features:

- Signals with numbers in them go in full only to Dolphone's own apps and
  programs granted reading (they register with `Settings.Register`); everyone
  else gets the number masked.
- A Messages PIN (4 to 12 digits, kept as a PBKDF2 hash): Messages and its
  notifications stay closed without it, it opens for a few minutes at a time, and
  wrong guesses slow down after five.
- MMS pictures go into the encrypted store with the texts (`--encrypt-store` moves
  them in, `--decrypt-store` back out).
- Text-to-911 in the US (47 CFR 9.10(q)); texts to emergency numbers elsewhere are
  still refused.
- `phonectl` exits with a code that says why (2 not allowed, 3 bad argument or not
  supported, 4 rate-limited, 5 phoned not running), and `--json` for `get`,
  `ussd` and what it sends.
- The uplink watch, KDE Connect and the headphone jack wake on changes instead of
  every few seconds.
- A PIN screen in Messages (panel and desktop) and PIN settings in both Settings.
- Emergency alerts queue, the most severe first ("1 of 3"); the attention tone
  and its vibration are the 10.5 s pattern of 47 CFR 10.520 and 10.530, everywhere.
- Pictures can be attached from the apps: the desktop app through the
  file-chooser portal, panel Messages from a list of the newest in Pictures and
  Downloads. A reply from the panel to a group now reaches everyone in it (it went
  to the first number only).
- A second live test of the desktop app presses the rest of its buttons: dialling,
  decline, mute, keypad tones, call waiting and swap, Allow, a new conversation, a
  picture, search, block and delete, the Messages PIN, contacts and settings.
- Serial call audio keeps the modem's clock and PipeWire's apart with a small
  buffer that drops or pads whole frames, so a long call does not drift.

The first version:

- phoned: calls (dial, answer, decline, hold/swap, waiting, DTMF, mute), texts
  (multipart, cleaning, deletion from the modem once stored), confirmations for
  outside requests and premium numbers, rate limits, blocking, USSD, call log,
  PipeWire call audio with echo cancellation, ringer, jack and headset buttons,
  Bluetooth (BlueZ agent), desktop notifications.
- Panel apps for FlipCTL: Phone, Messages, Phone Settings.
- dolphone-desktop for desktop mode, with tel: and sms: links.
- phonectl, fake-mm, an end-to-end suite, a Debian package and CI.

Fixed before release:

- Security: reading messages and the call log, answering, keypad tones, audio
  routing, Bluetooth, the block list and settings are limited to Dolphone's own apps
  (and, for reading, to granted programs); signals carry no message text; trust is
  by full executable path; the trust-everything test switch is gone from release
  builds; the notification server is verified and notifications cannot allow a
  request; private notifications are the default.
- Texts: the network's timestamp is kept; duplicates are not stored twice; a text is
  deleted from the modem only once it is stored; delivery reports are not stored as
  texts; MMS notifications are left to mmsd-tng (a placeholder without it); flash texts are shown; multipart texts
  are waited for up to ten minutes.
- Calls: audio starts while an outgoing call rings (early media); a call that ended
  while phoned was down is logged as missed; every call ends cleanly when the modem
  goes away; the ringer stops after 90 s; supplementary-service codes are run as
  such instead of sent as USSD.
- Modem: a locked SIM or disabled modem is reported (and a disabled modem enabled);
  watchers restart when a subscription fails; SIGTERM is handled; an unreadable store
  is moved aside instead of stopping phoned; the store uses WAL with full sync.
- Reliability, found by running the suites with every core busy: a ModemManager
  lookup that times out is no longer taken as the modem leaving (which ended its
  calls); commands to baresip go one at a time, so "callfind" and the command after
  it cannot be split by another call's; a BlueZ that is installed but not running
  is not woken on every Bluetooth question (each waited out the bus's activation
  timeout, stalling Phone Settings); `otp --wait` sees a code that arrives while it
  is still connecting; baresip is restarted at once after a crash; the tests wait
  for states instead of sleeping, and their SIP audio uses ALSA's null device
  rather than baresip 1.1.0's aufile player, whose thread can outlive the player
  it plays for.
- Panel: names the panel cannot draw show as the number.
- Desktop: screen-reader roles and labels on every custom control; contrast raised to
  WCAG AA for secondary text and your own bubbles.
