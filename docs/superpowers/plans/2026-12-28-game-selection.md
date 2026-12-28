# Game Selection Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The player chooses which games Turning Points uses (Accounts, Speeds, period), and the app fetches, judges and shows only those.

**Architecture:** The Selection is stored with the settings and the Accounts. The Trainer decides everything: what is in the Selection, which games to take, which month to fetch next from Chess.com, and when a month is kept for good. `src-tauri` only fetches what the Trainer asks for and hands the answers back. Games from Chess.com are kept in the database, month by month. Games from Lichess are not.

**Tech Stack:** Rust 2024, rusqlite, jiff, Tauri 2, reqwest, Svelte 5, TypeScript. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-28-game-selection-design.md`. Read it first. It follows `docs/superpowers/specs/2026-12-28-turning-points-design.md`, which is built on this branch.

## Global Constraints

- Everything is in English. Terms follow `GLOSSARY.md`: Account, Speed, Selection, Turning Point, Exercise, Engine.
- Never change a released migration. Add one entry at the end of `MIGRATIONS`. The tables `game_gone_through` and `turning_point` are not released.
- Nothing is asked of a site unless the player presses the button. Every request to a site goes through `Sites::ask`, one at a time.
- A run takes the **20** newest games of each ticked Account. It fetches at most **24** months from Chess.com for an Account. A month is kept for good when it ended at least **2 days** ago. Lichess is asked at most **3** times for an Account in a run.
- Only rated games of usual chess from the usual start, as today.
- Never stored: the opponent, clocks, links to games, and whole games from Lichess.
- **Your Games must behave as before:** rated blitz and rapid only, the same requests, the same counts.
- Commits: one sentence in the imperative, like the others on the branch. No `Co-Authored-By` line.
- Checks, run the independent ones at the same time:
  `cargo fmt --all --check`, `cargo test --locked -p trainer`, `cargo test --locked -p chess-trainer`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `npm run check`.

## Review Focus

Each has its test in the task named.

1. **Nothing ticked.** A Selection with no Account or no Speed: a run asks no site and goes through nothing, and the page says what is missing. (Task 5, Task 6)
2. **A long gap on Chess.com.** 30 months with no game that fits: the run stops after 24 fetches, tells how far back it came, and the next press goes on from there without fetching those 24 again. (Task 3, Task 5)
3. **An answer from Lichess full of games that cannot be gone through.** The app asks again for as many more as are missing, at most twice, and never loops. (Task 5)
4. **The edge of a month in the player's time zone.** A game that ended 31 January 23:30 UTC is in February for a player in Oslo. (Task 2)
5. **Two games of an Account that ended in the same instant**, as daily games can. The second is left out without a failure, when kept and when gone through. (Task 3)

## File Structure

| File | Responsibility |
|---|---|
| `crates/trainer/src/account.rs` | `Speed` gets every kind of game. `Account` can be read from the page. |
| `crates/trainer/src/selection.rs` (new) | `Selection`, `FetchedGame`, `LichessAsk`, and the rules that need no storage. |
| `crates/trainer/src/storage.rs` | The migration, the Selection, the Speed of a game, first months, kept months and games. |
| `crates/trainer/src/lib.rs` | The `Trainer` methods below, and the page following the Selection. |
| `crates/trainer/tests/selection.rs` (new) | All of the above through the public interface. |
| `src-tauri/src/games.rs`, `chess_com.rs`, `accounts.rs` | A game from a site has its Speed. Lichess is asked as a `LichessAsk` says. Chess.com gives its months, and one month. |
| `src-tauri/src/turning_points.rs` | The run, and the command that stores the Selection. |
| `src/lib/GameSelection.svelte`, `src/lib/MonthRange.svelte` (new) | The checkboxes, and the slider with two handles. |
| `src/lib/TurningPoints.svelte`, `trainer.ts`, `text.ts` | Show it, send it, and the texts. |

---

### Task 1: Store the Selection and the Speed of a game

**Files:**
- Modify: `crates/trainer/src/account.rs`, `crates/trainer/src/storage.rs`, `crates/trainer/src/lib.rs`, `GLOSSARY.md`
- Create: `crates/trainer/src/selection.rs`, `crates/trainer/tests/selection.rs`
- Modify: `crates/trainer/tests/turning_points.rs`, `src-tauri/src/turning_points.rs` (callers of `save_gone_through` only)

**Interfaces:**
- Produces:
  - `pub enum Speed { Bullet, Blitz, Rapid, Classical, Daily }` with `Speed::ALL: [Speed; 5]`, `name(self) -> &'static str`, `from_name(&str) -> Option<Speed>`. Written `bullet`, `blitz`, `rapid`, `classical`, `daily`, also by serde, which now reads it too.
  - `Account` implements `Deserialize` through `Account::new`, so a username the sites do not allow cannot be read.
  - `pub struct Selection { pub accounts: Vec<Account>, pub speeds: Vec<Speed>, pub from_month: Option<String>, pub to_month: Option<String> }`, `Serialize + Deserialize`, camelCase. `accounts` are the ticked ones. A month is written `2024-03`. `None` is no limit.
  - `Trainer::selection(&self) -> Result<Selection, TrainerError>`
  - `Trainer::set_selection(&mut self, selection: &Selection) -> Result<bool, TrainerError>`. `false`, and nothing changes, when a month is not a month or `from_month` is after `to_month`. An Account the player has not added is left out. A Speed named twice counts once.
  - `Trainer::save_gone_through(&mut self, account: &Account, ended_at: Timestamp, speed: Speed, turning_points: &[TurningPoint])`
  - `Trainer::games_gone_through_to` is removed, with its storage function and its test.

