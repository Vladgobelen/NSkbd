use rdev::Key as RdevKey;
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct ModifierState {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl ModifierState {
    pub fn update(&mut self, key: &RdevKey, is_press: bool) {
        match key {
            RdevKey::ShiftLeft | RdevKey::ShiftRight => self.shift = is_press,
            RdevKey::ControlLeft | RdevKey::ControlRight => self.ctrl = is_press,
            RdevKey::Alt | RdevKey::AltGr => self.alt = is_press,
            RdevKey::MetaLeft | RdevKey::MetaRight => self.meta = is_press,
            _ => {}
        }
    }

    pub fn matches(&self, required_mods: &HashSet<&str>) -> bool {
        (required_mods.contains("shift") == self.shift)
            && (required_mods.contains("ctrl") == self.ctrl)
            && (required_mods.contains("alt") == self.alt)
            && (required_mods.contains("meta") == self.meta)
    }
}