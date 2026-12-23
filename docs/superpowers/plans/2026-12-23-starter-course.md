# Starter Course, First Half: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The app suggests one Line at a time from three course Openings, as long as the player's Level calls for.

**Architecture:** All rules stay in `crates/trainer`. A new module `plan.rs` takes a snapshot of what is learned and what the settings allow, and answers every question about it: how long a Line is now, which Lines are the same, and what to learn next. `Trainer` asks it, and the UI renders the answers through `Guide`, `OpeningSummary` and `StartScreen`.

**Tech Stack:** Rust 2024, rusqlite, toml, Tauri 2, Svelte 5, TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-23-common-moves-design.md`, part B. The second half (new Lines, "1. e4 against other replies", "Your setup") gets its own plan.

## Global Constraints

- Terms follow `GLOSSARY.md`. Code, comments, commits and docs are in English.
- Course, in order: `italian-game`, `scandinavian-defense`, `queens-pawn-game`.
- Limits: Beginner / A little: 5 Lines per Opening, 8 half-moves. Improving / More: 10 and 10. Experienced / Everything: no limits.
- A Line is cut at the player's last move within the limit: 7 and 9 for White, 8 and 10 for Black.
- "How much to learn": Follow my level (default), A little, More, Everything.
- The length limit applies to every Opening, also outside the course. No Opening is hidden or locked.
- Never change a released migration. Add one. Rows from before it count as learned to the end.
- Line ids never change. The app works offline.
- Test first. Commit locally per task, without `Co-Authored-By`. No push, release or opening of the app without the owner's word.

## Decisions the spec leaves open

- **Learning again never gets shorter.** Learn goes to the limit or as far as the Line is already learned, whichever is longer, since Practice asks for all of it.
- **Learning the rest** starts from the first move, and makes the Line Due the next day, since the new moves are as fresh as a new Line.
- **Same Lines.** When Lines are equal within the limit and one is learned no further than that, the others count as learned too, and starting any of them starts that one. This keeps the same moves from being repeated twice.
- **Turns** go to the course Opening with the fewest finished Lines, the first one on a tie. For a new player that is 1, 2, 3, 1, 2, 3.
- **A missing number** puts a Line last among suggestions, as in the move tree. In Practice it still does not hold a Line back.
- A completed Line in Learn suggests the next one in the same Opening, most common first.

## Review Focus

1. A player from 0.1.x with all Lines learned opens the new version at Beginner: nothing is lost, nothing is offered twice, and Practice still goes to the end. (Task 3)
2. A player learns both Fried Liver and Polerio at Beginner: one Due Line, not two. (Task 3)
3. A player raises and lowers the setting back and forth: learned length never shrinks. (Task 3)
4. A player changes the setting between two Lines of a Due session: the running session keeps its length. (Task 3)
5. The course is finished at Beginner, or every Line is: the start screen moves on to other Openings, and its text does not claim that every Line there is has been learned. (Tasks 4 and 5)

## Files

| File | Responsibility |
|---|---|
| `content/course.toml` (new) | the course, in order |
| `crates/trainer/src/course.rs` (new) | reading and checking the course |
| `crates/trainer/src/plan.rs` (new) | `Amount`, limits, equal Lines, what to learn next |
| `crates/trainer/src/{lib,storage,content,frequencies,guide,session}.rs` | wiring |
| `crates/trainer/tests/{course,amount}.rs` (new) | tests of the course and of lengths |
| `src/App.svelte`, `src/lib/{Browse,MoveTree,Register,Session,Settings,Start}.svelte`, `src/lib/{trainer,text}.ts`, `src-tauri/src/main.rs` | showing it |

---

### Task 1: The course list

**Interfaces — Produces:**
```rust
#[derive(Default)]
pub struct Content<'a> { pub openings: &'a [&'a str], pub frequencies: Option<&'a str>, pub course: Option<&'a str> }
impl Trainer { pub fn with_content(environment: Environment, content: Content) -> Result<Self, TrainerError>; }
pub struct OpeningSummary { /* as before */ pub course_number: Option<usize> } // from 1
pub(crate) struct Course; // Default, read(file, &[Opening]), openings() -> &[String]
```

- [ ] **Step 1: Failing tests** in `tests/course.rs`: `the_course_has_three_openings_in_order` (shipped `course_number`s 1, 2, 3 for the ids above, `None` for the other five). In `tests/reject_content.rs`: `a_course_with_an_unknown_opening_is_rejected` (`"course: there is no opening called nope"`) and `a_course_that_lists_an_opening_twice_is_rejected` (`"course: e4 is listed more than once"`).
- [ ] **Step 2:** `cargo test -p trainer` fails to compile.
- [ ] **Step 3: Implement.** `content/course.toml` holds `openings = [...]`; unknown fields are malformed. Move all callers of `with_content` to `Content`, also in `crates/count-moves/tests/count.rs`.
- [ ] **Step 4:** `cargo test -p trainer -p count-moves` passes. Commit `Add the starter course`.

### Task 2: The setting and how far a Line is learned

**Interfaces — Produces:**
```rust
#[serde(rename_all = "kebab-case")]
pub enum Amount { #[default] FollowLevel, ALittle, More, Everything } // name(), from_name() as Level
impl Trainer { pub fn amount(&self) -> Result<Amount, _>; pub fn set_amount(&mut self, amount: Amount) -> Result<(), _>; }
// Storage
fn learned_to(&self) -> Result<Vec<(String, Option<usize>)>, _>; // None: to the end
fn add_learned_line(&self, line_id, learned_to: usize, today, schedule) -> Result<(), _>;
```

- [ ] **Step 1: Failing tests** in `tests/settings.rs`: `the_amount_follows_the_level_until_the_player_changes_it` (default, kept by reset and restart) and `an_amount_this_version_does_not_know_is_an_error`.
- [ ] **Step 2:** They fail to compile.
- [ ] **Step 3: Implement** one new migration: `settings.amount TEXT NOT NULL DEFAULT 'follow-level'` and `learned_line.learned_to INTEGER` (nullable, null means to the end). `add_learned_line` on conflict updates `learned_to`, `interval_days` and `due_on` only where the new `learned_to` is greater.
- [ ] **Step 4:** Tests pass. Commit `Remember how much to learn and how far each line is learned`.

### Task 3: Length in Learn and Practice

**Interfaces — Produces:**
```rust
pub(crate) struct Plan<'a>; // snapshot: level, limits, frequencies, learned steps
impl<'a> Plan<'a> {
    /// The step Learn goes to now.
    fn learn_end(&self, opening: &Opening, line: &Line) -> usize;
    /// The step a Learned Line is practised to.
    fn learned_to(&self, line: &Line) -> Option<usize>;
    /// The Line itself, or an equal one, if it is learned.
    fn learned_as(&self, opening: &'a Opening, line: &'a Line) -> Option<&'a Line>;
    /// Lines that are equal within the limit are one, both lists most common first.
    fn distinct_lines(&self, opening: &'a Opening) -> Vec<DistinctLine<'a>>;
}
Frequencies::line_share(&self, level, opening, path: &[usize], missing: f64) -> f64;
```
`OpeningSummary.lines` and `.learned_lines` count distinct Lines.

- [ ] **Step 1: Failing tests** in `tests/amount.rs`:
  - `lines_are_cut_at_the_players_last_move_within_the_limit`: last step for Giuoco Pianissimo / Scandinavian Main Line is 7/8, 9/10, 11/12 at the three Levels, and the same for A little, More, Everything whatever the Level.
  - `lines_outside_the_course_are_cut_too`: Ruy Lopez Morphy ends at 7.
  - `practice_goes_as_far_as_the_line_is_learned`: learned at A little, raised to Everything, Practice still ends at 7; learn again, Practice ends at 11.
  - `lowering_the_amount_loses_nothing`: learned at Everything, lowered: Practice and Learn go to 11; after learning again and raising, still 11.
  - `learning_the_rest_makes_the_line_due_the_next_day`, and learning no further keeps the schedule.
  - `equal_lines_count_as_one`: Italian Game has 3 Lines at Beginner and 4 at Experienced; after Fried Liver, starting Polerio in Learn or Practice gives Fried Liver, and one Line is Due the next day.
  - `equal_lines_part_when_the_amount_is_raised`: then Polerio is not learned, Fried Liver is, and 1 of 4 is learned.
  - `progress_from_before_amounts_is_learned_to_the_end`: database with `user_version = 6` and all Italian Lines; Practice ends at 11 at Beginner, 3 of 3 learned, and Fried Liver and Polerio are both Due.
  - `a_session_keeps_its_length_when_the_amount_changes`.
- [ ] **Step 2:** They fail.
- [ ] **Step 3: Implement.** The session's positions end at the chosen step. Completing Learn saves that step. Practice weights use the share up to the learned step. Older tests that need whole Lines set `Amount::Everything`.
- [ ] **Step 4:** All tests pass. Commit `Cut lines to what the player's level calls for`.

### Task 4: Suggestions

**Interfaces — Produces:**
```rust
pub struct LineToLearn { pub opening: String, pub line: String, pub name: String, pub is_rest: bool }
SessionView.next_line: Option<LineToLearn>
Plan::next_line(&self, opening: &Opening) -> Option<LineToLearn>;
Plan::line_to_learn(&self, openings: &[Opening], course: &Course) -> Option<LineToLearn>;
```

- [ ] **Step 1: Failing tests** in `tests/course.rs`, learning each suggestion in turn:
  - `a_beginner_takes_turns_between_the_course_openings`: `italian-fried-liver, scandinavian-main-line, queens-pawn-london, italian-giuoco-pianissimo, scandinavian-e5, queens-pawn-queens-gambit-declined, italian-philidor, scandinavian-nf3, queens-pawn-colle`.
  - `after_the_course_other_openings_are_suggested`: the tenth suggestion is not from the course; with a Caro-Kann Line learned, it is from the Caro-Kann.
  - `an_opening_that_is_behind_gets_the_next_turn`: Philidor learned freely, then the Scandinavian is suggested.
  - `raising_the_amount_offers_the_rest_of_a_line`: `is_rest`, and it is gone once learned.
  - `at_most_five_lines_per_opening_are_suggested_to_a_beginner`: an Opening of six Lines gives 5, 6 at Improving; the sixth can still be learned freely.
  - `a_line_without_a_number_is_suggested_last`.
  - In `tests/repeat_lines.rs`: nothing is suggested when all is learned, also at Beginner.
- [ ] **Step 2:** They fail.
- [ ] **Step 3: Implement.** Candidates are the distinct Lines within the number limit, and any Line with a rest, that are not learned to the present end. After the course: an Opening the player has started, then the first in the register. Practice of an Opening with nothing learned starts Learn with `Plan::next_line`.
- [ ] **Step 4:** Tests pass. Commit `Suggest the most common line of each course opening in turn`.

### Task 5: Showing it

**Interfaces — Produces:**
```rust
pub struct Guide { pub replies: Vec<Reply>, pub lines: Vec<LineGuide>, /** nodes beyond the end of every Line */ pub later_moves: Vec<usize> }
pub struct LineGuide { pub id: String, pub learned: bool, pub due: bool, pub has_rest: bool }
```

- [ ] **Step 1: Failing tests** in `tests/guide.rs`: `moves_after_the_end_of_a_line_are_later_moves` (Italian Game at Beginner: `later_moves` starts at step 8 on every path; empty at Everything; Fried Liver learned to 11 leaves only Polerio's and the others' own moves); `the_guide_tells_what_is_learned_due_and_left` (also for the equal Line).
- [ ] **Step 2:** They fail. **Step 3:** Implement in Rust, then `cargo test -p trainer` passes.
- [ ] **Step 4: UI.**
  - Tauri commands `amount` and `set_amount`. Remove `learned_lines` and `due_lines`, which the guide replaces.
  - `App`: `guide` is its own state, fetched again with progress. Changing Level or amount refreshes progress.
  - `Register`: "Starter course" on top, always open, "1. Italian Game". The groups are unchanged.
  - `MoveTree`: later moves are faded, with a tooltip. `Browse` explains it below the keys hint when there are any.
  - `Browse`: with a rest, "Learn the rest of this line" is the primary button next to "Practice this line".
  - `Start` and `Session`: "Learn the rest of <line>" when `is_rest`. The text when nothing is left says "every line for your level".
  - `Settings`: a select for "How much to learn" below Level, with lengths in whole moves (4, 5, whole lines).
- [ ] **Step 5:** `npm run check`, `npm run build`, `cargo clippy --workspace --all-targets -- -D warnings` pass. Update `GLOSSARY.md` (Course, Amount, Learned Line) and the README's list of content. Commit `Show the course and where lines end`.

### Task 6: Verify

- [ ] All CI commands pass locally. One independent review of the whole branch; fix what holds up.
- [ ] With the owner's word only: try the app on Linux, including the arrow-keys hint above the move tree.
