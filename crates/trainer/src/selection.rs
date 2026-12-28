//! Which games the player has chosen for Turning Points.

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};

use crate::{Account, Speed, turning_point};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    /// The ticked Accounts.
    pub accounts: Vec<Account>,
    pub speeds: Vec<Speed>,
    /// A month is written `2024-03`. `None` is no limit.
    pub from_month: Option<String>,
    pub to_month: Option<String>,
}

impl Selection {
    /// Whether a game is one of those chosen. Its month is that where the
    /// player is.
    pub(crate) fn holds(
        &self,
        account: &Account,
        speed: Speed,
        ended_at: Timestamp,
        zone: &TimeZone,
    ) -> bool {
        // The sites see no difference between upper and lower case.
        let is_ticked = self.accounts.iter().any(|ticked| {
            ticked.site() == account.site()
                && ticked.username().eq_ignore_ascii_case(account.username())
        });
        let day = turning_point::day(ended_at, zone);
        let month = &day[..7];
        is_ticked
            && self.speeds.contains(&speed)
            && self.from_month.as_deref().is_none_or(|from| from <= month)
            && self.to_month.as_deref().is_none_or(|to| month <= to)
    }

    /// Whether the months are months, and do not end before they start.
    pub(crate) fn has_valid_period(&self) -> bool {
        let is_month =
            |month: &String| month.len() == 7 && format!("{month}-01").parse::<Date>().is_ok();
        let mut months = self.from_month.iter().chain(&self.to_month);
        let is_backwards = matches!(
            (&self.from_month, &self.to_month),
            (Some(from), Some(to)) if from > to
        );
        months.all(is_month) && !is_backwards
    }
}
