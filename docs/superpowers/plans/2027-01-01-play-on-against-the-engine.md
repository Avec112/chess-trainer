# Playing On Against the Engine Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task, on the branch `play-against-engine`. Steps use checkbox (`- [ ]`) syntax.

**Goal:** When a Line, a Snapshot or an Exercise is complete, Stockfish can play the opponent, and a bar tells who is ahead.

**Architecture:** The Trainer chooses the opponent's move among the Engine's lines, by the Level. Two commands ask the Engine: `play_on` for the bar, `opponent_moves` for the move. `Exploring` gets an optional opponent from its start, so that what suggests the move can be replaced alone. `PlayOn.svelte` has the box.

**Tech Stack:** Rust 2024, cozy-chess, Tauri 2, Svelte 5, TypeScript, `node --test`. No new dependencies.

**Spec:** `docs/superpowers/specs/2027-01-01-play-on-against-the-engine-design.md`. Read it first.

## Global Constraints

- Everything is in English. Terms follow `GLOSSARY.md`. Texts are short.
- Nothing played after the end is stored, or changes the result. Only the box is stored.
- No bar value, arrow or move of the opponent before the Line or Exercise is complete.
- Turning Points, and Exercises from the player's own games, work as before and get no opponent.
- Never a negative `Skill Level`, and no `UCI_Elo`.
- Never change `~/.local/share/io.github.avec112.chess-trainer`. Run the app only with `XDG_DATA_HOME` in a temporary folder, and a development server on another port than 1420.
- Commits: one sentence in the imperative. No `Co-Authored-By` line.
- Checks after each task, at the same time: `cargo fmt --all --check`, `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `npm run check`, `npm test`, `npm run build`.

## Review Focus

1. **Back, Start again, Next or the box while the opponent thinks:** its move never lands on another position. (Task 3)
2. **The player's move ends the game:** the opponent is not asked, and the bar shows the result. (Tasks 1 and 3)
3. **The Engine is removed, busy or stops answering:** the app says so, and the player moves for both Sides. (Tasks 2 and 3)
4. **All moves lose, or the opponent can mate:** it still moves, and does not let the mate go. (Task 1)
5. **The box is ticked at a position that was tried without it:** the position is judged then. (Task 3)

## Settled while planning

- First guess of the strength: the Engine searches 50,000 positions for its 10 best moves. Those within 150 (Beginner), 100 (Improving) or 50 (Experienced) hundredths of a pawn of the best are possible. Three at random are shown, and one of the three is played. All limits are less than a piece. Of several mates, only the quickest is played.
- The box is a setting with the other settings, ticked by default. It counts only where Stockfish is installed. This is a new migration.
- The candidates are asked for before the judgement for the bar, so that the arrows do not wait for it.
- Without Stockfish, the offer is folded under "Play against Stockfish", so that it does not fill the pane after every Line.
- The Engine quits when the player goes to another Line, and when they leave a session with Exercises.

## File Structure

- `crates/trainer/src/opponent.rs`, `tests/opponent.rs` (new): which moves the opponent considers, and which it plays.
- `crates/trainer/src/{play_on,turning_point,storage,lib}.rs`: a position to judge, `Care::Shallow`, the setting.
- `src-tauri/src/play_on.rs` (new): the two commands. `turning_points.rs`: shares how one position is judged. `stockfish.rs`: the setting.
- `src/lib/exploring.svelte.ts`, `notation.ts`, `engine.svelte.ts`, `trainer.ts`, `text.ts`.
- `src/lib/{PlayOn,ExploreBoard,Board,Session,Exercise}.svelte`.
- `GLOSSARY.md`, `README.md`.

---

### Task 1: The Trainer chooses the opponent's move

**Interfaces, produces:**

```rust
// play_on.rs. The second part is what is left for the Engine: `None` when the game is over.
pub fn play_on(start: &str, moves: &[String]) -> Option<(Explored, Option<Unjudged>)>;
// turning_point.rs: 50_000 nodes, 10 lines
Care::Shallow
// opponent.rs
pub struct Considered { pub moves: Vec<ExploredMove>, pub plays: usize } // at most 3, serialized
// lib.rs. `None` if no line starts with a legal move.
impl Trainer {
    pub fn opponent_moves(&mut self, unjudged: &Unjudged, lines: &[JudgedLine]) -> Result<Option<Considered>, TrainerError>;
    pub fn engine_plays(&self) -> Result<bool, TrainerError>; // true until the player says no
    pub fn set_engine_plays(&mut self, plays: bool) -> Result<(), TrainerError>;
}
```

- [ ] **Step 1: Tests that fail.** `tests/opponent.rs`, each over 200 choices with `Score`s made by hand:
  - `how_much_worse_follows_the_level`: lines at 0, -50, -100, -150 and -200. Played: exactly the first 2 for Experienced, 3 for Improving, 4 for Beginner. Never the last.
  - `at_most_three_are_considered`: five equal lines give three different moves, in the Engine's order, and each of the five is played at some time.
  - `a_mate_is_not_let_go`: with `Mate(1)`, `Mate(2)` and `Pawns(900)`, only the first. With `Pawns(-900)` and `Mate(-3)`, never the mate.
  - `it_moves_when_every_move_loses`: all `Mate(-1)` gives a move.
  - `an_illegal_line_is_left_out`; no legal line gives `None`.
  - `tests/play_on.rs`: a mate by White gives `white == Some(100)`, `Judging::Stored` and nothing unjudged. An ongoing position gives `Judging::NotAsked` and an `Unjudged` whose `judged` gives White's score also when Black is to move.
  - `tests/settings.rs`: `engine_plays` is true at first, and remembered as false.
- [ ] **Step 2: Run them, and see them fail.** `cargo test -p trainer --test opponent --test play_on --test settings`
- [ ] **Step 3: Implement.** Migration: `ALTER TABLE settings ADD COLUMN engine_plays INTEGER NOT NULL DEFAULT 1`.
- [ ] **Step 4: All checks pass. Commit** "Choose the opponent's move by the Level".

### Task 2: The app asks the Engine

**Interfaces, produces:**

```ts
playOn(start: string, moves: string[], judges: boolean): Promise<Explored | null>
/** `considered` is `null` when `judging` is not "engine". */
opponentMoves(start: string, moves: string[]): Promise<{ considered: { moves: ExploredMove[]; plays: number } | null; judging: "engine" | "no-engine" | "busy" } | null>
setEnginePlays(plays: boolean): Promise<void>
EngineState.plays: boolean
```

- [ ] **Step 1: Tests that fail,** in `src-tauri/src/play_on.rs`: the names that the UI knows for both answers, and (ignored, needs `STOCKFISH`) `stockfish_does_not_give_a_piece_away`: where the queen is attacked, no choice of 50 for a Beginner loses it.
- [ ] **Step 2: Implement.** `judge_one` takes the `Care`. What `explore_turning_point` does around it, with `EngineUse`, becomes a function that the three commands share.
- [ ] **Step 3: All checks pass, and the ignored tests with Stockfish. Commit** "Ask the Engine for the opponent's move".

### Task 3: The opponent on the board

**Interfaces, produces:**

```ts
// notation.ts: how many moves are left when the player goes back to their last turn
stepsBefore(tried: number, firstStep: number, side: Side): number
// exploring.svelte.ts
interface Opponent { isOn: () => boolean; ask: typeof trainer.opponentMoves without `start` }
Start.opponent?: Opponent
Exploring: considered, isThinking, opponentWaits, startAgain(), goOn(), canMove
```

- [ ] **Step 1: Test that fails** in `notation.test.mjs`: with White from step 1, 3 tried moves give 2, 2 give 0, 1 gives 0. With White from step 2 (Black first), 1 gives 0, 2 and 3 give 1. 0 gives 0.
- [ ] **Step 2: `Exploring`.** Each `explore` gets a number, and a late answer with another number is thrown away. After the position is shown: the opponent is asked if it is on, to move, and not waiting. Arrows for 1500 ms, then the move.
- [ ] **Step 3: The views.** `Board` takes `arrows`. `ExploreBoard` takes no `exploring` before the end, and shows the bar full after a mate that completes the Exercise. `Session` and `Exercise` keep room for the bar while the box counts. `PlayOn` has the box, the offer, and what is wrong when the Engine cannot play.
- [ ] **Step 4: Texts** in `text.ts`, `GLOSSARY.md` and `README.md` that say the Engine is only for the player's games.
- [ ] **Step 5: All checks pass. Commit** "Let Stockfish play the opponent when a Line or an Exercise is complete".

### Task 4: Try it in the app

- [ ] Run the app with Stockfish in a temporary `XDG_DATA_HOME`, and go through the spec: a Line, a Snapshot, an Exercise, Back, Start again, the box, without Stockfish, leaving while it thinks. No Stockfish process is left after the session.
- [ ] A reviewer with fresh eyes reads the whole branch against the spec. Fix what it finds.
- [ ] Mark the spec as built. The owner tries it. Do not merge.
