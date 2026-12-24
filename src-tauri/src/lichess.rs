//! What everything that asks Lichess has in common. There is one for the whole
//! app, so that a refusal of one request also stops the others.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use tauri::async_runtime;

use crate::accounts::LookupFailure;

/// Lichess asks for a full minute without requests after the answer "too many
/// requests".
const PAUSE: Duration = Duration::from_secs(60);

/// The pause does not outlive the app.
#[derive(Default)]
pub struct Lichess {
    pause_ends: Mutex<Option<Instant>>,
    turn: async_runtime::Mutex<()>,
}

impl Lichess {
    /// Sends one request when it is its turn: Lichess wants one at a time, and
    /// none during a pause.
    pub async fn ask<T>(
        &self,
        now: impl Fn() -> Instant,
        request: impl Future<Output = Result<T, LookupFailure>>,
    ) -> Result<T, LookupFailure> {
        let _turn = self.turn.lock().await;
        if self.is_paused(now()) {
            return Err(LookupFailure::TooManyRequests);
        }
        let answer = request.await;
        if matches!(answer, Err(LookupFailure::TooManyRequests)) {
            *self.pause_ends() = Some(now() + PAUSE);
        }
        answer
    }

    fn is_paused(&self, now: Instant) -> bool {
        self.pause_ends().is_some_and(|end| now < end)
    }

    fn pause_ends(&self) -> MutexGuard<'_, Option<Instant>> {
        self.pause_ends
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
