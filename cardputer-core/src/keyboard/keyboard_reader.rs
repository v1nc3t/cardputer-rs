// SPDX-FileCopyrightText: 2025 M5Stack Technology CO LTD
// SPDX-License-Identifier: MIT

use heapless::Vec;

pub const MAX_KEYS: usize = 56;

pub type KeyList = Vec<Point2D, MAX_KEYS>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point2D {
    pub x: u8,
    pub y: u8,
}

pub trait KeyboardReader {
    fn begin(&mut self) {}
    fn update(&mut self) {}
    fn key_list(&self) -> &[Point2D];
}
