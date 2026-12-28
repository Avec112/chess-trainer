# Run in the Background Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The player chooses how many cores Stockfish may use, sees why a run takes time and how far it has come, and is told in the menu when it is done.

**Architecture:** The choice of cores is one more setting in the Trainer. `src-tauri/src/engine.rs` turns it into a number of threads for this computer, and the run gives it to the Engine again before every game. The run tells more in the `Progress` and `Run` it already sends. The menu reads the shared `run` in `src/lib/engine.svelte.ts`. No new thread, plugin or dependency: a run already goes on when the player leaves the page.

**Tech Stack:** Rust 2024, rusqlite, Tauri 2, Svelte 5, TypeScript. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-28-run-in-the-background-design.md`. Read it first, with its ten calls. It follows `2026-12-28-turning-points-design.md` and `2026-12-28-game-selection-design.md`, both built on this branch.

## Global Constraints

- Everything is in English. Terms follow `GLOSSARY.md`: Account, Selection, Turning Point, Exercise, Engine, Level, Line.
- Never change a released migration. Add one entry at the end of `MIGRATIONS`.
- The steps are **1, 2, 4 and 8**, none above half the threads of the computer, and always at least 1.
- From the start: the largest step that is not above what the app uses today, which is half the threads, at most **4**.
- Trying moves at a Turning Point (`judge_once`) keeps what the app uses today, whatever the player chose.
- The app never says "quiet" about a step. It names cores and time.
- No notice from the operating system. No pauses between positions. No sound.
- A run asks the sites exactly as before.
- Texts are short. Exact copy is given where the spec fixes it.
- Commits: one sentence in the imperative, like the others on the branch. No `Co-Authored-By` line.
- Checks, run the independent ones at the same time:
  `cargo fmt --all --check`, `cargo test --locked -p trainer`, `cargo test --locked -p chess-trainer`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `npm run check`, `npm run build`.

## Review Focus

Each has its test in the task named, or is checked by hand where the page has no test harness.

1. **A stored choice the computer cannot give.** The database is moved to a computer with fewer threads, or holds 0 or 3: the Engine gets the largest step that fits, and the page shows that one chosen. (Task 2)
2. **A game with no move the Trainer can read.** The Trainer never tells a total of 0, and the page does not divide by it, so the bar cannot become `NaN`. (Task 1, Task 5)
3. **Several Accounts.** The time left is unknown again for the first game of the next Account, and never carried over. (Task 3)
4. **The Engine refuses its new threads between games.** The run ends as when the Engine gives up, and what was done is kept. (Task 3)
5. **The player is on Turning points when the run ends, or cancels it.** The menu says nothing afterwards. (Task 5, by hand)

---

### Task 1: What the Trainer keeps and tells

**Files:**
- Modify: `crates/trainer/src/storage.rs` (last in `MIGRATIONS`; two functions beside `update_checks_on`)
- Modify: `crates/trainer/src/lib.rs` (beside `set_level`; `turning_points()` at `shows_unnamed`)
- Modify: `crates/trainer/src/turning_point.rs` (`Judge`, `turning_points`)
- Test: `crates/trainer/tests/settings.rs`, `crates/trainer/tests/turning_points.rs`

**Interfaces:**
- Produces:
  - `Trainer::engine_cores(&self) -> Result<Option<u32>, TrainerError>`: `None` until the player chooses.
  - `Trainer::set_engine_cores(&mut self, cores: u32) -> Result<(), TrainerError>`
  - `Trainer::shown(&self, found: &[TurningPoint]) -> Result<usize, TrainerError>`: how many of them the page shows at the player's Level.
  - `Judge::reached(&mut self, _step: usize, _steps: usize) {}`: a method with an empty default, so no other `Judge` changes.

- [ ] **Step 1: Write the failing tests**

In `tests/settings.rs`, in the form of the test of `update_checks_on` there:

```rust
#[test]
fn the_cores_of_the_engine_are_not_chosen_until_the_player_does() {
    // open a Trainer on a file as the neighbouring tests do
    assert_eq!(first.engine_cores().unwrap(), None);
    first.set_engine_cores(2).unwrap();
    // open it again
    assert_eq!(second.engine_cores().unwrap(), Some(2), "remembered");
}
```

The test there that upgrades an old database must also find `None` afterwards.

In `tests/turning_points.rs`, with a `Judge` that records what `reached` is given, around the judge the file already uses for a game with a Turning Point:

```rust
#[test]
fn a_judge_is_told_how_far_the_game_has_come() {
    // let steps: Vec<(usize, usize)> = what `reached` was given
    assert!(steps.len() > 2);
    assert!(steps.iter().all(|&(step, of)| of > 0 && step <= of));
    assert!(steps.windows(2).all(|pair| pair[0].0 <= pair[1].0), "never backwards");
    assert_eq!(steps.windows(2).filter(|pair| pair[0].1 != pair[1].1).count(), 0, "one total");
}

