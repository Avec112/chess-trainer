# Playing on after an Exercise from your own game

**Status: approved by the owner on 2026-12-28, and built on the branch `exercise-play-on`.**

Follows `2026-12-28-turning-points-design.md`. Terms follow `GLOSSARY.md`.

## Why

The owner trains the Exercises made from Turning Points. They look for the better move, find it or not, and then the Exercise is over. They missed three things that the page of Turning points already has: playing on from the position, letting the Engine show how the game goes on, and the bar that tells who is ahead.

## What the player sees

When an Exercise from their own game is solved, its board becomes the board of that Turning Point:

- the bar beside the board;
- moves for both Sides, from the move that solved it;
- **The position**, **What you played** and **The better move**;
- **Back**, **The engine's move**, and the box **Show the engine's move**;
- what the Trainer says about the first move tried, and the Engine's line.

**Next** is where it was. Nothing of what is tried is stored, and it does not change whether the Exercise counts as right or when it returns.

## Goals, and what it must not do

- The same board and the same words in both places, from one piece of code.
- **Not before the Exercise is solved.** The Engine's move and the bar would give the answer away.
- Not for the Exercises that come in Packs: they have no Turning Point to play on from.
- While a run goes through games, the Engine is busy, and moves off the stored lines are not judged, as on the page.

## What it builds on

From `docs/research/2026-12-28-game-review.md`, section C, with the limits written there:

- Trying first and getting corrective feedback afterwards helps learning, and so does going through the reasoning that led to the mistake (Metcalfe, 2017, a review of laboratory studies of other material than chess).
- Testing yourself is one of the two best-supported ways to study, and explaining to yourself is promising (Dunlosky et al., 2013, about school material).

Neither is about chess. That playing on after your own mistake makes you a better player is an assumption, as the research note says of the whole of Turning Points.

## Approaches

- **The board of the Turning Point takes over in the Exercise (chosen).** The Trainer tells which Turning Point an Exercise is made from, and the page's board and tools are moved out to parts that both use.
- **A link from the Exercise to the page of Turning points.** No new code for the board, but it ends the session to look at one position.
- **A board of its own for the Exercise.** Two of everything to keep alike.

## For the builder

- `PlayedInGame` in `crates/trainer/src/exercise.rs` has `turning_point` and `before`: the moves from the position of the Turning Point to where the Exercise starts. With the move that solved it, they are where the player goes on from.
- `src/lib/exploring.svelte.ts` holds the moves tried and what the Trainer says. `ExploreBoard.svelte` and `ExploreTools.svelte` show them, on the page and in `Exercise.svelte`.
- The Exercise finds its Turning Point in the list the page reads (`turning_points`). A command for one Turning Point is not built.

## Left out

- The arrow keys for Back and The engine's move, which the page has, in the Exercise.
- Sound when moves are tried, as on the page.
