// SPDX-FileCopyrightText: 2025 M5Stack Technology CO LTD
// SPDX-License-Identifier: MIT

pub mod io_matrix;
pub mod keyboard_def;
pub mod keyboard_reader;
pub mod tca8418;

pub use keyboard_def::*;
pub use keyboard_reader::{KeyList, KeyboardReader, MAX_KEYS, Point2D};

use heapless::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyValue {
    pub value_first: u8,
    pub value_second: u8,
    pub value_third: u8,
}

const fn kv(value_first: u8, value_second: u8, value_third: u8) -> KeyValue {
    KeyValue {
        value_first,
        value_second,
        value_third,
    }
}

pub const KEY_VALUE_MAP: [[KeyValue; 14]; 4] = [
    [
        kv(b'`', b'~', KEY_ESCAPE),
        kv(b'1', b'!', KEY_F1),
        kv(b'2', b'@', KEY_F2),
        kv(b'3', b'#', KEY_F3),
        kv(b'4', b'$', KEY_F4),
        kv(b'5', b'%', KEY_F5),
        kv(b'6', b'^', KEY_F6),
        kv(b'7', b'&', KEY_F7),
        kv(b'8', b'*', KEY_F8),
        kv(b'9', b'(', KEY_F9),
        kv(b'0', b')', KEY_F10),
        kv(b'-', b'_', KEY_F11),
        kv(b'=', b'+', KEY_F12),
        kv(KEY_BACKSPACE, KEY_BACKSPACE, KEY_DELETE),
    ],
    [
        kv(KEY_TAB, KEY_TAB, KEY_NONE),
        kv(b'q', b'Q', KEY_NONE),
        kv(b'w', b'W', KEY_NONE),
        kv(b'e', b'E', KEY_NONE),
        kv(b'r', b'R', KEY_NONE),
        kv(b't', b'T', KEY_NONE),
        kv(b'y', b'Y', KEY_NONE),
        kv(b'u', b'U', KEY_NONE),
        kv(b'i', b'I', KEY_NONE),
        kv(b'o', b'O', KEY_NONE),
        kv(b'p', b'P', KEY_NONE),
        kv(b'[', b'{', KEY_NONE),
        kv(b']', b'}', KEY_NONE),
        kv(b'\\', b'|', KEY_NONE),
    ],
    [
        kv(KEY_FN, KEY_FN, KEY_FN),
        kv(KEY_LEFT_SHIFT, KEY_LEFT_SHIFT, KEY_NONE),
        kv(b'a', b'A', KEY_NONE),
        kv(b's', b'S', KEY_NONE),
        kv(b'd', b'D', KEY_NONE),
        kv(b'f', b'F', KEY_NONE),
        kv(b'g', b'G', KEY_NONE),
        kv(b'h', b'H', KEY_NONE),
        kv(b'j', b'J', KEY_NONE),
        kv(b'k', b'K', KEY_NONE),
        kv(b'l', b'L', KEY_NONE),
        kv(b';', b':', KEY_UP),
        kv(b'\'', b'"', KEY_NONE),
        kv(KEY_ENTER, KEY_ENTER, KEY_NONE),
    ],
    [
        kv(KEY_LEFT_CTRL, KEY_LEFT_CTRL, KEY_NONE),
        kv(KEY_OPT, KEY_OPT, KEY_NONE),
        kv(KEY_LEFT_ALT, KEY_LEFT_ALT, KEY_NONE),
        kv(b'z', b'Z', KEY_NONE),
        kv(b'x', b'X', KEY_NONE),
        kv(b'c', b'C', KEY_NONE),
        kv(b'v', b'V', KEY_NONE),
        kv(b'b', b'B', KEY_NONE),
        kv(b'n', b'N', KEY_NONE),
        kv(b'm', b'M', KEY_NONE),
        kv(b',', b'<', KEY_LEFT),
        kv(b'.', b'>', KEY_DOWN),
        kv(b'/', b'?', KEY_RIGHT),
        kv(b' ', b' ', KEY_NONE),
    ],
];