#[test]
fn a_game_without_moves_never_tells_a_total_of_none() {
    // a Game with `moves: ""`
    assert!(steps.iter().all(|&(step, of)| of > 0 && step <= of));
}

#[test]
fn a_beginner_is_shown_only_the_turning_points_with_a_name() {
    // found: two Turning Points, one with `gain: None`
    // Level::Beginner
    assert_eq!(trainer.shown(&found).unwrap(), 1);
    trainer.set_level(/* any other Level */).unwrap();
    assert_eq!(trainer.shown(&found).unwrap(), 2);
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked -p trainer --test settings --test turning_points`
Expected: does not compile, `engine_cores`, `shown` and `reached` are missing.

- [ ] **Step 3: Implement**

- Migration, last: `ALTER TABLE settings ADD COLUMN engine_cores INTEGER`, with a comment that it is empty until the player chooses.
- `turning_points` in `turning_point.rs` goes over the game twice. With `n` positions it calls `judge.reached(index, 2 * n)` before each position of the first pass, and `judge.reached(n + ply, 2 * n)` before each move of the second.
- `Trainer::shown` and `shows_unnamed` in `turning_points()` use one rule, written once.

- [ ] **Step 4: Run the tests**

Run: `cargo test --locked -p trainer`
Expected: all pass. Two tests in `tests/your_games.rs` rewind the database: they must also undo the new migration, as they do for the one before it.

- [ ] **Step 5: Commit**

`git commit -m "Keep the player's choice of cores, and tell how far a game has come"`

---

### Task 2: The Engine takes the cores it is given

**Files:**
- Modify: `src-tauri/src/engine.rs` (`MOST_THREADS`, `Engine::start`)
- Modify: `src-tauri/src/stockfish.rs` (`EngineStatus`, `engine`)
- Modify: `src-tauri/src/turning_points.rs` (`judge_once`, `start_engine`)
- Modify: `src-tauri/src/main.rs` (the command and `generate_handler!`)

**Interfaces:**
- Consumes: `Trainer::engine_cores`, `Trainer::set_engine_cores` (Task 1).
- Produces, in `engine.rs`:
  - `pub fn computer_threads() -> usize`: `available_parallelism`, 1 if unknown.
  - `pub fn steps(threads: usize) -> Vec<usize>`
  - `pub fn threads_for(chosen: Option<u32>, threads: usize) -> usize`
  - `Engine::start(program: &Path, threads: usize) -> io::Result<Self>`
  - `Engine::set_threads(&mut self, threads: usize) -> io::Result<()>`: asks nothing of the program when the number is the one it has.
- Produces, to the page: `EngineStatus` gets `threads: usize` (of the computer), `cores: usize` (what a run uses now) and `steps: Vec<usize>`; the command `set_engine_cores(cores: u32) -> Result<(), Failure>`.

- [ ] **Step 1: Write the failing tests**

In `engine.rs`:

```rust
#[test]
fn the_steps_stay_within_half_the_threads() {
    assert_eq!(steps(24), [1, 2, 4, 8]);
    assert_eq!(steps(12), [1, 2, 4]);
    assert_eq!(steps(6), [1, 2]);
    assert_eq!(steps(4), [1, 2]);
    assert_eq!(steps(3), [1]);
    assert_eq!(steps(1), [1]);
}

#[test]
fn the_engine_gets_a_step_the_computer_has() {
    // Not chosen: what the app used before, rounded down to a step.
    assert_eq!(threads_for(None, 24), 4);
    assert_eq!(threads_for(None, 6), 2);
    assert_eq!(threads_for(None, 2), 1);
    assert_eq!(threads_for(Some(8), 24), 8);
    assert_eq!(threads_for(Some(1), 24), 1);
    // A choice from another computer, or one that is no step.
    assert_eq!(threads_for(Some(8), 4), 2);
    assert_eq!(threads_for(Some(3), 24), 2);
    assert_eq!(threads_for(Some(0), 24), 1);
}
```

And one beside the other `stockfish_*` tests, ignored as they are, with the program from `STOCKFISH`:

```rust
#[test]
#[ignore = "needs Stockfish"]
fn stockfish_takes_a_new_number_of_threads() {
    // start with 1 thread, then:
    engine.set_threads(2).unwrap();
    engine.set_threads(2).unwrap();
    assert!(!engine.judge(START, 10_000, 1).unwrap().is_empty());
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked -p chess-trainer engine::`
Expected: does not compile.

- [ ] **Step 3: Implement**

- `Engine::start` sets the threads it is given instead of working them out. `set_threads` sends `setoption name Threads value N` and waits for `readyok`, as `start` does.
- `judge_once` starts with `threads_for(None, computer_threads())`.
- `start_engine` takes the number of threads. `go_through_games` gives it `threads_for(trainer.engine_cores()?, computer_threads())`.
- `EngineStatus`: `threads = computer_threads()`, `steps = steps(threads)`, `cores = threads_for(stored, threads)`.
- The command stores what it is given. `threads_for` makes any number safe when it is read.

- [ ] **Step 4: Run the tests**

Run: `cargo test --locked -p chess-trainer` and, with `STOCKFISH` set to a Stockfish 19 if the computer has one, `cargo test --locked -p chess-trainer stockfish_takes -- --ignored`
Expected: all pass. Say in the report if the ignored test was not run.

- [ ] **Step 5: Commit**

`git commit -m "Let the Engine use the cores the player chose"`

---

### Task 3: The run tells more, and follows a new choice from the next game

**Files:**
- Modify: `src-tauri/src/turning_points.rs` (`Progress`, `Run`, `go_through_games`, `go_through_accounts`, `go_through`, `find`, `EngineJudge`, `judge_once`)

**Interfaces:**
- Consumes: `Judge::reached`, `Trainer::shown`, `Trainer::engine_cores` (Task 1); `Engine::set_threads`, `threads_for`, `computer_threads` (Task 2).
- Produces, as JSON in camelCase:
  - `Progress` gets `step: usize`, `steps: usize` (how far within the game, both 0 until the Engine has begun on it) and `seconds_left: Option<u64>`.
  - `Run` gets `turning_points: usize`: those found in this run that the page shows at the player's Level.
- Inside the file: `fn seconds_left(elapsed: Duration, done: usize, games: usize) -> Option<u64>`, and `judge` in `go_through_accounts` returns a struct `Judged { games: usize, turning_points: usize, is_stopped: bool }` in place of the pair.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn the_time_left_is_worked_out_from_the_games_that_are_done() {
    let minute = Duration::from_secs(60);
    assert_eq!(seconds_left(minute, 0, 20), None, "not before one is done");
    assert_eq!(seconds_left(minute, 1, 20), Some(19 * 60));
    assert_eq!(seconds_left(10 * minute, 10, 20), Some(600));
    assert_eq!(seconds_left(minute, 20, 20), Some(0));
}
```

Extend the tests in the file that drive `go_through` and `go_through_accounts` with made-up `find`, `save` and `judge`:

- `progress_is_written_as_the_page_reads_it` (the one that asserts the JSON of `Progress`): the JSON holds `"step":3,"steps":80,"secondsLeft":300`, and `"secondsLeft":null` when unknown.
- `a_run_counts_the_turning_points_it_found`: two Accounts whose `judge` gives 3 and 4 give `run.turning_points == 7`.
- `the_time_left_starts_over_for_the_next_account`: the first progress of a game that is the first of its Account has `seconds_left == None`, also for the second Account.
- In `a_run_ends_when_the_engine_gives_up`: the games done before it gave up still count, and so do their Turning Points.

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked -p chess-trainer turning_points::`
Expected: does not compile.

- [ ] **Step 3: Implement**

- `EngineJudge` gets a third field, a closure that `reached` calls. `judge_once` gives it one that does nothing.
- Before each game the run reads `engine_cores` and calls `Engine::set_threads`. If that fails, it is the Engine giving up (`Stopped`).
- The time left is worked out once, when a game begins, from the time since the Engine began on the first game of this Account, and is the same in every `Progress` of that game. Worked out again within a game it would grow.
- A `Progress` is sent when a game begins (`step` and `steps` 0) and for every `reached`.
- `Run.turning_points` adds `Trainer::shown` of what each game gave, for the games that were stored.

- [ ] **Step 4: Run the tests**

Run: `cargo test --locked -p chess-trainer` and `cargo clippy --locked --workspace --all-targets -- -D warnings`
Expected: all pass, no warnings.

- [ ] **Step 5: Commit**

`git commit -m "Tell how far a run has come within a game, how long is left and what it found"`

---

### Task 4: The choice of cores under Settings

**Files:**
- Modify: `src/lib/trainer.ts` (`EngineState`, a new `setEngineCores`)
- Modify: `src/lib/engine.svelte.ts` (a new `setEngineCores(cores, onfail)` that stores and then calls `refreshEngine`)
- Modify: `src/lib/Settings.svelte` (under `text.engine`, when the Engine is installed)
- Modify: `src/lib/TurningPoints.svelte`, `src/App.svelte` (the line beside the button, and a prop `onsettings` that opens Settings)
- Modify: `src/lib/text.ts`
- Modify: `README.md` (line 92 says "with half the cores of the processor, at most 4")

**Interfaces:**
- Consumes: `EngineStatus.threads`, `.cores`, `.steps` and the command `set_engine_cores` (Task 2).
- Produces: `EngineState` gets `threads: number`, `cores: number`, `steps: number[]`.

- [ ] **Step 1: The texts, exactly**

For a computer with 24 threads, with 4 chosen:

```
How hard may Stockfish work? Your computer has 24 cores.
( ) 1 core    takes about 8 times as long
( ) 2 cores   about 4 times as long
(•) 4 cores   about twice as long
( ) 8 cores   fastest
Fewer cores make less heat. Whether the fan stays quiet depends on your computer.
```

- The time is the fastest step of this computer divided by the step: `fastest` for 1, `about twice as long` for 2, `about N times as long` above. The first row of the list begins with `takes`.
- With one step there is no choice and no line about heat, only: `Stockfish uses 1 core. Your computer has 2.`
- While a run goes, under the choice: `A change counts from the next game.`
- Beside the button on Turning points: `Uses 4 of your 24 cores.` followed by a button that looks like a link, `Change`, which opens Settings. With one step, the sentence alone.

- [ ] **Step 2: Implement**

Radio buttons in a `fieldset` whose `legend` is the question, like the other groups of choices in `Settings.svelte`. The one checked is `engine.state.cores`. The README sentence becomes: Stockfish judges the games on your computer, one at a time, with the number of cores you choose under **Settings > Chess engine**, at most half of them.

- [ ] **Step 3: Check**

Run: `npm run check` and `npm run build`
Expected: 0 errors, 0 warnings.

- [ ] **Step 4: Commit**

`git commit -m "Let the player choose how many cores Stockfish uses"`

---

### Task 5: Progress that moves, why it takes time, and the menu

**Files:**
- Modify: `src/lib/trainer.ts` (`GoingThrough`, `GoneThrough`)
- Modify: `src/lib/engine.svelte.ts` (`run` gets `isSeen: boolean`)
- Modify: `src/lib/TurningPoints.svelte` (the bar, `progressLabel`, the hint)
- Modify: `src/lib/Menu.svelte`
- Modify: `src/lib/text.ts`

**Interfaces:**
- Consumes: `Progress.step`, `.steps`, `.secondsLeft` and `Run.turningPoints` (Task 3).
- Produces: `GoingThrough` gets `step: number`, `steps: number`, `secondsLeft: number | null`; `GoneThrough` gets `turningPoints: number`.

- [ ] **Step 1: The texts, exactly**

- The line under the bar: `Game 7 of 20 · about 5 minutes left`, and `Game 7 of 20` while the time is not known. With several Accounts the Account comes first, as `text.gameNumber` does today. Under 90 seconds it is `about a minute left`, otherwise minutes rounded.
- `text.goThroughHint` becomes: `Takes the 20 newest games of each account that fit your choice and are not gone through. Stockfish looks at every move, so it takes some minutes. You can train lines and exercises meanwhile, and the menu tells when it is done. Moves you try at a turning point are not judged until then. What is done is kept if you cancel.`
- In the menu, as small text under `Exercises`:
  - during a run: `going through games, 7 of 20`, and `going through games` while the games are fetched or the run starts;
  - after a run with `turningPoints > 0`, no Account that failed and `engineFailed` false: `12 new turning points` (`1 new turning point`);
  - after any other run that the player did not cancel: `games gone through`;
  - nothing after the player's own Cancel, and nothing once `run.isSeen` is true.

- [ ] **Step 2: Implement**

- The bar: `max` is `games`, `value` is `game - 1 + (steps > 0 ? step / steps : 0)`.
- `goThroughGames` in `engine.svelte.ts` sets `run.isSeen = false` just before it stores the result. `TurningPoints.svelte` sets it `true` in an effect that reads `run.result`, so it is true when the page is opened and when a run ends while it is open.
- `Menu.svelte` imports `run` and needs no new prop. The words during a run are not announced. The words after a run are in an element with `role="status"` that is in the page before they arrive, so a screen reader says them once.

- [ ] **Step 3: Check**

Run: `npm run check` and `npm run build`
Expected: 0 errors, 0 warnings.

- [ ] **Step 4: Commit**

`git commit -m "Show how far a run has come, and say in the menu when it is done"`

---

### Task 6: All of it together

**Files:** none, unless a check finds a fault.

- [ ] **Step 1:** Run every check in Global Constraints, the independent ones at the same time. Expected: all pass.
- [ ] **Step 2:** With `STOCKFISH` set to a Stockfish 19, run `cargo test --locked -p chess-trainer -- --ignored stockfish_`. Expected: all pass. If the computer has none, say so and do not fetch one.
- [ ] **Step 3:** The page with a made-up backend in a headless browser, as for the Selection (see `.superpowers/sdd/2026-12-28-game-selection/progress.md`, Task 7): Settings with 24, 6 and 2 threads; the page during a run, with one and two Accounts; the menu during a run, after a run with 12, with 0, with a failed Account, and after Cancel. Best effort, at most half an hour. Do not touch the owner's database.
- [ ] **Step 4:** Report what nobody has seen in the real window, for the owner to try: a real run with the fan, changing cores while it goes, and leaving the page until the menu tells.
