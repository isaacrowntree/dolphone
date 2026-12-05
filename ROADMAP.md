# Roadmap

Everything buildable without the hardware is built (see CHANGELOG.md). What is left:

## 0. A real call on a Flipper One

Tested so far only against stand-ins: fake-mm for ModemManager, fake-mmsd for
mmsd-tng, a second baresip for SIP, a pty for a SIM7600's serial audio. The go/no-go
test is the [bring-up test](https://isaacrowntree.com/dolphone/HARDWARE.html#bring-up-test):
does a modem that can call give Linux two-way call audio? Quectel says the RM520N-GL
is data-only, so it tests texts and data, not calls (candidates for calls:
[Modems](https://isaacrowntree.com/dolphone/HARDWARE.html#modems)).

Waiting on a board:

| Item | Status | What a board must confirm |
|---|---|---|
| **Call over the M.2 slot's audio pins** | Overlay written: `dist/dts/rk3576-flipper-one-m2-pcm.dtso`; applies cleanly to Flipper's F0B1C2 device tree (`fdtoverlay`) | The Quectel EM12-G and Fibocom FM160-EAU (Telstra-certified for VoLTE, fit the slot as they are) put call audio on pins 20, 22, 24 and 28. Flipper's device tree joins them to the SoC's SAI0 ("Serial audio for M.2 WWAN") but builds no sound card; the overlay adds one. Confirm it loads (needs `CONFIG_SND_SOC_BT_SCO`, not in Flipper's kernel today), the pins are 1.8 V at the SoC as the pinout says, and audio passes both ways. Until then the SIMCom SIM7600G-H-M2 (call audio over USB) is the safe M.2 choice. |
| **Quectel commands** | Built: `phonectl modem setup` checks USB audio (`AT+QCFG="usbcfg"`), VoLTE (`AT+QCFG="ims"`), carrier profile (`AT+QMBNCFG="AutoSel"`); the Flipper One profile sends `AT+QPCMV=1,2` at every start | Their answers on real firmware: they come from Quectel's UAC application note for its LTE modules and Quectel's forum, not the RM520N's AT manual. |
| **The Flipper One itself** | Device-tree strings, LED names, sound card and headset jack now come from Flipper's kernel (branch `flipper-devel`) | ALSA names the card `NAU8822` (the mixer commands use it); pin switches route speaker, jack and both microphones; the Link LED flashes for a ring beside FlipCTL's network LEDs; calls and texts work from the panel with nobody logged in (flipctl runs outside any session; the polkit rule allows the `dolphone` group then). FlipCTL dependencies and how changes are caught: [FlipCTL](https://isaacrowntree.com/dolphone/INTERNALS.html#flipctl). |
| **MMS on a carrier** | mmsd-tng fetches over mobile data with the carrier's MMSC and APN, mostly found by itself | Nothing here has met a real MMSC. |
| **AT commands without ModemManager's debug mode** | Built: a spare AT port ModemManager ignores (`ID_MM_PORT_IGNORE`), which phoned talks to itself (`sudo dolphone-modem-access port on`; the Flipper One profile names the RM520N-GL's interface 3). Flipper's own RM520N-GL test confirms interface 3 is the secondary AT port, ignores it the same way, and finds ModemManager loses "almost nothing" without it | Tested only against a pty, and the RM520N cannot call: whether ModemManager still sees `RING` with the port gone waits for a modem that can (which port gets unsolicited messages, `AT+QURCCFG="urcport"`, is in no manual found). |

## 1. Optional, later

- **The panel outside Dolphone's apps**: a status-bar badge for missed calls and
  texts, a toast, a home tile; a large-text mode and a font beyond Latin and
  Cyrillic (Dolphone uses FlipCTL's fonts and shows the number where a name cannot
  be drawn). FlipCTL has none today. They belong in
  [FlipCTL](https://github.com/flipperdevices/flipctl-slint) for every app, but
  Dolphone could add them as its own options; undecided.
- No RCS: no route to it from Linux. Bridges to Matrix and others belong outside
  Dolphone, on its D-Bus API.

## 2. Not built yet

Nothing else buildable without the hardware.
