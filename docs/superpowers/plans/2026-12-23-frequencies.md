# Move Frequencies Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The app knows how often opponents at the player's Level play each reply, shows it in the move tree, practises common Lines more often, and shows an Opening's typical position when it is chosen.

**Architecture:** A maintainer's tool counts moves in a Lichess dump and writes `content/frequencies.toml`, which is built into the app. The Trainer reads it, stores the player's Level, and returns a *guide* for an Opening: its opponent replies in display order, with what to show next to each. The UI renders the guide.

**Tech Stack:** Rust 2024, `cozy-chess`, `serde`, `toml`, `rusqlite`; Tauri 2; Svelte 5 with TypeScript. No new dependencies in the app.

**Spec:** `docs/superpowers/specs/2026-12-23-common-moves-design.md`, part A. `begins` (where an Opening begins) is left to part B, the first to use it. The numbers it needs are in this part's file.

## Global Constraints

- All code, comments and commit messages in English. No `Co-Authored-By` line in commits.
- Terms follow `GLOSSARY.md`. All text the player sees is in `src/lib/text.ts`.
- All rules live in `crates/trainer` and are tested through the public interface of `Trainer`. The UI has no automated tests.
- The app works offline. The tool and the dumps are never shipped.
- Database migrations are append-only. Progress and settings from 0.1.2 are kept.
- Levels, by Lichess rating of **both** players: Beginner 600-1099, Improving 1100-1499, Experienced 1500-1999. Bullet is left out.
- A position with fewer than 100 games at a Level has no number there.
- Checks for every task: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`, `npm run check`.

## Review Focus

1. The most common reply is not in our Lines (London, 2...Nc6): no other reply may be called "Most common". (Task 2)
2. A new Line is added before the numbers are counted again: its replies come last, without a number, and nothing fails. (Task 2)
3. A database from 0.1.2 is opened: progress is kept and the Level is Beginner. (Task 1)
4. A Line whose replies are very rare: it can still be chosen in Practice. (Task 3)
5. Games with ratings missing, a `?` rating, clock comments, or that end after two moves: the tool skips or counts them without stopping. (Task 5)

## Files

| File | Responsibility |
|---|---|
| `crates/trainer/src/frequencies.rs` (new) | `Level`, reading `frequencies.toml`, the share of a reply |
| `crates/trainer/src/guide.rs` (new) | `Guide` and `Reply`: order and marks for one Opening |
| `crates/trainer/src/{lib,storage,content}.rs` | setting, wiring, `shows` |
| `crates/count-moves/` (new) | the maintainer's tool |
| `content/frequencies.toml` (new, generated) | the numbers |
| `src/lib/{Browse,MoveTree,Settings}.svelte`, `src/App.svelte`, `src/lib/{trainer,text}.ts` | showing it |

---

### Task 1: The Level setting

**Files:** Create `crates/trainer/src/frequencies.rs`. Modify `crates/trainer/src/{lib,storage}.rs`, `GLOSSARY.md`. Test `crates/trainer/tests/settings.rs`.

**Interfaces — Produces:**
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level { #[default] Beginner, Improving, Experienced }
impl Trainer {
    pub fn level(&self) -> Result<Level, TrainerError>;
    pub fn set_level(&mut self, level: Level) -> Result<(), TrainerError>;
}
```

- [ ] **Step 1: Failing tests** in `settings.rs`:
  - `the_level_is_beginner_until_the_player_changes_it`: a new Trainer gives `Level::Beginner`; after `set_level(Level::Improving)`, a reset and a restart on the same file, it gives `Level::Improving`.
  - `progress_from_before_levels_is_kept`: with `rusqlite` as a dev-dependency (same version and features as the dependency), create a database with the first five entries of `MIGRATIONS` written out in the test, `user_version = 5`, and `italian-philidor` in `learned_line` due 2026-01-02. Opening it gives `learned_lines() == ["italian-philidor"]` and `Level::Beginner`.
