#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::{
    Foundation::{LPARAM, WPARAM},
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, GetKeyState, VIRTUAL_KEY, VK_0, VK_1, VK_2, VK_3, VK_4, VK_5, VK_6,
            VK_7, VK_8, VK_9, VK_A, VK_B, VK_BACK, VK_C, VK_CAPITAL, VK_CONTROL, VK_D, VK_DELETE,
            VK_DOWN, VK_E, VK_END, VK_ESCAPE, VK_F, VK_F1, VK_F10, VK_F11, VK_F12, VK_F2, VK_F3,
            VK_F4, VK_F5, VK_F6, VK_F7, VK_F8, VK_F9, VK_G, VK_H, VK_HOME, VK_I, VK_INSERT, VK_J,
            VK_K, VK_L, VK_LBUTTON, VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_M,
            VK_MBUTTON, VK_MENU, VK_N, VK_NEXT, VK_NUMLOCK, VK_NUMPAD0, VK_NUMPAD1, VK_NUMPAD2,
            VK_NUMPAD3, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_NUMPAD7, VK_NUMPAD8, VK_NUMPAD9,
            VK_O, VK_P, VK_PRIOR, VK_Q, VK_R, VK_RBUTTON, VK_RCONTROL, VK_RETURN, VK_RIGHT,
            VK_RMENU, VK_RSHIFT, VK_RWIN, VK_S, VK_SCROLL, VK_SHIFT, VK_SPACE, VK_T, VK_TAB, VK_U,
            VK_UP, VK_V, VK_W, VK_X, VK_Y, VK_Z,
        },
        WindowsAndMessaging::{
            WM_CHAR, WM_KEYDOWN, WM_KEYUP, WM_KILLFOCUS, WM_SYSKEYDOWN, WM_SYSKEYUP,
        },
    },
};

const VK_TABLE_LEN: usize = 256;

static KEY_DOWN: [AtomicBool; VK_TABLE_LEN] = [const { AtomicBool::new(false) }; VK_TABLE_LEN];
static KEY_PRESSED: [AtomicBool; VK_TABLE_LEN] = [const { AtomicBool::new(false) }; VK_TABLE_LEN];
static KEY_RELEASED: [AtomicBool; VK_TABLE_LEN] = [const { AtomicBool::new(false) }; VK_TABLE_LEN];
static WINDOW_INPUT_ACTIVE: AtomicBool = AtomicBool::new(false);
static W_TYPED_THIS_FRAME: AtomicBool = AtomicBool::new(false);

/// Mapped alphabet, numeric, and Windows virtual keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    // Alphabets
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    // Numerics
    Num0, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9,
    Numpad0, Numpad1, Numpad2, Numpad3, Numpad4,
    Numpad5, Numpad6, Numpad7, Numpad8, Numpad9,
    // Mouse & common virtual keys
    LButton, RButton, MButton,
    Backspace, Tab, Enter, Escape, Space,
    PageUp, PageDown, End, Home, Insert, Delete,
    Left, Up, Right, Down,
    Shift, Control, Alt,
    LShift, RShift, LControl, RControl, LAlt, RAlt, LWin, RWin,
    CapsLock, NumLock, ScrollLock,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
}