- [ ] **Step 1: Write the failing tests** in `crates/trainer/tests/selection.rs`, with `common::Calendar` as in `turning_points.rs`. A Turning Point is written out as `mate_allowed()` in the tests of `src-tauri/src/turning_points.rs`.

  - `the_selection_starts_with_every_account_and_blitz_and_rapid`: with two Accounts added, `selection()` is both Accounts in the order added, `[Blitz, Rapid]`, `None`, `None`.
  - `the_selection_is_kept_when_the_app_is_opened_again`: set one Account, `[Bullet]`, `Some("2024-03")`, `Some("2025-06")` on a file, open it again, get the same. `set_selection` returned `true`.
  - `a_new_account_is_ticked_and_a_removed_one_is_gone`: after unticking all, `add_account` gives a Selection with only the new one. `remove_account` takes it out.
  - `a_period_that_makes_no_sense_is_refused`: `from_month` of `"2024-13"`, of `"March"`, and `from_month` `"2025-06"` with `to_month` `"2024-03"` each return `false` and leave the Selection as it was. The same month for both is allowed.
  - `an_unknown_account_and_a_speed_named_twice_are_left_out`.
  - `games_gone_through_before_they_had_a_speed_are_removed`: build a database at the version before this migration, as `turning_points_from_before_the_scores_were_kept_are_kept` does, with one game, one Turning Point and one try at its Exercise. After `Trainer::open`: no game, no Turning Point, no try with the Motif `your-games`, and a try at another Motif is still there.

- [ ] **Step 2: Run them.** `cargo test --locked -p trainer --test selection`. Expected: does not compile, `Selection` is not found.

- [ ] **Step 3: Implement.**
  - One new entry in `MIGRATIONS`:
    - removes the tries with the Motif `your-games`, and drops `turning_point` and `game_gone_through`
    - makes both again as they are now, the four score columns included, with `speed TEXT NOT NULL` on `game_gone_through`
    - `account`: `in_selection INTEGER NOT NULL DEFAULT 1` and `first_month TEXT`
    - `settings`: `selection_speeds TEXT NOT NULL DEFAULT 'blitz rapid'`, `selection_from TEXT`, `selection_to TEXT`
    - `kept_month (account_id, month TEXT, PRIMARY KEY (account_id, month))`: the months of Chess.com that are never fetched again
    - `kept_game (account_id, month TEXT, ended_at INTEGER, speed TEXT, is_white INTEGER, result TEXT, moves TEXT, PRIMARY KEY (account_id, ended_at))`, all `NOT NULL`, `STRICT`
  - `remove_account` also removes the rows of `kept_month` and `kept_game`.
  - `turning_points_from_before_the_scores_were_kept_are_kept` in `tests/turning_points.rs` no longer holds: remove it. Give every other caller of `save_gone_through` a Speed. In `src-tauri/src/turning_points.rs` pass `Speed::Blitz` for now. Task 5 replaces it.

- [ ] **Step 4: Run** `cargo test --locked -p trainer` and `cargo test --locked -p chess-trainer`. Expected: all pass.

