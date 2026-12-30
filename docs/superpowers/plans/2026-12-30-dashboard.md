# The Dashboard Implementation Plan (part 3 of the dashboard)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task, on a branch `dashboard`. The owner decided that subagents do all the work: the main session reads no source files, and only hands out tasks and takes short reports. Steps use checkbox (`- [ ]`) syntax for tracking. A fresh reviewer reads the whole branch before it goes into `main`.

**Goal:** Today becomes a page that answers "have I become better since I began to train?", with the rating, what is trained, the openings, the losses and the days as charts.

**Architecture:** One call, `Trainer::dashboard()`, works out everything from the kept games and the log each time, as Your Games does. The rules live in the Trainer and are tested through it. The UI asks once and only draws, in its own SVG and HTML components.

**Tech Stack:** Rust 2024, rusqlite, jiff, Tauri 2, Svelte 5, TypeScript. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-30-dashboard-design.md`: "What the player sees", all of "Rules" up to "Focus", "The charts", and "For the builder". Read it first.

## Global Constraints

- Everything is in English. Terms follow `GLOSSARY.md`. Texts are short.
- The page never says that training was the cause, and never adds ratings of different sites or Speeds together.
- The word in the heading comes from the results, never from the rating.
- Only games of the unbroken period count (`kept_from <= ended_at`).
- A day is a day where the player is, from `Environment::clock`. A game that ended on `began_on` or later is "since".
- Limits: 30 games on each side, the newest 100 of each; 10 games on each side for an Opening; 40 different Exercises for a Motif, the first and the latest 20; score in percent from 20 games; 10 losses for a chart; 26 weeks; 30 days for the split and for "trained most".
- `z` limits: above 1.645 Better, 1 to 1.645 Looks better, between -1 and 1 No clear change, and the same downwards.
- No pie charts and no chart library. Numbers are always in text too. Color is never the only difference.
- The migrations in `MIGRATIONS` are never changed. Add one entry at the end.
- Not in this part: Focus, recommendations, "Add to focus" (part 4), the weekly plan (part 5). Leave no empty places for them.
- Commits: one sentence in the imperative. No `Co-Authored-By` line.
- Checks after each task, the independent ones at the same time: `cargo fmt --all --check`, `cargo test --locked -p trainer`, `cargo test --locked -p chess-trainer`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `npm run check`.

## Calls made in this plan

The spec leaves these open. The owner can turn each down.

1. **The uncertainty of a difference between two shares** uses both groups together (the usual test of two shares). Otherwise 20 of 20 has no uncertainty, and the division fails.
2. **A calendar day is filled or not**, without shades. The number is in the tooltip and the table.
3. **Days before the games were fetched look different from days without games**, so a hole never looks like "not played".
4. **Time on one Snapshot counts at most 2 minutes, and on an Exercise at most 2 minutes for each move the player finds**, only in the split and in "trained most". The spec has this limit for Lines only, but the stored time of the others has none.
5. **Lines learned before the log began count as trained days**, by the day they were first learned.
6. **Fetch older games stays on Your Games too**, and so does its Check now.
7. **One set of colors for the dark themes and one for the light**, instead of ten. Checked against all ten surfaces, see Task 7.

## Review Focus

1. **An app left open during an Exercise overnight.** The split must not show nine hours of Exercises. (Task 5)
2. **The shown Account is removed, or its remembered Speed has no games.** The page falls back to the pair with the most games, and another Account that is added later does not inherit the choice. (Task 1)
3. **Games without a rating for the opponent or the player.** They are left out of the comparison and the line, but count as played and in the results. (Tasks 1 and 2)
4. **A player who changes Account while a slow answer is on its way, or a fetch that ends meanwhile.** The older answer never replaces the newer choice. (Task 7)
5. **A brand new player.** No heading about progress, no empty charts, only the welcome and the offer of an Account. (Task 7)

## File Structure

| File | Responsibility |
|---|---|
| `crates/trainer/src/comparison.rs` (new) | `Change`, and the two comparisons: strength from results, and two shares. Only numbers in, no storage. |
| `crates/trainer/src/dashboard.rs` (new) | The types of the page, and how games and tries become them. |
| `crates/trainer/src/games.rs` | Sorting games by Opening once, so that several counts can use it. |
| `crates/trainer/src/storage.rs` | The migration, the shown Account and Speed, and reading the log. |
| `crates/trainer/src/lib.rs` | `Trainer::dashboard`, `Trainer::set_shown`. |
| `crates/trainer/tests/dashboard.rs` (new) | All tests of the rules. |
| `src-tauri/src/games.rs`, `main.rs` | The commands. |
| `src/lib/Start.svelte` | What is Due, as today, and then the dashboard. |
| `src/lib/Dashboard.svelte` (new) | Asks for it, the choice of Account and Speed, the heading, what is trained, and the split. |
| `src/lib/RatingChart.svelte`, `GameCharts.svelte`, `Calendars.svelte` (new) | The charts. |
| `src/lib/trainer.ts`, `text.ts`, `src/app.css` | Types, texts, colors. |

---

### Task 1: The shown Account and Speed, and the rating

**Files:** Create `dashboard.rs`, `tests/dashboard.rs`. Modify `storage.rs`, `lib.rs`, `tests/common/mod.rs`.

**Interfaces — produces** (all `Serialize`, camelCase; enums with data are tagged `kind`; days are `2026-01-30`):

```rust
pub struct Dashboard {
    pub began_on: String,
    pub today: String,
    /// Every Account, as in Your Games.
    pub accounts: Vec<KeptAccount>,
    /// `None` without an Account.
    pub shown: Option<ShownGames>,
    // Tasks 4 and 5 add `trained`, `trained_days`, `split` and `played`.
}
pub struct ShownGames {
    pub account: Account,
    /// `None` if no games are kept.
    pub speed: Option<Speed>,
    /// Those with kept games, in the order of `Speed::ALL`.
    pub speeds: Vec<Speed>,
    pub rating: Option<RatingChange>,
    /// The last of each day, the oldest first.
    pub ratings: Vec<RatingPoint>,
    /// Where the chart starts until the player asks for all: 6 months before `began_on`.
    pub ratings_from: String,
    // Tasks 2 and 3 add `answer`, `since` and `all`.
}
pub struct RatingChange { pub before: u32, pub now: u32, /** Since `began_on`. */ pub games: usize }
pub struct RatingPoint { pub day: String, pub rating: u32 }

