// SPDX-FileCopyrightText: M5Stack
// SPDX-License-Identifier: MIT

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonState {
    #[default]
    StateNochange,
    StateClicked,
    StateHold,
    StateDecideClickCount,
}

#[derive(Clone, Debug)]
pub struct Button {
    last_msec: u32,
    last_change: u32,
    last_raw_change: u32,
    last_clicked: u32,
    msec_debounce: u16,
    msec_hold: u16,
    last_hold_period: u16,
    current_state: ButtonState,
    raw_press: bool,
    press: u8,
    old_press: u8,
    click_count: u8,
}

impl Default for Button {
    fn default() -> Self {
        Self {
            last_msec: 0,
            last_change: 0,
            last_raw_change: 0,
            last_clicked: 0,
            msec_debounce: 10,
            msec_hold: 500,
            last_hold_period: 0,
            current_state: ButtonState::StateNochange,
            raw_press: false,
            press: 0,
            old_press: 0,
            click_count: 0,
        }
    }
}

impl Button {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn was_clicked(&self) -> bool {
        self.current_state == ButtonState::StateClicked
    }

    pub fn was_hold(&self) -> bool {
        self.current_state == ButtonState::StateHold
    }

    pub fn was_single_clicked(&self) -> bool {
        self.current_state == ButtonState::StateDecideClickCount && self.click_count == 1
    }

    pub fn was_double_clicked(&self) -> bool {
        self.current_state == ButtonState::StateDecideClickCount && self.click_count == 2
    }

    pub fn was_decide_click_count(&self) -> bool {
        self.current_state == ButtonState::StateDecideClickCount
    }

    pub fn get_click_count(&self) -> u8 {
        self.click_count
    }

    pub fn is_holding(&self) -> bool {
        self.press == 2
    }

    pub fn was_change_pressed(&self) -> bool {
        (self.press != 0) != (self.old_press != 0)
    }

    pub fn is_pressed(&self) -> bool {
        self.press != 0
    }

    pub fn is_released(&self) -> bool {
        self.press == 0
    }

    pub fn was_pressed(&self) -> bool {
        self.old_press == 0 && self.press != 0
    }

    pub fn was_released(&self) -> bool {
        self.old_press != 0 && self.press == 0
    }

    pub fn was_released_after_hold(&self) -> bool {
        self.press == 0 && self.old_press == 2
    }

    pub fn was_release_for(&self, ms: u32) -> bool {
        self.old_press != 0 && self.press == 0 && self.last_hold_period as u32 >= ms
    }

    pub fn pressed_for(&self, ms: u32) -> bool {
        self.press != 0 && self.last_msec.wrapping_sub(self.last_change) >= ms
    }

    pub fn released_for(&self, ms: u32) -> bool {
        self.press == 0 && self.last_msec.wrapping_sub(self.last_change) >= ms
    }

    pub fn set_debounce_thresh(&mut self, msec: u32) {
        self.msec_debounce = msec as u16;
    }

    pub fn set_hold_thresh(&mut self, msec: u32) {
        self.msec_hold = msec as u16;
    }

    pub fn get_state(&self) -> ButtonState {
        self.current_state
    }

    pub fn last_change(&self) -> u32 {
        self.last_change
    }

    pub fn get_debounce_thresh(&self) -> u32 {
        self.msec_debounce as u32
    }

    pub fn get_hold_thresh(&self) -> u32 {
        self.msec_hold as u32
    }

    pub fn get_update_msec(&self) -> u32 {
        self.last_msec
    }

    pub fn set_state(&mut self, msec: u32, mut state: ButtonState) {
        if self.current_state == ButtonState::StateDecideClickCount {
            self.click_count = 0;
        }
        self.last_msec = msec;
        let flg_timeout = msec.wrapping_sub(self.last_clicked) > self.msec_hold as u32;
        match state {
            ButtonState::StateNochange => {
                if flg_timeout && self.press == 0 && self.click_count != 0 {
                    if self.old_press == 0 && self.current_state == ButtonState::StateNochange {
                        state = ButtonState::StateDecideClickCount;
                    } else {
                        self.click_count = 0;
                    }
                }
            }
            ButtonState::StateClicked => {
                self.click_count = self.click_count.wrapping_add(1);
                self.last_clicked = msec;
            }
            _ => {}
        }
        self.current_state = state;
    }

    pub fn set_raw_state(&mut self, msec: u32, press: bool) {
        let mut state = ButtonState::StateNochange;
        let disable_db = msec.wrapping_sub(self.last_msec) > self.msec_debounce as u32;
        let old_press = self.press;
        self.old_press = old_press;
        if self.raw_press != press {
            self.raw_press = press;
            self.last_raw_change = msec;
        }
        if disable_db || msec.wrapping_sub(self.last_raw_change) >= self.msec_debounce as u32 {
            if press != (old_press != 0) {
                self.last_change = msec;
            }
            if press {
                let hold_period = msec.wrapping_sub(self.last_change);
                self.last_hold_period = hold_period as u16;
                if old_press == 0 {
                    self.press = 1;
                } else if old_press == 1 && hold_period >= self.msec_hold as u32 {
                    self.press = 2;
                    state = ButtonState::StateHold;
                }
            } else {
                self.press = 0;
                if old_press == 1 {
                    state = ButtonState::StateClicked;
                }
            }
        }
        self.set_state(msec, state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(btn: &mut Button, from: u32, to: u32, press: bool) {
        for t in (from..to).step_by(10) {
            btn.set_raw_state(t, press);
        }
    }

    #[test]
    fn click_then_single_click() {
        let mut btn = Button::new();
        btn.set_raw_state(0, true);
        btn.set_raw_state(10, true);
        assert!(btn.was_pressed());
        run(&mut btn, 20, 100, true);
        btn.set_raw_state(100, false);
        btn.set_raw_state(110, false);
        assert!(btn.was_released());
        assert!(btn.was_clicked());
        let mut single = false;
        for t in (120..1000).step_by(10) {
            btn.set_raw_state(t, false);
            single |= btn.was_single_clicked();
        }
        assert!(single);
    }

    #[test]
    fn hold() {
        let mut btn = Button::new();
        let mut held = false;
        for t in (0..700).step_by(10) {
            btn.set_raw_state(t, true);
            held |= btn.was_hold();
        }
        assert!(held && btn.is_holding() && btn.pressed_for(600));
        btn.set_raw_state(700, false);
        btn.set_raw_state(710, false);
        assert!(btn.was_released_after_hold());
    }
}