- [ ] **Step 5: `GLOSSARY.md`.** Add **Speed** (the kind of game by how long the players have to think: Bullet, Blitz, Rapid, Classical or Daily, as the site names it; _Avoid_: time control, game type) and **Selection** (the games the player has chosen for Turning Points: which Accounts, which Speeds, and which period; _Avoid_: filter, focus). Say in **Turning Point** that only games in the Selection are gone through and shown, and in **Account** that it can be ticked in the Selection.

- [ ] **Step 6: Commit.** `git commit -m "Store which games turning points uses, and the speed of a game"`

---

### Task 2: Let the page and the Exercises follow the Selection

**Files:**
- Modify: `crates/trainer/src/selection.rs`, `crates/trainer/src/storage.rs`, `crates/trainer/src/lib.rs`, `crates/trainer/src/turning_point.rs`
- Test: `crates/trainer/tests/selection.rs`

**Interfaces:**
- Consumes: `Selection`, `set_selection`, `save_gone_through` with a Speed (Task 1).
- Produces:
  - `TurningPointsScreen` gets `pub selection: Selection`, `pub first_month: Option<String>` and `pub this_month: String`. `first_month` is the earliest known among the ticked Accounts.
  - `Trainer::set_first_month(&mut self, account: &Account, month: &str) -> Result<(), TrainerError>` and `Trainer::first_month(&self, account: &Account) -> Result<Option<String>, TrainerError>`.
  - `Selection::holds(&self, account: &Account, speed: Speed, ended_at: Timestamp, zone: &TimeZone) -> bool`, inside the crate. The Account is ticked, the Speed is ticked, and the month the game ended in `zone` is within the period. Usernames are the same whatever the case.

- [ ] **Step 1: Write the failing tests.** Three games gone through: a blitz game of `zoe` on 9 January 2026, a bullet game of `zoe` on 12 January, and a rapid game of `other` on 20 December 2025, each with a Turning Point that is an Exercise.

  - `the_page_shows_only_the_games_in_the_selection`: from the start (Blitz and Rapid) the screen has `games == 2`, `first_day` `2025-12-20`, `last_day` `2026-01-09`, and two Turning Points. With `[Bullet]`: one game, of 12 January. With `zoe` unticked: only that of `other`. With `from_month` `"2026-01"`: without that of December. With `to_month` `"2025-12"`: only that.
  - `what_comes_back_counts_the_games_in_the_selection`: three blitz games and three bullet games that each left the same thing. With `[Blitz]`, the advice says 3 of 3 games.
  - `exercises_from_the_games_follow_the_selection`: `exercises_screen()` has 2 for the Motif `your-games` from the start, 1 with `[Bullet]`, and 2 again with `[Blitz, Rapid]`. A try stored before the change is still there after it, seen in `solved` of the summary.
  - `a_session_from_the_games_ends_when_the_selection_changes`: start Exercises with `your-games`, change the Selection, and the next call for the session is `TrainerError::NoSession`, as after `remove_account`.
  - `a_game_is_in_the_month_it_ended_where_the_player_is` (Review Focus 4): with a clock in `Europe/Oslo`, a game that ended `2026-01-31T23:30:00Z` is in the period with `from_month` `"2026-02"`, and not with `to_month` `"2026-01"`.
  - `the_slider_starts_at_the_earliest_first_month_that_is_known`: `first_month` is `None` at first. After `set_first_month(&zoe, "2021-03")` and `set_first_month(&other, "2019-11")` it is `"2019-11"`. With `other` unticked it is `"2021-03"`. `this_month` is `"2026-01"`.

- [ ] **Step 2: Run them.** `cargo test --locked -p trainer --test selection`. Expected: FAIL, the screen has no `selection`.

- [ ] **Step 3: Implement.** The storage gives the Account and the Speed with each game gone through, and the Trainer filters with `Selection::holds` in `turning_points()` and in `read_game_exercises`. `advice` gets only the games that are left. `set_selection` reads the Exercises again and drops the session, as `remove_account` does.

- [ ] **Step 4: Run** `cargo test --locked -p trainer`. Expected: all pass. The tests in `turning_points.rs` use blitz games and the Selection from the start, so they hold.

- [ ] **Step 5: Commit.** `git commit -m "Show and train only the turning points of the games chosen"`

---

### Task 3: Decide which games a run takes

