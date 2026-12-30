# Building from the source

This is for developers. To play, take the ready-made program from the
[releases](https://github.com/olivergrosche/earth-seeker-port/releases/latest); nothing on this page is needed for that.

You need [Rust](https://rustup.rs) 1.100 or newer and a C compiler: MinGW-w64 `gcc` on the path for the
`x86_64-pc-windows-gnu` toolchain, which was used here, or the Visual Studio Build Tools for `-msvc`.

```sh
git clone https://github.com/olivergrosche/earth-seeker-port
cd earth-seeker-port/port
cargo build --release
```

The program is `port/target/release/earthseeker.exe`. Copy it into a folder of its own before you start
it: it keeps the game and your saves next to itself, and `cargo clean` would delete them. For Android, see
[port/android/README.md](../port/android/README.md).
