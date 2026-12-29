# Playing on after an Exercise from your own game

**Status: both parts are built on the branch `exercise-play-on` (not merged, not pushed).** The second part, "The bar from the start, and the engine when the player asks", was approved by the owner on 2026-12-28 and changes two things written for the first: the bar is there before the Exercise is solved, and the Exercise finds its Turning Point when it is shown.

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

Sound when moves are tried was left out at first, on the page too. The owner missed it twice and said that there must always be sound, so every board is heard when its pieces move by a move: the board of a Turning Point in both places (a move by hand, the engine's move, Back and the three views, when the Trainer answers), the moves of an Opening the player steps through, and the solved examples. Stepping is heard as the move it comes to, back as well as forward (`stepSound`). Still silent: a Wrong Move being taken back, and going to another position that no move leads to.

## The bar from the start, and the engine when the player asks (built)

The owner tried the first part and expected more: the bar should be there while they look for the move, and they should be able to turn the engine on themselves. The bar tells how the position stands with the best play, so it says how much there is to find and not which move. The page of Turning points already shows it before a move is tried. Holding it back until the answer was wrong.

### What the player sees

```
┌─┬──────────────┐  Find the best move for Black
│ │              │  The opponent's last move is marked.
│▓│    board     │
│▓│              │  ☐ Show the engine's move
└─┴──────────────┘
```

1. **The bar is there from the start** in an Exercise from the player's own game, and moves when the move is made.
2. **The box "Show the engine's move" can be ticked at any time.** Before the answer it shows the arrow with the best move. After the answer everything is as built: moves for both Sides, The engine's move, Back and the three views.
3. **An Exercise where the engine was asked before the answer counts as not found.** It returns at the end of the session and after 1, 3 and 7 days, as when the arrow comes after Wrong Moves today. The owner agreed to this. It is the attempt that gives the learning (Dunlosky et al., 2013, practice testing; Metcalfe, 2017), so an answer that was shown must not count as one that was found.
4. **The box is unticked again at every new Exercise**, so the player always tries first.

### Left out, and told to the owner

- **Sessions that mix Motifs.** Where an Exercise comes from is secret there until it is solved (`inGame` is `null`), and the bar would give it away. The bar and the tools come after the answer, as built.
- **The Exercises that come in Packs**, such as forks. They have no Turning Point, so the bar and the engine there need the Engine to judge each position. A larger piece of work that the owner may ask for afterwards.
- A Wrong Move is taken back after a moment and is not judged, so the bar does not show what it cost.

### For the builder

- Before the answer the bar needs no Engine: `explore_turning_point(inGame.turningPoint, inGame.before)` answers from what is stored. Show `ChanceBar` beside the Exercise's own `Board`, with `exercise.side` at the bottom. `Exercise.svelte` already finds the Turning Point when the Exercise is solved; it must do so when the Exercise is shown.
- The arrow before the answer is the hint the Trainer already has (`ExerciseView.nextMove`, which comes after enough Wrong Moves). The Trainer needs a way to ask for it at once that counts as a Wrong Move, with a test first, and a command in `src-tauri`. No Engine is needed for it: the best move is stored.
- The tools after the answer are `ExploreTools.svelte`, whose box is `Exploring.showsEngineMove`. The box before the answer is the same words, and must not be two boxes once the Exercise is solved.
- Checks of the page: there is no test harness in the repository. The scripts used so far drive the page with a made-up backend in a headless Chromium and are in the session's temporary folder, not in the repository. **Start a development server of your own on another port than 1420** (`npx vite --port 1437 --strictPort`): 1420 is the one `npm run tauri dev` uses, and the owner's app was disturbed when a check stopped the server on it.
- Not checked by anyone in the real window: the first part after an Exercise is solved. The owner has only shown the Exercise before the answer.

### As built

- `Trainer::show_exercise_move` (command `show_exercise_move`) brings the arrow at once and counts as a Wrong Move, once.
- The box is `ExploreTools.svelte` with `boxOnly` before the answer, so it is the same box and the same `Exploring.showsEngineMove` after it. Unticked, it hides the arrow. The arrow that comes after three Wrong Moves ticks it.
- `ExploreBoard.svelte` takes the Exercise's own board beside its bar until the Exercise is solved.
- The board of an Exercise from the player's own game waits for its Turning Point, so the bar does not come after it.
- Checked with a made-up backend in a headless Chromium, and not in the real window.