**Files:**
- Modify: `crates/trainer/src/selection.rs`, `crates/trainer/src/storage.rs`, `crates/trainer/src/lib.rs`
- Test: `crates/trainer/tests/selection.rs`

**Interfaces:**
- Consumes: `Selection::holds` (Task 2).
- Produces, all `pub` and exported from the crate:
  - `pub const GAMES_IN_RUN: usize = 20;` and `pub const MOST_MONTHS: usize = 24;`
  - `pub struct FetchedGame { pub ended_at: Timestamp, pub speed: Speed, pub side: Side, pub result: GameResult, pub moves: String }`, `Debug + Clone + PartialEq`.
  - `pub struct LichessAsk { pub speeds: Vec<Speed>, pub since: Option<Timestamp>, pub until: Option<Timestamp>, pub most_games: usize }`
  - `Trainer::lichess_ask(&self, account: &Account, selection: &Selection) -> Result<LichessAsk, TrainerError>`. The Speeds of the Selection. `since` is the start of `from_month` and `until` the last millisecond of `to_month`, where the player is. `most_games` is 20 more than the games of the Account that are gone through at those Speeds and ended at or after `since`.
  - `pub fn lichess_more(asked: usize, answered: usize, new_games: usize) -> Option<usize>`. How many to ask for next: `asked + 20 - new_games` when `answered >= asked` and `new_games < 20`. Otherwise `None`.
  - `Trainer::to_go_through(&self, account: &Account, selection: &Selection, games: Vec<FetchedGame>) -> Result<Vec<FetchedGame>, TrainerError>`. Those in the Selection that are not gone through, the newest first, at most 20.
  - `Trainer::next_month(&self, account: &Account, selection: &Selection, months: &[String], fetched: &[String]) -> Result<Option<String>, TrainerError>`. `months` are all that Chess.com lists, written `2026-12`, in any order. `fetched` are those fetched so far in this run.
  - `Trainer::keep_month(&mut self, account: &Account, month: &str, games: &[FetchedGame]) -> Result<(), TrainerError>`. The games take the place of those kept for the month. The month is kept for good when the clock is at least 2 days past its end, in UTC.
  - `Trainer::kept_to_go_through(&self, account: &Account, selection: &Selection) -> Result<Vec<FetchedGame>, TrainerError>`. `to_go_through` of the games kept for the Account.

`next_month` is the one rule the signatures do not settle:

```
enough = 0
for month in the months of the period, the newest first:
    if month is kept for good, or is in fetched:
        enough += kept games of the month that are in the Selection and not gone through
        if enough >= 20: return None
    else if fetched.len() >= 24: return None
    else: return Some(month)
return None
```

A month is in the period by its own name, between `from_month` and `to_month`.

- [ ] **Step 1: Write the failing tests.** The clock is noon on 30 January 2026, UTC.

  - `a_run_takes_the_twenty_newest_that_are_not_gone_through`: of 25 blitz games on 25 days, with the 3 newest gone through, `to_go_through` gives 20: the 4th newest first, the 23rd newest last. A bullet game among them is left out with the Selection from the start. With the Account unticked it gives none.
  - `lichess_is_asked_for_twenty_more_than_are_gone_through`: with 2 blitz games and 1 bullet game gone through, `most_games` is 22 and `speeds` is `[Blitz, Rapid]`. With the period `"2026-01"` to `"2026-01"`: `since` is `2026-01-01T00:00:00Z`, `until` is `2026-01-31T23:59:59.999Z`, and a game gone through in December is not counted. With no period both are `None`.
  - `lichess_is_asked_for_more_when_the_answer_is_full_and_too_few_are_new`: `lichess_more(22, 22, 17) == Some(25)`, `lichess_more(22, 21, 5) == None`, `lichess_more(22, 22, 20) == None`, `lichess_more(20, 20, 0) == Some(40)`.
  - `chess_com_is_asked_for_one_month_at_a_time_until_there_are_twenty`: with months `2025-10` to `2026-01`: first `Some("2026-01")`. After `keep_month` of it with 5 blitz games and `fetched` `["2026-01"]`: `Some("2025-12")`. After `keep_month` of that with 15: `None`. `kept_to_go_through` gives the 20, the newest first.
  - `a_month_that_is_over_is_fetched_once`: go on from there in a new run, `fetched` empty: `Some("2026-01")` again, since January is not over. With `fetched` `["2026-01"]`: `None`, without `2025-12` being asked for. When the 20 are gone through and `fetched` is `["2026-01"]`: `Some("2025-11")`.
  - `a_month_is_kept_for_good_two_days_after_it_ended`: `keep_month` of `2026-01` on 2 February at noon, and the next run asks for it again. On 3 February at noon, and it does not.
  - `the_games_of_a_month_take_the_place_of_those_kept`: `keep_month` of `2026-01` with games A and B, then with B and C: `kept_to_go_through` gives B and C.
  - `a_run_gives_up_after_24_months_and_goes_on_from_there_the_next_time` (Review Focus 2): 30 months listed, each kept with one bullet game as it is asked for. The 25th call, with 24 in `fetched`, is `None`. In the next run, `fetched` empty, the first is the current month and the second is the 25th month back.
  - `only_the_months_of_the_period_are_asked_for`: with `from_month` `"2025-11"` and `to_month` `"2025-12"`: `Some("2025-12")`, then `Some("2025-11")`, then `None`.
  - `two_games_that_ended_in_the_same_instant_are_one` (Review Focus 5): `keep_month` with two games with the same `ended_at` is `Ok`, and one is kept. `save_gone_through` twice with the same time is `Ok`, and the screen has one game.
  - `removing_the_account_removes_what_is_kept`: after `keep_month` and `remove_account`, add the Account again: `kept_to_go_through` is empty, `next_month` asks for the month again, and `first_month` is `None`.