impl Trainer {
    pub fn dashboard(&self) -> Result<Dashboard, TrainerError>;
    /// Remembers what the player chose to see. Without a Speed, the one with the most games.
    pub fn set_shown(&mut self, account: &Account, speed: Option<Speed>) -> Result<(), TrainerError>;
}
```

The migration. The mark is on the Account, so it goes away with it; ids are used again.

```sql
ALTER TABLE account ADD COLUMN is_shown INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN shown_speed TEXT;
```

- Until the player chooses: the pair with the most kept games in the last 12 months, or of all time if there are none. Without games, the first Account.
- After: the marked Account, and `shown_speed` if it has games there, otherwise its Speed with the most games in the same way.
- `rating.before` is the last known rating before `began_on`, or the first known since. `now` is the last known. Games without a rating are skipped.
- Read the kept games of every Account once in `dashboard()`, and pass them on to all that Tasks 2 to 5 add.

- [ ] **Step 1:** Extend `back_to_0_6_0` in `tests/common/mod.rs` to drop the two columns.
- [ ] **Step 2: Write the failing tests** in `tests/dashboard.rs`, with `Calendar`, `check` and `fetched_game` from `tests/common`:
  - `without_an_account_there_are_no_games_to_show`: `shown` is `None`, `began_on` is the first day.
  - `the_pair_with_the_most_games_of_the_last_year_is_shown_first`: Rapid with 3 games this year wins over Blitz with 5 from two years ago.
  - `the_choice_is_remembered`: after `set_shown` and a restart, also when another pair gets more games.
  - `the_choice_goes_away_with_the_account`: remove it and add another; that one is shown only because it has the most games.
  - `a_speed_without_games_gives_way`: `shown_speed` Blitz, and an Account with only Rapid.
  - `the_rating_is_from_before_the_player_began_and_now`: 864, then 938, `games: 61`. Without games before: the first after. A newest game with `rating: None` does not hide 938.
  - `a_day_has_its_last_rating`, with games at 23:30 and 00:30 in Oslo, and two games that ended in the same instant (the answer is the same each time).
  - `a_database_from_0_6_0_gets_a_dashboard`.
- [ ] **Step 3:** Run `cargo test --locked -p trainer --test dashboard`. Expected: it does not compile.
- [ ] **Step 4:** Implement.
- [ ] **Step 5:** All checks pass. Commit: `Work out the rating of the shown account and speed since the player began`.

### Task 2: Have I become better, in the games

**Files:** Create `comparison.rs`. Modify `dashboard.rs`, `lib.rs`, `tests/dashboard.rs`.

**Interfaces — produces:**

```rust
pub enum Change { Better, LooksBetter, NoClearChange, LooksLower, Lower }
/// `ShownGames::answer`, an `Option`: `None` when no games are kept.
pub enum Progressed {
    /// Too few games from before the player began. Waiting does not help.
    NothingBefore { games: usize, of: usize },
    TooEarly { games: usize, of: usize },
    Compared { change: Change, before: usize, since: usize },
}
```

In `comparison.rs`:

```rust
/// `z` for the newest games of each group, as the opponents' ratings and the score (0, 0.5 or 1).
pub(crate) fn strength_z(before: &[(u32, f64)], since: &[(u32, f64)]) -> f64;
impl Change { pub(crate) fn from_z(z: f64) -> Self; }
```

- Strength: add one win and one loss against the average opponent of the group, then find the rating by halving an interval from -10 000 to 20 000 (the expected score only rises with the rating). The two added games count in the uncertainty too.
- Exactly 1 is "Looks better" and exactly 1.645 is too.
- Only games with the opponent's rating count, also towards the 30. When both groups are too small, it is `NothingBefore`.

- [ ] **Step 1: Write the failing tests.** All opponents are rated 1000. The numbers are worked out in advance with a separate script:

| Before (score of games) | Since | `z` | Expected |
|---|---|---|---|
| 50 of 100 | 62 of 100 | 1.69 | `Better` |
| 50 of 100 | 61 of 100 | 1.55 | `LooksBetter` |
| 50 of 100 | 58 of 100 | 1.12 | `LooksBetter` |
| 50 of 100 | 57 of 100 | 0.98 | `NoClearChange` |
| 50 of 100 | 43 of 100 | -0.98 | `NoClearChange` |
| 50 of 100 | 42 of 100 | -1.12 | `LooksLower` |
| 50 of 100 | 38 of 100 | -1.69 | `Lower` |
| 30 of 30 | 30 of 30 | 0 | `NoClearChange` |
| 0 of 30 | 30 of 30 | 4.78 | `Better` |

  - `the_word_follows_the_results`: every row of the table.
  - `the_word_does_not_follow_the_rating`: the same results, with ratings that rise by 200, is `NoClearChange`.
  - `stronger_opponents_count`: 50 of 100 against 1000, then 50 of 100 against 1200, is `Better`.
  - `it_takes_30_games_on_each_side`: 30 and 29 is `TooEarly { games: 29, of: 30 }`, 29 and 30 is `NothingBefore { games: 29, of: 30 }`, 30 and 30 is `Compared`.
  - `only_the_newest_100_count`: 100 older losses before 100 even games change nothing, and `before` is 100.
  - `a_game_without_the_opponents_rating_does_not_count`.
  - `a_player_who_began_before_any_game_has_nothing_to_compare_with`.
  - `the_games_of_another_speed_do_not_count`.
- [ ] **Step 2:** Run them. Expected: they do not compile.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** All checks pass. Commit: `Tell whether the results are better since the player began`.

### Task 3: Your openings, and how you lose

**Files:** Modify `games.rs`, `dashboard.rs`, `lib.rs`, `tests/dashboard.rs`.

**Interfaces — produces:**

```rust
pub struct GameCharts {
    /// Those that can be read, as in Your Games.
    pub games: usize,
    /// The five most played, the most frequent first.
    pub openings: Vec<OpeningInGames>,
    /// All the rest, also games without a name for the opening. `None` if there are none.
    pub other: Option<Results>,
    /// The most frequent first, without those that never happened.
    pub losses: Vec<Loss>,
}
pub struct Loss { pub ending: Ending, pub games: usize } // Ending becomes Serialize, camelCase
// in ShownGames:
//   pub since: Option<GameCharts>  // since `began_on`; None with fewer than 20 games
//   pub all: GameCharts
```

In `games.rs`, the reading of the moves is split from the counting, as it takes almost all the time:

```rust
/// A game and what it is counted as. `sort` gives one for each game, in the same order, so that the
/// caller knows which Account it is of. `None` for one that cannot be read.
pub(crate) struct Sorted<'a> { pub(crate) game: Game<'a>, topic: Topic, departure: Option<Departure> }
pub(crate) fn sort<'a>(openings: &[Opening], games: impl IntoIterator<Item = Game<'a>>) -> Vec<Option<Sorted<'a>>>;
impl GameCounts { pub(crate) fn of<'s, 'a: 's>(sorted: impl IntoIterator<Item = &'s Sorted<'a>>) -> Self; }
impl Sorted<'_> {
    /// The Opening it is in by the rules of Your Games, also when only the name says so.
    pub(crate) fn opening<'o>(&self, openings: &'o [Opening]) -> Option<&'o Opening>;
    pub(crate) fn left_by_player(&self) -> bool;
}
```

`GameCounts::count` becomes `sort` and then `of`. The rule that finds an Opening by name moves out of `GameReport::new`, which then uses the same function. `GameReport::new` gives `openings`; `other` is all the results minus the five.

- [ ] **Step 1: Write the failing tests:** `the_five_most_played_openings_and_the_rest` (six openings and a game without a name: `other` has the last two); `the_same_opening_with_each_side_is_two`; `the_score_takes_20_games` (19 is `None`, 20 is a number); `fewer_than_20_games_since_the_player_began_show_all` (19 and 20); `losses_are_counted_by_how_they_ended` (a win on time and a draw are not in it).
- [ ] **Step 2:** Run them. Expected: they do not compile.
- [ ] **Step 3:** Implement. `tests/games.rs`, `your_games.rs` and `from_games.rs` pass unchanged.
- [ ] **Step 4:** All checks pass. Commit: `Count the openings and the losses of the shown games`.

### Task 4: Have I become better, in what is trained

**Files:** Modify `dashboard.rs`, `comparison.rs`, `storage.rs`, `lib.rs`, `tests/dashboard.rs`.

**Interfaces — produces:**

```rust
// Dashboard::trained: Vec<Trained>, what was trained most in the last 30 days first. The UI shows three.
pub struct Trained { pub what: TrainedIn, pub standing: TrainedStanding }
/// For an Opening, the games where the player did not leave the Lines first.
pub struct Share { pub right: u32, pub of: u32 }
pub enum TrainedIn { Opening { id: String, name: String, side: Side }, Motif { motif: Motif } }
pub enum TrainedStanding {
    Waiting { have: usize, need: usize },
    /// An Opening with too few games from before.
    OnlyNow { now: Share },
    Compared { before: Share, now: Share, change: Change },
}
// comparison.rs
pub(crate) fn share_z(before: Share, now: Share) -> f64;
// storage.rs
/// Every first try at an Exercise in a session, in order.
pub(crate) fn exercise_tries(&self) -> Result<Vec<ExerciseTry>, TrainerError>;
pub(crate) struct ExerciseTry { exercise_id: String, motif: Motif, tried_on: Date, is_right: bool, millis: u32 }
pub(crate) fn line_tries(&self) -> Result<Vec<LineTry>, TrainerError>;
pub(crate) struct LineTry { line_id: String, completed_on: Date, is_learn: bool, millis: u32 }
pub(crate) fn snapshot_tries(&self) -> Result<Vec<SnapshotTry>, TrainerError>;
pub(crate) struct SnapshotTry { opening_id: String, tried_on: Date, millis: u32 }
```

- **An Opening** is a row once a Line in it is learned. The day that counts is the earliest `learned_on` among its Lines. Games that ended that day count on neither side. `Share` is the games where the player did not leave first, of all games in the Opening, in all Accounts and Speeds. Fewer than 10 now is `Waiting { need: 10 }`; then fewer than 10 before is `OnlyNow`.
- **A Motif** is a row once an Exercise at the player's Level now is tried, but never From your games. Take the first try at each different Exercise among those `Trainer::exercises(motif)` gives, in the order they were met. Fewer than 40 is `Waiting { need: 40 }`.
- `share_z`: with `p` as the share of both groups together, the difference divided by `sqrt(p * (1 - p) * (1/n1 + 1/n2))`, and 0 when `p` is 0 or 1. Only above 1.645 or below -1.645 is a change; the "Looks" words become `NoClearChange`.
- The order goes by the time in the last 30 days, today included, with the limits on time from Task 5, which this task puts in place. Equal ones keep the order of the Register, then of `Motif::ALL`.

- [ ] **Step 1: Write the failing tests:**
  - `staying_in_the_lines_is_compared_with_before_they_were_learned`: 3 of 10, then 7 of 10 (`z` 1.79) is `Better`; 3 of 10, then 6 of 10 (1.35) is `NoClearChange`.
  - `the_opponent_leaving_first_is_not_held_against_the_player`.
  - `games_of_every_account_and_speed_count_for_an_opening`, and the rows are the same after `set_shown`.
  - `the_day_the_line_was_learned_counts_on_neither_side`.
  - `an_opening_needs_10_games_on_each_side`: 9 now is `Waiting { have: 9, need: 10 }`; 9 before and 10 now is `OnlyNow`.
  - `a_motif_compares_the_first_20_exercises_with_the_latest_20`: 11 and 16 right (1.69) is `Better`, 11 and 15 (1.33) is `NoClearChange`; 39 different is `Waiting { have: 39, need: 40 }`.
  - `an_exercise_that_returns_counts_only_the_first_time`.
  - `exercises_of_another_level_do_not_count`.
  - `all_right_both_times_is_no_change`: 20 of 20 twice. And 0 of 20, then 20 of 20, is `Better`.
  - `what_was_trained_most_lately_comes_first`: 31 days ago does not count.
- [ ] **Step 2:** Run them. Expected: they do not compile.
- [ ] **Step 3:** Implement. Exercises are inserted with SQL where a test needs many, as `tests/selection.rs` does.
- [ ] **Step 4:** All checks pass. Commit: `Compare what is trained with how it was before`.

### Task 5: The days, and how the training was split

**Files:** Modify `dashboard.rs`, `storage.rs`, `lib.rs`, `tests/dashboard.rs`.

**Interfaces — produces:**

```rust
// in Dashboard, all days the oldest first and only those with something:
//   pub trained_days: Vec<TrainedDay>
//   pub played: Option<Played>          // None when no games are kept
//   pub split: Option<Split>            // None when nothing was timed in the last 30 days
pub struct TrainedDay { pub day: String, pub lines: u32, pub snapshots: u32, pub exercises: u32 }
pub struct Played {
    pub days: Vec<PlayedDay>,
    /// Days outside of this may have games that are not fetched: the latest `kept_from` of
    /// the Accounts with games kept, and the latest day one of them was checked.
    pub from: String,
    pub to: String,
}
pub struct PlayedDay { pub day: String, pub games: u32 }
/// In milliseconds.
pub struct Split { pub openings: u64, pub exercises: u64, pub your_games: u64 }
```

- A Line that was learned before the log has no row in `line_try`: it counts as one Line on its `learned_on`. One with a row in mode `learn` is not counted twice.
- Times are cut when they are read (Task 4 has this in place): a Snapshot at 120 000 ms, an Exercise at 120 000 ms for each move the player finds (1 for a solution of one move, 2 for one of three). Use the constant that `session.rs` has.
- Lines and Snapshots are `openings`, `Motif::YourGames` is `your_games`, and the other Motifs are `exercises`.

- [ ] **Step 1: Write the failing tests:** `a_trained_day_counts_lines_snapshots_and_exercises`; `a_line_learned_before_the_log_has_its_day` (and one learned after it counts once); `played_days_are_of_every_account_also_before_the_player_began`; `days_before_the_games_were_fetched_are_not_known` (two Accounts kept from different days: the latest); `a_day_ends_at_midnight_where_the_player_is` (Oslo, 23:30 and 00:30, for a game); `the_split_is_of_the_last_30_days`; `an_exercise_left_open_does_not_become_hours` (9 hours on a mate in one is 2 minutes, on a mate in two 4); `reset_progress_starts_the_page_again` (`began_on` is today, no trained days, no rows, the played days stay).
- [ ] **Step 2:** Run them. Expected: they do not compile.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Measure `dashboard()` with 5000 kept games of 80 moves in a release build. `your_games()` took 70 ms. If it takes more than 150 ms, find out what is read or sorted twice.
- [ ] **Step 5:** All checks pass. Commit: `Count the days with training and games, and how the training was split`, with the time measured in the body.

### Task 6: The commands

**Files:** Modify `src-tauri/src/games.rs`, `main.rs`, `src/lib/trainer.ts`, `src/lib/games.svelte.ts`.

**Interfaces — produces:**

```rust
#[tauri::command(async)] dashboard() -> Dashboard      // off the main thread, since it takes a moment
#[tauri::command] set_shown(account: Account, speed: Option<Speed>)
#[tauri::command] check_account(account: Account, on_progress: Channel<Progress>) -> Vec<GameLookup>
```

```ts
export const dashboard = () => invoke<Dashboard>("dashboard");
export const setShown = (account: Account, speed: Speed | null) => invoke<void>("set_shown", { account, speed });
export const checkAccount = (account: Account, onProgress: (progress: GameProgress) => void) =>
  invoke<GameLookup[]>("check_account", { account, onProgress: new Channel(onProgress) });
