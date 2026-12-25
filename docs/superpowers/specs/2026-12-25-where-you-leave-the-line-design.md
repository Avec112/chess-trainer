# Where you leave the Line: from the player's games to training

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The rest is a proposal that the owner has not yet approved for building. Builds on Your Openings (#14) and Snapshots.

## Why

Your Openings says how often the player leaves the Lines first, but not where, nor what they played instead. The player cannot act on a number. This shows the position, and lets them train it.

- It is shown on the page of the Opening (decided).
- The games are not looked up again for each Opening. Chess.com only gives whole months, so that would fetch the same 200 games every time.

## What the research says

| Finding | Used for | How sure |
|---|---|---|
| [Errors followed by corrective feedback help learning, and feedback should explain](https://pubmed.ncbi.nlm.nih.gov/27648988/) | Showing the Line's move with its explanation next to the player's own | A review, but mostly laboratory studies |
| [Practice that adapts to how the learner does on each item beat fixed schedules, also later](https://doi.org/10.1037/xge0000170) | Training the positions the player gets wrong | Two experiments. It adapted when items return, not which are chosen |
| [Adaptive retrieval practice was not generally better](https://pmc.ncbi.nlm.nih.gov/articles/PMC7567101) | Not letting this replace the schedule of the Lines | One study, multiple choice |

The first two were read only as abstracts, the third only as a search summary. We found no study of training chess openings from the player's own games, so we measure it.

## What the player sees

On the page of an Opening, under its description:

```
▾ From your games: 2 positions · looked up today
Move 3, after d6: you played Nc3 (4) and d3 (2) · the line plays Nxe5
Move 4, after Nxe4: you played h3 (3) · the line plays Nf3
[Practice these positions]
```

1. A row is a button. It shows the position on the board, and selects a Line through it. **Forward** then shows the Line's move and its explanation, as it does today.
2. If a Line through the position is Learned, **Practice these positions** asks for it as a Snapshot.
3. If none is, the row says "not learned yet", and the page's own **Learn** button teaches the Line that was selected.
4. At most 3 rows, the most frequent first. Without any, nothing is shown.
5. The rows can be folded away, and are folded at first in a low window, so the buttons below stay visible.

**No blame:** the app does not know whether the player's move was bad, and never says so. "You played" and "the Line plays" are facts.

## Rules

- **Leaving:** as in Your Openings today. The player, not the opponent, makes the first move outside the Lines, counted from the last position that is in them.
- **At least 2 games** in the same position before it is shown. Once may be chance.
- **Forgotten or never learned:** only games from a later day than the Line was learned can show that a move was forgotten. A row for a Learned position therefore counts only those. One that is not Learned counts all games.
- **Practice these positions** starts a normal Snapshots session with only the shown, Learned positions. The tries are stored as usual, and the schedule of the Lines does not change.
- **New content:** the Line's move is found when the page is shown. A position that is no longer in a Line, or a move that now is, is left out.

## What is stored

For each Account: the Opening, the position, the move the player made, the number of games, and how many of them were played after the Line was learned. No game, opponent, date or address of a game.

- It is still only counts, so what we wrote in #17 holds. The games are thrown away once counted.
- It is replaced when the games are looked up again, and removed with the Account. **Reset progress** sets the number after learning to zero.
- The README and the text on the page must say that positions and moves are counted too.
- Counts from before this have no positions. The page says nothing until the player looks up the games again.

## Does it work?

- **Main number:** among positions the player practised from here, the share of later games that reach them where the player still leaves the Line. It needs the number of games that reach each position, which is one more count to store.
- With 200 games most positions occur a few times, so this says something only after months, and only added up over positions.

## Approaches

- **Count positions and moves when the games are looked up (chosen).** Works offline and at once, for all Openings, and later for **Today** (#21).
- **Look up the games when an Opening is opened.** Stores nothing, but waits every time, fetches the same games again, and training cannot use it.
- **Store the games.** Allows any analysis later, but the terms of Chess.com are unclear on it, and we do not need it.

## Left out

- Whether the player's move was bad, and other good moves. That needs a chess engine (#22).
- Letting this steer **Today** (#21).
- Positions where the opponent leaves the Lines. They show which Lines we lack, not what the player should train.
- Links to the games themselves.

## For the builder

- `Book::follow` in `crates/trainer/src/games.rs` already finds the last position in the Lines. `Topic::Taught` keeps only the move number.
- `Game` needs the day it was played: `end_time` from Chess.com, `lastMoveAt` from Lichess.
- `position_text` identifies the position, as in `snapshot_try`. A new migration adds the table. Never change a released one.
- `goToNode` in `src/lib/Browse.svelte` already shows a position and selects a Line.
- The pane beside the board is low at the smallest window (1000 x 600). Check that the move tree is still usable.
