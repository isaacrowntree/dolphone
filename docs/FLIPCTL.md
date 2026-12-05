# Living with FlipCTL

Dolphone's job is **calls and texts on a Flipper One**, done the way the device
already works: a modem in the M.2 slot rings, and the owner answers with the
Flipper's own buttons on the Flipper's own panel. FlipCTL is that panel. So the
first rule of the design is *add to FlipCTL, never replace it*: no launcher, status
bar or keyboard of our own, FlipCTL's widgets and fonts, and SIM, APN and data left
to Flipper's own 5G Modem app. Underneath, phoned is the one owner of calls, texts
and call audio, so the panel, the desktop and scripts never disagree.

FlipCTL is moving fast and is not a stable API. This page lists everything Dolphone
relies on in it, what each one is today, and how a change upstream gets noticed
before it reaches a device.

## What Dolphone relies on

As of flipctl-slint `87e062a` (2026-12-04, branch `dev`).

| What | Where in FlipCTL | Today | Dolphone |
|---|---|---|---|
| The widget library, fonts, theme, keys | `flipctl-app`, `flipper-ui` (git dependency, default branch) | Builds; the nightly rebuilds against the newest commit | The three panel apps link it, as Flipper's own apps do |
| Bundles and the manifest | `tools/appimage`, `app.toml` (`name`, `wayland`, `icon`, `audio`, `folder`) | Unchanged | `scripts/bundle.sh` packs with FlipCTL's own tools |
| Where apps live | `~/Apps`, one folder level | Unchanged; the App Manager also fills it from a catalogue | `dolphone-install-apps` copies to `~/Apps/Phone`; not in the catalogue (below) |
| Raising an app | `flipctl open <bundle>`: 0 on the panel, 1 refused, 2 nothing listening | Unchanged | phoned raises the Dialer for a ring or a request, with one retry on 2 |
| The environment an app runs in | `wl.rs`: `FLIPCTL_HOSTED=1`, `FLIPCTL_SOCKET`, and an `XDG_RUNTIME_DIR` **of each app's own** | Per-app runtime directory since August 2026 | Hosted apps put the Dialer-to-Messages hand-over in `/run/user/<uid>/dolphone` (`phone_bus::files::runtime_dir`). The session bus comes from flipctl.service's own `DBUS_SESSION_BUS_ADDRESS` |
| Back and Escape | Back reaches the app since 2026-11-24; on its first step the app asks for the background with `POST /leave`. Esc does what its label says | Changed | Back steps back, and on the first screen calls `flipctl_app::leave()`. It never declines, ends or denies |
| Which app is in front | The Wayland window's activation | Unchanged, but read through Slint's private API, pinned by the lock file | The Dialer and Messages use it to vibrate and buzz only when it matters |
| The status bar | `StatusSource`, which since 2026-12-02 asks flipctl (`GET /status`) | Changed, needing only a rebuild | Uses `apply_status!` |
| The touchpad and the motor | `TouchpadSource`, `Haptic`, opened by the app | flipctl grabs the buttons (2026-11-26) but not the touchpad or the motor | The keypad's taps and every vibration |
| The network LEDs | `net_leds.rs`: flipctl draws eth0, eth1 and wifi itself and keeps **Link** dark (2026-11-26); `70-flipctl-devices.rules` opens them to the `leds` group | Changed | A ring flashes Link only, in white, and gives its colour back |
| Running with no login session | `flipctl.service` runs as `user` outside any session (2026-11-26); the image lingers the user | Changed | The polkit rule lets a sessionless member of `dolphone` use the modem; the package adds the panel's user to `dolphone` and `leds` |
| ModemManager | flipctl's 5G Modem app runs MM in debug mode (`50-flipctl-debug.conf`), sends `AT+QRSRP` and the like while its Signal page is open, and resets the modem on a SIM switch | New | phoned follows the modem through resets; AT commands pass whether or not Dolphone's own install question said yes |
| Fonts | The panel's bitmap fonts | ASCII on the panel, by FlipCTL's own account | A name the font cannot draw falls back to the number |

## How a change is noticed

- **It stops building.** `.github/workflows/nightly.yml`, job `upstream`, rebuilds
  and tests the apps against FlipCTL's newest commit every night.
- **It still builds, but behaves differently.** None of the 2026-11 changes above
  broke a build. The `contract` job fails when FlipCTL has touched any file behind
  the table since the commit the apps are pinned to (`apps/dialer/Cargo.lock`), and
  lists the commits. Against the previous pin it would have listed 36, all four
  changes among them.

When `contract` fails:

1. Read the listed commits against the table, and fix what moved.
2. Move the three apps to the new commit:
   `for a in dialer messages settings panel; do (cd apps/$a && cargo update -p flipctl-app -p flipper-ui -p flipper-tokens); done`
3. Run the unit tests, `scripts/e2e.sh` and `scripts/ui-e2e.sh` (DEVELOPING.md),
   and update the table's commit and rows.

Some of it only a board shows: the LEDs, the session, the 5G Modem app beside
phoned. HARDWARE.md has those checks.

## Leaning on FlipCTL's own code

Where FlipCTL already does a thing, Dolphone uses its code rather than a copy, so
a change upstream arrives with a rebuild instead of breaking the apps:

- **`attach!`** runs each app's buttons and status bar: the soft key's press flash,
  the chevrons, the status poll, and Escape and Back where an app leaves them (Escape
  closes, Back goes to the background). An app's handler returns false for a key it
  leaves; the models say so with `Quit` (and the Dialer's `Leave`). Typed characters
  (a USB keyboard, the remote view) still come through the page's own `keyed`.
- **`flipctl_app::render`** draws the screens headlessly for the tests
  (`DOLPHONE_RENDER=1`), as flipctl's own apps do.

Also taken:

- **The 5G Modem app's Signal page** is the field test: Phone Settings' Modem page
  points to it (`flipctl open` starts bundles only, so it cannot be opened from
  there), and Dolphone's own screen is gone; `phonectl cell` stays for scripts.
- **The lent keyboard** (`type_text`) types a new conversation's number, a search,
  and every setting that is not a secret. A text's body keeps Dolphone's keyboard
  for its live segment counter, and the SIP password and the PIN keep it because
  FlipCTL's does not hide what is typed. Without a keyboard to lend (an older
  flipctl, or run outside one), Dolphone's opens instead.
- **Row icons** (`ListItem.picture`, from `flipctl_app::icon`) mark calls in, out
  and missed, and conversations read and unread (`phone_bus::icons`).
- **The detail gauge** shows the signal on the Modem page.

Not taken, and why:

| FlipCTL | Why not |
|---|---|
| Dimming the status bar under a modal (`status_scrim`) | Only FlipCTL's canvas screen has it. The emergency alert is a detail screen; dimming the bar would mean Dolphone drawing the alert itself |
| The pages framework (`App`, `Page`, `main!`) | Its pages have no keyboard of their own and no modal over a menu, which Messages and Settings need |
| The App Manager's catalogue | It delivers AppImages only, and Dolphone's apps need the `.deb` (phoned, polkit, udev, systemd units), which no apt source on the device carries |
| An LED or notification API | FlipCTL has none; `leds.rs` and the udev rule stay until it does |

What stays Dolphone's own, because nothing upstream does it: phoned itself (GNOME
Calls and Chatty are ModemManager clients for a desktop, and would race it), the
serial call audio bridge, confirmations and grants, and the polkit rule.