// games.svelte.ts
export const checkOne = (account: trainer.Account, onfail: OnFail) =>
  run((onprogress) => trainer.checkAccount(account, onprogress), onfail);
```

`check_account` is `fetch_older_games` with `FetchKind::Check`, ticked or not. Share their body. The 10 minutes are kept by `start_game_fetch`.

- [ ] **Step 1:** Write the failing test `the_ui_gets_the_dashboard_as_it_expects` in `src-tauri/src/games.rs`: the JSON of a `Dashboard` with one Account has `beganOn`, `shown.speeds`, and `{"kind":"tooEarly","games":6,"of":30}` as `shown.answer`. Run it. Expected: FAIL.
- [ ] **Step 2:** Implement, with every type in `trainer.ts` under the same names as in Rust.
- [ ] **Step 3:** All checks pass. Commit: `Let the UI ask for the dashboard, and check one account`.

### Task 7: The page, the answer and the rating

**Files:** Create `Dashboard.svelte`, `RatingChart.svelte`. Modify `Start.svelte`, `App.svelte`, `text.ts`, `app.css`.

**The page.** `Start.svelte` becomes a `.page`. `CheckQuestion` and what is Due come first, with the texts, buttons and focus they have now. Then `<Dashboard {screen} {onaccounts} {onfail} />`:

1. A row with Account, Speed (a `<select>` each, the Account only when there are several), "Checked today", Check now, and the checkbox `text.keepUpToDate` for the shown Account. Progress, Cancel, failures and waits as on Your Games. Without Accounts, one line and `text.addAnAccount` instead.
2. A `.columns` with "In your games" (the word, the rating, the line chart) and "In what you have trained" (Task 8).
3. The charts of Task 8.

- It asks again when `screen` changes (each minute, when the window gets the focus, after a session), when a fetch ends and after a choice. Count the questions as `YourGames.svelte` does with `asked`, so that a slow answer never replaces a newer one. The page keeps what it shows until the new answer is there.
- With nothing trained and no games kept, only the row with Accounts, or the offer of one, is shown.
- `NothingBefore` shows Fetch older games when the Account has `canFetchOlder`, with its wait. `TooEarly` has a `<progress max=30>`.

**The colors**, in `app.css`, for all dark themes in `:root` and all light ones in `[data-theme$="-light"]`. They are checked on the surface of all ten: at least 3 to 1 in contrast, and every pair can be told apart with normal sight and with red-green color blindness.

| | Dark | Light |
|---|---|---|
| `--won` | `#4f94ea` | `#1f62c8` |
| `--drawn` | `#b0b0b0` | `#6a6a6e` |
| `--lost` | `#d68400` | `#b85c00` |

