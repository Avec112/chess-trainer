# All Openings as one tree of moves

**Status: approved by the owner and built on 2026-12-29.** Issue #42. The owner tried a clickable prototype and said that it is what they had in mind. Terms follow `GLOSSARY.md`.

## Why

The owner wants a new way to see the game: you choose a move, the opponent has several replies, you choose again, and the choices not taken stay beside the way you went. It is for looking around, and for seeing how the Openings hang together. After 1. e4 e5 2. Nf3 Nc6, the third move decides whether it becomes the Italian Game, the Ruy Lopez or the Scotch Game. Nothing in the app shows that today.

It is not a form of training, and we do not claim that it makes anyone better. Learn and Practice stay as they are.

## What the player sees

```
‹ All openings        [ White | Black ]   [ Beginner | Improving | Experienced ]

               Start                             ┌──────────────┐
      c4 1%    e4 67%      d4 20%                │              │
     English  10 openings 3 openings             │    board     │
  c6    e6    e5    d5    c5    +5 more          │              │
  5%    6%    60%   12%   5%                     └──────────────┘
     Nc3 6%  Nf3 56%  Bc4 12%  f4 2%             3. Bb5
     Vienna 5 openings Bishop's King's Gambit    Attack the knight that defends e5.
        d6   Nc6   Nf6   Bc5   +3 more           How often White plays it, by rating
        11%  57%   14%   5%                       600–1099  ██ 13%
     Bb5 13%  Bc4 40%  d4 16%                    1100–1499  ███ 18%
     Ruy Lopez Italian  Scotch                   1500–1999  ███ 21%
```

1. **A page of its own**, opened by a button beside **Your games** on the page with all Openings. One tree holds all Openings the player plays as White, another all as Black.
2. **One move in each node.** White's moves are light and Black's are dark. The tree grows downwards.
3. **The way chosen** is marked from the start to the current move, and the moves not chosen stay on both sides. The most common stands in the middle and the rarer ones further out. What does not fit is folded behind "+5 more".
4. **How often a move is played** stands on every node that has a number, at the Level chosen, and thicker lines mean more common. This also goes for Beginner, where the rest of the app shows no numbers. Where the player chooses between Openings, the name stands under the move and the number beside it.
5. **Pointing at a move**, or reaching it with the Tab key, shows the position before it with one arrow, in the colors Learn has: one for the player's moves and one for the opponent's. The piece itself is not marked, because the arrow tells both which piece and where to. Clicking plays the move.
6. **Beside the board** are the explanation, how often the move is played at all three Levels, how many of 100 games get there, and the Openings it leads to.
7. **Go to the Opening.** Once only one Opening is left, a button opens its page at this position. Three Lines are in two Openings to the end, and there both have a button.
8. Pieces can be moved on the board, and the arrow keys step: up and down along the tree, left and right between the moves beside each other. Moves are heard as on other boards.
9. **The scroll wheel** moves the tree sideways when it can only scroll sideways: up goes left and down goes right. When it can also scroll up and down, the wheel does that, and the player scrolls sideways by hand.

## Goals, and what it must not do

- **Only show what we have.** The tree never says that a reply or an Opening is missing. Filling the gaps is our job and not the player's, and has an issue of its own.
- Never look surer than we are. One node is one move, since the opponent plays the only reply in our Lines just about half the time. Where there are too few games, the line is dotted and there is no number.
- New Openings and Lines show up by themselves.
- It must fit in the smallest window (1000 by 600). The tree scrolls in its own area, and the current move and the next two stay in view.

## Approaches

- **One move in each node, growing downwards (chosen).** An Opening is long but has few common replies to each move, so the length matters most. The window has room for about eight moves down and five beside each other.
- **The same, growing across.** About four or five moves deep in the app's window, with ten beside each other. In the prototype behind a switch, which is not built.
- **Moves without a choice gathered in one box.** The first prototype. It hid how unsure those moves are, and the owner did not recognise it as a tree.
- **A tree on the page of each Opening.** There the player always has one move, so it soon becomes a straight stem, and the page already lists the moves.

## For the builder

- The Trainer merges the Openings of a Side into one tree by the moves played, with the ids of the Openings that go through each node. `Opening.tree` has the moves, the positions and the explanations. When Openings explain a move differently, the first in the Register counts. The same position reached by other moves stays apart.
- The numbers come from `Frequencies` for all three Levels, not from `Guide`, which leaves them out for Beginner. The limit of 100 games stays.
- **The player's own moves are only counted where an Opening for the other Side has the same position.** That gives 9 of the 20 places where the player chooses between moves, the most important among them. `crates/count-moves` must also count the positions where our Lines for one Side have more than one move for the player, and the moves must be counted again. Only those positions, so that `frequencies.toml` stays small. The tree works before that, without those numbers.
- "How many of 100 games" multiplies the shares of the opponent's moves, not the player's own.
- `Board.svelte` has the arrow (`arrow`), and `geometry.ts` tells which pieces moved.
- The nodes slide when the tree changes, so only a pointer that really moves may count as pointing. Otherwise the board jumps to whatever slides under it.
- The wheel is turned sideways only when the tree's area has nothing to scroll up or down (`scrollHeight <= clientHeight`). A wheel or touchpad that scrolls sideways by itself keeps doing so. Not in the prototype.
- A word for the tree goes into `GLOSSARY.md` when it is built.
- The Level chosen here is the player's own, the same as in Settings (changed in `2026-12-29-menu-and-levels-design.md`).

## Left out

- **Win rates.** The dump has the results, but they say more about the players than the moves at these ratings (`2026-12-23-common-moves-design.md`), and could tempt beginners into bad moves that win because nobody punishes them.
- One number for all ratings. More than half of the games counted are from the strongest group, and replies differ much: 1. e4 c5 is played in 5% of the games at 600–1099 and 19% at 1500–1999.
- Hiding the player's moves as training, a chart to print, Learned Lines, and Your Games.
