# Turning points: learning from the player's own games

Issue: #40. Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided earlier. The rest is a proposal for discussion, built on a branch while the owner was away, with no questions asked. [The assumptions](#assumptions) are listed so each can be turned down.

## Why

The owner wants the app to go through the player's finished games, find what went wrong and what was missed, show what comes back, and recommend training that fits the player's Level and real needs, also as Exercises made from the player's own games.

- The strategy asks for training that tells the player what to train, why, and how (D-16), fitted to the player (D-19), and tied to their own games between games, never during one (H-17).
- It names this very idea as a hypothesis to try: a voluntary engine on the player's computer that finds what mattered in their games and gives personal Exercises (H-19).
- **Your Games** counts openings. It cannot say whether a move was good: leaving the Lines is a choice. Saying more takes a chess engine (#22).
- An engine is no reason to leave out a form of training. The app says what it needs, and the player chooses whether to download it (decided, #22).

## What the research says

| Finding | Used for | How sure |
|---|---|---|
| [Being wrong and then shown the right answer helps learning, most of all when one was sure](https://doi.org/10.1146/annurev-psych-010416-044022) | The player sees their own move beside the better one, and then finds it themselves | Good, but facts and concepts in the laboratory, not chess |
| [Testing oneself and spreading it over time are the two best-supported ways to learn](https://doi.org/10.1177/1529100612453266) | Turning Points become Exercises that return after 1, 3 and 7 days | Strong, but school subjects |
| [Serious study alone predicts chess skill best](https://doi.org/10.1002/acp.1106), though [another study found games played matter most and study little](https://doi.org/10.1002/acp.1834) | Training between games as an addition to playing, with no promise | Mixed: what players remember of their hours, no experiment |
| [Among 44,000 players, deliberate practice went with faster gains than playing](https://doi.org/10.1177/09567976261452568) | The same | Abstract only; not about going through one's own games |
| [What makes a position hard explains more of the big slips than rating or time does](https://arxiv.org/abs/1606.04956) | One line for everybody, not one per Level. Clocks are left out | Good, but endgames with six pieces in fast games |
| [Lichess calls a drop of 15 points in the chance of winning a blunder](https://github.com/lichess-org/lila), and [a study of human play used 10](https://arxiv.org/abs/2006.01855) | Where the line for a Turning Point goes | A convention, fitted on strong players' games. Not shown to be right for learning |
| [Lichess makes its puzzles only where the best move is more than 35 points ahead of the second](https://github.com/ornicar/lichess-puzzler) | When a Turning Point becomes an Exercise, so a good move is never called wrong | A working practice behind millions of puzzles, not research |

Read as summaries and abstracts, not in full: `docs/research/2026-12-28-game-review.md` has the quotes, the links and what we could not confirm. We found no study showing that going through one's own games with an engine makes a player better. So this is a hypothesis that the app measures ([Does it work?](#does-it-work)), and the texts promise nothing.

## What the player sees

A new page, **Turning points**, opened from **Your games** and from **Exercises**:

```
Turning points                                  All your games
Positions from your own games where one move changed a lot,
found by the chess engine Stockfish on your computer.

[Go through 20 more games]        40 games gone through, 3 to 27 December

What comes back
  You left material that could be taken in 9 of 40 games.
  Before you move, look at what your opponent can take.   [Train from your games]
  You missed a mate in two in 4 of 40 games.              [Train mate in two]

From your games                              23 positions, 4 due
  [Train]

12 December, as White, move 14                A move that cost you
  You played 14. Bd3. Then 14... Nxe4 wins material.
  14. Nxe5 was better.                        Before: about even. After: losing.
9 December, as Black, move 22                 A chance you missed
  ...
```

1. **Without the Engine** the page explains what it is and offers **Download Stockfish, about 80 MB**. Nothing is downloaded by itself. Settings shows the Engine too, with **Remove**.
2. **Go through 20 games** takes, for each ticked Account, the 20 newest rated games of the Selection that have not been gone through, and lets the Engine judge them, one game at a time, the newest first. It shows "Game 7 of 20" and can be cancelled. What is done is kept. The player chooses the Accounts, Speeds and period, see [the game selection design](2026-12-28-game-selection-design.md).
3. **A Turning Point** is shown on the board: the position, the move the player played and what followed, and the move the Engine prefers with its line. The words name what was there when the rules of chess can tell: mate, a Motif, or material that could be taken. Otherwise they say that the Engine prefers another move, and that we cannot say why.
4. **What comes back** names at most three things that returned in several games, each with one sentence of advice and one button to train it: the Motif that fits, or the player's own positions.
5. **From your games** is a Motif like the others. Its Exercises are the player's own Turning Points. They come back after 1, 3 and 7 days when missed, are in **Repeat exercises** on Today, and in **Mixed exercises**, where the Motif is named only when the Exercise is solved.
6. **In such an Exercise** the player either finds the better move, or, when the move they played could be answered in one clearly best way, finds that answer from the opponent's side. When it is solved, the app says what the player played in the game.
7. **A Beginner** sees only the Turning Points that can be named, with a count of the others and a way to show them. The other Levels see all.

8. **On the board** the player can try a move before anything is shown, and the app says what it was: the move they played in the game, the move the Engine prefers, another move that also costs, or one that holds. They can go on from there, with their own moves or the Engine's, one move at a time, and take moves back (decided, after the owner tried the page).
9. **A bar** to the left of the board shows the Engine's judgement of White against Black in the position on the board. It moves when the board goes from the position to what the player played. Inside it is the Engine's score in pawns, such as 1.8, or M3 for mate in three: at the bottom, on the player's side, when they are ahead, and at the top when the opponent is (decided).

The page never calls a move a mistake or a blunder, and never shows the opponent.

## Rules

- **Whose moves:** only the player's. The opponent's moves are judged to know the position, never shown as theirs to blame.
- **The chance of winning** is worked out from the Engine's score with the formula Lichess uses: `100 / (1 + e^(-0.00368208 * centipawns))`, with at most 10 pawns either way. Mate counts as 100 or 0.
- **A Turning Point** is a move by the player after which their chance of winning is at least 15 points lower than after the Engine's best move. That is the line Lichess draws for a blunder. Smaller differences are left out for everybody: they are less certain, and harder to explain.
- **Twice:** every position gets a quick judgement (150,000 positions searched). Those that look like Turning Points get a careful one (1,500,000, with the two best moves), also of the position after the player's move. Only the careful one counts.
- **A chance missed or a move that cost:** it is a chance missed when the player is about as well off after their move as before the opponent's last move (within 5 points, by the quick judgement of that position). The opponent gave something, and it was not taken. Otherwise the move cost something.
- **What was there**, from the Engine's line of three moves: the best line for a chance missed, and the opponent's answer for a move that cost.
  - Mate in one or two.
  - A Fork, Pin, Skewer or Discovered Attack, by the same rules as when we make Packs.
  - Material that could be taken. Two lines are followed from the position before the player's move: the best line, and the line played with the opponent's answer. In each, the material is counted when the taking is over: three moves in or later, where the next move takes nothing. For a chance missed, the best move takes something, and the best line leaves the player at least two pawns better off than both the line played and where they stood. For a move that cost, the opponent's answer takes something, and the line played leaves the player at least two pawns worse off than both the best line and where they stood. A line that ends before the taking is over names nothing, so an exchange is never named.
  - Otherwise nothing is named.
- **An Exercise** is made when one move is clearly best: the second best move is more than 35 points behind, as when Lichess makes its puzzles. For a chance missed it is the best move. For a move that cost, it is the opponent's best answer, and if that is not clear, the player's best move. Any mate is right, as in other Exercises.
- **What comes back** counts, in the 40 games last gone through, the games with each thing: what was there, and whether it was missed or cost something. At least 3 games, and at most three pieces of advice, most games first. Mate missed leads to Mate in one or Mate in two, mate allowed to Defend against mate, a Motif to that Motif, and material that could be taken to From your games.
- **Level** changes what is shown, not what is stored, so changing Level needs no new run.

### Trying the position

- **The moves** are played from the position before the player's move, for both sides. **The engine's move** plays what the Engine prefers in the position on the board, so pressing it again and again shows how a line goes on.
- **Along the two lines that are stored**, the best line and the move played with its answers, the judgement and the Engine's moves come from what was stored. That works without the Engine too.
- **Off those lines** the Engine judges the position then and there, with a careful judgement. Without the Engine, or while it goes through games, such a move can be played but is not judged, and the page says so.
- **The first move tried** gets one of four answers: the move played in the game, the move the Engine prefers, a move that also costs (at least 15 points below the best move, the line for a Turning Point), or a move that holds.
- **The arrow** shows the Engine's move for the opponent. For the player's own side it is shown only when they ask for it, so they can think first.
- **The bar** is filled by White's chance of winning in the position on the board, and the number in it is the Engine's own score. It is left empty where the position is not judged. Along a stored line, a mate comes one move closer for each move the mating side plays.
- **Nothing is stored**, and a move tried here is not a try at an Exercise.

## The Engine

- **Which:** Stockfish 19, the official program from the Stockfish project on GitHub, for the player's computer. The app knows the address, size and SHA-256 of each file in advance, and a file that does not match is thrown away, as for Packs.
- **How it runs:** as a program of its own that the app starts and talks to with text (UCI). It is not built into the app, and the app does not include or pass on a copy: the player's computer fetches it from Stockfish. Stockfish is GPL-3.0, the app is not (decided, #22; ADR 0005).
- **Fetching rules**, as for Packs: only when the player presses the button, a wait of 10 minutes after a fetch, doubling after failures up to a day, and stored so a restart does not end it.
- **Load:** half the cores of the computer, at most 4, and a table of 64 MB. The program used about 400 MB in all when we measured. One game took about 5 seconds on a fast desktop computer, so 20 games take some minutes on most.
- **Faults:** if the Engine does not answer within 30 seconds, or stops, the run ends with a message, and the games already done are kept.

## What is stored

On the player's computer, in the same file as the rest:

- For each game gone through: the Account, when the game ended and its Speed. This is how the app knows which games are new.
- For each Turning Point: the position, the opponent's last move, the move the player played, the Engine's two lines, the chances and the Engine's scores before and after, what was there, and whether it is an Exercise.
- Tries at the Exercises, like all others.

Not stored: the opponent's name or rating, clocks, links to the games, and whole games from Lichess, which are thrown away after the Engine has judged them. The rated games from Chess.com are kept, see [the game selection design](2026-12-28-game-selection-design.md). Removing the Account removes all of it. **Reset progress** removes the tries and keeps the Turning Points, as it keeps the counts.

`README.md` and the privacy text on the page say this. It is more than the counts that Your Games stores, and it comes from the same two sites.

## Does it work?

The app stores what is needed to see it, on the player's computer, with no page yet:

- The share of own Exercises that are right when they return after 1, 3 and 7 days (remembering).
- The share of Exercises with the same Motif from Packs that are right on the first try, before and after (using it in new positions).
- Turning Points per game, by month (the games themselves). Many other things change this number, so it proves nothing alone.

### What we measured

The real app went through 21 real games, 20 of them from one Account on Lichess: 52 Turning Points, between 0 and 6 a game, 35 where the move cost and 17 chances missed. 12 could be named: material that could be taken in 7, a Fork in 4, and mate in two in 1. 14 became Exercises, 10 of them the opponent's answer. A game took about 5 seconds on a fast desktop computer.

The first rule for material named 4 plain exchanges. That is why it now waits until the taking is over, and compares the two lines.

Most Turning Points cannot be named, so a Beginner sees about one in four. These were not a beginner's games. Beginners leave pieces and mates more often, so their games should name more. That is not shown yet. If the Exercises are too few, the 35 points are the number to lower.

## Approaches

- **An Engine the player downloads, run beside the app (chosen).** Judges every move, works offline after the download, and keeps the app small and free of the GPL. Costs a download and some minutes of computing.
- **The rules of chess only, no Engine.** Finds mates in one and two that were missed or allowed, with no download. Says nothing about material or anything else, which is most of what happens in the games of our players.
- **The analysis the sites have made.** Lichess gives the Engine's scores only for games the player has already asked it to analyse, and Chess.com gives none. It would lean on their computing for our training (against D-12).
- **Stockfish inside the app.** No download step, but everybody gets 80 MB, and the app would pass on GPL software and take on its duties.
- **Stockfish in the web view (WASM).** The same duties, slower, and the page is not allowed network or workers today.

## Assumptions

Made without asking. Each is easy to change, and the first three are the ones that matter most.

1. **The owner wants this built now.** The strategy says H-19 is a hypothesis with no order to build. The request for this work is taken as that order, for a branch, not a release.
2. **Both sites.** Lichess was judged fine (#16). For Chess.com the terms are unclear on what is made from the games (#17, legal analysis). The app is not sold, and Your Games already uses the games, so they are in. One constant turns a site off.
3. **Positions from games may be stored**, with the moves, as above. This goes further than "only counts are stored".
4. **One line for everybody** (the one Lichess uses for a blunder), not a lower one for stronger players. We found no research for other lines. Level decides what is shown.
5. **The words.** "Turning point", "a move that cost you" and "a chance you missed", not mistake or blunder, to keep the app's way of not blaming. The glossary gets the terms.
6. **Finding the opponent's answer to one's own move** is a fair Exercise. It trains seeing what a move allows. Not shown by research: measured as above.
7. **20 games at a time, rated**, for each Account. The player chooses which Accounts, Speeds and period, blitz and rapid from the start. See [the game selection design](2026-12-28-game-selection-design.md).
8. **No link to the game and no opponent.** Less is stored, and the board shows the position anyway.
9. **The Engine is checked when it is fetched**, not each time it runs.
10. **Free.** Nothing here is behind payment, and nothing prepares for it (D-18, H-19).
11. **The player moves for both sides** when trying the position, and the Engine never answers by itself. The player presses for its move, or plays another.
12. **The bar is filled by the chance of winning**, like the words Before and After, since that is what a Turning Point is measured by. The number in it is in pawns, as players know it from other places (the number decided by the owner).
13. **Trying before being shown** builds on the same finding as the Exercises: being wrong and then shown the right answer helps. For going on through a line we have no research.

## Left out

- Today is not steered by the games (#21). Due Exercises from games are there like all others.
- Time trouble, since clocks are not read. Where in the game the Turning Points come.
- Smaller differences than the line above, and advice about plans or positions in words.
- Longer solutions than one move. Choosing which games to go through was left out at first, and came with [the game selection design](2026-12-28-game-selection-design.md).
- Games from files (PGN). It would cover games over the board and avoid the sites' terms.
- Using the Engine in other training (#34, #35, #39).
- A page for the numbers in [Does it work?](#does-it-work).

## For the builder

- **The rules live in the Trainer**, in a module of their own, tested through its public interface with a scripted judge in place of the Engine. The Trainer never starts a program. It gets a `Judge`: something that takes a position and returns the best lines with their scores.
- **The Engine and the network stay in `src-tauri`**: fetching and checking the file beside `packs.rs`, the UCI talk in a file of its own, and the run as a command with progress and cancel like `count_games`. The run must not hold the Trainer's lock while the Engine thinks.
- **`tactics.rs` moves** from `make-packs` into the Trainer, and `make-packs` uses it from there. Not copied.
- **The new Motif** has no Packs, no examples and no Level. Check every place that assumes a Motif has them.
- **Games** need the time they ended, and the fetches a "newer than" and a "how many". Through `Sites`, as today.
- **New migration** for the tables. Never change a released one. `remove_account` removes the new rows.
- **Windows:** start the Engine without a console window.
- `GLOSSARY.md` gets **Engine** and **Turning Point**, and the entries for Exercise, Motif and Your Games follow. `README.md`, the privacy texts and Credits (Stockfish, GPL-3.0, with a link to its source) follow.
- One test, ignored by default like the network tests, runs a real Stockfish on a short game with a known Turning Point.
