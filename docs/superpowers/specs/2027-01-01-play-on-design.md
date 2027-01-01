# Playing on after a Line, a Snapshot or an Exercise

Part 1 of #45: without the Engine. Part 2, where the Engine answers, gets a design of its own. Terms follow `GLOSSARY.md`.

## Why

When a Line or an Exercise is complete, the board stops, just when the player wants to see what comes next. The owner wants to go on from there without asking for it: the board stays live, and a move is enough.

That playing on makes better players is an assumption. We have found no research on it.

## What the player sees

    ┌──────────────┐  Nf3 is right!
    │              │  (the explanation, as before)
    │    board     │
    │              │  You can play on from here, for both sides.
    └──────────────┘  [ Next ]  [ Back to today ]

After a move:

    ┌──────────────┐  Nf3 is right!
    │              │  (the explanation, as before)
    │    board     │
    │              │  8... Be7 9. d4
    └──────────────┘  [ Back ]  [ Start again ]
                      [ Next ]  [ Back to today ]

- **There is no button for playing on.** When a Line (in Learn and Practice), a Snapshot or an Exercise is complete, the pieces of the Side to move can be moved, for both Sides in turn.
- **The result and the explanation stay.** One line says that the player can play on. The moves tried take its place.
- **Back** takes back one move. **Start again** goes to the position where the Line or Exercise was complete. Both come with the first move, and are not in the way before it.
- **Next** and the other buttons are where they were and do the same. The main button stays the main one.
- Every move is heard, also Back, as on the board of a Turning Point.
- When the game is over, by mate or a draw, a text says so, and Back still works. If it is over already when the Exercise is complete, as after mate in one and mate in two, nothing is offered.

## Must not happen

- Anything played after the end is stored, or changes whether it was right, when it returns, or the numbers of the session.
- Playing on becomes a step before Next.
- A text mentions the Engine or offers the download. That belongs to part 2.
- A session that mixes Motifs or Openings tells more than it does today.

## Approaches

- **One command that takes a position and the moves tried (chosen).** It works from any position, which part 2 and the bot (#46) also need.
- **A command each for the Line, the Snapshot and the Exercise.** The same work three times, and of no use to the bot.
- **The rules of chess in the UI.** No commands, but two sets of rules to keep alike.

A **Play on** button was the first proposal. The owner preferred that it just goes on.

## For the builder

- **Trainer:** `SessionView` and `ExerciseView` get the position in FEN when they are complete and the game is not over, otherwise `None`. The UI needs it because `Position` has only the pieces, and not castling, en passant or whose turn it is.
- **Trainer:** `turning_point::explore` already plays the moves, makes a pawn a queen, and finds the legal moves and the end. Move that part out and use it in both places. The new function takes the FEN and the moves, needs no stored progress, and gives `None` for a position or a move that is not legal.
- **UI:** `Exploring` takes a start (position, Side, number of the first move, and how to ask the Trainer) instead of a `TurningPointView`. Without the Engine it never asks for a judgement. What is only about Turning Points (the verdict, the three views, the Engine's move) must work as today on their page.
- **UI:** one small component with the text, the moves, Back and Start again, used by `Session.svelte` and `Exercise.svelte`. `ExploreTools.svelte` is about the Engine and stays as it is.
- The numbers of the moves come from the FEN, so they are right for a Line. For an Exercise, check that the numbers in the content are real.
- Exercises from the player's own games have the board of their Turning Point already, and keep it. If the Turning Point is no longer among those chosen, they play on like the others.
- An answer that arrives after the player has gone on to the next Line or Exercise is ignored.

### Tests

In the Trainer: playing on for both Sides, castling and promotion, mate and a draw, a move and a position that are not legal, no FEN before the end or after mate, and that progress is the same before and after. The tests of Turning Points must pass unchanged. In the app: each of the four places by hand, and that Next works after playing on.

## Left out

- The bar that tells who is ahead, and judging the moves.
- Arrow keys for Back.
- Choosing what a pawn becomes: always a queen, as elsewhere. *Changed later on 2027-01-01: the player chooses, on every board.*

## Next

**Changed on 2027-01-01:** part 2 comes first, with Stockfish, and the prototype of #47 afterwards. See `2027-01-01-play-on-against-the-engine-design.md`.

1. **The prototype of #47:** compare Maia-3 with Stockfish made weaker, at the three Levels. `UCI_Elo` goes no lower than 1320 and is not Lichess ratings, so it does not suit beginners. The owner wants an opponent that matches the player. This changes #47, which says that the bot does not wait for it.
2. **Part 2 of #45**, with the opponent that came out best:
   - It makes the opponent's moves itself. The player never moves for it.
   - Arrows show the moves it considers, and after one or two seconds it plays one of them. `Board.svelte` takes one arrow today. In Learn, the opponent's arrow is shown for 1.1 seconds.
   - If the opponent is to move when the Line or Exercise is complete, it does so by itself. When the player answers, the game is on. If the player is to move, it waits for them.
   - The explanation stays when the board changes, and Back leads to the position it is about.
   - `GLOSSARY.md` says that the Engine is never used during a game. That must be reworded.
3. **The bot (#46)** uses the same opponent.
