//! Eine Fernbedienung mit Nunchuk auf Kanal 0, gespielt mit Tastatur, Maus oder Pad (`wii-input`).
//! Nach lo12-recomp und FaceShip (GPL-3.0).

use crate::code::original;
use crate::speaker;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use wii_input::kpad::{self, Repeat, STATUS_SIZE, Synth};
use wii_runtime::{Cpu, GuestFn};

pub const HOOKS: [(&str, GuestFn); 5] = [
    ("wpad_probe", hle_wpad_probe),
    ("kpad_read", hle_kpad_read),
    ("kpad_set_connect_callback", hle_kpad_set_connect_callback),
    ("wpad_get_info_async", hle_wpad_get_info_async),
    ("wpad_control_motor", hle_wpad_control_motor),
];

pub const ERR_NONE: u32 = 0;
const ERR_NO_CONTROLLER: u32 = -2i32 as u32;
/// So lange nach der Anmeldung meldet sich die Fernbedienung, wie über Bluetooth.
const CONNECTS_AFTER: Duration = Duration::from_millis(200);

struct Reader {
    synth: Synth,
    repeat: Repeat,
    last_read: Option<Instant>,
}
static READER: Mutex<Option<Reader>> = Mutex::new(None);
/// Der Rückruf des Spiels für Kanal 0, solange er noch nichts von der Fernbedienung weiß.
static WAITING: Mutex<Option<(u32, Instant)>> = Mutex::new(None);

pub fn connected(chan: u32) -> bool {
    chan == 0
}

/// Ruft `callback(kanal, ergebnis)` im Spiel auf und lässt die Register, wie sie waren.
pub fn call_guest(c: &mut Cpu, callback: u32, chan: u32, result: u32) {
    let saved = c.save_registers();
    (c.r[3], c.r[4], c.lr) = (chan, result, 0);
    c.call_indirect(callback);
    c.restore_registers(&saved);
}

extern "C" fn hle_wpad_probe(c: &mut Cpu) {
    let (chan, device) = (c.r[3], c.r[4]);
    let (kind, result) = if connected(chan) { (kpad::DEV_NUNCHUK, ERR_NONE) } else { (kpad::DEV_NONE, ERR_NO_CONTROLLER) };
    if device != 0 {
        c.mem.w32(device, kind as u32);
    }
    c.r[3] = result;
}

/// `KPADSetConnectCallback(kanal, rückruf)`.
extern "C" fn hle_kpad_set_connect_callback(c: &mut Cpu) {
    let (chan, callback) = (c.r[3], c.r[4]);
    if chan == 0 {
        *WAITING.lock().unwrap() = (callback != 0).then(|| (callback, Instant::now()));
    }
    original(0x802c_40e0, c);
}

/// `KPADRead(kanal, datensätze, platz)`: wie viele, der neueste zuerst.
extern "C" fn hle_kpad_read(c: &mut Cpu) {
    let (chan, records, length) = (c.r[3], c.r[4], c.r[5]);
    let mem = c.mem;
    if !connected(chan) {
        if length > 0 {
            mem.w8(records + 0x5C, kpad::DEV_NONE);
            mem.w8(records + 0x5D, ERR_NO_CONTROLLER as u8);
            mem.w8(records + 0x5F, 0);
        }
        c.r[3] = 0;
        return;
    }
    let due = WAITING.lock().unwrap().take_if(|(_, since)| since.elapsed() >= CONNECTS_AFTER);
    if let Some((callback, _)) = due {
        eprintln!("[fernbedienung] verbunden, mit Nunchuk");
        call_guest(c, callback, chan, ERR_NONE);
    }
    crate::qol::every_picture(c);
    crate::steer::calls(c);
    let samples = {
        let mut reader = READER.lock().unwrap();
        let reader = reader.get_or_insert_with(|| Reader { synth: Synth::new(), repeat: Repeat::default(), last_read: None });
        let now = Instant::now();
        let elapsed = reader.last_read.map_or(0.0, |t| (now - t).as_secs_f64());
        reader.last_read = Some(now);
        // Solange „Jetzt speichern“ läuft, ruht die Fernbedienung: Das Spiel soll nicht selbst zu speichern anfangen.
        let remote = if matches!(crate::qol::saving(), crate::qol::Saving::Running(_)) { wii_input::Remote::default() } else { wii_input::sample() };
        reader.synth.read(&remote, elapsed, length as usize, &mut reader.repeat)
    };
    for (i, record) in samples.iter().enumerate() {
        mem.write_bytes(records + (i * STATUS_SIZE) as u32, &record.to_bytes());
    }
    speaker::finish(c, chan);
    c.r[3] = samples.len() as u32;
}

/// `WPADGetInfoAsync(kanal, info, rückruf)`: Batterie und was eingeschaltet ist.
extern "C" fn hle_wpad_get_info_async(c: &mut Cpu) {
    let (chan, info, callback) = (c.r[3], c.r[4], c.r[5]);
    if !connected(chan) {
        original(0x8027_dc10, c);
        return;
    }
    if info != 0 {
        for (offset, value) in [(0x00, 1), (0x04, speaker::enabled(chan) as u32), (0x08, 1), (0x0C, 0), (0x10, 0)] {
            c.mem.w32(info + offset, value);
        }
        c.mem.write_bytes(info + 0x14, &[4, 0x1, 0, 0]);
    }
    if callback != 0 {
        call_guest(c, callback, chan, ERR_NONE);
    }
    c.r[3] = ERR_NONE;
}

extern "C" fn hle_wpad_control_motor(c: &mut Cpu) {
    match c.r[3] {
        0 => wii_input::rumble(c.r[4] == 1),
        _ => original(0x8027_de30, c),
    }
}