#[derive(Clone, Debug, Default)]
pub struct KeysState {
    pub tab: bool,
    pub fn_: bool,
    pub shift: bool,
    pub ctrl: bool,
    pub opt: bool,
    pub alt: bool,
    pub backspace: bool,
    pub del: bool,
    pub enter: bool,
    pub space: bool,
    pub esc: bool,
    pub f1: bool,
    pub f2: bool,
    pub f3: bool,
    pub f4: bool,
    pub f5: bool,
    pub f6: bool,
    pub f7: bool,
    pub f8: bool,
    pub f9: bool,
    pub f10: bool,
    pub f11: bool,
    pub f12: bool,
    pub up: bool,
    pub left: bool,
    pub down: bool,
    pub right: bool,
    pub modifiers: u8,

    pub word: Vec<u8, MAX_KEYS>,
    pub hid_keys: Vec<u8, MAX_KEYS>,
    pub modifier_keys: Vec<u8, 4>,
}

impl KeysState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub struct Keyboard<R> {
    keyboard_reader: Option<R>,
    keys_state_buffer: KeysState,
    is_caps_locked: bool,
    last_key_size: usize,
}

impl<R> Default for Keyboard<R> {
    fn default() -> Self {
        Self {
            keyboard_reader: None,
            keys_state_buffer: KeysState::default(),
            is_caps_locked: false,
            last_key_size: 0,
        }
    }
}