**The line chart:** SVG, 180 px high and as wide as its box. A 2 px line in `--accent`, a dot of 8 px at the end, and thin lines in `--raised` at 3 or 4 round ratings. The scale does not start at 0. A dashed line in `--muted` with "You began" at `began_on`. Two buttons with `aria-pressed`: "From 6 months before" and "All"; hidden when they show the same. With one point, a dot. The pointer moves a hairline to the nearest day and shows day and rating. The chart is `role="slider"`, with the day and rating as `aria-valuetext`; left and right step, Home and End jump. Under it, `<details>` with the numbers as a table. Days are placed by `Date.UTC`, so that summer time moves nothing.

Texts:

| Where | Text |
|---|---|
| Heading | `Since you began on 28 October: ` and one of: `better`, `looks better, but not certain yet`, `no clear change`, `looks lower, but not certain yet`, `lower`, `too early to say` |
| `TooEarly` | `6 of 30 games since you began` |
| `NothingBefore` | `There are 6 games from before you began, and it takes 30. So there is nothing to compare with.` With older ones to fetch, also: `Older games may help.` |
| Rating | `Rating 864 → 938, 61 games` |
| Under the two parts | `In your games`, `In what you have trained` |
| `<details>` | `How do we know?` |
| Its text | `The word does not come from the rating, which goes up and down by itself. It compares your results against the ratings of your opponents, in up to 100 games before you began and up to 100 since. "Better" means that chance alone rarely gives so large a difference, about 1 time in 20. If you look every day, you will meet it by chance more often. A real gain often takes more than 60 games to show. It does not tell what made the difference.` |
| How far back | `412 games since 30 December 2025` (`text.keptGames`) |
| Without an Account | `Add your account on Lichess or Chess.com to see whether you do better in your games.` |
| No games kept | `text.notFetched` |

