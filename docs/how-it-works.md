# What was found out about the game

Addresses are those of the `main.dol` of the English translation 2.04 (`R8EJQC`). The
replaced functions are in [`port/es.cfg`](../port/es.cfg), most other addresses in `port/app/src/qol.rs`.

## The program

- One `main.dol`, no REL or RSO modules. RVL SDK of 23 August 2010, IOS 56, NW4R, THP films,
  Squirrel scripts (`files/NUT`).
- **Two graphics FIFOs.** The processor and the graphics chip have one each and swap them every
  picture. recomp-wii only knew a single one (`take_fifo` in `recomp-wii/crates/hw/src/bus.rs`).
- **HID2 counts for every thread.** Otherwise the film player stops with "Fail to prepare".
- **Sound in buffers of 3 ms** (96 samples at 32 kHz). If one is late, the output waits up to
  40 ms for it and catches up, instead of playing silence (`Dsp::waits`). Before that, the music
  stuttered on a tablet.

## Save data

`80440220`, 0x3bd8 bytes, is what the save file holds.

| Offset | What it is |
| --- | --- |
| +0x324 | money |
| +0x330 | the running mission, -1 in town |
| +0x348 | 16 guardians of 0x104 bytes: number, name, values from +0x30, five skills at +0x92 in those |
| +0x1544 | 4 players of 0x254 bytes |

## Comfort functions (`port/app/src/qol.rs`)

- **Save now.** The game only saves in town. The port drives the game's own save steps: manager
  `801de3b8`, reset `801de3c4`, one step for each picture `801de470(manager, 2, 0)` until it returns 1.
  `800979ec` hands over the data; during a mission it gives a copy whose mission is -1. "Saved" is only
  shown if the file was really written, and the save before it is copied to `data/sicherung`, five copies in turn.
- **Skill growth.** `800e629c(values, skill, points)` is the only way to grow. The levels are at 100,
  300, 500, 700, 1000, 1500 and 2000 points. The limit for a mission is its start + 150 (`804479d8`), the
  story's limit is 800 at first and rises later. The port raises the first one and keeps the second.
- **Free camera.** `800fede4` calls `80101fc8(camera, turn, tilt)`. The call that returns to `800ff344` is
  the player's, the one that returns to `800ff378` moves the view 20 % back to the horizon each picture,
  and is left out.
- **Fill the screen.** `80235910` (projection) and `80368580` (what is drawn at all) get the shape of the
  screen.

## Testing without hands

`--hidden --mute` keeps the window off the screen and silent. `--seconds N` ends the program by
itself and writes a picture every second to `data/shots`. `--press "20:A,31:0.5/0.7"` presses buttons
at those seconds (`port/app/src/script.rs`), and with `ES_STEUER=FILE` the program reads steps from a
file while it runs (`port/app/src/steer.rs`).