- [ ] **Step 2: Run them.** `cargo test --locked -p trainer --test selection`. Expected: does not compile, `FetchedGame` is not found.

- [ ] **Step 3: Implement.** `keep_month` writes in one transaction, and leaves out a second game with the same time (`ON CONFLICT DO NOTHING`), with this comment at the insert: `// shortcut: two games of an Account that ended in the same instant are one; key the games by what the site calls them if players miss games`.

- [ ] **Step 4: Run** `cargo test --locked -p trainer`. Expected: all pass.

- [ ] **Step 5: Commit.** `git commit -m "Decide which games a run takes, and keep the months of Chess.com"`

---

### Task 4: Let the sites give the Speed, and what a run asks for

**Files:**
- Modify: `src-tauri/src/games.rs`, `src-tauri/src/chess_com.rs`, `src-tauri/src/accounts.rs`
- Test: the `tests` modules of the same files

**Interfaces:**
- Consumes: `Speed`, `FetchedGame`, `LichessAsk` (Tasks 1 and 3).
- Produces:
  - `PlayedGame` gets `pub speed: Speed`, and `pub fn fetched(self) -> Option<FetchedGame>`: `None` without the time it ended.
  - `pub struct LichessAnswer { pub games: Vec<PlayedGame>, pub lines: usize }`. `lines` counts every game Lichess sent, also those left out.
  - `pub async fn fetch_from_lichess(client: &Client, account: &Account, ask: &LichessAsk, report: impl Fn(usize)) -> Result<LichessAnswer, LookupFailure>`. No games is `Ok` with none, unless a line could not be read: then `LookupFailure::Site`, as today.
  - `chess_com::months(client: &Client, account: &Account) -> Result<Vec<String>, LookupFailure>`: every month Chess.com lists, written `2026-12`, the newest first.
  - `chess_com::month(client: &Client, account: &Account, month: &str) -> Result<Vec<PlayedGame>, LookupFailure>`: the rated games of usual chess in it at every Speed, the newest first.
  - `accounts::lichess_joined(client: &Client, account: &Account) -> Result<Timestamp, LookupFailure>`: `createdAt` of the user, which is in milliseconds.
  - `chess_com::has_newest` and `MOST_NEW_MONTHS` are removed, with their tests.

