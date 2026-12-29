//! Bedienung eines laufenden Spiels für Tests: `ES_STEUER=DATEI`. Jede Zeile, die an die Datei angehängt wird, ist ein
//! Schritt wie bei `--press` (`A`, `lean0/1`, `_B`, `tempo3`), `warte 500` (Millisekunden) oder `bild PFAD`.

use crate::script::Step;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

static CALLS: std::sync::Mutex<Vec<Vec<u32>>> = std::sync::Mutex::new(Vec::new());

pub fn calls(c: &mut wii_runtime::Cpu) {
    for call in std::mem::take(&mut *CALLS.lock().unwrap()) {
        let Some((&address, arguments)) = call.split_first() else { continue };
        eprintln!("[ruf] {address:08x} -> {:08x}", crate::qol::call(c, address, arguments));
    }
}

static MEM: std::sync::OnceLock<wii_runtime::Mem> = std::sync::OnceLock::new();

pub fn start(file: PathBuf, mem: wii_runtime::Mem) {
    let _ = MEM.set(mem);
    std::thread::spawn(move || {
        let mut at = 0;
        loop {
            std::thread::sleep(Duration::from_millis(20));
            let Ok(mut open) = std::fs::File::open(&file) else { continue };
            if open.seek(SeekFrom::Start(at)).is_err() {
                continue;
            }
            let mut lines = BufReader::new(open);
            let mut line = String::new();
            while lines.read_line(&mut line).is_ok_and(|n| n > 0) && line.ends_with('\n') {
                at += line.len() as u64;
                run(line.trim());
                line.clear();
            }
        }
    });
}

fn run(line: &str) {
    match line.split_once(' ') {
        Some(("warte", time)) => std::thread::sleep(Duration::from_millis(time.parse().unwrap_or(0))),
        // `lies 80440550 4`: so viele Wörter aus dem Speicher des Spiels. `setz 80440550 ffffffff`: ein Wort dorthin.
        Some(("lies", what)) => {
            let mut parts = what.split(' ');
            let at = parts.next().and_then(|at| u32::from_str_radix(at, 16).ok());
            let count = parts.next().and_then(|n| n.parse().ok()).unwrap_or(1);
            if let (Some(at), Some(mem)) = (at, MEM.get()) {
                let words: Vec<String> = (0..count).map(|i| format!("{:08x}", mem.r32(at + 4 * i))).collect();
                eprintln!("[lies] {at:08x}: {}", words.join(" "));
            }
        }
        Some(("setz", what)) => {
            let mut parts = what.split(' ').filter_map(|v| u32::from_str_radix(v, 16).ok());
            if let (Some(at), Some(value), Some(mem)) = (parts.next(), parts.next(), MEM.get()) {
                mem.w32(at, value);
            }
        }
        // `ruf 800e629c 80440598 0 1`: ruft eine Funktion des Spiels beim nächsten Bild auf.
        Some(("ruf", what)) => CALLS.lock().unwrap().push(what.split(' ').filter_map(|v| u32::from_str_radix(v, 16).ok()).collect()),
        Some(("bild", path)) => wii_render::shoot(path.into()),
        _ if line == "speichern" => crate::qol::save_now(std::path::Path::new("../data-test")),
        _ => match Step::parse(line) {
            Some(step) => {
                step.play(Duration::from_millis(120));
                std::thread::sleep(Duration::from_millis(80));
            }
            None => eprintln!("[steuer] unbekannt: {line}"),
        },
    }
}
