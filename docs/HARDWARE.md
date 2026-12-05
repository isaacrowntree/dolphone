# Hardware

phoned needs what any Linux machine with a modem has: ModemManager, PipeWire, BlueZ,
logind and D-Bus. It is built for the **Flipper One** (FlipCTL panel apps, the
Flipper's buttons); the daemon, `phonectl` and the desktop app run elsewhere too.
What differs is the modem, and the hardware around it, which a device profile
describes. Nothing here has been tried on real hardware yet; every claim comes from
the source linked beside it.

## Modems

Any modem ModemManager supports works, but what the phone can do depends on the
modem, then on the SIM.

### Three different limits

| | What it means | What Dolphone does |
|---|---|---|
| **A data-only modem** | No voice support at all (ModemManager shows no Voice interface). Most M.2 5G modules, the RM520N-GL included. Some still send and receive texts. | Knows straight away. The Dialer says "texts only, no calls"; dialling says "this modem cannot make calls"; 000 says to call from another phone; the modem's setup leaves call audio and VoLTE alone. Texts, picture messages and SIP calls still work. |
| **A data-only SIM** (or plan) | The modem could call, but the plan has no calls or texts. | Cannot tell until the network refuses: a call fails when dialled, a text when sent. Check the plan, not the modem. |
| **No VoLTE on your network** | Modem and plan can call, but the carrier will not carry this modem's VoLTE calls. In Australia, with 3G gone, that means no mobile calls at all, and the ACMA rules have carriers block a device that can call but cannot reach 000 over VoLTE ([ACMA](https://www.acma.gov.au/ensuring-mobiles-can-reach-000-after-3g-shutdown)). | Calls fail to connect. Ask the carrier before buying. |

**Calls over the internet (SIP)** need none of this: a SIP account works over any
data link (a data-only modem, a data-only SIM, Wi-Fi). SIP cannot reach emergency
services; only a modem that can call does.

![The Dialer on a data-only modem: Fakecom AU - texts only, no calls](screens/dialer-keypad-texts-only.png)

### Carriers

For a whole phone in Australia a modem has to do VoLTE, be accepted by the carrier,
and get its call audio to Linux.

- Telstra publishes the modules it has certified, and which for VoLTE ([Telstra's
  list](https://www.telstra.com.au/content/dam/shared-component-assets/tecom/iot/capabilities/certified-devices/telstra-m2m-certified-devices-modules.pdf),
  28 October 2026); Optus and Vodafone publish no such list.
- Telstra's minimum bands (same list): 4G B3, B7, B28; 5G n7, n26, n78.
- In community testing, modems on their generic profile get VoLTE on Optus and
  Vodafone more often than on Telstra, where a modem without a Telstra profile is
  reported refused ([Consumer Rights Wiki](https://consumerrights.wiki/w/Voice_over_LTE)).
  Ask the module's vendor for Telstra's certified firmware.

### Which modem

Fits the Flipper One's slot with no adapter: Key B; 2242, 3042 or 3052, and 2230
with an extender; single-sided ([Flipper's specs](https://docs.flipper.net/one/general/tech-specs)).

The tables below are generated from `docs/data/modems.toml`; edit that file, then
`DOLPHONE_DOCS=write cargo test --workspace`.

<!-- generated:modems -->
### In the slot as it is

| For | Modem | Calls | Call audio | Telstra | Catch | Sources |
|---|---|---|---|---|---|---|
| Texts and data, no mobile calls | **Quectel RM520N-GL** (5G, M.2 3052) | No: Quectel staff say "data-only", no voice coming | None | Certified, without VoLTE | A user reports texts work (not confirmed by Quectel). Add a SIP account for calls. | [Quectel forum](https://forums.quectel.com/t/quectel-rm520n-gl-and-volte/32316), [Quectel forum](https://forums.quectel.com/t/voice-call-with-the-rm520n-gl/34404) |
| Calls, asking nothing of the Flipper but USB | **SIMCom SIM7600G-H-M2** (4G Cat 4, M.2 3042; B3, B7, B28) | Yes | USB: raw PCM on a serial port, which Dolphone bridges to PipeWire (as on the uConsole) | SIM7600G-H certified with VoLTE as a chip and as mini PCIe; the M.2 card is not named, so ask SIMCom for Telstra-certified firmware | No published Australian VoLTE call. A Librem 5 owner found it would not call out of the box; ModemManager issue 797: in-call audio sometimes fails to set up. | [Core Electronics](https://core-electronics.com.au/sim7600g-h-m2-4g-hat-for-raspberry-pi-lte-cat4-high-speed-4g3g2g-gnss-global-band-1.html), [SIMCom USB audio note](https://files.waveshare.com/upload/8/8e/SIM7100_SIM7500_SIM7600_Series_USB_AUDIO_Application_Note_V1.03.pdf), [Waveshare](https://waveshare.com/wiki/SIM7600G-H-M.2), [Purism forum](https://forums.puri.sm/t/simcom-sim7600g-h-alternative-modem-for-l5-tested/17534), [ModemManager issue 797](https://gitlab.freedesktop.org/mobile-broadband/ModemManager/-/issues/797) |
| Calls, certified as an M.2 card (experimental) | **Quectel EM12-G (voice, "Telematics" version)** (4G Cat 12, M.2 3042) | Yes | PCM on M.2 pins 20, 22, 24, 28 at 1.8 V, not USB (Quectel lists voice over USB as not yet supported). On the Flipper these reach the SoC's SAI0 but no sound card is built on it; Dolphone's overlay for one is untested and needs a kernel option Flipper's kernel lacks | Certified with VoLTE, by name | One Linux owner got two-way PCM audio but "so distorted" whatever AT+QDAI setting, where another modem on the same board was clear. Quectel's USB audio note covers the EM120R-GL and EM121R-GL, not the EM12-G; Telstra certifies the EM120R-GL without VoLTE. Not yet a safe buy. | [Quectel hardware design](https://www.quectel.com/content/uploads/2024/02/Quectel_EM12-G_Hardware_Design_V1.3-2.pdf), [Flipper pinout](https://docs.flipper.net/one/hardware/m2-port), [Flipper device tree](https://github.com/flipperdevices/flipper-linux-kernel/blob/flipper-devel/arch/arm64/boot/dts/rockchip/rk3576-flipper-one.dtsi), [Quectel forum, 2024](https://forums.quectel.com/t/voices-calls-in-linux-with-em12-g/36578), [Quectel UAC note](https://quectel.com/content/uploads/2024/05/Quectel_EG512REM12xREM160R_Series_UAC_Application_Note_V1.0.pdf) |
| 5G and calls (experimental) | **Fibocom FM160-EAU** (5G, M.2 3052; B28, n28, n78, not n26) | Yes: VoLTE and VoNR | I2S/PCM on the slot's pins: the same route as the EM12-G (SAI0, the overlay) | Certified with VoLTE | Lacks Telstra's n26. No M.2 5G module documented to put call audio on USB was found. | [4G LTE Mall](https://www.4gltemall.com/fibocom-fm160-eau.html), [M2M Germany](https://www.m2mgermany.de/shop/produkt/fm160-eau-01-00-5g-m.2-modul-usb-version) |

### With an adapter, or unconfirmed

| Modem | Calls | Call audio | Telstra | Catch | Sources |
|---|---|---|---|---|---|
| Quectel EG25-G (the PinePhone's modem) (4G, mini PCIe (needs an adapter)) | Yes | USB sound card, working after a firmware update (user report) | The EG25-GL is certified with VoLTE; the EG25-G is not listed | VoLTE reported working on ALDI Mobile and Amaysim. Nobody has tried an adapter in a Flipper One. | [Quectel forum (UAC)](https://forums.quectel.com/t/eg25-and-uac-for-audio/31663), [Quectel forum (VoLTE)](https://forums.quectel.com/t/eg25-g-firmware-request-volte-not-registering-on-australian-carriers/56633), [Pine64 forum](https://forum.pine64.org/showthread.php?tid=12560) |
| Quectel EM060K | Voice optional; one owner reports VoLTE registering |  | EM060K-GL and EM060K-EA certified without VoLTE | An EM061K-GL owner found its call commands unsupported. | [Purism forum](https://forums.puri.sm/t/em060k-discussion/23551), [Quectel forum](https://forums.quectel.com/t/em061k-gl-calls-not-available/50510) |
| Quectel EC25-E, EM05-E | Yes |  |  | VoLTE call audio reported not to reach the USB sound card on current firmware. | [Quectel forum](https://forums.quectel.com/t/ec25-e-em05-e-volte-audio-not-flowing-over-uac-0-bytes-during-calls-firmware-request/58506) |

### Not for calls

By their makers' or certifiers' accounts:

- Quectel EM05-G ([Quectel forum](https://forums.quectel.com/t/can-the-em05-g-support-volte-calls/53006))
- Sierra EM9191 ([Sierra forum](https://forum.sierrawireless.com/t/volte-support-on-em-series/22377))
- Fibocom FM350-GL ([T-Mobile](https://www.t-mobile.com/business/solutions/iot/device-certification/fibocom-fm350-gl))
- Telit FN990 ([NTT](https://www.ntt.com/business/iot/product/m263.html))
- SIMCom SIM8200EA-M2 ([Waveshare](https://www.waveshare.com/wiki/SIM8200EA-M2_5G_HAT))
- Quectel RM500Q, RM502Q: Register VoLTE for some, but calls fail. ([Quectel forum](https://forums.quectel.com/t/voice-over-usb-volte-rm502q-gl/27890))
<!-- /generated:modems -->

A modem with its call audio on the slot's pins (EM12-G, FM160-EAU) also needs the
Flipper One profile changed: its `modem_at` sends the RM520N-GL's `AT+QPCMV=1,2`,
which moves Quectel call audio to USB, and it would need the codec's voice path
instead of a bridge, as the PinePhone's profile has (see [G2](#g2-call-audio)).

If you try one, run the [bring-up test](#bring-up-test) and report what passed: that
is how a row goes from "reported" to "tested".

## Devices

```sh
phonectl device                   # the profile in use, and why it was chosen
phonectl device list              # every profile phoned knows
phonectl device use pinephone     # choose one by hand (auto to detect again)
```

Phone Settings > About shows it on the panel too. A profile's id is its file name in
`dist/devices/` (`flipper-one`, `clockworkpi-uconsole`, `raspberry-pi`, `pinephone`,
`librem5`, `laptop`, `generic`); its `[match]` says how it is recognised.

<!-- generated:devices -->
| Device | Status | Front ends | What works |
|---|---|---|---|
| Flipper One | expected | flipctl, desktop | everything: the panel apps, desktop mode, the CLI |
| ClockworkPi uConsole | untested | desktop | calls (the SIM7600's serial call audio bridged to PipeWire), texts, SIP |
| Laptop | untested | desktop | the desktop app, SIP calls, texts and calls where the WWAN modem allows them |
| PinePhone | untested | desktop | calls through its UCM voice-call profile, on the earpiece first; texts, SIP |
| Purism Librem 5 | untested | desktop | calls (its modem is a separate sound card, bridged as on the Flipper), on the earpiece first; texts, SIP |
| Raspberry Pi with a modem | untested | desktop | texts, SIP calls; mobile calls where the modem offers USB audio |
| Generic Linux machine | expected | desktop | default devices, nothing touched |
<!-- /generated:devices -->

"Untested" means the values come from the sources each file cites (kernel device
trees, alsa-ucm-conf, vendor documentation), but nobody has run the bring-up test on
that machine. Running it and reporting back, pass or fail, is the most useful
contribution there is.

On the PinePhone and Librem 5, stop callaudiod and GNOME Calls first: one program
should own the modem's calls and texts, and the package conflicts with GNOME Calls
and Chatty for that reason.

### Where a difference between devices goes

In this order of preference, so a new device is a file or a few lines:

1. **Detected at run time**: the sound card, the modem's ports, whether FlipCTL is
   there to lend a keyboard. Nothing to write.
2. **A device profile**: the mixer, the jack, the LEDs, AT commands, which front
   ends fit. A TOML file.
3. **A `Host`** (`apps/panel/src/host.rs`): how the panel apps meet the machine (a
   keyboard to borrow, stepping out of the way, bringing another app up). `Flipctl`
   is a Flipper One's panel; `Window` is an ordinary Wayland window anywhere else
   (uConsole, PinePhone, laptop), chosen when an app starts. A device needing
   something else gets a third implementation there, and the three apps pick it up
   unchanged. The motor is the same idea one level down (`Motor`,
   `apps/panel/src/motor.rs`).

What a screen shows and what its keys do (each app's `model.rs` and `view.rs`) is the
same on every device.

### Adding a device

Copy `generic.toml` (`/usr/share/dolphone/devices/` once installed, `dist/devices/`
in the repository) to `~/.config/dolphone/devices/`, give it an id, and fill in what
you know:

```toml
id = "my-board"
name = "My Board"
status = "untested"              # tested once the bring-up test passes on it
source = "where the values came from"
notes = "what works, what does not"
front_ends = ["desktop"]         # "flipctl" too, if it runs FlipCTL
ring_leds = []                   # names under /sys/class/leds to flash while ringing
modem_at = []                    # AT commands each time the modem appears
call_at_start = []               # AT commands when a mobile call connects
call_at_end = []                 # and when it ends (these four go above [match])

[match]                          # any one of these picks the profile
dt_compatible = ["vendor,board"]      # exact strings from /proc/device-tree/compatible
dt_model = ["My Board"]               # substrings of /proc/device-tree/model
dmi_vendor = []                       # substrings, on machines with DMI (x86)
dmi_product = []
dmi_family = []
dmi_version = []
dmi_chassis = []                      # SMBIOS chassis types: 9 laptop, 10 notebook...
file_contains = [["/etc/hostname", "myboard"]]
priority = 50                         # higher wins when several match

[at_port]                        # a spare AT port of the modem's (see below)
usb_vendor = "2c7c"                   # hex ids, as lsusb and sysfs write them
usb_products = ["0801"]
usb_interface = "03"                  # bInterfaceNumber

[audio]                          # any key of dist/audio.example.json
codec_sink = ""                       # PipeWire node names; empty for the default
mic_source = ""
speaker_commands = [["amixer", "-q", "sset", "Speaker", "unmute"]]
wired_commands = [["amixer", "-q", "sset", "Headphone", "unmute"]]
headset_mic_commands = []             # a headset's microphone, on the jack route
internal_mic_commands = []            # the built-in one, on every other route
modem_match = ["Quectel"]             # how to spot the modem's USB audio nodes
call_start_commands = []              # a UCM verb, an AT command, an amplifier
call_stop_commands = []
earpiece_commands = []                # a phone's earpiece: calls start there when set
serial_pcm = ""                       # a modem's serial audio port, as on a SIM7600
assume_wired = false
```

Restart phoned (or `phonectl device use my-board`), place a call, and check with
`phonectl device` and `journalctl --user -u phoned`. When it works, a pull request
adding the file to `dist/devices/` (and to the list in `crates/phoned/src/devices.rs`)
brings it to everyone; the unit tests check that every profile parses, is described,
and can be detected.

Where the facts are:

- `cat /proc/device-tree/compatible | tr '\0' '\n'` and `/proc/device-tree/model` on
  ARM boards; `/sys/class/dmi/id/*` on x86.
- `aplay -l` and `wpctl status`: sound cards and PipeWire's nodes.
- `amixer scontrols`, or the codec's driver in the kernel (`sound/soc/codecs/`):
  mixer controls.
- `/usr/share/alsa/ucm2/`: UCM profiles and their verbs.
- `mmcli -m 0` for what the modem offers, `lsusb` for its USB functions (a "USB
  Audio" interface is what phoned can bridge).

**Precedence**: built-in profiles, then `/usr/share/dolphone/devices/`, then
`~/.config/dolphone/devices/` (a later file with the same id replaces an earlier
one). The owner's `device_profile` setting picks one by id; otherwise the best match
is used. `~/.config/dolphone/audio.json` still has the last word on any audio key.

### AT commands without debug mode

`modem_at`, `call_at_start`, `call_at_end`, `phonectl modem setup`,
`mmcli --command`, and the call forwarding and caller-ID codes are AT commands.
ModemManager passes them from a client only in **debug mode**. Installing the package
asks whether to turn it on (yes by default on a Flipper One, where call audio needs
`AT+QPCMV=1,2` at every start):

```sh
sudo dolphone-modem-access on      # or off, or status; dpkg-reconfigure dolphone asks again
```

Phone Settings > Modem offers **Turn on** too, with a password prompt. The cost:
`--debug` also sets ModemManager's log level to DEBUG. ModemManager hides numbers and
message text from its QMI and MBIM log lines unless started with
`--log-personal-info` (since 1.20), but not from AT traffic, so with an AT modem the
journal can hold them. Removing the package turns it off again.

**Or a spare AT port**, with debug mode off. A profile's `[at_port]` names one by its
place on USB, and phoned talks to it itself once udev tells ModemManager to leave it
alone (`ID_MM_PORT_IGNORE`). The package's
`/usr/lib/udev/rules.d/70-dolphone-at-port.rules` does that for the Quectel RM520N-GL
and RM500Q, interface 3, and gives the port to the `dolphone` group; it does nothing
until:

```sh
sudo dolphone-modem-access port on   # port off undoes it; ModemManager restarts
sudo adduser $USER dolphone          # then log in again
phonectl modem setup                 # "at commands  ok  on phoned's own port /dev/ttyUSB3"
```

Only the Flipper One profile has an `[at_port]`; it is untested on a real modem. For
another modem, find an AT port ModemManager does not need as its primary
(`mmcli -m any` lists the ports and what each is used for; the vendor's Linux USB guide gives
the interface numbers), copy the rule to `/etc/udev/rules.d/` with the same name,
change its ids and interface, and add `[at_port]` to the profile. phoned uses a
profile's port only when udev reports `ID_MM_PORT_IGNORE` on it, since two programs
on one AT port garble each other's answers. The `at_port` setting overrides:
`phonectl set at_port /dev/ttyUSB3` uses that port whatever udev says,
`modemmanager` never uses one, and `auto` (the default) uses the profile's port once
udev has tagged it.

### LEDs for a ringing call

`ring_leds` names LEDs under `/sys/class/leds` to flash while a call rings (the
`flash_on_ring` setting, on by default). Afterwards each gets back what it had: its
trigger, and for the `netdev` trigger the interface and modes it had (the kernel
drops those when the trigger changes); or, with no trigger, its brightness and colour
(`multi_intensity`). A multicolour LED flashes white.

On the Flipper One, FlipCTL draws the three network LEDs (`eth0`, `eth1`, `wifi`)
itself (since November 2026) and leaves **Link** dark, so the profile rings only
`flipper-one:rgb:link`: flashing the others would fight FlipCTL's fades. Their files
belong to root; FlipCTL's udev rule gives trigger, brightness and colour to its
`leds` group, and the package's `/usr/lib/udev/rules.d/70-dolphone-leds.rules` gives
the rest (the timer's delays) to the `dolphone` group. On a Flipper One the package
adds the panel's user to both; elsewhere join once:

```sh
sudo adduser $USER dolphone      # then log in again
```

On another machine, copy the rule to `/etc/udev/rules.d/`, change its `KERNEL` match
to your LEDs' names (`ls /sys/class/leds`), and run
`sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=leds`.

## Bring-up test

Everything in Dolphone runs against fake-mm; whether it is a phone on real hardware
comes down to five gates. Run them on an **RK3576 board from Flipper's supported
list** (or any arm64 Debian 13 machine) with a modem in an M.2 Key-B to USB adapter
and a SIM with VoLTE. Until a Flipper One exists, that board running Flipper OS is
the target.

**The modem decides which gates apply.** On the **RM520N-GL** (data-only) G3 is the
test and G1, G2 and G4 do not apply. For calls, use a modem with voice whose call
audio reaches Linux: over USB (SIM7600G-H-M2), or on the slot's audio pins if Flipper
wires them (EM12-G, FM160-EAU) ([Modems](#modems)). The Quectel commands below are
for Quectel modems that have voice.

| Gate | Question | Pass |
|---|---|---|
| **G1 Call setup** | Does ModemManager place and receive VoLTE calls on your carrier? | `mmcli` calls connect both ways |
| **G2 Call audio** (decides it) | Can Linux hear and speak a call? | two-way audio through a USB audio card the modem exposes (UAC), or a wired PCM path on a modem that has one |
| **G3 Texts** | Do texts work over IMS on the same SIM? | send and receive |
| **G4 Carrier safety** | Will the carrier accept the device? | the IMEI is not blocked for lacking VoLTE emergency calling (Australia blocks such devices since the 3G shutdown: check with your carrier or ACMA) |
| **G5 Wake** | Does an incoming call wake the board from suspend? | (can wait for the Flipper One itself) |

**GO** when G1-G3 pass on at least one modem. **NO-GO** when G2 fails on every
candidate: publish what was measured and stop.

On another machine (Raspberry Pi, uConsole, PinePhone, Librem 5, laptop) the same
gates take its profile from "untested" to "tested": run them, note what passed, and
send the profile back with its `status` and `notes` updated ([Devices](#devices)).

### Prepare the board

Install the package first: several gates use `phonectl` and its modem commands, and
the package brings the polkit rule that lets your session (and phoned) use Voice and
Messaging, and `dolphone-modem-access`.

```sh
# A release's .deb, or one built on any arm64 Debian 13 machine. Without
# flipctl-slint's tools there, leave the panel bundles out:
SKIP_BUNDLES=1 scripts/package-deb.sh
sudo apt install ./target/deb/dolphone_*_arm64.deb    # answer yes: AT commands
```

Log in again so phoned starts with your session (`systemctl --user status phoned`).
See [install](introduction.md#install). `scripts/dev-setup.sh` is for a machine
without a modem: it refuses to run where it finds one, since it masks ModemManager
for the fake.

### G0: the modem is there

```sh
sudo apt install modemmanager libqmi-utils
mmcli -L
mmcli -m any                       # model, firmware, state, signal
mmcli -m any --command='AT+QGMR' 2>/dev/null || sudo qmicli -p -d /dev/cdc-wdm0 --dms-get-revision
```

Write down the firmware revision: Quectel asks for it. AT commands need debug mode or
a spare AT port ([above](#at-commands-without-debug-mode)).

**Check the spare AT port.** The RM520N-GL (USB `2c7c:0801`) has two AT ports:
interface 2, ModemManager's primary, and interface 3, the "modem" port, which takes AT
commands too and which ModemManager uses only as its secondary (Quectel's
UMTS/LTE/5G Linux USB Driver User Guide V3.1, Table 1; ModemManager's
`77-mm-quectel-port-types.rules`). Flipper's own
[RM520N-GL test](https://docs.flipper.net/one/testing/RM520N-GL) (firmware
`RM520NGLAAR03A04M4G`) found the same layout, ignored interface 3 the same way, and
reports ModemManager loses "almost nothing" without it, keeping interface 2 and QMI.
Dolphone's own use of the port is untested:

```sh
ls -d /sys/bus/usb/devices/*/ttyUSB*           # which ttyUSB is which interface (…:1.3 is 3)
sudo dolphone-modem-access port on             # then log in again if you just joined dolphone
udevadm info -q property -n /dev/ttyUSB3 | grep ID_MM_PORT_IGNORE   # =1
mmcli -m any | grep -A4 " ports:"              # ttyUSB3 no longer listed; ttyUSB2 still (at)
ls -l /dev/ttyUSB3                             # crw-rw---- root dolphone
phonectl modem setup                           # "at commands ... on phoned's own port /dev/ttyUSB3"
```

Record whether ModemManager still finds the modem, places and receives calls (G1)
with the port gone, and still sees `RING` and new texts. Which port gets those
unsolicited messages (`AT+QURCCFG="urcport"`) is in no RM520N manual found; if
ModemManager misses them, ask `AT+QURCCFG="urcport"` on interface 3 and note the
answer. If the interface numbers differ (another USB composition from
`AT+QCFG="usbcfg"`), the rule and the profile's `[at_port]` need the right one.

### G1: calls

```sh
mmcli -m any --voice-create-call="number=0491570156"     # a number you own
mmcli -o <call> --start
mmcli -m any --voice-list-calls                          # watch ringing-out, active
mmcli -o <call> --hangup
# Incoming: ring the SIM from another phone, then
mmcli -m any --voice-list-calls
mmcli -o <call> --accept
```

If calls fail to set up: `mmcli -m any | grep -i "carrier config"` should name your
carrier's VoLTE profile (Quectel calls it MBN); `AT+QMBNCFG="List"` shows the
profiles the firmware has. Dolphone checks the setup a Quectel modem needs for calls
and can make it:

```sh
phonectl modem setup           # USB audio, VoLTE, carrier profile: ok or change
phonectl modem setup apply     # waits for a press on the device; the modem restarts
```

| Step | Checked with | Changed with | Source |
|---|---|---|---|
| USB call audio | `AT+QCFG="usbcfg"` (the last function is UAC) | the same with it set to 1 | Quectel LTE Standard UAC Application Note §4.1 |
| VoLTE | `AT+QCFG="ims"` (`<setting>,<registered>`) | `AT+QCFG="ims",1` | Quectel forum (EC25, RM520N-GL threads) |
| Carrier profile | `AT+QMBNCFG="AutoSel"` | `AT+QMBNCFG="AutoSel",1` | Quectel forum |
| Restart | | `AT+CFUN=1,1` | 3GPP TS 27.007 |

None of the three is in the public RM5x0N AT manual (V1.0): treat a "change" on real
firmware as something to confirm, and report what it answered. Phone Settings >
Modem shows the same check, with **Set up** when there is something to do.

### G2: call audio

The deciding gate. Call audio comes over USB, as a sound card (UAC, the Quectel way
below) or a serial PCM stream (SIMCom's, which ModemManager names and phoned
bridges), or on the M.2 slot's PCM pins (20, 22, 24, 28 at 1.8 V on the EM12-G).

**USB (UAC), Quectel:**

1. Turn on UAC: `phonectl modem setup apply`, or by hand as Quectel's LTE Standard
   UAC Application Note describes: query `AT+QCFG="usbcfg"`, send the same values
   back with the last one set to 1, and restart (`AT+CFUN=1,1`). A firmware that
   lists only six functions cannot do it by AT command; ask Quectel for the
   RM520N-GL note and a firmware that can, with your revision.
2. Send voice to USB: `AT+QPCMV=1,2`. The modem forgets it at every restart; the
   Flipper One profile's `modem_at` sends it each time the modem appears.
3. Check a new card appears:
   ```sh
   aplay -l; arecord -l             # a Quectel card
   pw-dump | grep -i quectel        # its PipeWire nodes
   ```
4. Make a call (G1) and route it by hand (node names from `wpctl status` or
   `pw-cli ls Node`):
   ```sh
   pw-loopback --capture=<quectel source> --playback=<speaker or headset sink> &
   pw-loopback --capture=<microphone> --playback=<quectel sink> &
   ```
   Both people should hear each other. The note gives 8 kHz, mono, 16-bit; PipeWire
   converts.
5. Then let phoned do it: stop the loopbacks, call again, and check
   `pgrep -a pw-loopback` shows phoned's two (`dolphone-downlink`,
   `dolphone-uplink`).

If the card appears but carries silence, try the other UAC mode the note lists,
check `AT+QAUDMOD`, and capture `pw-top` during the call. Record what you tried.

**The slot's PCM pins.** The Flipper One's
[device tree](https://github.com/flipperdevices/flipper-linux-kernel/blob/flipper-devel/arch/arm64/boot/dts/rockchip/rk3576-flipper-one.dtsi)
enables the RK3576's SAI0 on its `sai0m2` pins as "Serial audio for M.2 WWAN", but
builds no sound card on it, so a modem there has nowhere to send audio yet.
[`dist/dts/rk3576-flipper-one-m2-pcm.dtso`](https://github.com/isaacrowntree/dolphone/blob/main/dist/dts/rk3576-flipper-one-m2-pcm.dtso)
(installed to `/usr/share/dolphone/dts/`) is an untested overlay adding one, "M.2
Modem PCM", with the modem driving the clocks. Before trying it:

- the kernel needs `CONFIG_SND_SOC_BT_SCO`, the generic PCM codec, which Flipper's
  kernel does not enable today;
- the EM12-G's PCM is 1.8 V, and Flipper's pinout and F0B0C1 M.2 schematic give
  GPIO_5 to GPIO_8 as 0/1.8 V too; the SoC side (GPIO1_A0, A1, A7 and B2) is on no
  published sheet, so measure a pin before trusting it;
- the modem's PCM format (Quectel: `AT+QDAI`) must match the overlay's (DSP A, 8 kHz,
  16-bit mono, the modem as clock master).

Then `aplay -l` shows the card, and phoned bridges it to the codec like a USB
modem's with `~/.config/dolphone/audio.json` holding
`"modem_match": ["M.2 Modem PCM"]`, and the profile's `modem_at` emptied
(`AT+QPCMV=1,2` would move a Quectel's audio to USB): copy `flipper-one.toml` to
`~/.config/dolphone/devices/`, where it replaces the built-in one, and empty it
there. The pass is two-way audio through the NAU8822.

### Call forwarding and caller ID

ModemManager has no API for these, so the dialer sends the standard AT commands (3GPP
TS 27.007), through the spare AT port when there is one, otherwise debug mode:

| Keypad | Does | Command |
|---|---|---|
| `**21*0412345678#` | forward every call | `AT+CCFC=0,3,"0412345678",129,1` |
| `**67*n#`, `**61*n#`, `**62*n#` | forward when busy, unanswered, unreachable | `AT+CCFC=1/2/3,3,...` |
| `**61*n**20#` | unanswered after 20 s | `...,1,,,20` |
| `*#21#` | is it on? | `AT+CCFC=0,2` |
| `#21#`, `##21#`, `##002#` | off, cleared, clear every forward | `AT+CCFC=…,0` / `,4` |
| `*#31#`, `#31#`, `*31#` | caller ID: ask, show, hide | `AT+CLIR?`, `=2`, `=1` |
| `*43#`, `#43#`, `*#43#` | call waiting | ModemManager's Voice API |

Barring codes (`*33*…#`) are refused: they need the network's barring password. On
real hardware, after setting a forward, ring the SIM from another phone and check
where the call goes.

### G3: texts

```sh
mmcli -m any --messaging-create-sms="number=0491570156,text='Dolphone test'"
mmcli -s <sms> --send
mmcli -m any --messaging-list-sms        # after texting the SIM from another phone
```

On Australian 4G-only networks texts travel over IMS too: if G1 needed a carrier
profile, G3 does as well.

Picture messages and group texts come over mobile data (MMS), so they need a data
connection and mmsd-tng:

```sh
sudo apt install mmsd-tng                # it finds most carriers' MMS settings itself
# Send the SIM a picture from another phone, then:
phonectl threads                         # the text, with [Picture]
phonectl mms 0491570156 --file test.jpg "Dolphone MMS test"
```

If nothing arrives, check `~/.mms/modemmanager/mms` against your carrier's MMSC,
proxy and APN, and `journalctl --user -u mmsd-tng`. Record what you changed.

### Then: Dolphone itself

```sh
phonectl status                          # your operator, signal, number
journalctl --user -u phoned -f           # what phoned makes of the modem
```

- `phonectl cell` (after `phonectl set read_grants +phonectl`, allowed on the
  device) lists the cells the firmware reports; whether the RM520N-GL fills in the
  5G NR fields is unconfirmed, so note what it shows.
- **LEDs** (Flipper One): ring the SIM and check Link (`flipper-one:rgb:link`)
  flashes white and goes dark again, while `eth0`, `eth1` and `wifi` keep showing
  their ports. If Link stays dark, FlipCTL's Settings > LED Brightness > Link may be
  Off; if phoned logs that it cannot flash it, check `id user` lists `leds` and
  `dolphone` (the package adds them; a reboot applies them).
- **Nobody logged in**, as a Flipper One runs: reboot and, without a desktop or SSH
  login, text and call from the panel. If ModemManager refuses
  (`journalctl --user -u phoned` says not authorized), the polkit rule did not see
  phoned as sessionless or in the `dolphone` group: `loginctl list-sessions` and
  `id user` show which.
- **Mixer**: the commands assume ALSA names the codec's card `NAU8822` (`aplay -l`)
  and use its pin switches (`amixer -c NAU8822 contents`); note any that fail in
  `journalctl --user -u phoned`, and whether a headset's microphone is heard on a
  call through the jack (the profile switches to it when the jack reports one).

### Report back

Open an issue titled `Hardware test: <modem> on <board>` with: modem and firmware,
carrier and country, which gates passed, the commands that worked, and for G2 the
card names and what you heard. A NO-GO report is as useful as a GO.
