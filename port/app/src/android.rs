//! Android: SDLs Activity lädt das Programm als Bibliothek und ruft `SDL_main` auf einem eigenen Thread. Nach FaceShip (GPL-3.0).

use std::ffi::{c_char, c_int};
use std::sync::OnceLock;

static ARGS: OnceLock<Vec<String>> = OnceLock::new();

pub fn arguments() -> Vec<String> {
    ARGS.get().cloned().unwrap_or_default()
}

/// # Safety
/// `argv` hat `argc` C-Zeichenketten, wie SDL sie übergibt.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn SDL_main(argc: c_int, argv: *const *const c_char) -> c_int {
    // SAFETY: SDLs eigene Argumente, und noch läuft nichts vom Spiel.
    let start = unsafe { wii_sdl::android::start(argc, argv, "spiel.log") };
    let _ = ARGS.set(start.args);
    if let Err(e) = super::play() {
        eprintln!("FEHLER: {e}");
        wii_sdl::android::system_log(&format!("Earth Seeker: {e}"));
    }
    // Der nächste Start braucht einen frischen Prozess.
    std::process::exit(0)
}
