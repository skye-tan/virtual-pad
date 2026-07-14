use evdev::KeyCode;

// Mouse buttons.
pub const MOUSE_BUTTONS: &[(&str, KeyCode); 5] = &[
    ("BTN_LEFT", KeyCode::BTN_LEFT),
    ("BTN_RIGHT", KeyCode::BTN_RIGHT),
    ("BTN_MIDDLE", KeyCode::BTN_MIDDLE),
    ("BTN_SIDE", KeyCode::BTN_SIDE),
    ("BTN_EXTRA", KeyCode::BTN_EXTRA),
];

/// Alphabet keys.
pub const ALPHABET_KEYS: &[(&str, KeyCode); 26] = &[
    ("KEY_A", KeyCode::KEY_A),
    ("KEY_B", KeyCode::KEY_B),
    ("KEY_C", KeyCode::KEY_C),
    ("KEY_D", KeyCode::KEY_D),
    ("KEY_E", KeyCode::KEY_E),
    ("KEY_F", KeyCode::KEY_F),
    ("KEY_G", KeyCode::KEY_G),
    ("KEY_H", KeyCode::KEY_H),
    ("KEY_I", KeyCode::KEY_I),
    ("KEY_J", KeyCode::KEY_J),
    ("KEY_K", KeyCode::KEY_K),
    ("KEY_L", KeyCode::KEY_L),
    ("KEY_M", KeyCode::KEY_M),
    ("KEY_N", KeyCode::KEY_N),
    ("KEY_O", KeyCode::KEY_O),
    ("KEY_P", KeyCode::KEY_P),
    ("KEY_Q", KeyCode::KEY_Q),
    ("KEY_R", KeyCode::KEY_R),
    ("KEY_S", KeyCode::KEY_S),
    ("KEY_T", KeyCode::KEY_T),
    ("KEY_U", KeyCode::KEY_U),
    ("KEY_V", KeyCode::KEY_V),
    ("KEY_W", KeyCode::KEY_W),
    ("KEY_X", KeyCode::KEY_X),
    ("KEY_Y", KeyCode::KEY_Y),
    ("KEY_Z", KeyCode::KEY_Z),
];

// Number keys.
pub const NUMBER_KEYS: &[(&str, KeyCode); 10] = &[
    ("KEY_0", KeyCode::KEY_0),
    ("KEY_1", KeyCode::KEY_1),
    ("KEY_2", KeyCode::KEY_2),
    ("KEY_3", KeyCode::KEY_3),
    ("KEY_4", KeyCode::KEY_4),
    ("KEY_5", KeyCode::KEY_5),
    ("KEY_6", KeyCode::KEY_6),
    ("KEY_7", KeyCode::KEY_7),
    ("KEY_8", KeyCode::KEY_8),
    ("KEY_9", KeyCode::KEY_9),
];

// Number keys.
pub const FUNCTION_KEYS: &[(&str, KeyCode); 12] = &[
    ("KEY_F1", KeyCode::KEY_F1),
    ("KEY_F2", KeyCode::KEY_F2),
    ("KEY_F3", KeyCode::KEY_F3),
    ("KEY_F4", KeyCode::KEY_F4),
    ("KEY_F5", KeyCode::KEY_F5),
    ("KEY_F6", KeyCode::KEY_F6),
    ("KEY_F7", KeyCode::KEY_F7),
    ("KEY_F8", KeyCode::KEY_F8),
    ("KEY_F9", KeyCode::KEY_F9),
    ("KEY_F10", KeyCode::KEY_F10),
    ("KEY_F11", KeyCode::KEY_F11),
    ("KEY_F12", KeyCode::KEY_F12),
];

// Special keys.
pub const SPECIAL_KEYS: &[(&str, KeyCode); 15] = &[
    ("KEY_SPACE", KeyCode::KEY_SPACE),
    ("KEY_ENTER", KeyCode::KEY_ENTER),
    ("KEY_ESC", KeyCode::KEY_ESC),
    ("KEY_TAB", KeyCode::KEY_TAB),
    ("KEY_BACKSPACE", KeyCode::KEY_BACKSPACE),
    ("KEY_LEFTSHIFT", KeyCode::KEY_LEFTSHIFT),
    ("KEY_RIGHTSHIFT", KeyCode::KEY_RIGHTSHIFT),
    ("KEY_LEFTCTRL", KeyCode::KEY_LEFTCTRL),
    ("KEY_RIGHTCTRL", KeyCode::KEY_RIGHTCTRL),
    ("KEY_LEFTALT", KeyCode::KEY_LEFTALT),
    ("KEY_RIGHTALT", KeyCode::KEY_RIGHTALT),
    ("KEY_UP", KeyCode::KEY_UP),
    ("KEY_DOWN", KeyCode::KEY_DOWN),
    ("KEY_LEFT", KeyCode::KEY_LEFT),
    ("KEY_RIGHT", KeyCode::KEY_RIGHT),
];

// Gamepad buttons.
pub const GAMEPAD_BUTTONS: &[(&str, KeyCode); 11] = &[
    ("BTN_0", KeyCode::BTN_SOUTH),
    ("BTN_1", KeyCode::BTN_EAST),
    ("BTN_2", KeyCode::BTN_NORTH),
    ("BTN_3", KeyCode::BTN_WEST),
    ("BTN_4", KeyCode::BTN_TL),
    ("BTN_5", KeyCode::BTN_TR),
    ("BTN_6", KeyCode::BTN_TL2),
    ("BTN_7", KeyCode::BTN_TR2),
    ("BTN_8", KeyCode::BTN_THUMBL),
    ("BTN_9", KeyCode::BTN_THUMBR),
    ("BTN_10", KeyCode::BTN_MODE),
];
