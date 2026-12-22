//! When a Learned Line is Due.

use jiff::{ToSpan, civil::Date};

/// The days between Practice, growing for as long as the player is flawless.
const INTERVALS: [i32; 5] = [1, 3, 7, 14, 30];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Schedule {
    pub(crate) interval_days: i32,
    pub(crate) due_on: Date,
}

impl Schedule {
    /// For a newly Learned Line, and for any Line after a Wrong Move.
    pub(crate) fn first(today: Date) -> Self {
        Self::after(today, INTERVALS[0])
    }

    /// After Practice without Wrong Moves. Unchanged if the Line was not Due.
    pub(crate) fn after_flawless_practice(self, today: Date) -> Self {
        if self.due_on > today {
            return self;
        }
        let longer = INTERVALS.into_iter().find(|&i| i > self.interval_days);
        Self::after(today, longer.unwrap_or(INTERVALS[INTERVALS.len() - 1]))
    }

    /// 0 or less if the Line is Due.
    pub(crate) fn days_left(self, today: Date) -> i32 {
        (self.due_on - today).get_days()
    }

    fn after(today: Date, interval_days: i32) -> Self {
        Self {
            interval_days,
            due_on: today + interval_days.days(),
        }
    }
}
