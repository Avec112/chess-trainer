# Snapshots Implementation Plan

> **For agentic workers:** Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The player plays the right move from single positions in their Learned Lines.

**Architecture:** A Snapshot is a `Session` in a new mode that starts in the middle of a Line and ends after one move, so moves, hints and taking back are reused. A new module `snapshot.rs` finds and chooses the positions. `Trainer` holds the queue and stores the tries.

**Tech Stack:** Rust 2024, rusqlite, Tauri 2, Svelte 5, TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-25-snapshots-design.md`

## Global Constraints

- Terms follow `GLOSSARY.md`. Everything is in English.
- At most 10 positions in a session. No countdown. The time is stored, never shown.
- The schedule and the Wrong Moves of Lines never change.
- Never change a released migration.

## Review Focus

1. The player starts another session halfway: the tries so far are kept, and the queue is gone.
2. A Wrong Move followed by the right one: stored once, as wrong.
3. Two Openings that call for different moves in one position: it is not asked in Mixed, but still from each Opening.
4. A Line learned only in part: no position after the learned part.
5. Progress from 0.2.0 opens with everything kept.

---

### Task 1: The rules in the Trainer

**Files:** create `crates/trainer/src/snapshot.rs` and `crates/trainer/tests/snapshots.rs`; modify `session.rs`, `storage.rs`, `lib.rs`, `GLOSSARY.md`.

**Produces:**
```rust
pub enum Mode { Learn, Practice, Snapshot }
pub struct SnapshotProgress { number: Option<usize>, total: usize, left: usize, right_first_try: usize, opening_is_secret: bool }
SessionView.snapshot: Option<SnapshotProgress>
StartScreen.mixed_snapshots: bool
Trainer::start_snapshots(&mut self, opening_id: Option<&str>) -> Result<Option<SessionView>, _>; // None: mixed, or nothing to ask
Trainer::next_snapshot(&mut self) -> Result<Option<SessionView>, _>;
Trainer::play_snapshot_move(&mut self, from, to, millis: u32) -> Result<MoveResult, _>;
```

- [x] Tests for every rule in the spec and every line under Review Focus, through the public interface
- [x] Implement, then `cargo test -p trainer -p count-moves`, `cargo fmt --all --check` and clippy pass

### Task 2: The UI

**Files:** `src-tauri/src/main.rs`, `src/lib/{trainer,text}.ts`, `src/lib/{Session,Browse,Start}.svelte`.

- [x] Commands for the three functions. The time runs from when the board is shown to the move
- [x] **Snapshots** on an Opening with a Learned Line, **Mixed snapshots** on Today when `mixedSnapshots`
- [x] `npm run check`, `npm run build`, clippy for the workspace and `cargo test -p chess-trainer` pass
