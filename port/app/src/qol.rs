//! Was das Komfort-Menü am Spiel ändert. Fundstellen und Belege: docs/how-it-works.md.

use crate::code::original;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::time::{Instant, SystemTime};
use wii_runtime::ps::Ps;
use wii_runtime::{Cpu, GuestFn};

pub const HOOKS: [(&str, GuestFn); 5] = [
    ("data_to_save", hle_data_to_save),
    ("add_skill", hle_add_skill),
    ("turn_camera", hle_turn_camera),
    ("mtx_perspective", hle_mtx_perspective),
    ("set_frustum", hle_set_frustum),
];

/// Die Spieldaten, wie sie auch in der Speicherdatei stehen.
const GAME: u32 = 0x8044_0220;
/// Darin: die laufende Mission, -1 in der Stadt.
const QUEST: u32 = GAME + 0x330;
/// Die Obergrenzen der Fertigkeiten in der laufenden Mission (Stand zu Beginn + 150): Wächter, dann Spieler.
const LIMITS: u32 = 0x8044_79D8;

/// Punkte je Treffer.
pub static SKILL: AtomicU32 = AtomicU32::new(1);
pub static FREE_CAMERA: AtomicBool = AtomicBool::new(true);
/// In Prozent.
pub static CAMERA_SPEED: AtomicU32 = AtomicU32::new(100);
pub static CAMERA_INVERT: AtomicBool = AtomicBool::new(false);

/// Wie „Jetzt speichern“ steht.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saving {
    Idle,
    /// Seit so vielen Bildern.
    Asked(u32),
    /// Seit so vielen Bildern.
    Running(u32),
    Done,
    /// Kein Spielstand geladen, oder gerade spielt man nicht (Film, Laden, Titel).
    NotNow,
    /// Das Spiel ist fertig, aber die Datei ist die alte.
    Failed,
}

static SAVING: Mutex<Saving> = Mutex::new(Saving::Idle);
/// Der Platz, auf den gerade gespeichert wird, und wann seine Datei vorher geschrieben wurde.
static BEFORE: Mutex<(i8, Option<SystemTime>)> = Mutex::new((0, None));
/// Wann die Kamera zuletzt gedreht werden konnte: dann wird gespielt.
static PLAYED: Mutex<Option<Instant>> = Mutex::new(None);

pub fn saving() -> Saving {
    *SAVING.lock().unwrap()
}

/// Der Datenordner, sobald gespeichert werden soll.
static FOLDER: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Ein „ging nicht“, das der Spieler noch nicht gesehen hat: Das Menü geht dafür wieder auf.
pub static UNSEEN: AtomicBool = AtomicBool::new(false);

/// Speichert auf dem Platz, von dem geladen wurde, sobald das Spiel weiterläuft.
pub fn save_now(folder: &Path) {
    let mut saving = SAVING.lock().unwrap();
    if !matches!(*saving, Saving::Asked(_) | Saving::Running(_)) {
        *FOLDER.lock().unwrap() = Some(folder.into());
        *saving = Saving::Asked(0);
    }
}

fn saves(data: &Path) -> PathBuf {
    data.join("nand/title/00010000/5238454a/data")
}

/// Kopiert die Spielstände nach `sicherung/N`, reihum in fünf Ordner. Der älteste geht erst, wenn die Kopie steht.
fn keep_saves(data: &Path) -> std::io::Result<()> {
    const KEPT: u32 = 5;
    let all = data.join("sicherung");
    let made = |n: &u32| std::fs::metadata(all.join(n.to_string()).join("save00.bin")).and_then(|m| m.modified()).ok();
    let names = ["save00.bin", "save01.bin", "save02.bin"];
    let read = |folder: &Path| names.map(|name| std::fs::read(folder.join(name)).ok());
    let now = read(&saves(data));
    let newest = (1..=KEPT).filter(|n| made(n).is_some()).max_by_key(|n| made(n));
    if newest.is_some_and(|n| read(&all.join(n.to_string())) == now) {
        return Ok(());
    }
    let partial = all.join("neu");
    let _ = std::fs::remove_dir_all(&partial);
    std::fs::create_dir_all(&partial)?;
    for (name, bytes) in names.iter().zip(now) {
        std::fs::write(partial.join(name), bytes.ok_or_else(|| std::io::Error::other(format!("{name} fehlt")))?)?;
    }
    let to = all.join((1..=KEPT).min_by_key(|n| made(n)).unwrap_or(1).to_string());
    if to.exists() {
        std::fs::remove_dir_all(&to)?;
    }
    std::fs::rename(&partial, &to)
}

/// Wann die Speicherdatei des Platzes zuletzt geschrieben wurde.
fn written(slot: i8) -> Option<SystemTime> {
    let folder = FOLDER.lock().unwrap().clone()?;
    std::fs::metadata(saves(&folder).join(format!("save{slot:02}.bin"))).and_then(|m| m.modified()).ok()
}

