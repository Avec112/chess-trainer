//! Sessions with a number of single tasks, Snapshots or Exercises, where those
//! missed return at the end until they are right.

use std::collections::VecDeque;

use jiff::civil::Date;

use crate::Progress;

/// The most tasks in one session.
pub(crate) const MOST_TASKS: usize = 10;

/// The ordering puts what to ask first at the front: tasks missed last time
/// before others, and then the ones tried longest ago.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LastTry {
    pub(crate) is_right: bool,
    pub(crate) tried_on: Date,
}

/// The tasks for one session, in random order. Those never tried are chosen
/// first.
pub(crate) fn choose<T>(
    mut tasks: Vec<T>,
    last_try: impl Fn(&T) -> Option<LastTry>,
    random: &mut fastrand::Rng,
) -> Vec<T> {
    // Sorting keeps the random order of those that are equal.
    random.shuffle(&mut tasks);
    tasks.sort_by_key(last_try);
    tasks.truncate(MOST_TASKS);
    random.shuffle(&mut tasks);
    tasks
}

/// A session with tasks, one of which the player is at.
pub(crate) struct Round<T> {
    pub(crate) current: T,
    /// `None` when the current task has returned after a Wrong Move.
    number: Option<usize>,
    total: usize,
    /// Those that follow, with their numbers.
    queue: VecDeque<(Option<usize>, T)>,
    right_first_try: usize,
    is_mixed: bool,
}

impl<T: Clone> Round<T> {
    /// `None` without any tasks.
    pub(crate) fn new(tasks: Vec<T>, is_mixed: bool) -> Option<Self> {
        let total = tasks.len();
        let mut queue: VecDeque<_> = (1..).map(Some).zip(tasks).collect();
        let (number, current) = queue.pop_front()?;
        Some(Self {
            current,
            number,
            total,
            queue,
            right_first_try: 0,
            is_mixed,
        })
    }

    /// Goes on to the next task. `None` after the last one.
    pub(crate) fn next(mut self) -> Option<Self> {
        (self.number, self.current) = self.queue.pop_front()?;
        Some(self)
    }

    pub(crate) fn is_retry(&self) -> bool {
        self.number.is_none()
    }

    /// Notes that the player has solved the current task.
    pub(crate) fn complete(&mut self, wrong_moves: u32) {
        if wrong_moves > 0 {
            self.queue.push_back((None, self.current.clone()));
        } else if !self.is_retry() {
            self.right_first_try += 1;
        }
    }

    pub(crate) fn progress(&self, is_complete: bool) -> Progress {
        Progress {
            number: self.number,
            total: self.total,
            left: self.queue.len(),
            right_first_try: self.right_first_try,
            origin_is_secret: self.is_mixed && !is_complete,
        }
    }
}
