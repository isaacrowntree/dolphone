# Contributing

Most needed: **hardware reports**.

- An RK3576 board and an M.2 modem: run the
  [bring-up test](https://isaacrowntree.com/dolphone/HARDWARE.html#bring-up-test)
  and report GO or NO-GO.
- Another machine with a modem (Raspberry Pi, uConsole, PinePhone, Librem 5,
  laptop): the same checks move its device profile from "untested" to "tested". A
  new machine is one TOML file:
  [Devices](https://isaacrowntree.com/dolphone/HARDWARE.html#devices).

## Ground rules

- **Add to FlipCTL, never replace it.** Screens use FlipCTL's widgets, fonts and
  soft-key roles ([Buttons](https://isaacrowntree.com/dolphone/BUTTONS.html)).
  What FlipCTL lacks belongs in
  [flipctl-slint](https://github.com/flipperdevices/flipctl-slint), though Dolphone
  could add it as its own option; undecided.
- **The Flipper One comes first.** Features are designed for its panel and buttons;
  other machines get them through their device profile and the desktop app.
  Hardware facts in a profile cite their source.
- **phoned is the one owner** of calls, texts and call audio. Front ends talk to it,
  never to ModemManager or PipeWire.
- **Tests come with changes.** Logic in `model.rs` files is tested directly; screens
  are rendered (`DOLPHONE_RENDER=1 cargo test`) and looked at; daemon behaviour goes
  in `scripts/e2e.sh`; a new flow through an app goes in its `live_*` test
  (`scripts/ui-e2e.sh`).
- Before a pull request run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`
  and the tests; CI runs the same.

## AI-assisted contributions

Welcome, on Flipper Devices' terms for its own repositories: you must understand,
test and be able to defend every line, and answer review yourself. Pull requests
that relay a tool's output unread are closed.

## Flipper Devices

Dolphone is unofficial. Do not open issues about Dolphone on Flipper's repositories;
their rules ask for discussion on Discord and designs as comments on their "help
wanted" tasks.