/// Ruft eine Funktion des Spiels auf, gibt ihr Ergebnis zurück und lässt die Register, wie sie waren.
pub fn call(c: &mut Cpu, address: u32, arguments: &[u32]) -> u32 {
    let saved = c.save_registers();
    c.r[3..3 + arguments.len()].copy_from_slice(arguments);
    c.lr = 0;
    c.call_indirect(address);
    let result = c.r[3];
    c.restore_registers(&saved);
    result
}

/// Einmal je Bild, vom Faden des Spiels: treibt „Jetzt speichern“ voran, wie es das System-Menü tut (80198048, 80198098).
pub fn every_picture(c: &mut Cpu) {
    const MANAGER: u32 = 0x801D_E3B8;
    const RESET: u32 = 0x801D_E3C4;
    const STEP: u32 = 0x801D_E470;
    const SAVE: u32 = 2;
    /// Der Platz des geladenen Spielstands.
    const SLOT: u32 = 0x8009_7E28;
    const GAME_MANAGER: u32 = 0x8044_7AD0;
    let now = saving();
    let next = match now {
        Saving::Asked(pictures) => {
            // (Im Menü stand das Spiel: Die Kamera meldet sich erst mit den nächsten Bildern wieder.)
            let plays = PLAYED.lock().unwrap().is_some_and(|at| at.elapsed().as_millis() < 500);
            let slot = call(c, SLOT, &[GAME_MANAGER]) as i8;
            if !plays && pictures < 30 {
                Saving::Asked(pictures + 1)
            } else if !plays || !(0..3).contains(&slot) || c.mem.r32(GAME) != 0x4554_4553 {
                eprintln!("[komfort] Speichern geht gerade nicht (Platz {slot}, im Spiel: {plays})");
                Saving::NotNow
            } else {
                let kept = FOLDER.lock().unwrap().as_deref().map(keep_saves);
                if let Some(Err(e)) = kept {
                    eprintln!("[komfort] nicht gespeichert, denn die Sicherung davor ging nicht: {e}");
                    UNSEEN.store(true, Relaxed);
                    *SAVING.lock().unwrap() = Saving::Failed;
                    return;
                }
                eprintln!("[komfort] speichert auf Platz {slot}, Mission {}", c.mem.r32(QUEST) as i32);
                *BEFORE.lock().unwrap() = (slot, written(slot));
                let manager = call(c, MANAGER, &[]);
                call(c, RESET, &[manager]);
                Saving::Running(0)
            }
        }
        Saving::Running(pictures) => {
            let manager = call(c, MANAGER, &[]);
            // (Bis zu sechs Sekunden braucht es sonst. Danach darf der Spieler nicht länger warten müssen.)
            const LONGEST: u32 = 25 * 30;
            if call(c, STEP, &[manager, SAVE, 0]) != 1 && pictures < LONGEST {
                *SAVING.lock().unwrap() = Saving::Running(pictures + 1);
                return;
            }
            // (Fertig ist das Spiel auch, wenn es nicht schreiben konnte.)
            let (slot, before) = *BEFORE.lock().unwrap();
            let new = written(slot);
            if new.is_some() && new != before {
                eprintln!("[komfort] gespeichert");
                Saving::Done
            } else {
                eprintln!("[komfort] das Spiel hat nichts geschrieben");
                Saving::Failed
            }
        }
        _ => return,
    };
    if matches!(next, Saving::NotNow | Saving::Failed) {
        UNSEEN.store(true, Relaxed);
    }
    *SAVING.lock().unwrap() = next;
}

/// Die Spieldaten für die Speicherdatei. Mitten in einer Mission bekommt sie eine Kopie, in der keine läuft: Geladen wird
/// immer in der Stadt, und mit einer Mission darin wüsste das Spiel nicht, wo es steht.
extern "C" fn hle_data_to_save(c: &mut Cpu) {
    const SIZE: u32 = 0x3BD8;
    /// Speicher, den das Spiel nicht kennt (`PORT_MEMORY` in wii-hw).
    const COPY: u32 = 0x93FC_0000;
    original(0x8009_79EC, c);
    let from = c.r[3];
    if c.mem.r32(QUEST) != u32::MAX {
        for at in (0..SIZE).step_by(4) {
            c.mem.w32(COPY + at, c.mem.r32(from + at));
        }
        c.mem.w32(COPY + (QUEST - GAME), u32::MAX);
        c.r[3] = COPY;
    }
}