- [ ] **Step 2:** `cargo test -p trainer --test settings` fails to compile: no `Level`.
- [ ] **Step 3: Implement.** Append the migration `ALTER TABLE settings ADD COLUMN level TEXT NOT NULL DEFAULT 'beginner'`. Store the same names as serde uses. An unknown name is a `TrainerError::Database`, made like the date error in `Storage::schedule`.
- [ ] **Step 4:** The tests pass.
- [ ] **Step 5:** Add to `GLOSSARY.md` under Training: **Level** (the strength of the opponents the player expects, as a range of Lichess ratings; avoid: rating, difficulty) and **Frequency** (how often opponents at a **Level** play a move in a position; avoid: popularity). Commit: `Let the player choose a Level`.

### Task 2: Frequencies and the guide

**Files:** Modify `crates/trainer/src/{frequencies,lib}.rs`, `crates/trainer/tests/common/mod.rs`. Create `crates/trainer/src/guide.rs`, `crates/trainer/tests/guide.rs`.

**Interfaces**
- Consumes: `Level` from Task 1.
- Produces:
```rust
#[serde(rename_all = "camelCase")]
pub struct Guide {
    /// Every opponent reply in the tree. Replies to the same position are in display order.
    pub replies: Vec<Reply>,
    /// The ids of all Lines, in the order the tree shows them.
    pub lines: Vec<String>,
}
#[serde(rename_all = "camelCase")]
pub struct Reply { pub node: usize, pub most_common: bool, pub percent: Option<u32> }

impl Trainer {
    pub fn guide(&self, opening_id: &str) -> Result<Guide, TrainerError>; // UnknownOpening
    /// `frequencies` is the content of frequencies.toml. Without it, no reply has a number.
    pub fn with_content(environment: Environment, files: &[&str], frequencies: Option<&str>)
        -> Result<Self, TrainerError>;
}
// crate-private, for Task 3
impl Frequencies { fn share(&self, level: Level, moves_before: &str, san: &str) -> Option<f64>; } // 0.0..=1.0
```
`Trainer::open` passes `None` until Task 5.

**The file.** Moves have no check or mate signs. A key is the moves from the starting position, separated by spaces (`""` is the starting position). Each position holds its moves in our trees, plus the most common move even if it is not in them:
```toml
source = "Lichess rated games, November 2026 (CC0)"
games = { beginner = 100, improving = 200, experienced = 300 }
[positions."e4 e5 Nf3"]
beginner = { games = 5600, moves = { Nc6 = 3136, Nf6 = 784, d6 = 616 } }
```

**Rules**
- Replies to one position are sorted by share, highest first. Replies without a number keep the order of the Opening's file and come last.
- `lines` follows a depth-first walk of the tree in that order.
- Beginner: `percent` is always `None`. `most_common` is true for a reply when the position has two or more replies in our tree **and** it is the most common of all moves in the file for that position.
- Improving and Experienced: `percent` is the share rounded to a whole number, for every opponent reply with a number. `most_common` is always false.

- [ ] **Step 1: Failing tests** in `guide.rs`. The content is `opening("white", &[("c5", "e4 c5 Nf3"), ("e5", "e4 e5 Nf3"), ("d5", "e4 d5 exd5")])`. Replies are compared by SAN through the tree.
  - `replies_come_in_order_of_frequency`: with `e5 = 570, c5 = 60, d5 = 120, games = 1000`, replies are `e5, d5, c5` and `lines` is `["e5", "d5", "c5"]`.
  - `a_beginner_sees_a_mark_and_no_numbers`: only `e5` has `most_common`, and every `percent` is `None`.
  - `other_levels_see_percentages_and_no_mark`: at Improving, with the same numbers there, percentages are `57, 12, 6`.
  - `nothing_is_most_common_when_the_most_common_reply_is_missing`: with `e6 = 700` added, no reply is marked.
  - `replies_without_numbers_come_last`: with `d5` missing from the file, the order is `e5, c5, d5` and `d5` has `percent: None` at Improving.
  - `fewer_than_100_games_give_no_numbers`: with `games = 99`, the order is that of the Opening's file, without marks or percentages. With `games = 100`, there are numbers.
  - `a_single_reply_is_not_marked_for_a_beginner`: for `opening("white", &[("a", "e4 e5 Nf3")])`, no mark.
  - `without_frequencies_the_guide_follows_the_file` and `the_guide_of_an_unknown_opening_is_an_error`.
