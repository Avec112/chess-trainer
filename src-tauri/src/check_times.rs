//! Decides when the app looks for a newer version of itself.

use jiff::{Error, Timestamp, ToSpan, Zoned};

/// The hour of the daily check, in the player's time zone. The settings and
/// the README mention it too.
const DAILY_HOUR: i8 = 20;

/// How often a failed check is repeated. Right after the computer wakes up,
/// the network may not be ready.
const RETRIES: u8 = 2;

/// Remembers when the app last looked, for as long as the app is open.
#[derive(Debug, Default)]
pub struct CheckTimes {
    last: Option<Timestamp>,
    retries_left: u8,
    retry: bool,
}

impl CheckTimes {
    /// Whether to look now. If so, the check counts as made. Ask often: after
    /// the computer has slept, the first question catches up on a missed check.
    pub fn start_if_due(&mut self, now: &Zoned) -> Result<bool, Error> {
        let daily = latest_daily_check(now)?;
        let due = self.last.is_none_or(|last| last < daily);
        if due {
            self.last = Some(now.timestamp());
            self.retries_left = RETRIES;
        }
        Ok(std::mem::take(&mut self.retry) || due)
    }

    /// The check that was started got no answer. The next question may start it again.
    pub fn failed(&mut self) {
        self.retry = self.retries_left > 0;
        self.retries_left = self.retries_left.saturating_sub(1);
    }
}

/// The last time the clock was 20:00.
fn latest_daily_check(now: &Zoned) -> Result<Timestamp, Error> {
    let at_daily_hour = |date: jiff::civil::Date| {
        date.at(DAILY_HOUR, 0, 0, 0)
            .to_zoned(now.time_zone().clone())
    };
    let today = at_daily_hour(now.date())?;
    let latest = if today <= *now {
        today
    } else {
        at_daily_hour(now.date().checked_sub(1.day())?)?
    };
    Ok(latest.timestamp())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A time in Oslo, which changes to summer time on 2027-03-28.
    fn oslo(time: &str) -> Zoned {
        format!("{time}[Europe/Oslo]").parse().unwrap()
    }

    fn starts(times: &mut CheckTimes, now: &str) -> bool {
        times.start_if_due(&oslo(now)).unwrap()
    }

    #[test]
    fn checks_once_when_the_app_starts() {
        let mut times = CheckTimes::default();
        assert!(starts(&mut times, "2027-01-10T09:00"));
        assert!(!starts(&mut times, "2027-01-10T09:01"));
    }

    #[test]
    fn checks_again_every_day_at_20() {
        let mut times = CheckTimes::default();
        assert!(starts(&mut times, "2027-03-27T09:00"));
        assert!(!starts(&mut times, "2027-03-27T19:59"));
        assert!(starts(&mut times, "2027-03-27T20:00"));
        assert!(!starts(&mut times, "2027-03-27T20:01"));
        assert!(!starts(&mut times, "2027-03-28T19:59"));
        assert!(starts(&mut times, "2027-03-28T20:00"));
    }

    #[test]
    fn checks_once_after_sleeping_past_20() {
        let mut times = CheckTimes::default();
        assert!(starts(&mut times, "2027-01-10T09:00"));
        assert!(starts(&mut times, "2027-01-13T07:30"));
        assert!(!starts(&mut times, "2027-01-13T07:31"));
        assert!(starts(&mut times, "2027-01-13T20:00"));
    }

    #[test]
    fn follows_the_player_to_another_time_zone() {
        let mut times = CheckTimes::default();
        assert!(starts(&mut times, "2027-01-10T21:00"));
        // The same evening in New York: 20:00 there is 02:00 in Oslo.
        let new_york = |time: &str| format!("{time}[America/New_York]").parse().unwrap();
        assert!(!times.start_if_due(&new_york("2027-01-10T19:59")).unwrap());
        assert!(times.start_if_due(&new_york("2027-01-10T20:00")).unwrap());
    }

    #[test]
    fn retries_a_failed_check_twice() {
        let mut times = CheckTimes::default();
        assert!(starts(&mut times, "2027-01-10T20:00"));
        for retry in ["2027-01-10T20:01", "2027-01-10T20:02"] {
            times.failed();
            assert!(starts(&mut times, retry));
            assert!(!starts(&mut times, retry), "one try at a time");
        }
        times.failed();
        assert!(!starts(&mut times, "2027-01-10T20:03"), "gave up");

        assert!(starts(&mut times, "2027-01-11T20:00"));
        times.failed();
        assert!(
            starts(&mut times, "2027-01-11T20:01"),
            "a new day, new tries"
        );
    }
}