- [ ] **Step 1:** Implement, with the texts above.
- [ ] **Step 2:** `npm run check` and `npm run build` pass, and so does `cargo test --locked -p chess-trainer`, which reads `text.ts`.
- [ ] **Step 3:** Commit: `Show on Today whether the player does better since they began`.

### Task 8: What is trained, the openings, the losses and the days

**Files:** Create `GameCharts.svelte`, `Calendars.svelte`. Modify `Dashboard.svelte`, `text.ts`.

- **What is trained:** a list with three rows, and "Show all" when there are more. `Compared`: two dots on a line from 0 to 100%, before with only an edge and now filled, both percents as text, and the word. `OnlyNow`: one dot. `Waiting`: `4 of 10 games` with a `<progress>`. A note says that the games are from all accounts and speeds.
- **Your openings:** a real `<table>`: name with the Side, a bar split into won, drawn and lost with a gap of 2 px, `won–drawn–lost`, and the score. Bars have the same length, since the number of games is in the text. A legend with the three words. Then "Other openings".
- **How you lose:** a list with a bar in `--lost`, the number and the word for each. Fewer than 10 losses are one sentence.
- Both follow one pair of buttons, "Since you began" and "All games". Without `since`, there are no buttons, and the heading says all games.
- **Calendars:** two grids with 26 columns of weeks from Monday to Sunday, the last one with today, in one scale and with the same arrows. A trained day is filled with `--accent`, a played one with `--won`, a day without in `--raised`, and a day outside `played.from` and `played.to` has only a dotted edge, with "Games not fetched" beside the legend. Each cell has a `title` with the day and the numbers. Above each, how many days in these weeks. `<details>` with the days as a table. The arrow back stops at the first day with something.
- **How the training was split:** one bar with a gap of 2 px, for Openings in `--accent`, Exercises in `--muted` and From your games in `color-mix(in srgb, var(--accent) 55%, var(--background))`, with name, time and percent under it in the same order. A part of 0 is not drawn, but is in the text.