- [ ] **Step 2:** `cargo test -p trainer --test guide` fails to compile.
- [ ] **Step 3: Implement.** Compare SAN without `+` and `#`. Unknown positions in the file are ignored. A malformed file is `ContentError::Malformed`. Give `common/mod.rs` a helper `trainer_with_frequencies(files: &[&str], frequencies: &str) -> Trainer`.
- [ ] **Step 4:** `cargo test -p trainer` passes.
- [ ] **Step 5:** Commit: `Order an opening's replies by how common they are`.

### Task 3: Practise common Lines more often

**Files:** Modify `crates/trainer/src/lib.rs` (`start_opening_practice`). Test `crates/trainer/tests/practice_opening.rs`.

**Interfaces — Consumes:** `Frequencies::share` from Task 2.

**The weight.** A Line's share is the product of the shares of its opponent replies at the player's Level, where a reply without a number counts as 1. Its frequency factor is `1 + round(4 * share / highest share among the Learned Lines in the Opening)`, so 1 to 5. The weight is `(1 + wrong_moves) * factor`.

- [ ] **Step 1: Failing test** `common_lines_are_chosen_more_often`: two Learned Lines, `e4 e5 Nf3` with `e5 = 900` and `e4 c5 Nf3` with `c5 = 100` of 1000 games. In 120 rounds, the first is chosen 85 to 112 times (5 to 1 is about 100) and the second at least once.
- [ ] **Step 2: Failing test** `a_very_rare_line_is_still_chosen`: with `c5 = 1` of 1000, the second Line is chosen at least once in 120 rounds.
- [ ] **Step 3:** The first test fails, since both are now equally likely.
- [ ] **Step 4: Implement**, and let the existing tests about Wrong Moves use the shipped Opening files without frequencies, so that they still test one thing. Their expected values do not change.
- [ ] **Step 5:** `cargo test -p trainer` passes. Commit: `Practise common lines more often`.

### Task 4: The typical position

**Files:** Modify `crates/trainer/src/content.rs`, all eight files in `content/`, `crates/trainer/tests/common/mod.rs` (`shows = 1`). Test `reject_content.rs`, `shipped_content.rs`.

**Interfaces — Produces:** `pub shows: usize` on `Opening`: how many half-moves into its first Line the typical position is. Required in each Opening file.

| Opening | `shows` | Position after |
|---|---|---|
| italian-game | 5 | 3. Bc4 |
| ruy-lopez | 5 | 3. Bb5 |
| queens-gambit | 3 | 2. c4 |
| london-system | 3 | 2. Bf4 |
| kings-pawn-game | 2 | 1...e5 |
| scandinavian-defense | 2 | 1...d5 |
| caro-kann-defense | 2 | 1...c6 |
| queens-pawn-game | 2 | 1...d5 |

- [ ] **Step 1: Failing tests.** `reject_content.rs`: `shows = 0`, and one more than the moves in the first Line, are rejected with `opening {id}: shows a position that is not in its first line`. `shipped_content.rs`: `every_opening_shows_its_typical_position` checks the SAN at `lines[0].path[shows]` against the table.
- [ ] **Step 2:** They fail.
- [ ] **Step 3: Implement** with `ContentError::UnknownPosition { opening: String }`.
- [ ] **Step 4:** `cargo test -p trainer` passes. Commit: `Give each opening a typical position`.

### Task 5: The counting tool and the numbers

**Files:** Create `crates/count-moves/{Cargo.toml,src/main.rs,src/lib.rs,tests/count.rs}`, `content/frequencies.toml`. Modify `Cargo.toml` (member), `.github/workflows/ci.yml` (`cargo test --locked -p trainer -p count-moves`), `crates/trainer/src/lib.rs` (`open` includes the file), `README.md`.

**Interfaces**
- Consumes: `Trainer::openings`, `Trainer::opening`, `Opening::tree`, `Level`.
- Produces:
```rust
pub fn count(pgn: impl BufRead, openings: &[Opening]) -> io::Result<Counts>;
impl Counts {
    pub fn to_toml(&self, source: &str) -> String;       // positions sorted by key, moves by count
    pub fn gaps(&self, opening: &Opening) -> Vec<Gap>;    // at Beginner, most common first, at most 15
}
pub struct Gap { pub moves: String, pub percent: f64 }
```
Use: `zstd -dc dump.pgn.zst | cargo run --release -p count-moves -- "<source>" > content/frequencies.toml`. The gaps go to stderr.

