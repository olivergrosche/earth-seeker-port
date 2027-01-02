//! Earth Seeker nativ. `earthseeker [ABBILD] [--data ORDNER] [--disc ORDNER] [--seconds N] [--press SKRIPT] [--mute] [--hidden]`
//! Aufbau nach lo12-recomp und FaceShip (GPL-3.0). `--seconds` beendet von selbst und schreibt jede Sekunde ein Bild nach `shots`.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(target_os = "android")]
mod android;
mod code;
mod hooks;
mod keys;
mod menu;
mod options;
mod qol;
mod remote;
mod script;
mod setup;
mod sound;
mod speaker;
#[cfg(windows)]
mod start;
mod steer;
#[cfg(windows)]
mod theme;
mod words;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use wii_hw::{GuestOs, Paths, Surround, boot};
use wii_runtime::Mem;

type AnyResult<T> = Result<T, Box<dyn std::error::Error>>;

const TITLE: &str = "Earth Seeker";
const MAIN_THREAD_STACK: usize = 256 << 20;
const GUEST_OS: GuestOs = GuestOs { dispatch_interrupt: 0x8022_e7d0, decrementer_callback: 0x8022_89a0 };
static FRAMES: AtomicU64 = AtomicU64::new(0);
static DRAWS: AtomicU64 = AtomicU64::new(0);

const GAME: wii_game::Game = wii_game::Game { title: TITLE, program: "earthseeker", app_id: "earthseeker", versions: &["R8EJQC"], discord: None };

struct Options {
    data: PathBuf,
    disc: PathBuf,
    /// Das Abbild für die Einrichtung (`--image`, oder auf das Programm gezogen).
    image: Option<PathBuf>,
    seconds: Option<u64>,
    press: Option<script::Script>,
    mute: bool,
    hidden: bool,
    windowed: bool,
    /// Zeigt die Touch-Bedienung immer, auch mit Pad.
    touch: bool,
    /// Schreibt den Ton des Spiels in eine WAV-Datei.
    sound_file: Option<PathBuf>,
    lines: Option<u32>,
    /// Aus `optionen.ini`.
    comfort: options::Options,
}

fn options() -> AnyResult<Options> {
    // Von Haus aus liegt alles neben dem Programm.
    let home = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("data"))).unwrap_or_else(|| "data".into());
    let mut o = Options { disc: home.join("game"), data: home, image: None, seconds: None, press: None, mute: false, hidden: false, windowed: false, touch: false, sound_file: None, lines: None, comfort: Default::default() };
    #[cfg(target_os = "android")]
    let mut args = {
        android::arguments().into_iter()
    };
    #[cfg(not(target_os = "android"))]
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--mute" => o.mute = true,
            "--hidden" => o.hidden = true,
            "--touch" => o.touch = true,
            "--fenster" | "--windowed" => o.windowed = true,
            _ if !flag.starts_with("--") => o.image = Some(flag.into()),
            _ => {
                let value = args.next().ok_or_else(|| format!("{flag}: a value is missing"))?;
                match flag.as_str() {
                    "--data" => o.data = value.into(),
                    "--disc" => o.disc = value.into(),
                    "--image" => o.image = Some(value.into()),
                    "--seconds" => o.seconds = Some(value.parse()?),
                    "--press" => o.press = Some(value.parse()?),
                    "--ton" => o.sound_file = Some(value.into()),
                    "--lines" => o.lines = Some(value.parse()?),
                    _ => return Err(format!("unknown: {flag}").into()),
                }
            }
        }
    }
    o.comfort = options::Options::read(&o.data);
    o.comfort.always_touch = o.touch;
    Ok(o)
}

#[cfg(not(target_os = "android"))]
fn main() -> AnyResult<()> {
    #[cfg(windows)]
    setup::sharp_windows();
    play().inspect_err(|e| {
        eprintln!("[error] {e}");
        if !std::env::args().any(|flag| flag == "--hidden") {
            setup::complain(&e.to_string());
        }
    })
}