impl<R: KeyboardReader> Keyboard<R> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin(&mut self, mut reader: R) {
        reader.begin();
        self.keyboard_reader = Some(reader);
    }

    pub fn reader(&mut self) -> Option<&mut R> {
        self.keyboard_reader.as_mut()
    }

    pub fn get_key(&self, key_coor: Point2D) -> u8 {
        if key_coor.x >= 14 || key_coor.y >= 4 {
            return 0;
        }
        let value = self.get_key_value(key_coor);
        if self.keys_state_buffer.ctrl || self.keys_state_buffer.shift || self.is_caps_locked {
            value.value_second
        } else {
            value.value_first
        }
    }

    pub fn update_key_list(&mut self) {
        if let Some(reader) = &mut self.keyboard_reader {
            reader.update();
        }
    }

    pub fn key_list(&self) -> &[Point2D] {
        match &self.keyboard_reader {
            Some(reader) => reader.key_list(),
            None => &[],
        }
    }

    pub fn get_key_value(&self, key_coor: Point2D) -> KeyValue {
        KEY_VALUE_MAP[key_coor.y as usize][key_coor.x as usize]
    }

    pub fn is_pressed(&self) -> u8 {
        self.key_list().len() as u8
    }

    pub fn is_change(&mut self) -> bool {
        let current_size = self.key_list().len();
        if self.last_key_size != current_size {
            self.last_key_size = current_size;
            true
        } else {
            false
        }
    }

    pub fn is_key_pressed(&self, c: u8) -> bool {
        self.key_list().iter().any(|&k| self.get_key(k) == c)
    }

    pub fn update_keys_state(&mut self) {
        let Some(reader) = &self.keyboard_reader else {
            self.keys_state_buffer.reset();
            return;
        };
        let state = &mut self.keys_state_buffer;
        state.reset();
        let keys = reader.key_list();

        for &key_pos in keys {
            let key_code = KEY_VALUE_MAP[key_pos.y as usize][key_pos.x as usize].value_first;
            match key_code {
                KEY_FN => state.fn_ = true,
                KEY_OPT => {
                    state.opt = true;
                    continue;
                }
                KEY_LEFT_CTRL => state.ctrl = true,
                KEY_LEFT_SHIFT => state.shift = true,
                KEY_LEFT_ALT => state.alt = true,
                _ => continue,
            }
            if key_code != KEY_FN {
                state.modifiers |= 1 << (key_code - 0x80);
            }
            let _ = state.modifier_keys.push(key_code);
        }

        if state.fn_ {
            for &key_pos in keys {
                let key_code = KEY_VALUE_MAP[key_pos.y as usize][key_pos.x as usize].value_third;
                match key_code {
                    KEY_NONE => continue,
                    KEY_ESCAPE => state.esc = true,
                    KEY_DELETE => state.del = true,
                    KEY_F1 => state.f1 = true,
                    KEY_F2 => state.f2 = true,
                    KEY_F3 => state.f3 = true,
                    KEY_F4 => state.f4 = true,
                    KEY_F5 => state.f5 = true,
                    KEY_F6 => state.f6 = true,
                    KEY_F7 => state.f7 = true,
                    KEY_F8 => state.f8 = true,
                    KEY_F9 => state.f9 = true,
                    KEY_F10 => state.f10 = true,
                    KEY_F11 => state.f11 = true,
                    KEY_F12 => state.f12 = true,
                    KEY_UP => state.up = true,
                    KEY_LEFT => state.left = true,
                    KEY_DOWN => state.down = true,
                    KEY_RIGHT => state.right = true,
                    _ => {}
                }
                let _ = state.hid_keys.push(key_code);
            }
            return;
        }

        for &key_pos in keys {
            let key_value = KEY_VALUE_MAP[key_pos.y as usize][key_pos.x as usize];
            let key_code = key_value.value_first;
            match key_code {
                KEY_OPT | KEY_LEFT_CTRL | KEY_LEFT_SHIFT | KEY_LEFT_ALT => continue,
                KEY_TAB | KEY_BACKSPACE | KEY_ENTER => {
                    match key_code {
                        KEY_TAB => state.tab = true,
                        KEY_BACKSPACE => state.backspace = true,
                        _ => state.enter = true,
                    }
                    let _ = state.hid_keys.push(key_code);
                    continue;
                }
                b' ' => state.space = true,
                _ => {}
            }

            let hid_key = KB_ASCIIMAP.get(key_code as usize).copied().unwrap_or(0);
            if hid_key != 0 {
                let _ = state.hid_keys.push(hid_key);
            }
            let c = if state.ctrl || state.shift || self.is_caps_locked {
                key_value.value_second
            } else {
                key_value.value_first
            };
            let _ = state.word.push(c);
        }
    }

    pub fn keys_state(&self) -> &KeysState {
        &self.keys_state_buffer
    }

    pub fn capslocked(&self) -> bool {
        self.is_caps_locked
    }

    pub fn set_caps_locked(&mut self, is_locked: bool) {
        self.is_caps_locked = is_locked;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_value_map_matches_the_c_library() {
        let key = |x: usize, y: usize| KEY_VALUE_MAP[y][x];
        assert_eq!(key(0, 0), kv(b'`', b'~', KEY_ESCAPE));
        assert_eq!(key(13, 0).value_third, KEY_DELETE);
        assert_eq!(key(11, 2).value_third, KEY_UP);
        assert_eq!(key(12, 3).value_third, KEY_RIGHT);
        assert_eq!(key(13, 3), kv(b' ', b' ', KEY_NONE));
    }

    struct FakeReader(KeyList);

    impl KeyboardReader for FakeReader {
        fn key_list(&self) -> &[Point2D] {
            &self.0
        }
    }

    fn keyboard(keys: &[(u8, u8)]) -> Keyboard<FakeReader> {
        let mut list = KeyList::new();
        for &(x, y) in keys {
            list.push(Point2D { x, y }).unwrap();
        }
        let mut kb = Keyboard::new();
        kb.begin(FakeReader(list));
        kb.update_keys_state();
        kb
    }

    #[test]
    fn shift_gives_upper_case() {
        let kb = keyboard(&[(2, 2), (1, 2)]);
        let state = kb.keys_state();
        assert!(state.shift);
        assert_eq!(state.word.as_slice(), b"A");
        assert_eq!(state.modifiers, 0b10);
        assert_eq!(state.hid_keys.as_slice(), &[0x04]);
        assert!(kb.is_key_pressed(b'A'));
    }

    #[test]
    fn fn_layer_wins() {
        let kb = keyboard(&[(11, 2), (0, 2)]);
        let state = kb.keys_state();
        assert!(state.fn_ && state.up);
        assert!(state.word.is_empty());
        assert_eq!(state.hid_keys.as_slice(), &[KEY_UP, KEY_FN]);
    }

    #[test]
    fn special_keys_and_caps_lock() {
        let mut kb = keyboard(&[(13, 2), (13, 3)]);
        let state = kb.keys_state();
        assert!(state.enter && state.space);
        assert_eq!(state.word.as_slice(), b" ");
        assert_eq!(kb.is_pressed(), 2);
        assert!(kb.is_change());
        assert!(!kb.is_change());

        kb.set_caps_locked(true);
        assert_eq!(kb.get_key(Point2D { x: 4, y: 1 }), b'R');
    }
}
