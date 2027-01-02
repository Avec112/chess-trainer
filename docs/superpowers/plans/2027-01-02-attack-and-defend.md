# Attack and defend, part 1: the page. Implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development or superpowers:executing-plans, task by task.

**Goal:** A page under Exercises where beginners see what attacks and defends, then count and judge without help.
**Architecture:** The Trainer (Rust) works out attacks and exchanges. `make-packs` picks the tasks with the same function. Svelte only draws and compares answers.
**Spec:** `docs/superpowers/specs/2027-01-02-attack-and-defend-design.md` (#53). Part 2, the switch, is not in this plan.

## Four choices, approved by the owner

1. **The rule and the answers can seem to disagree.** One knight against a knight with two defenders is "fewer", but comes out as an even trade: you take, they take back, you stop. I keep the approved rule, and add: "Fewer does not always lose: you can stop after the first trade."
2. **Dragging in part 1:** only in the three examples. Symbols show the position after the move, and the piece goes back when let go. Nothing is played.
3. **99 tasks:** 11 for each pair of 1, 2 or 3 attackers and the three answers. A round has 4, 3 and 3 tasks with 1, 2 and 3 attackers, and none comes again until too few are left.
4. **Kings:** they count as attackers and defenders in the numbers, but never get a shield or the "no defender" mark themselves.

## Global constraints

- Work in `~/projects/chess-trainer-claude`, on a new branch `claude/attack-and-defend` from `main`. Run the app with its own port and data, as in `CLAUDE.md`.
- Values 1, 3, 3, 5, 9. No new dependency, no database change, nothing stored, no Stockfish.
- Code and texts in English, texts short. No `Co-Authored-By` in commits.
- Without the new props, `Board.svelte` looks and behaves as today, and asks for nothing.

## Review focus

- A task where the player is Black: board turned, signs in the sum still from the player's side (test in task 2).
- Trade ends while defenders remain: the page says they do not take back because it would cost them more (by hand, task 5).
- Fast dragging: a late answer for an earlier square is ignored (by hand, task 4).
- Leaving or pressing Next while captures are played: the timer stops (by hand, task 5).
- Broken pieces or squares sent to `relations`: `None`, never a panic (test in task 1).

## Task 1: What attacks and defends what

**Files:** create `crates/trainer/src/relations.rs`, `crates/trainer/tests/relations.rs`; modify `tactics.rs`, `position.rs` (`PlacedPiece` and `SquareMove` get `Deserialize`), `lib.rs`, `GLOSSARY.md` (Attacker, Defender).

**Produces:**
- `tactics::piece_attacks(piece: Piece, color: Color, from: Square, occupied: BitBoard) -> BitBoard`, which `attacks` now calls
- `pub struct Relation { square: String, attacks: Vec<String>, defends: Vec<String>, attacked_by: usize, defended_by: usize }`, serialized in camelCase
- `pub fn relations(pieces: &[PlacedPiece], after: Option<&SquareMove>) -> Option<Vec<Relation>>`

- [ ] Copy this plan to `docs/superpowers/plans/2027-01-02-attack-and-defend.md`.
- [ ] Write failing tests: each kind of piece; a slider stops at the first piece; a pawn attacks diagonally only, for both colors; a pinned piece counts; one behind another does not; a king has `defended_by == 0`; bad input gives `None`.
- [ ] Tests for `after`: a capture removes the piece, castling moves the rook, en passant removes the pawn, a pawn on the last rank becomes a queen.
- [ ] Implement, run `cargo test -p trainer`, commit.

## Task 2: The exchange on a square

**Files:** create `crates/trainer/src/exchange.rs`, `crates/trainer/tests/exchange.rs`; modify `lib.rs`, `GLOSSARY.md` (Exchange).

**Produces:**
- `pub struct Exchange { steps: Vec<ExchangeStep>, total: i32 }`, `pub struct ExchangeStep { position: Position, gain: i32 }`, gains seen from the player, who is the one to move
- `pub fn exchange(fen: &str, square: &str) -> Option<Exchange>`, `None` if nothing can legally be taken there
- `pub enum Outcome { Win, Even, Lose }`, `pub enum Missing { Attacker, CheaperPiece }`
- `pub struct ExchangeTask { id, side: Side, position: Position, square: String, legal_moves: Vec<SquareMove>, attackers: usize, defenders: usize, outcome: Outcome, exchange: Exchange, missing: Option<Missing> }`
- `ExchangeTask::read(id: &str, fen: &str, square: &str) -> Option<Self>` and `counting_is_right(&self) -> bool` (more = win, as many = even, fewer = lose)

**Rules:**
- The first capture must be made. After it, each side takes with what is best, or stops. On a tie: stop, and take with the cheapest piece. Gain is the change in `tactics::ahead`.
- `read` gives `None` unless there are 1–3 attackers and 0–4 defenders, all attackers can legally take, and no counted piece is a king, pinned, or has another behind it. Nor if a pawn would promote there.
- Behind another: the attackers and defenders change when all of them are taken off the occupied squares.
- `missing` is set only for `Lose`: `Attacker` if one more attacker, a queen that takes last, makes the total 0 or more. Otherwise `CheaperPiece`.

- [ ] Write failing tests, with these three, which are also the examples on the page:
  - Win, +3, 2 against 1: `6k1/5ppp/2n5/4n3/8/5NB1/5PPP/6K1 w - - 0 1`, e5
  - Even, 0, 1 against 1: `6k1/5ppp/2n5/4n3/8/5N2/5PPP/6K1 w - - 0 1`, e5
  - Lose, −8, 1 against 1, `CheaperPiece`: `6k1/5ppp/3p4/4p3/8/8/4QPPP/6K1 w - - 0 1`, e5
- [ ] More tests: fewer attackers; a pawn takes a defended knight; a pinned defender cannot take back; a king cannot take a defended piece; `Missing::Attacker`; the first position with colors swapped gives the same total; `read` refuses a pin, a king and a battery.
- [ ] Implement, run `cargo test -p trainer`, commit.

## Task 3: Pick the tasks, and hand them out

**Files:** create `crates/make-packs/src/bin/pick-exchanges.rs`, `crates/make-packs/src/exchanges.rs`, `crates/make-packs/tests/exchanges.rs`, `content/exercises/exchanges.csv`, `content/exercises/exchange-examples.csv`; modify `crates/make-packs/Cargo.toml` (`default-run = "make-packs"`, or the command in the README stops working), its `lib.rs`, `crates/trainer/src/lib.rs`, `src-tauri/src/main.rs`, `README.md`.

**Produces:**
- `make_packs::pick_exchanges(csv: impl BufRead, each: usize) -> io::Result<Vec<String>>`, rows `id,fen,square`
- `Trainer::exchange_examples(&self) -> &[ExchangeTask]` and `Trainer::exchange_tasks(&mut self) -> Vec<ExchangeTask>` (ten)
- Tauri commands `relations`, `exchange_examples`, `exchange_tasks`

- [ ] Write failing tests for the picker: at most one task from each puzzle, the position is the one after the opponent's move, and an error if a group is not full.
- [ ] Implement it: 11 in each of the 9 groups, at most 7 of them where counting is right. So at least 36 of 99 need the values.
- [ ] Run it on `~/chess-trainer-packs/source/lichess_db_puzzle.csv.zst`, write to a temporary file, then move it into `content/exercises`. If a group cannot be filled, stop and tell the owner.
- [ ] Write failing Trainer tests: all 99 rows can be read, 33 of each answer, at least 33 where counting is wrong, the examples are win, even, lose, and a round has 4, 3 and 3 with no repeats in the next round.
- [ ] Add both files to `Content` as optional, as `examples` is. A bad row gives `ContentError::InvalidExercise`.
- [ ] Run `cargo test` and `cargo clippy --workspace --all-targets -- -D warnings`, commit.

## Task 4: Symbols on the board

**Files:** create `src/lib/Symbol.svelte` (our own SVG sword and shield); modify `src/lib/Board.svelte`, `src/lib/trainer.ts`, `src/lib/text.ts`.

**Produces:** Board props `relations?: Relation[]`, `pointed?: string | null` (bindable), `onpreview?: (move: SquareMove | null) => void`; `trainer.relations(pieces, after)`; `text.relation(piece, relation)`, such as "Knight on e5. Attacked by 2, defended by 1."

- [ ] Draw in a layer by square, above the pieces, that takes no pointer events: small numbers in the corners, large faint symbols for the pointed piece, and a mark of its own form on an attacked piece with no defender.
- [ ] Hover points; a click keeps it until the next click; Tab goes between the pieces. Squares can be focused only when `relations` is given.
- [ ] While dragging, call `onpreview` only when the square changes, and with `null` when it is not a legal one. The moved piece is then the pointed one.
- [ ] Run `npm run check` and `npm test`, commit.

## Task 5: The page

**Files:** create `src/lib/AttackAndDefend.svelte`; modify `src/App.svelte`, `src/lib/Menu.svelte` (`attackAndDefend` under `exercises`), `src/lib/text.ts`.

- [ ] **See:** the three examples, the rule from the spec word for word, the sentence from point 1, and that it holds only when the pieces are worth the same. The line of text for the pointed piece is shown and read aloud.
- [ ] **Count and judge:** the piece is pointed out with `highlight`, three questions with the house `.switch` buttons, and Check when all are answered. No symbols before that.
- [ ] **After Check:** right or wrong for each, symbols on, captures played one by one with the sum, and what is missing if it loses. Always there: "This is only about taking on this square. Another move may be better."
- [ ] **After ten:** how many were right of each kind, and "Ten more".
- [ ] By hand in the app: pointing, clicking, dragging, keyboard only, White and Black at the bottom, light and dark theme, 1000 × 600, and that Learn, Practice and Exercises look as before.
- [ ] Run everything in `.github/workflows/ci.yml` that can run here, independent parts in parallel. Commit.

## When it is done

Ask for one review of the whole branch. Before merging into `~/projects/chess-trainer`, check whether your app is running, and wait for an OK if it is.

**How to build it:** I recommend that I do all five tasks myself in one session, with one fresh review at the end, since each task builds on the types of the one before. The other way is a new agent and a review for each task: more thorough, but dearer.
