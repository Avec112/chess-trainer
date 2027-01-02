# Playing on against the Engine

Part 2 of #45. Follows `2027-01-01-play-on-design.md`, which is built and in `main`. Terms follow `GLOSSARY.md`.

**Status: approved by the owner on 2027-01-01. Built, and in `main`.**

**Changed by the owner on 2027-01-01, after trying it.** "One panel" below goes before the rest where they differ.

## One panel

The player wonders how it goes on from a position. So the same three switches are wherever they can take over the play.

| Switch | Choices |
|---|---|
| Opponent | I move · Show · Show and play |
| Strength | My level · Best moves |
| Show the best move for me | off · on |

- **Show** points out what the opponent would play, and moves nothing. The player goes back, plays one of the moves, or lets the opponent choose with **The engine's move**.
- **Show and play** is as described below. **Back** then goes to the player's last turn, and otherwise one move. Where the player has gone all the way back, or a button has led to the position, the opponent shows its moves but waits.
- **My level** considers up to three moves. **Best moves** is the one the bar is judged by, at full strength.
- **Start again** is always there.
- It is told whose turn it is. Where the opponent does not move by itself, the button for the engine's move is called **Opponent's move**.
- Under the strength it is told who chooses the opponent's moves. At **My level** that is Maia-3, with the rating of the players it plays like, or Stockfish. With **Best moves** it is Stockfish at full strength. The bar is marked **Stockfish**, since it always judges.
- When a Line is complete, the row above the board says so, with what the player can do next: **Play on**, the next Line, and what the main button leads to. The opponent waits until the player goes on. Before, it moved after 1.5 seconds, and the owner did not notice that the Line was over. After a Snapshot or an Exercise it still moves by itself, since those come one after another.
- When the game is over, the same row says who won, with **Back**, what follows and **Start again**. The king that is mated is marked, and the sound of the end is heard. It is not a dialog, since that would hide the position.
- The choices are remembered, one set for Turning Points with the Exercises from the player's own games, and one for all else. At first: *Show* and *Best moves* for the first, *Show and play* and *My level* for the other, and no help with the player's own moves.
- The bar is there whenever Stockfish is, and has no switch.
- Before an Exercise from the player's own game is solved, its own box for the move stays, starts unticked, and counts as a Wrong Move. Nothing else is pointed out or played then, except that the piece to move is marked after two Wrong Moves, as in every Exercise. The arrow comes only with the box.
- **Play on from here** is also on the page of an Opening and in the Opening Tree, from the position that is shown.
- Without Stockfish: Turning Points follow the lines that are stored, as before. Elsewhere the offer is in the place of the switches, and the player moves for both Sides.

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

- Good moves are far more likely than bad ones. At first all within the limit were equally likely, and as a Beginner the opponent played 10. Rc1 and then 11. Rb1 in the Scandinavian Defense, which the owner found unrealistic: Rb1 costs only 0.9 pawns, but no plan leads to it.

### Next: measure it

Agreed with the owner on 2027-01-01, after this is in `main`.

1. Measure real games from the Lichess database at each Level, in moves after the opening: how much a move loses, how often a piece or a mate in one is missed. Some of the games have Stockfish's judgement already. Measure the opponent in the same positions, and tune it. Check on games that were not used to tune it.
2. Measure also how often the opponent picks the move that was really played. The size of the mistakes does not tell whether a person would make them.
3. Measure Maia-3 in the same way, in a prototype outside the app (#47). It is an extra download, so it must be clearly better.

Measured on 2027-01-01, see `docs/research/2027-01-01-measured-opponent.md`. The owner decided the same day that the opponent may give pieces away and miss mates about as often as players at the Level do.

The owner also decided that Maia-3 chooses the moves at the player's Level when the player has downloaded it (ADR 0006). Without it, Stockfish chooses as before.

## Must not happen

- Anything played after the end is stored, or changes the result or when it returns.
- The bar, an arrow or the opponent's move gives an answer away before the Line or Exercise is complete.
- Next waits for the Engine, or an answer reaches the next Line or Exercise.
- The Engine runs on after the player has left the session.
- The Engine disturbs a run that goes through games, or the other way round. While it is busy, say so, and let the player move for both Sides. Maia-3 does not need the Engine, so at **My level** it goes on playing, and only the judgement is missing.

## For the builder

- The bar is `ChanceBar.svelte`, and `ExploreBoard.svelte` shows it beside a board. Keep its room through the whole session when the box is ticked, so that the board does not change size when it is complete.
- `Exploring` and `fromEnd` (`src/lib/exploring.svelte.ts`) hold the moves tried. `fromEnd` never asks for a judgement today. `explore_turning_point` and `judge_one` in `src-tauri/src/turning_points.rs` show how one position is judged, with `EngineUse` and `KeptEngine`.
- `Engine::judge` takes the number of positions to search and of lines, so it can give the candidates. Choosing among them is a rule of training, so it belongs in the Trainer, with tests.
- `Board.svelte` takes one arrow today, and must take several.
- `EngineDownload.svelte` is the offer.
- `GLOSSARY.md` says that nothing but the player's games needs the Engine, and that it is never used during a game. Reword it.

## Left out

- A strength between the two, or an exact rating.
- The bot (#46), which can use the same opponent.
