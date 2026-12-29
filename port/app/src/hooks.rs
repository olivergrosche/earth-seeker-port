//! Threads und Ausgaben. Nach lo12-recomp und FaceShip (GPL-3.0).

use crate::code::original;
use wii_hw::report::{self, GuestArgs};
use wii_hw::sched;
use wii_runtime::{Cpu, GuestFn};

pub const HOOKS: [(&str, GuestFn); 4] = [
    ("os_save_context", hle_os_save_context),
    ("os_load_context", hle_os_load_context),
    ("os_init_context", hle_os_init_context),
    ("os_report", hle_os_report),
];

extern "C" fn hle_os_save_context(c: &mut Cpu) {
    let context = c.r[3];
    original(0x8022_9fe0, c);
    sched::context_saved(context);
}

extern "C" fn hle_os_load_context(c: &mut Cpu) {
    sched::load_context(c);
}

extern "C" fn hle_os_init_context(c: &mut Cpu) {
    let context = c.r[3];
    original(0x8022_a1e0, c);
    sched::context_initialized(context);
}

extern "C" fn hle_os_report(c: &mut Cpu) {
    let text = report::format(c.mem, c.r[3], &mut GuestArgs::new(c, 4));
    eprintln!("[spiel] {}", text.trim_end_matches('\n'));
}
