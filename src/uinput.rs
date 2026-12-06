use anyhow::{Context, Result};
use evdev::{uinput::VirtualDevice, AttributeSet, Key};

pub fn create_virtual_keyboard() -> Result<VirtualDevice> {
    let mut keys = AttributeSet::new();
    let all_keys = [
        Key::KEY_A, Key::KEY_B, Key::KEY_C, Key::KEY_D, Key::KEY_E,
        Key::KEY_F, Key::KEY_G, Key::KEY_H, Key::KEY_I, Key::KEY_J,
        Key::KEY_K, Key::KEY_L, Key::KEY_M, Key::KEY_N, Key::KEY_O,
        Key::KEY_P, Key::KEY_Q, Key::KEY_R, Key::KEY_S, Key::KEY_T,
        Key::KEY_U, Key::KEY_V, Key::KEY_W, Key::KEY_X, Key::KEY_Y,
        Key::KEY_Z,
        Key::KEY_0, Key::KEY_1, Key::KEY_2, Key::KEY_3, Key::KEY_4,
        Key::KEY_5, Key::KEY_6, Key::KEY_7, Key::KEY_8, Key::KEY_9,
        Key::KEY_SPACE, Key::KEY_ENTER, Key::KEY_BACKSPACE,
        Key::KEY_LEFTSHIFT, Key::KEY_RIGHTSHIFT,
        Key::KEY_LEFTCTRL, Key::KEY_RIGHTCTRL,
        Key::KEY_LEFTALT, Key::KEY_RIGHTALT,
        Key::KEY_MINUS, Key::KEY_EQUAL,
        Key::KEY_LEFTBRACE, Key::KEY_RIGHTBRACE,
        Key::KEY_SEMICOLON, Key::KEY_APOSTROPHE,
        Key::KEY_COMMA, Key::KEY_DOT, Key::KEY_SLASH,
        Key::KEY_BACKSLASH, Key::KEY_GRAVE,
        Key::KEY_TAB, Key::KEY_ESC,
        Key::KEY_LEFT, Key::KEY_RIGHT, Key::KEY_UP, Key::KEY_DOWN,
        Key::KEY_HOME, Key::KEY_END, Key::KEY_PAGEUP, Key::KEY_PAGEDOWN,
        Key::KEY_DELETE, Key::KEY_INSERT,
    ];
    for k in all_keys {
        keys.insert(k);
    }
    VirtualDeviceBuilder::new()
        .context("Failed to create VirtualDeviceBuilder")?
        .name("nskbd-virtual-keyboard")
        .with_keys(&keys)
        .context("Failed to set keys")?
        .build()
        .context("Failed to create virtual device")
}

use evdev::uinput::VirtualDeviceBuilder;