Texts:

| Where | Text |
|---|---|
| Rows | `Stayed in the lines: Italian Game, as White`, `Right first time: Fork` |
| The words | `better`, `lower`, `no clear change` |
| Numbers | `30% before, 68% now`, and for `OnlyNow` `68% now` |
| Note | `Openings count games from all your accounts and speeds. A change is named only when chance alone rarely gives it.` |
| Headings | `Your openings`, `How you lose`, `Days you trained`, `Days you played`, `How your training was split, last 30 days` |
| Losses | `Checkmated`, `Resigned`, `Out of time`, `Left the game`, `Other` |
| Few losses | `You lost 4 games: 3 resigned, 1 out of time.` |
| Days | `Trained on 34 days`, `Played on 51 days` |
| Arrows | `Earlier weeks`, `Later weeks` |
| Split | `Openings 2 h 10 min, 54%` |

- [ ] **Step 1:** Implement, with the texts above.
- [ ] **Step 2:** `npm run check` and `npm run build` pass, and so does `cargo test --locked -p chess-trainer`.
- [ ] **Step 3:** Commit: `Show what is trained, the openings, the losses and the days as charts`.

### Task 9: Words, privacy, and the real app

**Files:** Modify `README.md`, `GLOSSARY.md`, `src/lib/text.ts`.

