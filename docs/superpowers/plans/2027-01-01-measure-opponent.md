# Measure the opponent against real players

**Goal:** Know how players at each Level err, tune the Stockfish opponent to that, and find out whether Maia-3 is clearly better.

**Spec:** "Next: measure it" in `docs/superpowers/specs/2027-01-01-play-on-against-the-engine-design.md`. Work on a branch `measure-opponent`.

**Approach:** A maintainer's tool, `crates/measure-opponent`, judges every legal move in a sample of positions once and keeps the result in a file. Players, Stockfish and Maia-3 are then compared on that same file, and a new setting is tried without asking Stockfish again.

## Choices I made, please check

- **Games:** the 1.5 GB of November 2026 already in `~/lichess-2026-11`. Only Rapid and Classical, both players in the same Level, and no move made with under 60 seconds left. Blitz mistakes come partly from the clock, which the opponent in the app does not have.
- **Positions:** one random move per game, from move 10 to 40. 2000 per Level to tune on, and 1000 per Level from other games to check.
- **Judgement:** our own Stockfish 19 for every move, not the one stored in some games. Those are games somebody asked to have analysed, so they may not be typical.
- **Time:** Stockfish takes about 1 second per position here, so about 15 minutes for all 9000 on half the threads.

## 1. Sample and judge

- [x] Read games with their Level, speed, clocks and moves. Reuse the tag and move reading in `count-moves`, and `Engine` in `make-packs` with a new method that returns scored lines.
- [x] For each position, store FEN, Level, tune or check, the move played, the score of every legal move (1,000,000 nodes), and the app's own 10 lines (`Care::Shallow`, one thread).
- [x] Tests: wrong speed, mixed Levels, little time, a cut-off game, castling and promotion, same seed gives same sample.

## 2. Report

- [x] `Trainer`: give `consider` its two numbers (margin and steepness) as an argument, with today's values for each Level. The app behaves as before.
- [x] Per Level, for players and opponent: average loss in winning chance (`Score::chance`), share losing 5, 10 and 20 points or more, pieces given away, pieces missed (at least 2.5 pawns), mates in one missed, and mates in one allowed.
- [x] How often the opponent picks the move that was really played, beside always playing the best move and a random one. Each number with its uncertainty.
- [x] Tests with small made-up positions where the right numbers are known.

## 3. Stop: you decide

- [x] Put the numbers in `docs/research/2027-01-01-measured-opponent.md` and show them to you. **You decide whether the opponent may give pieces away and miss mates as often as players do.** Today it never does on purpose, so tuning alone cannot reach their numbers.

## 4. Tune

The owner chose to try Maia-3 first. Values for Stockfish are found and checked, but not put into the app.


- [ ] Try a grid of margin and steepness for each Level on the tuning games, and take the closest match in size of mistakes, within your decision.
- [ ] Run once on the check games. If it does not hold there, say so and keep today's values.
- [ ] Update the values, `tests/opponent.rs`, the spec and the README. All CI checks pass. You try it in the app.

## 5. Maia-3, outside the app (#47)

- [x] In `~/.cache/chess-trainer/maia`, with its own Python environment: run Maia3-5M on the check positions, and write its chance for each legal move to a file the report reads.
- [x] Compare with the tuned opponent. Proposed bar for "clearly better": it picks the real move at least 1.25 times as often at every Level, and its mistakes are at least as close in size.
- [x] Write the result on #47. Licence and running without Python are looked into only if it passes.

## Left out

- Any change to the UI, and building Maia-3 into the app. No data from Lichess is committed, only the numbers.
- Whether a more human opponent makes better players. This measures likeness, not learning.