impl Key {
    pub fn to_vk(self) -> VIRTUAL_KEY {
        match self {
            Key::A => VK_A, Key::B => VK_B, Key::C => VK_C, Key::D => VK_D,
            Key::E => VK_E, Key::F => VK_F, Key::G => VK_G, Key::H => VK_H,
            Key::I => VK_I, Key::J => VK_J, Key::K => VK_K, Key::L => VK_L,
            Key::M => VK_M, Key::N => VK_N, Key::O => VK_O, Key::P => VK_P,
            Key::Q => VK_Q, Key::R => VK_R, Key::S => VK_S, Key::T => VK_T,
            Key::U => VK_U, Key::V => VK_V, Key::W => VK_W, Key::X => VK_X,
            Key::Y => VK_Y, Key::Z => VK_Z,
            Key::Num0 => VK_0, Key::Num1 => VK_1, Key::Num2 => VK_2, Key::Num3 => VK_3,
            Key::Num4 => VK_4, Key::Num5 => VK_5, Key::Num6 => VK_6, Key::Num7 => VK_7,
            Key::Num8 => VK_8, Key::Num9 => VK_9,
            Key::Numpad0 => VK_NUMPAD0, Key::Numpad1 => VK_NUMPAD1, Key::Numpad2 => VK_NUMPAD2,
            Key::Numpad3 => VK_NUMPAD3, Key::Numpad4 => VK_NUMPAD4, Key::Numpad5 => VK_NUMPAD5,
            Key::Numpad6 => VK_NUMPAD6, Key::Numpad7 => VK_NUMPAD7, Key::Numpad8 => VK_NUMPAD8,
            Key::Numpad9 => VK_NUMPAD9,
            Key::LButton => VK_LBUTTON, Key::RButton => VK_RBUTTON, Key::MButton => VK_MBUTTON,
            Key::Backspace => VK_BACK, Key::Tab => VK_TAB, Key::Enter => VK_RETURN,
            Key::Escape => VK_ESCAPE, Key::Space => VK_SPACE,
            Key::PageUp => VK_PRIOR, Key::PageDown => VK_NEXT, Key::End => VK_END,
            Key::Home => VK_HOME, Key::Insert => VK_INSERT, Key::Delete => VK_DELETE,
            Key::Left => VK_LEFT, Key::Up => VK_UP, Key::Right => VK_RIGHT, Key::Down => VK_DOWN,
            Key::Shift => VK_SHIFT, Key::Control => VK_CONTROL, Key::Alt => VK_MENU,
            Key::LShift => VK_LSHIFT, Key::RShift => VK_RSHIFT,
            Key::LControl => VK_LCONTROL, Key::RControl => VK_RCONTROL,
            Key::LAlt => VK_LMENU, Key::RAlt => VK_RMENU,
            Key::LWin => VK_LWIN, Key::RWin => VK_RWIN,
            Key::CapsLock => VK_CAPITAL, Key::NumLock => VK_NUMLOCK, Key::ScrollLock => VK_SCROLL,
            Key::F1 => VK_F1, Key::F2 => VK_F2, Key::F3 => VK_F3, Key::F4 => VK_F4,
            Key::F5 => VK_F5, Key::F6 => VK_F6, Key::F7 => VK_F7, Key::F8 => VK_F8,
            Key::F9 => VK_F9, Key::F10 => VK_F10, Key::F11 => VK_F11, Key::F12 => VK_F12,
        }
    }

    pub fn from_alphabet(ch: char) -> Option<Self> {
        match ch.to_ascii_uppercase() {
            'A' => Some(Key::A), 'B' => Some(Key::B), 'C' => Some(Key::C), 'D' => Some(Key::D),
            'E' => Some(Key::E), 'F' => Some(Key::F), 'G' => Some(Key::G), 'H' => Some(Key::H),
            'I' => Some(Key::I), 'J' => Some(Key::J), 'K' => Some(Key::K), 'L' => Some(Key::L),
            'M' => Some(Key::M), 'N' => Some(Key::N), 'O' => Some(Key::O), 'P' => Some(Key::P),
            'Q' => Some(Key::Q), 'R' => Some(Key::R), 'S' => Some(Key::S), 'T' => Some(Key::T),
            'U' => Some(Key::U), 'V' => Some(Key::V), 'W' => Some(Key::W), 'X' => Some(Key::X),
            'Y' => Some(Key::Y), 'Z' => Some(Key::Z),
            _ => None,
        }
    }