/// Mit einem Faktor über 1 gilt auch die Grenze „150 Punkte je Mission“ nicht; die des Spielfortschritts bleibt.
extern "C" fn hle_add_skill(c: &mut Cpu) {
    /// Die Werte einer Figur in den Spieldaten: 16 Wächter, 4 Spieler.
    const GUARDIANS: (u32, u32, u32) = (GAME + 0x378, 0x104, 16);
    const PLAYERS: (u32, u32, u32) = (GAME + 0x1544, 0x254, 4);
    const VALUES: u32 = 0x92;
    let (who, skill, mem) = (c.r[3], c.r[4], c.mem);
    let nth = |(first, size, count): (u32, u32, u32)| (0..count).find(|n| first + n * size == who);
    let limit = match (nth(GUARDIANS), nth(PLAYERS)) {
        _ if skill > 4 => None,
        (Some(n), _) => Some(LIMITS + 0x24 + 10 * n + 2 * skill),
        (_, Some(n)) => Some(LIMITS + 0xC4 + 10 * n + 2 * skill),
        _ => None,
    };
    let Some(limit) = limit else { return original(0x800e_629c, c) };
    let before = mem.r16(limit);
    let factor = SKILL.load(Relaxed);
    if factor > 1 {
        mem.w16(limit, 2000);
        c.r[5] = c.r[5].wrapping_mul(factor);
    }
    original(0x800e_629c, c);
    // Nie unter dem Erreichten: Sonst nähme das Spiel es beim nächsten Treffer mit Faktor 1 wieder weg.
    if factor > 1 {
        mem.w16(limit, before.max(mem.r16(who + VALUES + 2 * skill)));
    }
}

/// Die Verfolgerkamera (800fede4) dreht hiermit: erst nach dem Steuerkreuz, dann zurück zum Horizont.
extern "C" fn hle_turn_camera(c: &mut Cpu) {
    const BY_THE_PAD: u32 = 0x800F_F344;
    const TO_THE_HORIZON: u32 = 0x800F_F378;
    /// Im Kameraobjekt: die Höhe der Blickrichtung, die Eingabe hoch/runter und ihr geglätteter Wert.
    const LOOKS_UP: u32 = 0x38;
    const TILT_INPUT: u32 = 0x1C0;
    const TILT_SMOOTH: u32 = 0x1C8;
    /// (Neigung zählt nach unten.) So weit geht der Blick nach oben und unten, und so schnell neigt ihn ein voll gedrückter Stick je Bild.
    const LOWEST: f32 = -0.45;
    const HIGHEST: f32 = 1.1;
    const TILT: f32 = 0.035;
    let camera = c.r[3];
    let speed = CAMERA_SPEED.load(Relaxed) as f32 / 100.0;
    let free = FREE_CAMERA.load(Relaxed);
    if c.lr == BY_THE_PAD {
        *PLAYED.lock().unwrap() = Some(Instant::now());
        let [x, y] = wii_input::touch::take_look();
        let turn = c.f[1].0 as f32 * speed - x * speed;
        let mut tilt = c.f[2].0 as f32;
        if free {
            let up = if CAMERA_INVERT.load(Relaxed) { -1.0 } else { 1.0 };
            let now = (-c.mem.rf32(camera + LOOKS_UP)).clamp(-1.0, 1.0).asin();
            let wanted = now + up * (c.mem.rf32(camera + TILT_INPUT) * TILT - y) * speed;
            tilt = wanted.clamp(LOWEST, HIGHEST) - now;
            // Sonst fährt die Kamera dabei vor und zurück.
            c.mem.wf32(camera + TILT_SMOOTH, 0.0);
        }
        (c.f[1], c.f[2]) = (Ps::s32(turn), Ps::s32(tilt));
    } else if c.lr == TO_THE_HORIZON && free {
        return;
    }
    original(0x8010_1fc8, c);
}

/// Ein anderes Bildformat als 16:9: Das Spiel sieht dafür mehr nach oben und unten oder zu den Seiten.
extern "C" fn hle_mtx_perspective(c: &mut Cpu) {
    see_more(c);
    original(0x8023_5910, c);
}

/// Und zeichnet, was dort zu sehen ist.
extern "C" fn hle_set_frustum(c: &mut Cpu) {
    see_more(c);
    original(0x8036_8580, c);
}

fn see_more(c: &mut Cpu) {
    let shown = wii_render::picture_aspect() as f32;
    let (fov, aspect) = (c.f[1].0 as f32, c.f[2].0 as f32);
    // (Nur das Bild selbst: Schatten und Spiegelungen haben quadratische.)
    if (shown - 16.0 / 9.0).abs() > 0.01 && (1.6..2.0).contains(&aspect) {
        if shown < aspect {
            let half = (fov.to_radians() / 2.0).tan() * aspect / shown;
            c.f[1] = Ps::s32(half.atan().to_degrees() * 2.0);
        }
        c.f[2] = Ps::s32(shown);
    }
}
