# Buttons

FlipCTL's soft-key roles hold everywhere: **Escape** backs out or cancels, **View**
switches view or shows information, **Edit** edits, **Run** does the main thing.

| Key | What it does |
|---|---|
| Middle soft key (silkscreened **power**) | Reaches the app in front (flipctl forwards it like the other four), but Dolphone leaves it empty on purpose, so a press meant for power is never taken as Answer, End or Allow. |
| **Back** | Goes back a step, like Escape's "back" below. On an app's first screen (keypad, conversation list, main settings page), or over a call, a request or an alert, it puts the app in the background, where it keeps running (a call carries on). It never declines, ends or refuses anything. FlipCTL's rule since November 2026: Back reaches the app, which asks flipctl for the background on its first step. |
| **App switcher** | Never reaches an app; lists running apps, a live call among them. |
| Touchpad | Read only by the app in front (the one with the keyboard). |
| A **hold** | 0.6 s or more by default (`long_press_ms`, 300–3000 ms). |

## Dialer

| Screen | D-pad / Ok | Escape | View | Edit | Run | PTT | Touchpad |
|---|---|---|---|---|---|---|---|
| Keypad | move, press a key; hold 0 for +; on an empty keypad hold 1 for voicemail, hold 2–9 for speed dial | clear, then exit | Recents | delete (hold: clear) | Call (empty: redial; a name matched by its letters, "567" for Jordan: call them) | hold: Ring → Vibrate → Silent | tap a key, swipe to move |
| Keypad, SIM locked | type the PIN (shown as \*) | clear | Recents | delete | **Unlock** (an emergency number still dials) | | tap a key |
| Recents | move | back | Contacts | text | call back | | swipe |
| Contacts | move, Left/Right jump a letter; Ok calls, hold Ok to give the contact a speed-dial key | back | Keypad | text | call | | swipe |
| Speed dial picker | choose 2–9 | back | | clear that key | set | | |
| Incoming call | | **Decline** (hold, with "Hold to decline" on) | number details | reply with a text | **Answer** | silence the ringer | |
| Reply picker | choose | back | | | send and decline | | |
| In call | Ok swaps two calls; hold Ok merges them | | keypad | audio route | **End** (ignored for 1.5 s after answering) | mute / unmute | |
| In-call keypad | move, Ok sends the tone | close | close | audio route | End | | tap a key |
| Emergency alert | Ok dismisses | dismiss | | | **Dismiss** (**Next** while more wait) | | |
| Confirmation | | **Deny** | | | **Allow** | | |
| Service code reply | | close | | reply on the keypad | | | |

- **Guards.** Keys are ignored for 400 ms after a call, an alert or a confirmation
  appears unasked, so a press meant for the old screen cannot answer or allow. That
  ignored press, End within 1.5 s of answering, and a short press of a Decline that
  needs a hold each give the Refused stutter.
- **Emergency alerts queue** rather than replace each other: most severe first
  (National, Extreme, Severe, Amber, Test), same level in arrival order, "1 of 3" in
  the breadcrumb while more wait. A worse alert takes the screen at once; the one it
  covered comes back after it.
- **Touchpad** works as a keypad once it has learnt its size from a few strokes;
  until then it moves the selection like the D-pad.

## Vibrations

Each kind of news has its own feel, the same in every app (Messages uses Text for a
text). On Silent only Tick, Thump, Refused and Alert still vibrate.

