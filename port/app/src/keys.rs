//! Belegung für Earth Seeker: Das Steuerkreuz dreht im Spiel die Kamera, also tut es auch der rechte Stick.

use wii_settings::{Action as Act, AxisDirection::{Negative, Positive}, Bound, GamepadBind as Pad, InputBind::Key as K, InputSettings, Key, PadAxis, PadButton, PointerSource, Slot};

pub fn settings() -> InputSettings {
    let mut input = InputSettings { pointer_source: PointerSource::Mouse, ..InputSettings::as_in_the_readme() };
    for (action, slot, bind) in [
        (Act::DpadUp, Slot::Alt, Pad::Axis(PadAxis::RightStickY, Positive)),
        (Act::DpadDown, Slot::Alt, Pad::Axis(PadAxis::RightStickY, Negative)),
        (Act::DpadLeft, Slot::Alt, Pad::Axis(PadAxis::RightStickX, Negative)),
        (Act::DpadRight, Slot::Alt, Pad::Axis(PadAxis::RightStickX, Positive)),
        (Act::Minus, Slot::Main, Pad::Button(PadButton::Select)),
        (Act::Z, Slot::Alt, Pad::Button(PadButton::West)),
        (Act::Shake, Slot::Main, Pad::Button(PadButton::RightThumb)),
    ] {
        input.gamepad.set_slot(action, slot, Some(bind));
    }
    for (action, slot, key) in [
        (Act::DpadUp, Slot::Main, Key::ArrowUp),
        (Act::DpadDown, Slot::Main, Key::ArrowDown),
        (Act::DpadLeft, Slot::Main, Key::ArrowLeft),
        (Act::DpadRight, Slot::Main, Key::ArrowRight),
        (Act::Z, Slot::Alt, Key::KeyE),
        (Act::Shake, Slot::Alt, Key::KeyQ),
    ] {
        input.keyboard.set_slot(action, slot, Some(K(key)));
    }
    for action in [Act::StickUp, Act::StickDown, Act::StickLeft, Act::StickRight] {
        input.keyboard.set_slot(action, Slot::Alt, None);
    }
    input.fast_forward_key = Bound(None);
    input
}
