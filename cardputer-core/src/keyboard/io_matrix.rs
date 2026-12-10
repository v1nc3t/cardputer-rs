// SPDX-FileCopyrightText: 2025 M5Stack Technology CO LTD
// SPDX-License-Identifier: MIT

use super::keyboard_reader::{KeyList, Point2D};

pub const OUTPUT_LIST: [i32; 3] = [8, 9, 11];
pub const INPUT_LIST: [i32; 7] = [13, 15, 3, 4, 5, 6, 7];

pub struct Chart {
    pub value: u8,
    pub x_1: u8,
    pub x_2: u8,
}

pub const X_MAP_CHART: [Chart; 7] = [
    Chart {
        value: 1,
        x_1: 0,
        x_2: 1,
    },
    Chart {
        value: 2,
        x_1: 2,
        x_2: 3,
    },
    Chart {
        value: 4,
        x_1: 4,
        x_2: 5,
    },
    Chart {
        value: 8,
        x_1: 6,
        x_2: 7,
    },
    Chart {
        value: 16,
        x_1: 8,
        x_2: 9,
    },
    Chart {
        value: 32,
        x_1: 10,
        x_2: 11,
    },
    Chart {
        value: 64,
        x_1: 12,
        x_2: 13,
    },
];

/// Adds the keys found when output line `output` (0 - 7) is selected and the
/// input lines read `input_value` (bit set = key pressed).
pub fn decode(output: u8, input_value: u8, key_list: &mut KeyList) {
    for (j, chart) in X_MAP_CHART.iter().enumerate() {
        if input_value & (1 << j) != 0 {
            let x = if output > 3 { chart.x_1 } else { chart.x_2 };
            let y = if output > 3 { output - 4 } else { output };
            let _ = key_list.push(Point2D { x, y: 3 - y });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_like_the_c_library() {
        let mut list = KeyList::new();
        decode(0, 0b000_0001, &mut list);
        decode(7, 0b100_0000, &mut list);
        assert_eq!(list[0], Point2D { x: 1, y: 3 });
        assert_eq!(list[1], Point2D { x: 12, y: 0 });
    }
}