**Rules.** Count only positions in our trees where the opponent is to move, from every game that starts with the same moves. Moves in another order are another position. Comments, move numbers and `?!` are removed. A gap's percent is the product of the shares of the opponent's replies on the way, times that of the missing reply. The dump is cut off in the middle when only its start is downloaded: an incomplete last game is ignored.

- [ ] **Step 1: Failing tests** in `count.rs`, on PGN text in the test with the tags `Event`, `WhiteElo`, `BlackElo`:
  - `counts_replies_at_each_level`: ratings 1099/600 count as Beginner, 1100/1499 as Improving, 1999/1500 as Experienced. 1099/1100, 599/700 and 2000/1900 count nowhere.
  - `bullet_is_left_out`: `Rated Bullet game` and `Rated UltraBullet game`. `Rated Blitz game` counts.
  - `odd_games_do_not_stop_the_count`: a missing rating, a `?` rating, `{ [%clk 0:03:00] }` comments, a game of two half-moves, and a last game cut off in its tags.
  - `the_most_common_move_is_kept_even_if_it_is_not_in_our_lines`.
  - `gaps_are_listed_by_how_often_a_player_meets_them`.
  - `the_trainer_reads_what_the_tool_writes`: `to_toml` is accepted by `Trainer::with_content`, and `guide` has the expected order.
- [ ] **Step 2:** They fail. **Step 3: Implement.** **Step 4:** They pass.
- [ ] **Step 5: Count.** Take the first 1.5 GB of `https://database.lichess.org/standard/lichess_db_standard_rated_2026-11.pgn.zst` with `curl -r 0-1499999999`, outside the repository. Check against the design's own measurement, within 2 percentage points at Beginner: after `e4`, `e5` is 57% and `c5` is 6%.
- [ ] **Step 6:** Let `Trainer::open` include the file. Add to `shipped_content.rs`: `every_opening_has_numbers` (at Improving, the first opponent reply in every Opening has a `percent`).
- [ ] **Step 7:** Describe the tool in README under Development, including when to run it: after adding Lines. Commit: `Count how often each reply is played`.

### Task 6: Show it

**Files:** Modify `src-tauri/src/main.rs`, `src/lib/{trainer,text}.ts`, `src/lib/{Browse,MoveTree,Settings}.svelte`, `src/App.svelte`.

**Interfaces — Consumes:** `Trainer::{guide, level, set_level}`, `Opening::shows`. Commands: `guide(openingId)`, `level()`, `set_level(level)`.

- [ ] **Step 1: Shell and types.** Add the three commands, and `Guide`, `Reply`, `Level` and `shows` to `trainer.ts`.
- [ ] **Step 2: Choosing an Opening** loads the Opening and its guide together. The board starts at `shows`, or at the end of the Line if that is shorter. Back, Forward and the arrow keys work as before from there. Coming back from a session also starts there.
- [ ] **Step 3: Move tree.** Show replies in the guide's order. Up and down step through Lines in `guide.lines` order. After a reply: `Most common`, or its percentage in the muted colour, and `<1%` for 0. Nothing in Learn or Practice.
- [ ] **Step 4: Settings.** Between Sound and Updates: heading `Level`, the text `Shows how opponents at this level usually reply, and practices common replies more often.`, and a select with `Beginner (Lichess rating below 1100)`, `Improving (1100 to 1499)` and `Experienced (1500 and up)`.
- [ ] **Step 5: Credits.** Add `How often moves are played`, `Rated games from Lichess, in the public domain (CC0)`, `https://database.lichess.org/`, also in `CREDIT_PAGES`.
- [ ] **Step 6: Try it** in a packaged app: every Opening opens on its typical position; the London does not mark 2...Nf6 as most common; changing Level changes the tree; the Level survives a restart; up and down follow the tree.
- [ ] **Step 7:** Commit: `Show how common each reply is`.