    pub fn from_numeric(ch: char) -> Option<Self> {
        match ch {
            '0' => Some(Key::Num0), '1' => Some(Key::Num1), '2' => Some(Key::Num2),
            '3' => Some(Key::Num3), '4' => Some(Key::Num4), '5' => Some(Key::Num5),
            '6' => Some(Key::Num6), '7' => Some(Key::Num7), '8' => Some(Key::Num8),
            '9' => Some(Key::Num9),
            _ => None,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        let mut chars = name.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            return Self::from_alphabet(ch).or_else(|| Self::from_numeric(ch));
        }
        match name.to_ascii_lowercase().as_str() {
            "space" => Some(Key::Space),
            "enter" | "return" => Some(Key::Enter),
            "escape" | "esc" => Some(Key::Escape),
            "tab" => Some(Key::Tab),
            "backspace" | "back" => Some(Key::Backspace),
            "delete" | "del" => Some(Key::Delete),
            "insert" | "ins" => Some(Key::Insert),
            "home" => Some(Key::Home),
            "end" => Some(Key::End),
            "pageup" | "prior" => Some(Key::PageUp),
            "pagedown" | "next" => Some(Key::PageDown),
            "left" => Some(Key::Left),
            "up" => Some(Key::Up),
            "right" => Some(Key::Right),
            "down" => Some(Key::Down),
            "shift" => Some(Key::Shift),
            "lshift" => Some(Key::LShift),
            "rshift" => Some(Key::RShift),
            "ctrl" | "control" => Some(Key::Control),
            "lctrl" | "lcontrol" => Some(Key::LControl),
            "rctrl" | "rcontrol" => Some(Key::RControl),
            "alt" => Some(Key::Alt),
            "lalt" => Some(Key::LAlt),
            "ralt" => Some(Key::RAlt),
            "lwin" => Some(Key::LWin),
            "rwin" => Some(Key::RWin),
            "capslock" => Some(Key::CapsLock),
            "numlock" => Some(Key::NumLock),
            "scrolllock" => Some(Key::ScrollLock),
            "lbutton" => Some(Key::LButton),
            "rbutton" => Some(Key::RButton),
            "mbutton" => Some(Key::MButton),
            "numpad0" => Some(Key::Numpad0), "numpad1" => Some(Key::Numpad1),
            "numpad2" => Some(Key::Numpad2), "numpad3" => Some(Key::Numpad3),
            "numpad4" => Some(Key::Numpad4), "numpad5" => Some(Key::Numpad5),
            "numpad6" => Some(Key::Numpad6), "numpad7" => Some(Key::Numpad7),
            "numpad8" => Some(Key::Numpad8), "numpad9" => Some(Key::Numpad9),
            "f1" => Some(Key::F1), "f2" => Some(Key::F2), "f3" => Some(Key::F3),
            "f4" => Some(Key::F4), "f5" => Some(Key::F5), "f6" => Some(Key::F6),
            "f7" => Some(Key::F7), "f8" => Some(Key::F8), "f9" => Some(Key::F9),
            "f10" => Some(Key::F10), "f11" => Some(Key::F11), "f12" => Some(Key::F12),
            _ => None,
        }
    }
}

/// Clears per-frame edge states (`pressed`, `released`, and `W` char flag).
pub fn begin_frame() {
    for flag in &KEY_PRESSED {
        flag.store(false, Ordering::Relaxed);
    }
    for flag in &KEY_RELEASED {
        flag.store(false, Ordering::Relaxed);
    }
    W_TYPED_THIS_FRAME.store(false, Ordering::Relaxed);
}

/// Resets all tracked key states.
pub fn reset_state() {
    for flag in &KEY_DOWN {
        flag.store(false, Ordering::Relaxed);
    }
    begin_frame();
    WINDOW_INPUT_ACTIVE.store(false, Ordering::Relaxed);
}

/// Processes a Windows keyboard or focus message from `window_proc`.
pub fn process_window_message(message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
    match message {
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            WINDOW_INPUT_ACTIVE.store(true, Ordering::Relaxed);
            let vk = wparam.0 & 0xFF;
            let was_down = (lparam.0 & (1 << 30)) != 0;
            KEY_DOWN[vk].store(true, Ordering::Relaxed);
            if !was_down {
                KEY_PRESSED[vk].store(true, Ordering::Relaxed);
            }
            true
        }
        WM_KEYUP | WM_SYSKEYUP => {
            WINDOW_INPUT_ACTIVE.store(true, Ordering::Relaxed);
            let vk = wparam.0 & 0xFF;
            KEY_DOWN[vk].store(false, Ordering::Relaxed);
            KEY_RELEASED[vk].store(true, Ordering::Relaxed);
            true
        }
        WM_CHAR => {
            WINDOW_INPUT_ACTIVE.store(true, Ordering::Relaxed);
            if let Some(ch) = char::from_u32(wparam.0 as u32) {
                if ch.eq_ignore_ascii_case(&'w') {
                    W_TYPED_THIS_FRAME.store(true, Ordering::Relaxed);
                }
            }
            true
        }
        WM_KILLFOCUS => {
            for flag in &KEY_DOWN {
                flag.store(false, Ordering::Relaxed);
            }
            true
        }
        _ => false,
    }
}

pub fn is_vk_down(vk: VIRTUAL_KEY) -> bool {
    let idx = vk.0 as usize;
    if idx < VK_TABLE_LEN && WINDOW_INPUT_ACTIVE.load(Ordering::Relaxed) {
        return KEY_DOWN[idx].load(Ordering::Relaxed);
    }
    unsafe { (GetKeyState(vk.0 as i32) as u16 & 0x8000) != 0 || GetAsyncKeyState(vk.0 as i32) < 0 }
}

pub fn is_key_down(key: &str) -> bool {
    Key::from_name(key).is_some_and(|k| is_vk_down(k.to_vk()))
}

