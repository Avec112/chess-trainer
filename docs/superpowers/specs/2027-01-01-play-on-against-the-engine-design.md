# Playing on against the Engine

Part 2 of #45. Follows `2027-01-01-play-on-design.md`, which is built and in `main`. Terms follow `GLOSSARY.md`.

**Status: approved by the owner on 2027-01-01. Not planned or built.** Next: the plan, then build it on a branch of its own. The owner tries it before it goes into `main`.

## Why

The owner tried part 1 in the app and missed three things: the bar that tells who is ahead, the opponent's move by itself after the player's last one, and a way to turn Stockfish on.

Part 1 put the prototype of #47 first. The owner has turned that around: Stockfish now, and #47 afterwards. So what suggests the opponent's move is kept apart from what judges the position, and only the first is replaced if Maia-3 is better.

That playing on makes better players is an assumption, as in part 1.

## What the player sees

    ┌─┬──────────────┐  Line learned
    │ │              │  (the explanation, as before)
    │▓│    board     │
    │▓│   ↗ ↗ arrows │  10... exd4 11. Qe4+
    │▓│              │  [ Back ]  [ Start again ]
    └─┴──────────────┘  ☑ Play against Stockfish

With the box ticked, when a Line, a Snapshot or an Exercise is complete:

1. The result comes as before, and stays.
2. Up to three arrows show the moves the opponent considers. After about 1.5 seconds it plays one of them.
3. When the player moves, it answers again. If the player is to move first, it waits.
4. **Back** goes to the last time the player was to move. All the way back, at the position where the Line or Exercise was complete, the opponent waits until the player moves for it or presses **Start again**.
5. The bar tells who is ahead. It is empty until the Line or Exercise is complete, so it gives nothing away.

With the box not ticked: as in part 1, for both Sides and without the bar.

The box:

- It is remembered. It is ticked from the start if Stockfish is on the computer.
- Without Stockfish, the offer to download it is there instead (ADR 0005).

## Strength

- The opponent searches shallowly, and picks at random among a few of the best moves.
- How much worse the move may be follows the player's Level. It may make mistakes that can be punished, but not give pieces away for nothing.
- The limits are a first guess that the owner must try. Whether it suits Beginner is not known. `UCI_Elo` goes no lower than 1320 and is not Lichess ratings. Do not use a negative `Skill Level` (see #46).
- The bar is judged at full strength, as at a Turning Point.

## Must not happen

- Anything played after the end is stored, or changes the result or when it returns.
- The bar, an arrow or the opponent's move gives an answer away before the Line or Exercise is complete.
- Next waits for the Engine, or an answer reaches the next Line or Exercise.
- The Engine runs on after the player has left the session.
- The Engine disturbs a run that goes through games, or the other way round. While it is busy, say so, and let the player move for both Sides.

## For the builder

- The bar is `ChanceBar.svelte`, and `ExploreBoard.svelte` shows it beside a board. Keep its room through the whole session when the box is ticked, so that the board does not change size when it is complete.
- `Exploring` and `fromEnd` (`src/lib/exploring.svelte.ts`) hold the moves tried. `fromEnd` never asks for a judgement today. `explore_turning_point` and `judge_one` in `src-tauri/src/turning_points.rs` show how one position is judged, with `EngineUse` and `KeptEngine`.
- `Engine::judge` takes the number of positions to search and of lines, so it can give the candidates. Choosing among them is a rule of training, so it belongs in the Trainer, with tests.
- `Board.svelte` takes one arrow today, and must take several.
- `EngineDownload.svelte` is the offer.
- `GLOSSARY.md` says that nothing but the player's games needs the Engine, and that it is never used during a game. Reword it.

## Left out

- Turning Points and Exercises from the player's own games keep the tools they have, and get no opponent.
- Choosing the strength by hand.
- The bot (#46), which can use the same opponent.
