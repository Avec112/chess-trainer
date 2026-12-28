//! Which games the player has chosen for Turning Points.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::{Account, Speed};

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
