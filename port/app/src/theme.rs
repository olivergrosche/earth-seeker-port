//! Was das Startfenster dieses Ports ausmacht. Bild und Schriften liegen in `app/start`.

pub const NAME: &str = "Earth Seeker";
pub const TITLE: &[&str] = &["Earth", "Seeker"];
pub const TITLE_TOP: f32 = 48.0;
pub const TITLE_STEP: f32 = 78.0;
pub const TITLE_SIZE: f32 = 92.0;
/// Die Überschrift der Einstellungen und der Steuerung.
pub const HEAD_SIZE: f32 = 54.0;
pub const TITLE_FACE: &str = "Start Titel";
pub const TITLE_FONT: &[u8] = include_bytes!("../start/titel.ttf");
pub const PICTURE: &[u8] = include_bytes!("../start/hintergrund.jpg");
pub const ACCENT: u32 = 0xffc2_5a28;
/// Liegt unter den Einstellungen und der Steuerung über dem Bild.
pub const DARK: u32 = 0xd806_2a3a;
/// So viel Platz braucht die Einrichtung.
pub const GIGABYTES: u32 = 5;

/// Wozu, Tastatur und Maus, Gamepad: je deutsch und englisch.
pub const CONTROLS: &[[&str; 6]] = &[
    ["Gehen", "Walk", "W, A, S, D", "W, A, S, D", "linker Stick", "left stick"],
    ["Kamera", "Camera", "Pfeiltasten", "arrow keys", "rechter Stick, Steuerkreuz", "right stick, D-pad"],
    ["Wählen (A)", "Choose (A)", "Leertaste, Enter", "Space, Enter", "A, RB", "A, RB"],
    ["Zurück, Szene überspringen (B)", "Back, skip a scene (B)", "linke Maustaste, Rücktaste", "left button, Backspace", "B, RT", "B, RT"],
    ["Reden (Z)", "Talk (Z)", "linke Umschalttaste, E", "left Shift, E", "X, LT", "X, LT"],
    ["C-Knopf", "C button", "C, mittlere Maustaste", "C, middle button", "LB", "LB"],
    ["Menürad (−), Plus (+)", "Menu wheel (−), plus (+)", "Tab, Escape", "Tab, Escape", "Ansicht, Menü", "View, Menu"],
    ["1 und 2", "1 and 2", "1, 2", "1, 2", "", ""],
    ["Schütteln", "Shake", "rechte Maustaste, Q", "right button, Q", "Y, rechten Stick drücken", "Y, right stick pressed"],
    ["Menü des Ports", "The port's menu", "F2", "F2", "beide Sticks 1 s drücken", "both sticks held for 1 s"],
];
