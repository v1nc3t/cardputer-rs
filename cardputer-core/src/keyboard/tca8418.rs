// SPDX-FileCopyrightText: 2025 M5Stack Technology CO LTD
// SPDX-License-Identifier: MIT

use super::keyboard_reader::{KeyList, Point2D};

pub const DEFAULT_TCA8418_INT_PIN: i32 = 11;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyEventRaw {
    pub state: bool,
    pub row: u8,
    pub col: u8,
}

/// Returns `None` for the empty event (0), which the C++ library does not check.
pub fn get_key_event_raw(event_raw: u8) -> Option<KeyEventRaw> {
    let key = (event_raw & 0x7F).checked_sub(1)?;
    Some(KeyEventRaw {
        state: event_raw & 0x80 != 0,
        row: key / 10,
        col: key % 10,
    })
}

pub fn remap(key: &mut KeyEventRaw) {
    let mut col = key.row * 2;
    if key.col > 3 {
        col += 1;
    }
    let row = (key.col + 4) % 4;
    key.row = row;
    key.col = col;
}

pub fn update_key_list(event_raw: &KeyEventRaw, key_list: &mut KeyList) {
    let point = Point2D {
        x: event_raw.col,
        y: event_raw.row,
    };
    if point.x >= 14 || point.y >= 4 {
        return;
    }
    let pos = key_list.iter().position(|p| *p == point);
    match (event_raw.state, pos) {
        (true, None) => {
            let _ = key_list.push(point);
        }
        (false, Some(i)) => {
            key_list.remove(i);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_and_release() {
        let mut list = KeyList::new();
        // TCA8418 key 23 is row 2, col 2 -> Cardputer x 4, y 2
        let mut ev = get_key_event_raw(0x80 | 23).unwrap();
        remap(&mut ev);
        update_key_list(&ev, &mut list);
        assert_eq!(list.as_slice(), &[Point2D { x: 4, y: 2 }]);

        let mut ev = get_key_event_raw(23).unwrap();
        remap(&mut ev);
        update_key_list(&ev, &mut list);
        assert!(list.is_empty());
        assert_eq!(get_key_event_raw(0x80), None);
    }
}
