//! What everything that asks Lichess has in common.

use std::{
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

/// Lichess asks for a full minute without requests after the answer "too many
/// requests".
const PAUSE: Duration = Duration::from_secs(60);

/// Whether Lichess must be left alone. There is one for the whole app, so that a
/// refusal of one request also stops the others. It does not outlive the app.
#[derive(Default)]
pub struct Pause(Mutex<Option<Instant>>);

impl Pause {
    /// Must be called when Lichess answers "too many requests".
    pub fn start(&self, now: Instant) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(now + PAUSE);
    }

    /// Must be asked before each request.
    pub fn is_on(&self, now: Instant) -> bool {
        let end = *self.0.lock().unwrap_or_else(PoisonError::into_inner);
        end.is_some_and(|end| now < end)
    }
}