- [ ] **Step 1: Write the failing tests.**

  In `games.rs`:
  - `the_address_asks_for_the_right_games` still holds for what Your Games asks: Blitz and Rapid, no times, 200 games give exactly `https://lichess.org/api/games/user/someone?max=200&rated=true&perfType=blitz,rapid&opening=true`.
  - `the_address_names_the_speeds_and_the_period`: `[Bullet, Daily]`, `since` 1000 ms, `until` 2000 ms, 22 games give `...?max=22&rated=true&perfType=ultraBullet,bullet,correspondence&opening=true&since=1000&until=2000`.
  - `a_game_has_the_speed_lichess_gives_it`: `ultraBullet` and `bullet` are `Bullet`, `correspondence` is `Daily`, `classical` is `Classical`. A game with a speed the app does not know is left out, and counted in `lines`.
  - `an_answer_without_games_is_no_failure`: an empty body is `Ok` with no games and `lines == 0`. A body with only an aborted game is `Ok` with no games and `lines == 1`.
  - Give the games in the existing tests a `speed`, as Lichess always sends one.

  In `chess_com.rs`:
  - `a_game_has_the_speed_chess_com_gives_it`: `bullet`, `blitz`, `rapid` and `daily` are read, each with its Speed. Another `time_class` is left out.
  - `only_rated_blitz_and_rapid_games_of_usual_chess_count` still holds for what Your Games collects, with `bullet` and `daily` left out there.
  - `every_month_is_listed_with_the_newest_first`: from addresses ending `/2025/11` and `/2026/01`: `["2026-01", "2025-11"]`. 30 months give 30. Your Games still looks through at most 24.

  In `accounts.rs`:
  - `lichess_says_when_the_account_was_made`: `{"id":"someone","createdAt":1290415680000}` gives that time. Without `createdAt`: `LookupFailure::Site`.

- [ ] **Step 2: Run them.** `cargo test --locked -p chess-trainer`. Expected: does not compile.

- [ ] **Step 3: Implement.**
  - Your Games asks Lichess with Blitz and Rapid, no times and `MOST_GAMES`, and turns an answer with no games into `LookupFailure::NoGames`, so it tells the player the same as before.
  - On Chess.com the reading keeps every Speed. What Your Games collects keeps Blitz and Rapid, before `is_enough` counts.
  - In `turning_points.rs`, keep the run compiling with what it had: ask Lichess for Blitz and Rapid, and read Chess.com through what Your Games uses. Task 5 replaces it.

- [ ] **Step 4: Run** `cargo test --locked -p chess-trainer` and `cargo clippy --locked --workspace --all-targets -- -D warnings`. Expected: all pass, no warnings.

- [ ] **Step 5: Commit.** `git commit -m "Read the speed of a game, and ask the sites for the games of a selection"`

---

### Task 5: Run through the games of the Selection

**Files:**
- Modify: `src-tauri/src/turning_points.rs`, `src-tauri/src/main.rs`
- Test: the `tests` module of `turning_points.rs`

**Interfaces:**
- Consumes: everything in Tasks 1, 3 and 4.
- Produces:
  - `#[tauri::command] pub fn set_selection(trainer: SharedTrainer, selection: Selection) -> Result<bool, Failure>`, registered in `main.rs`.
  - `Run` gets `limits: Vec<Limit>`, and `pub struct Limit { account: Account, month: String }`, camelCase: the oldest month fetched for an Account when the run fetched 24 months from Chess.com and still found fewer than 20 games.
  - `Progress` and the other fields of `Run` are as today.

What a run does:

1. Reads the Selection once. Everything after uses that one.
2. Takes its Accounts on the sites in `SITES`. With no Speed ticked it takes none.
3. For an Account on Lichess: if its first month is not known, asks `lichess_joined` and stores the month, where the player is. Then asks as `lichess_ask` says, picks with `to_go_through`, and asks again as `lichess_more` says, at most 3 requests in all.
4. For an Account on Chess.com: asks for the months and stores the earliest as the first month. Then, as long as `next_month` names one: fetches it and stores it with `keep_month`, before the next. A game without the time it ended is left out, and its month is kept all the same. Then takes `kept_to_go_through`.
5. Judges the games, the newest first, and stores each with its Speed before the next, as today.

All requests for an Account are one turn of `Sites::ask`, as today. A failure of the Trainer ends the run as a `Failure`, never as a failure of the site. The months that were kept before a failure or a cancel stay kept.