pub fn is_key_pressed(key: &str) -> bool {
    Key::from_name(key).is_some_and(|k| KEY_PRESSED[k.to_vk().0 as usize].load(Ordering::Relaxed))
}

pub fn is_key_released(key: &str) -> bool {
    Key::from_name(key).is_some_and(|k| KEY_RELEASED[k.to_vk().0 as usize].load(Ordering::Relaxed))
}

pub fn is_alpha_down(letter: char) -> bool {
    Key::from_alphabet(letter).is_some_and(|k| is_vk_down(k.to_vk()))
}

pub fn is_numeric_down(digit: char) -> bool {
    Key::from_numeric(digit).is_some_and(|k| is_vk_down(k.to_vk()))
}

pub fn is_w_down() -> bool {
    is_key_down("w")
}

pub fn was_w_typed() -> bool {
    W_TYPED_THIS_FRAME.load(Ordering::Relaxed)
}

/// Central input room: checks alphabets, numerics, and virtual keys and returns active keys.
pub fn input_room() -> Vec<Key> {
    let mut active = Vec::new();

    // Alphabets (case-insensitive; 'w' or 'W' both match W)
    if is_alpha_down('w') || is_alpha_down('W') || was_w_typed() {
        active.push(Key::W);
    }
    for ch in 'a'..='z' {
        if ch != 'w' && is_alpha_down(ch) {
            if let Some(key) = Key::from_alphabet(ch) {
                active.push(key);
            }
        }
    }

    // Numerics
    for ch in '0'..='9' {
        if is_numeric_down(ch) {
            if let Some(key) = Key::from_numeric(ch) {
                active.push(key);
            }
        }
    }

    // Virtual keys
    const VIRTUAL_KEYS: &[Key] = &[
        Key::Numpad0, Key::Numpad1, Key::Numpad2, Key::Numpad3, Key::Numpad4,
        Key::Numpad5, Key::Numpad6, Key::Numpad7, Key::Numpad8, Key::Numpad9,
        Key::LButton, Key::RButton, Key::MButton,
        Key::Backspace, Key::Tab, Key::Enter, Key::Escape, Key::Space,
        Key::PageUp, Key::PageDown, Key::End, Key::Home, Key::Insert, Key::Delete,
        Key::Left, Key::Up, Key::Right, Key::Down,
        Key::Shift, Key::Control, Key::Alt,
        Key::LShift, Key::RShift, Key::LControl, Key::RControl, Key::LAlt, Key::RAlt,
        Key::LWin, Key::RWin,
        Key::CapsLock, Key::NumLock, Key::ScrollLock,
        Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6,
        Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12,
    ];
    for &key in VIRTUAL_KEYS {
        if is_vk_down(key.to_vk()) {
            active.push(key);
        }
    }

    active
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn maps_alphabets_and_numerics() {
        assert_eq!(Key::from_alphabet('w'), Some(Key::W));
        assert_eq!(Key::from_alphabet('W'), Some(Key::W));
        assert_eq!(Key::from_name("w"), Some(Key::W));
        assert_eq!(Key::from_name("W"), Some(Key::W));
        assert_eq!(Key::from_name("space"), Some(Key::Space));
        assert_eq!(Key::from_alphabet('1'), None);
        assert_eq!(Key::from_numeric('5'), Some(Key::Num5));
        assert_eq!(Key::from_numeric('a'), None);
    }

    #[test]
    fn input_room_handles_w_and_virtual_keys() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();

        process_window_message(WM_CHAR, WPARAM('w' as usize), LPARAM(0));
        assert_eq!(input_room(), vec![Key::W]);

        begin_frame();
        process_window_message(WM_CHAR, WPARAM('W' as usize), LPARAM(0));
        assert_eq!(input_room(), vec![Key::W]);

        begin_frame();
        process_window_message(WM_KEYDOWN, WPARAM(VK_W.0 as usize), LPARAM(0));
        assert!(is_key_down("w"));
        assert!(is_key_down("W"));

        process_window_message(WM_KEYDOWN, WPARAM(VK_A.0 as usize), LPARAM(0));
        process_window_message(WM_KEYDOWN, WPARAM(VK_7.0 as usize), LPARAM(0));
        process_window_message(WM_KEYDOWN, WPARAM(VK_SPACE.0 as usize), LPARAM(0));
        assert!(is_key_down("space"));
        assert_eq!(input_room(), vec![Key::W, Key::A, Key::Num7, Key::Space]);

        reset_state();
    }
}
