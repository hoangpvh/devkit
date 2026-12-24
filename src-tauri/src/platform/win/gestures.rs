use std::time::Duration;

use crate::platform::{HeldModifiers, Point};

const KEY_A: u16 = 0x41;
const PAGE_UP: u16 = 0x21;
const DOWN_ARROW: u16 = 0x28;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub windows: bool,
}

impl From<Modifiers> for HeldModifiers {
    fn from(held: Modifiers) -> Self {
        if held == Modifiers::default() {
            Self::None
        } else if held == (Modifiers { shift: true, ..Modifiers::default() }) {
            Self::OnlyShift
        } else {
            Self::Other
        }
    }
}

pub fn selects_text(key: u16, held: Modifiers) -> bool {
    // Page Up, Page Down, End, Home and the four arrows are consecutive key codes.
    let moves_cursor = (PAGE_UP..=DOWN_ARROW).contains(&key);
    let selects_all = key == KEY_A && held == Modifiers { control: true, ..Modifiers::default() };
    selects_all || (moves_cursor && held.shift)
}

#[derive(Clone, Copy, Debug)]
pub struct ClickLimits {
    pub interval: Duration,
    pub distance: f64,
}

// Low-level hooks only report single presses, so double clicks are counted here.
#[derive(Debug, Default)]
pub struct ClickCounter {
    last: Option<(Point, Duration)>,
    count: u32,
}

impl ClickCounter {
    pub fn press(&mut self, at: Point, time: Duration, limits: ClickLimits) {
        let continues = self.last.is_some_and(|(previous, previous_time)| {
            time.saturating_sub(previous_time) <= limits.interval
                && (at.x - previous.x).abs() <= limits.distance
                && (at.y - previous.y).abs() <= limits.distance
        });
        self.count = if continues { self.count + 1 } else { 1 };
        self.last = Some((at, time));
    }

    pub fn is_multi_click(&self) -> bool {
        self.count >= 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT_ARROW: u16 = 0x25;
    const KEY_C: u16 = 0x43;
    const LIMITS: ClickLimits = ClickLimits { interval: Duration::from_millis(500), distance: 4.0 };

    fn held(shift: bool, control: bool, alt: bool) -> Modifiers {
        Modifiers { shift, control, alt, windows: false }
    }

    #[test]
    fn recognises_keyboard_selection() {
        assert!(selects_text(LEFT_ARROW, held(true, false, false)));
        assert!(selects_text(LEFT_ARROW, held(true, true, false)));
        assert!(selects_text(KEY_A, held(false, true, false)));

        assert!(!selects_text(LEFT_ARROW, held(false, true, false)));
        assert!(!selects_text(KEY_A, held(true, false, false)));
        assert!(!selects_text(KEY_A, held(false, true, true)));
        assert!(!selects_text(KEY_C, held(false, true, false)));
    }

    #[test]
    fn only_a_lone_shift_counts_as_a_tap() {
        assert_eq!(HeldModifiers::from(held(true, false, false)), HeldModifiers::OnlyShift);
        assert_eq!(HeldModifiers::from(held(true, true, false)), HeldModifiers::Other);
        assert_eq!(HeldModifiers::from(held(false, false, false)), HeldModifiers::None);
    }

    #[test]
    fn counts_quick_presses_in_the_same_place() {
        let mut clicks = ClickCounter::default();
        let spot = Point { x: 10.0, y: 10.0 };
        clicks.press(spot, Duration::from_millis(1000), LIMITS);
        assert!(!clicks.is_multi_click());
        clicks.press(Point { x: 12.0, y: 10.0 }, Duration::from_millis(1300), LIMITS);
        assert!(clicks.is_multi_click());

        clicks.press(spot, Duration::from_millis(2500), LIMITS);
        assert!(!clicks.is_multi_click());
        clicks.press(Point { x: 80.0, y: 10.0 }, Duration::from_millis(2600), LIMITS);
        assert!(!clicks.is_multi_click());
    }
}