/// (Android fängt in `android.rs` an.)
fn play() -> AnyResult<()> {
    wii_game::set(GAME);
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut o = options()?;
    let (data, disc) = (o.data.clone(), o.disc.clone());
    std::fs::create_dir_all(data.join("shots")).map_err(|e| {
        format!("{}\n{}: {e}", words::t("Hier lässt sich nichts speichern. Lege das Programm in einen eigenen Ordner.", "Nothing can be saved here. Put the program into a folder of your own."), data.display())
    })?;
    #[cfg(windows)]
    {
        setup::only_one(&data)?;
        setup::keep_log(&data);
    }
    // `ES_START`: das Startfenster auch in einem Testlauf.
    #[cfg(windows)]
    if std::env::var_os("ES_CODE").is_none() {
        let stay = !o.hidden && o.press.is_none() && o.seconds.is_none() || std::env::var_os("ES_START").is_some();
        if (o.image.is_some() || setup::needed(&disc, &data) || stay && o.comfort.start_window) && !start::run(o.image.clone(), &disc, &data, o.hidden, stay, &mut o.comfort)? {
            return Ok(());
        }
    }
    #[cfg(not(any(windows, target_os = "android")))]
    if std::env::var_os("ES_CODE").is_none() && (o.image.is_some() || setup::needed(&disc, &data)) && !setup::run(o.image.clone(), &disc, &data, o.hidden)? {
        return Ok(());
    }
    let dol = wii_dol::Dol::parse(std::fs::read(disc.join("sys/main.dol"))?)?;
    let (boot_bin, bi2_bin, fst_bin, ios) = boot::read_boot_files(&disc)?;
    eprintln!("[spiel] {} IOS {ios:?}", String::from_utf8_lossy(&boot_bin[..6]));
    wii_hw::crash::install(wii_hw::crash::Config { dir: data.join("crashes"), version: env!("CARGO_PKG_VERSION").into(), settings: String::new() }, None);
    wii_render::on_failure(wii_hw::crash::report_error);
    let mem = Mem::new();
    wii_hw::crash::attach_memory(mem);
    for section in &dol.sections {
        mem.write_bytes(section.address, dol.section_bytes(section));
    }
    let ios_version = ios.ok_or("tmd.bin names no IOS")?;
    boot::setup(mem, &boot::BootImage { boot_bin: &boot_bin, bi2_bin: &bi2_bin, fst_bin: &fst_bin, ios_version });
    code::load(&data.join("code"))?;
    let _ = wii_hw::EXIT.set(wii_render::exit);
    wii_render::pause::set_pause_menu(Box::new(menu::Menu::new(data.clone(), o.comfort.clone(), o.mute, o.hidden)));
    let (display, mut sink) = wii_render::create(window(&o))?;
    // Japanische Konsole (0): die Übersetzung ersetzt die japanischen Texte.
    let paths = Paths { disc, nand: data.join("nand"), save_backups: None, language: Some(0), surround: Surround::Off };
    #[cfg(target_os = "android")]
    if std::env::var_os("ES_KERNE").is_none_or(|v| v != "0") {
        let _ = wii_hw::GRAPHICS_THREAD.set(android::on_the_fastest_cores);
    }
    wii_hw::install(mem, GUEST_OS, paths, || {})?;
    sound::start(if o.mute { 0.0 } else { 1.0 }, o.sound_file.as_deref())?;
    o.comfort.apply(o.mute);
    wii_input::configure(o.comfort.settings().input);
    wii_input::touch::set_camera(true);
    if o.press.is_some() || o.hidden {
        script::take_over();
    }
    if let Some(file) = std::env::var_os("ES_STEUER") {
        steer::start(file.into(), mem);
    }
    wii_hw::set_frame_sink(Box::new(move |mut frame| {
        frame.due = wii_hw::next_field();
        FRAMES.store(frame.picture, Ordering::Relaxed);
        let draws = frame.commands.iter().filter(|c| matches!(c, wii_hw::gx::Command::Draw(_))).count();
        DRAWS.fetch_add(draws as u64, Ordering::Relaxed);
        sink(frame);
    }));
    wii_hw::set_field_gate(wii_render::frames_full);
    std::thread::Builder::new().name("guest main".into()).stack_size(MAIN_THREAD_STACK).spawn(move || {
        wii_hw::run_main_thread(dol.entry);
        eprintln!("ENDE: das Spiel ist zurückgekehrt");
        wii_render::exit(2);
    })?;
    std::thread::spawn(move || {
        for second in 1.. {
            std::thread::sleep(Duration::from_secs(1));
            eprintln!("[{second:3} s] Bilder {} Zeichnungen {}", FRAMES.load(Ordering::Relaxed), DRAWS.load(Ordering::Relaxed));
            if let Some(script) = &o.press {
                script.second(second);
            }
            // Hilfe bei Hängern: wo steht jeder Thread?
            if std::env::var("ES_THREADS").is_ok_and(|at| at.split(',').any(|s| s.parse() == Ok(second))) {
                wii_hw::diag::dump_threads(mem);
            }
            // `ES_SHOTS=5`: nur alle fünf Sekunden ein Bild, 0 für keines.
            let every = std::env::var("ES_SHOTS").ok().and_then(|n| n.parse().ok()).unwrap_or(1);
            if o.seconds.is_some() && every > 0 && second % every == 0 {
                wii_render::shoot(data.join(format!("shots/{second:03}.png")));
            }
            if o.seconds == Some(second) {
                wii_hw::finish_saving();
                eprintln!("ENDE: Zeit um");
                wii_render::exit(0);
            }
        }
    });
    display.run()
}

fn window(o: &Options) -> wii_render::Options {
    use wii_settings::{Vsync, WindowMode};
    let between = o.comfort.smooth;
    wii_render::Options {
        title: TITLE.into(),
        settings: wii_render::Settings {
            aspect: 16.0 / 9.0,
            lines: Some(o.lines.unwrap_or(o.comfort.lines)),
            msaa: 1,
            anisotropy: 8,
            vsync: if o.hidden && !between { Vsync::Off } else { Vsync::On },
            interpolate: between,
            frame_cap: o.comfort.settings().graphics.framerate_cap,
            frame_cap_custom: o.comfort.settings().graphics.framerate_custom,
            dump: std::env::var("ES_BILDER").ok().and_then(|what| {
                // `ES_BILDER=ordner,900,960`: jedes gezeigte Bild dieser Nummern als PNG (mit WII_DUMP_SHOWN).
                let mut parts = what.split(',');
                Some(wii_render::Dump { dir: parts.next()?.into(), every: 1, from: parts.next()?.parse().ok()?, to: parts.next()?.parse().ok(), blend: None, steps: Vec::new() })
            }),
            cache_dir: Some(o.data.join("cache")),
            ..wii_render::example_settings()
        },
        aspect_from_window: o.comfort.fill,
        display: wii_settings::DisplaySettings { window_mode: if !o.comfort.full_screen || o.windowed || o.hidden { WindowMode::Windowed } else { WindowMode::Borderless }, width: if o.hidden { 1280 } else { 1600 }, height: if o.hidden { 720 } else { 900 }, ..Default::default() },
        validation: false,
        background: o.hidden,
        overlay: Default::default(),
        game_files: o.disc.join("files"),
        vr: None,
        settings_file: None,
        start_settings: Some(o.comfort.settings()),
        hd_keys: None,
        hd_pack_built: false,
        texture_pack_files: None,
        menu_host: None,
        hdr_calibration: false,
        early_start: None,
    }
}