- [ ] **Step 1: Write the failing tests.** The loops take what fetches as closures, as `go_through` does today, so no test asks a site.

  - `lichess_is_asked_again_when_games_that_cannot_be_gone_through_fill_the_answer` (Review Focus 3): the first answer has 20 lines and 15 games. The second ask is for 25. It answers 25 lines with 20 games, and there is no third.
  - `lichess_is_asked_three_times_at_most`: every answer is full and has no games. Three asks, for 20, 40 and 60, and then no games and no failure.
  - `lichess_is_asked_once_when_the_answer_is_short`: 7 lines to an ask for 20.
  - `the_first_month_of_a_lichess_account_is_asked_for_once`: not asked when the Trainer knows it.
  - `chess_com_months_are_kept_one_at_a_time`: with a Trainer in memory and three months listed, the second fetch fails with `LookupFailure::NoConnection`. The first month is kept, and the Account has that failure.
  - `the_run_tells_how_far_back_it_came_when_it_gives_up` (Review Focus 2): 30 months with no game that fits give 24 fetches, no games, and a `Limit` with the 24th month back.
  - `nothing_is_asked_when_no_account_or_no_speed_is_ticked` (Review Focus 1): no fetch is called, and the run has no lookups.
  - `the_newest_game_is_gone_through_first`: replaces `the_newest_games_that_are_not_gone_through_come_oldest_first`.
  - `the_ui_gets_the_names_it_knows` also has `"limits":[{"account":{...},"month":"2024-02"}]`.
  - Remove `no_games_is_a_failure_only_before_any_is_gone_through`. An Account with no games that fit is no failure.

- [ ] **Step 2: Run them.** `cargo test --locked -p chess-trainer`. Expected: FAIL.

- [ ] **Step 3: Implement.** `MOST_GAMES`, `newest`, `to_go_through` and `fetch_newest` in this file go away. `find` gets a `FetchedGame`, and makes the `Game` the Trainer judges with no opening and no day, which finding Turning Points does not read.

- [ ] **Step 4: Run** `cargo test --locked -p chess-trainer`, `cargo test --locked -p trainer` and `cargo clippy --locked --workspace --all-targets -- -D warnings`. Expected: all pass, no warnings.

- [ ] **Step 5: Commit.** `git commit -m "Go through the games the player has chosen"`

---

### Task 6: Let the player choose on the page

**Files:**
- Create: `src/lib/GameSelection.svelte`, `src/lib/MonthRange.svelte`
- Modify: `src/lib/TurningPoints.svelte`, `src/lib/trainer.ts`, `src/lib/text.ts`, `README.md`, `docs/superpowers/specs/2026-12-28-turning-points-design.md`

**Interfaces:**
- Consumes: the command `set_selection`, the new fields of the screen and of the run (Tasks 2 and 5).
- Produces in `trainer.ts`:
  - `type Speed = "bullet" | "blitz" | "rapid" | "classical" | "daily"`
  - `interface Selection { accounts: Account[]; speeds: Speed[]; fromMonth: string | null; toMonth: string | null }`
  - `TurningPointsScreen` gets `selection: Selection`, `firstMonth: string | null`, `thisMonth: string`
  - `GoneThrough` gets `limits: { account: Account; month: string }[]`
  - `setSelection(selection: Selection): Promise<boolean>`
- `GameSelection.svelte` props: `accounts: Account[]`, `selection: Selection`, `firstMonth: string | null`, `thisMonth: string`, `disabled: boolean`, `onchange: (selection: Selection) => void`.
- `MonthRange.svelte` props: `first: string`, `last: string`, `from: string | null`, `to: string | null`, `disabled: boolean`, `onchange: (from: string | null, to: string | null) => void`.

The texts, in `text.ts`:

| Name | Text |
|---|---|
| `whichGames` | `Which games` |
| `selectionAccounts`, `selectionSpeed`, `selectionPeriod` | `Accounts`, `Speed`, `Period` |
| `speeds` | `Bullet`, `Blitz`, `Rapid`, `Classical (Lichess only)`, `Daily` |
| `periodFrom`, `periodTo` | `From`, `To` |
| `period(from, to)` | `All your games`, `March 2024 to now`, `Up to June 2025`, `March 2024 to June 2025` |
| `periodAfterFirstRun` | `You can choose a period after the first run, when the app knows how far back your games go.` |
| `goThroughGames(isFirst)` | `Go through 20 games`, and `Go through 20 more games` when games in the Selection are gone through |
| `goThroughHint` | `Takes the 20 newest games of each account that fit your choice and are not gone through. It takes a while, and what is done is kept if you cancel.` |
| `nothingTicked` | `Tick at least one account.` and `Tick at least one speed.` |
| `noNewGames` | `All games that fit your choice are gone through.` |
| `reachedLimit(account, month)` | `Looked back to March 2024 for anna on Chess.com. Press again to go further back.` |
| `turningPointsPrivacy` | `The games come from Lichess and Chess.com. This page fetches them only when you choose to go through games. It stores when each game ended and its speed, and the positions of the turning points with the moves and the day of the game. From Chess.com it also keeps your rated games: when each ended, its speed, your side, the result and the moves. All of it is on your computer until you remove the account. Opponents and links are not stored, and whole games from Lichess are not.` |