- [ ] **Step 1: `README.md`:** a part about Today and how the word is found. "The app does not show this log yet" goes away. Check now is also on Today, for the shown account. The account and speed shown there are stored. The same in `gamesPrivacy` and `accountsPrivacy` where they list what makes the app ask.
- [ ] **Step 2: `GLOSSARY.md`:** **Dashboard**, the page called Today: what is Due, and whether the player does better since they began. _Avoid_: Statistics, home, profile.
- [ ] **Step 3: Try the app on a copy.** `npm run tauri dev` shares one database between all branches, so never open it from this branch. Copy the folder `io.github.avec112.chess-trainer` from `~/.local/share` to a temporary folder, and start with `XDG_DATA_HOME` set to that. Look at it at 1000 x 600 and at 1920 wide, in one dark and one light theme and in both Contrast themes, with screenshots. Check: an empty database; one with training and no Account; a real Account, before and after its first fetch; another Speed; the arrow keys in the line chart; the calendars back over New Year; that nothing flickers when the page asks again; that a session leads back to the page.
- [ ] **Step 4:** Compare the page with the numbers in Your Games for the same Account, Speed and period. They must agree.
- [ ] **Step 5:** All checks pass. Commit: `Tell what Today shows and how it is worked out`.
- [ ] **Step 6:** A fresh reviewer reads the whole branch against the spec and this plan. Fix what is real, then merge to `main` and push. No release.

## Known limits

- The UI has no automatic tests, as before. Steps 3 and 4 of Task 9 take their place.
- Practice from before the log began is unknown, so those days look empty unless a Line was learned or something else was tried.
- An old Account whose games go back only a short time makes the days before that "not fetched" for all, though days with games are still filled.
