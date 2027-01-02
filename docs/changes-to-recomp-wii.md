# Changes to recomp-wii

The folder `recomp-wii` is [adriadam10/recomp-wii](https://github.com/adriadam10/recomp-wii) 0.2.0
(commit `a7fa39b`), changed in December 2026 and January 2027:

- `hw`: a FIFO of the graphics chip's own, apart from the processor's; HID2 for every thread; a late
  sound buffer is waited for instead of being played as silence
- `gx`: a copy of the picture leaves a mark in memory, so that data the game loads again over it is not
  overwritten by the old copy
- `library`: compiles the game's library for arm64 Android too, with the NDK's libraries; and on Android itself, with
  the Rust compiler that is made for musl, started by musl's loader
- `input`, `render`: touch controls for a game without Galaxy's pictures (the left half of the
  screen walks, the right one looks), a menu button; the picture can fill the window, and the window
  can cover the screen, while the game runs; a test window beside the screen
- `hw`: the graphics commands run on a thread of their own, as the console's graphics processor runs beside its processor, and what the
  game writes to the command pipe is gathered (`WII_GX_THREAD=0`: as before). The game's thread waits for it where the console's would.
  The pixel engine's two interrupt flags read as 0, as on the console: a handler that wrote back what it read lost the other interrupt
- `render`: frame interpolation for a game of 30 frames a second. Each picture shown is a fixed step after the last, so the movement is even;
  none go between the game's frames where these already come as fast as the screen shows them (films at 60); a lowered clock of the
  graphics card, or one frame left waiting after a hitch, no longer ends it; flat pieces that change their picture are matched only
  near each other (`WII_PACE_LOG=1` says where each picture is)
- Left out: nothing but `.git` and `target`; `CLAUDE.md`, a link to `AGENTS.md` there, is a copy here

To see them all: `git diff --no-index` between a clone of the original at that commit and this folder.