- [ ] **Step 1: The types and the texts.** `trainer.ts` and `text.ts` as above. `npm run check` fails until the page uses the new `goThroughGames`.

- [ ] **Step 2: `MonthRange.svelte`.** Two `<input type="range">` on one track, in whole months from `first` to `last`, each with its own label (`periodFrom`, `periodTo`) and the name of its month as `aria-valuetext`. The first cannot pass the second. It calls `onchange` when the player lets go (`onchange`, not `oninput`), with `null` for a handle at its far end. While the player drags, only the words beside it follow. A stored month outside `first` to `last` is shown as the handle at that end, and the words say no limit on that side. The handle that was not moved keeps the month it was given, also one outside the track: `onchange` passes it on unchanged.

- [ ] **Step 3: `GameSelection.svelte`.** A `<fieldset>` with the legend `whichGames`, and inside it one group each for Accounts, Speed and Period. One checkbox for each Account, named as elsewhere (`username on Site`), and one for each Speed in the order of the table. The period is `MonthRange` from `firstMonth` to `thisMonth`, or `periodAfterFirstRun` when `firstMonth` is `null`. Every change calls `onchange` with the whole Selection. Follow the checkboxes in `Settings.svelte` for the look.

- [ ] **Step 4: `TurningPoints.svelte`.** Show `GameSelection` when the player has an Account, also without the Engine, since it decides what the page shows. `disabled` while a run goes on. On a change: `setSelection`, then read the screen and the Exercises again, as when a run ends. The button is `aria-disabled` with `nothingTicked` beside it when no Account or no Speed is ticked (Review Focus 1). After a run, list `reachedLimit` for each of `run.result.limits`, and `noNewGames` only when there are none of them.

- [ ] **Step 5: Run** `npm run check` and `npm run build`. Expected: no errors, no warnings.

- [ ] **Step 6: `README.md`**, under **Turning points** and **Your games**. Say:
  - which games are fetched: those the player chose, 20 for each Account at a time
  - that on Chess.com whole months are fetched, at most 24 at a time, and a month that is over only once
  - that the rated games from Chess.com are kept on the computer: when each ended, its Speed, the player's side, the result and the moves
  - that games from Lichess are thrown away after the Engine has judged them
  - that the opponent, clocks and links are not stored, and that removing the Account removes it all
  - take out "newer than the last one gone through" and "up to 3"

- [ ] **Step 7: The turning points design.** Bring it in line: number 2 under What the player sees, Whole games under What is stored, number 7 under Assumptions, and "choosing which games to go through" under Left out, each with a link to the game selection design.

- [ ] **Step 8: Commit.** `git commit -m "Let the player choose which games turning points uses"`

---

### Task 7: Check it in the real app

**Files:** none, unless something is wrong.

- [ ] **Step 1: All checks**, at the same time: the five commands under Global Constraints. Expected: all pass.

- [ ] **Step 2: The real sites**, with the ignored network tests as today (`cargo test --locked -p chess-trainer -- --ignored`, and see `chess_com_gives_games` and `lichess_gives_games` for the form). Add one for each of: `chess_com::months` and `chess_com::month` of a known account, a `LichessAsk` with `[Bullet]` and a period in the past, and `lichess_joined`.

- [ ] **Step 3: The app**, on this computer, with `npm run tauri dev` and the owner's own database, which has an Account on each site. Check:
  - after the update, the old games are gone and the page offers a run
  - a run with the Selection from the start takes 20 games from Chess.com, reaching back into 2025, not 2
  - a second press takes the next 20 and fetches no month that is over again (watch the requests in the terminal, or add a line to the log while checking and remove it)
  - ticking Bullet alone shows no Turning Points until a run, and the run takes bullet games only
  - the slider appears after the first run, and a period in 2025 shows only games of 2025
  - unticking an Account hides its games at once, in the list and under Exercises
  - the keyboard reaches every checkbox and both handles

- [ ] **Step 4: Say what was seen**, with the numbers, and what was not checked.
