# Earth Seeker Port

An unofficial native version of *Earth Seeker* (Wii, 2011, Japan only) for Windows and Android.
It is a static recompilation: the game's PowerPC code is translated to Rust and compiled for your
device, and the graphics commands are drawn with Vulkan. There is no emulator in it.

**There are no game files here.** You need a disc image of your own copy, and the game is
translated on your own device. This project is not connected with Enterbrain, Crafts & Meister or
Nintendo.

**Just want to play?** [Download the newest version for Windows or Android](https://github.com/olivergrosche/earth-seeker-port/releases/latest)
and follow [Playing on Windows](#playing-on-windows) or [Playing on Android](#playing-on-android). The program sets up everything by itself.

## What it adds

- Sharp pictures up to 2160 lines, full screen, and wide or tall screens filled without bars
- **Smoother motion**, if you want: 60 pictures a second instead of the game's 30. The game itself keeps its speed
- **Save almost anywhere**: whenever you can move, with a loaded save. Each time, the save before it
  is copied; five copies are kept
- **Free camera**: the view stays where you turn it, with the right stick or a finger
- **Faster skill growth** (2 to 16 times) and double game speed, if you want
- Keyboard, mouse and gamepad; on Android also touch, with the left half of the screen to walk
  and the right half to look around
- The menu in English and German, by your system's language

On Windows a start window comes first, with the settings and the controls; it can be turned off. In the game, the settings are in the menu: `F2`, both sticks held pressed, or the ≡ button on Android. For a
picture without bars, set "Picture shape" to "Fill the screen".

"Smoother motion" is off at first. The port then draws pictures between those of the game. Your device has more to draw, the game answers a
little later, and it only works at game speed 1×.

## Status

Tried so far: the start, the first town, fights, saving and loading. The game has not been played
to its end yet, so expect a bug here and there. The game runs at 30 pictures a second, like the original,
or shows 60 with "Smoother motion".

| | Tried on |
| --- | --- |
| Windows 11 | AMD Radeon RX 7600M XT |
| Android 16 | RedMagic Astra 2 (Adreno 840, with the Turnip driver) |

Known limits:

- Saving during a mission has hardly been tried. Loading always starts in town, and the mission begins again.
- The Classic Controller is not there; a gamepad plays as Wii Remote and Nunchuk.
- Other phones and tablets have not been tried. Graphics chips other than Adreno use the device's own driver.

## What you need

- 64-bit Windows 10 or 11, a processor with AVX2 (2013 or newer) and a graphics card with Vulkan 1.3
- About 5 GB of free space
- A disc image of *Earth Seeker*, game code `R8EJQC`, as `.rvz` or `.wia`

The port was made and tried with the image of the **English translation 2.04 by Brand Newman**.
The untouched Japanese image has not been tried and may not work.

`.iso`, `.wbfs` and `.ciso` images are encrypted. [Dolphin](https://dolphin-emu.org) converts them
to `.rvz` ("Convert File"). Or put your console's common key into the folder `data` as
`common-key.bin`; it is not included here.

## Playing on Windows

1. Download the zip from the [releases](https://github.com/olivergrosche/earth-seeker-port/releases),
   unpack it into a folder of its own and start `earthseeker.exe`.
2. Choose your disc image, or drop it on the window.
3. Wait some minutes. The game's files are copied and its code is built for your PC. If you have
   no Rust compiler 1.100 or newer of the `x86_64-pc-windows-gnu` kind, one is downloaded from rust-lang.org (140 MB) and removed
   afterwards.

Later starts show the start window; Enter or A on a gamepad starts the game (there it must be one that Windows takes for an Xbox gamepad). Everything of yours is in the folder `data` next to the
program: the game, your saves (`nand`, copies in `sicherung`), the settings (`optionen.ini`) and
`log.txt`. `data/code` and `data/game` come from your game: do not share them.

| Wii | Keyboard and mouse | Gamepad (Xbox names) |
| --- | --- | --- |
| Walk (Nunchuk stick) | W, A, S, D | left stick |
| Camera (D-pad) | arrow keys | right stick, D-pad |
| A | Space, Enter | A, RB |
| B | left button, Backspace | B, RT |
| Z (talk) | left Shift, E | X, LT |
| C | C, middle button | LB |
| − (menu wheel), + | Tab, Escape | View, Menu |
| 1, 2 | 1, 2 | |
| Shake | right button, Q | Y, R3 |
| The port's menu | F2 | both sticks, held for a second |

Hold B to skip a scene.

**Touch** (Android): the left half walks, the right half looks, a tap is A, and there are buttons for A,
B, Z, C, + and −. Shake, 1 and 2 are not on the screen.

**A new version**: close the game and copy the files from the new zip over the old ones. The folder `data`, with your game and your saves, stays.

## Playing on Android

You need an arm64 device of about 2021 or newer (Cortex-A78, ARMv8.2) with Android 12 or newer and Vulkan 1.3, and about 5 GB of
free space in addition to the image.

1. Copy your disc image to the device, preferably into the `Download` folder.
2. Download the `.apk` from the [releases](https://github.com/olivergrosche/earth-seeker-port/releases) on the device and install it. Android
   will ask you to allow your browser to install apps.
3. Start the app and choose the image. The app copies the game files and builds the game on your device. To do this it downloads the
   Rust compiler from rust-lang.org (150 MB), which it removes afterwards. On the tablet we tested, this took about two minutes. Please keep the app open until it is done.
   You can then delete the image from the device.

Later starts go straight into the game. After an app update, the game may have to be built again.
Your saves are in `Android/data/io.super7.earthseeker/files/nand`. **Android deletes them if you uninstall the app.**

## How it is made

| Folder | What is in it |
| --- | --- |
| `port/es.cfg` | The addresses of the game's functions that the port replaces |
| `port/code` | Translates the game's program and builds the library with it |
| `port/app` | The program: start, controls, speaker, menu, comfort functions |
| `port/android` | The Android app around it |
| `recomp-wii` | The recompiler and what replaces the console, with changes for this game |
| `docs/how-it-works.md` | What was found out about the game |

Most comments in `port` are in German.

For developers: [how to build it from the source](docs/building.md).

## Thanks and licence

This port stands on the work of others:

- [recomp-wii](https://github.com/adriadam10/recomp-wii) and
  [lo12-recomp](https://github.com/adriadam10/lo12-recomp) by adriadam10: the recompiler, the
  runtime and the example this port follows. The folder `recomp-wii` is version 0.2.0 (`a7fa39b`)
  with [our changes](docs/changes-to-recomp-wii.md).
- [FaceShip](https://github.com/tangerineturtle1/Faceship) by tangerineturtle1, which recomp-wii comes from
- [wiikit](https://github.com/vs-sr-dev/wiikit), [Dolphin](https://dolphin-emu.org) and
  [libadrenotools](https://github.com/bylaws/libadrenotools)
- Brand Newman for the English translation of the game
- The app icon is "compass" from [Lucide](https://lucide.dev), recoloured
  ([ISC and MIT licence](docs/licences/lucide.txt))
- The start window is set in Alegreya Sans by Juan Pablo del Peral ([licence](docs/licences/alegreya-sans.txt)).
  Its picture is drawn by code and shows nothing from the game

The port was largely written by an AI (Claude), directed and play-tested by a human.

Licence: [GPL-3.0-or-later](LICENSE).