<!-- generated:vibrations -->
| Pattern | Means | Milliseconds |
|---|---|---|
| Tick | a key press | 10 on |
| Thump | a call connecting or ending | 80 on |
| Text | a text arrived (not on Silent) | 60 on, 120 off, 60 on |
| Missed | a call was missed | 60 on, 100 off, 60 on, 100 off, 60 on |
| Waiting | a second call is waiting | 300 on, 200 off, 300 on |
| Dropped | a call dropped that nobody here ended | 600 on |
| Failed | a text failed to send | 60 on, 100 off, 60 on, 100 off, 400 on |
| Alert | an emergency alert, even on Silent (the alert tone's cadence, 47 CFR 10.530) | 2000 on, 500 off, 1000 on, 500 off, 1000 on, 500 off, 2000 on, 500 off, 1000 on, 500 off, 1000 on |
| Refused | a press ignored on purpose (a screen that just appeared, End right after answering) | 20 on, 40 off, 20 on, 40 off, 20 on |
<!-- /generated:vibrations -->

## Messages

| Screen | D-pad / Ok | Escape | View | Edit | Run |
|---|---|---|---|---|---|
| Threads | move, Ok opens | exit | | new message | open |
| Conversation | Up/Down scroll, Left/Right page, Ok writes | back | options | write | call |
| Options (Resend failed text, Quick reply, Attach a picture, Call, Block, Delete) | move | back | back | | select |
| Quick reply | choose | back | | edit it first | use (to the preview) |
| Attach a picture | choose, Ok as Run | back | | | **Add** (to the preview), or **Remove** one already added |
| Keyboard (FlipCTL's) | type | cancel | 123 | backspace | done |
| Preview | | edit again | **Attach** (**Pictures** once one is added) | edit again | **Send** |
| Locked (a Messages PIN is set) | Ok types the PIN | exit | | type the PIN | **Unlock**: type the PIN |
| PIN keyboard (opens on 123, the PIN shown as \*) | type | exit Messages | ABC | backspace | **Unlock** (4 to 12 digits) |

- **Messages PIN** (Settings > Privacy): Messages opens on the PIN and shows nothing
  of the texts until it is right, stays open for the time set there, then asks again.
  A wrong PIN says so; after five, phoned makes you wait. A number the Dialer hands
  over while locked opens once the PIN is in.
- **Attach a picture** lists the newest 50 pictures (JPEG, PNG, GIF, WebP) in the
  Pictures and Downloads folders (XDG's, from `user-dirs.dirs`, else `~/Pictures` and
  `~/Downloads`) and the folders directly in them, with size and date. Links are not
  followed; a file phoned would not send (empty, unreadable, over 8 MB) is left out.
  Added pictures are named above the text on the preview, which becomes a picture
  message (text optional); open the pictures again to **Remove** one. Up to 10, 8 MB
  in all, per message; a group's goes to everyone. Without pictures the preview sends
  a text.
- **Received picture messages** show their text with `[Picture]` (or `[Audio]`,
  `[Contact]`) below; the picture itself is only in the desktop app.
- **Groups** are one thread, named after everyone on it; a reply goes to all.
- **Keyboards:** a new conversation's number and a search use FlipCTL's keyboard; a
  text and the PIN use Dolphone's (which counts a text's segments as it is written).

## Phone Settings

| Row | Left / Right | Ok / Run | Edit | View | Escape |
|---|---|---|---|---|---|
| ON/OFF rows | toggle | toggle | | | up a page |
| `< value >` rows | step | step | | | up a page |
| Pages (Call audio, Bluetooth, Laptops, Calls, Calls over the internet, Texts, Emergency alerts, Privacy, Modem, About) | Right opens | open | | | up a page |
| Typed rows (voicemail number, SIP username, password, server, proxy, auth username) | | open the keyboard | open the keyboard | | up a page |
| Bluetooth device | | pair / connect / disconnect | forget | copy contacts (a paired phone) | |
| Blocked number | | unblock | unblock | | |
| A program allowed to text | | revoke | revoke | | |
| Privacy > Messages PIN | Right sets | **Set** / **Change**: the new PIN on the keyboard, then again | **Remove** (asks first) | | up a page |
| Privacy > Messages stay open | step 1, 5, 15 min | step | | | up a page |
| Modem page | | **Set up** when the modem's setup has changes to make, or **Turn on** when ModemManager's debug mode is off; both ask first | | | up a page |

Typed rows open FlipCTL's own keyboard over the app, except the SIP password and the
PIN, which use Dolphone's (a star per character). The cells, bands and each
antenna's signal are in FlipCTL's Network > 5G Modem, not the Modem page.

## Desktop app

| Keys | Does |
|---|---|
| Ctrl+1 … Ctrl+4 | Calls, Messages, Contacts, Settings |
| Ctrl+N | a new message |
| Ctrl+Enter | answer the ringing call |
| Ctrl+Backspace | decline the ringing call, or end the live one |
| Ctrl+M | mute or unmute |
| Tab, Shift+Tab | next or last control; over a call, a confirmation or an alert, only round that card's own buttons |
| Up, Down | along a list (calls, conversations, contacts, the lists in Settings) |
| Enter | a list row's main thing (call, open, unblock...), or press the focused control |
| Space | choose a list row, or press the focused control |

- **Initial focus:** call card on **Answer** (on **Keypad** once live, away from End);
  confirmation on **Deny**; alert on **Dismiss** (**Next alert** while more wait,
  with "1 of 3" beside the time; most severe first).
- **Messages PIN:** the Messages page is a PIN field and **Unlock** (Enter unlocks
  too) until it is right; **Lock** beside New closes it again. Settings > Messages
  PIN sets or changes it (the new PIN twice), removes it, and picks how long Messages
  stays open (1, 5 or 15 minutes).
- **Attach** in a conversation opens the desktop's file chooser (through the XDG
  desktop portal) for pictures; what is picked is named above the text, **Remove**
  drops it, **Send** sends the lot as one picture message. Without a portal, Attach
  says so.
