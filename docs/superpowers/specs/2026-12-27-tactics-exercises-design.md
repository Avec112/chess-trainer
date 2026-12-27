# Exercises: tactics

Issue: #33. Builds on [the design for mate](2026-12-26-mate-exercises-design.md), and only tells what differs. Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. Claude made the other choices while the owner was away, so they can be changed.

## Status

- [x] Investigation: the whole Lichess database counted, and research looked up
- [x] Design
- [x] The tool that makes packs
- [x] Rules in the Trainer, examples and 20 exercises for each motif and Level
- [x] The page Exercises, README and GLOSSARY
- [x] Check against this design
- [x] Packs published as `exercises-2`, and their rows in `packs.csv`
- [x] All checks and CI

## What is made

- **Four new motifs:** fork, pin, skewer and discovered attack.
- **No battery.** See [below](#battery-left-out).
- Everything else is as for mate: examples first, 10 in a session, mixed sessions, return after 1, 3 and 7 days, Today, packs and the wait between fetches (decided).

## What the research says

| Finding | Used for | How sure |
|---|---|---|
| [Comparing two cases helps, more so with the rule afterwards](https://api.openalex.org/works/doi:10.1080/00461520.2013.775712) | The two examples of a motif look different, and the last explanation ends with the rule | Good (57 experiments), but not chess, and only the abstract was read |
| [Mixing helps mainly when the categories look alike](https://pmc.ncbi.nlm.nih.gov/articles/PMC4141442/) | Pin and skewer are motifs of their own, and meet in mixed sessions | Moderate: invented shapes, not chess |
| [Concrete explanations of forks and pins beat empty ones, but not clearly no explanation](https://arxiv.org/pdf/2511.03730) | The rule of the motif is shown when the exercise is solved | Weak: a preprint, 70 people tested |

We found no study showing that exercises with these motifs make anybody stronger, and none on skewer, discovered attack or battery. So the app must not promise it, and we measure as for mate.

## The introduction

Asked for by the owner on 2026-12-27: explain the tactic to those who need it, without being in the way of those who do not.

- The first time a tactic is opened, one page tells the idea, why it works and what to look for. The board shows the first example after the player's move.
- From there the player goes to the examples, or straight to training.
- It never comes by itself again, and never in mixed sessions or from Today. The button **How it works** opens it, and the examples after it.

## Rules for the exercises

The player moves, the app plays the stored answer, and the player takes the gain. Every exercise has these two moves.

| Motif | To the player | The rule in the tool |
|---|---|---|
| Fork | One piece attacks two at once, and then takes one of them | The moved piece has at least two targets. It takes one of them next, and did not attack that one before |
| Pin | Your move pins a piece to its king, and you win it | The moved piece pins a piece to the king. That piece is then taken, or it takes the pinner, is worth more, and is taken back |
| Skewer | You attack a valuable piece, it moves away, and you take the one behind | The moved piece has a target in front, and only that between it and a piece worth the same or less. The front one moves, and the back one is taken |
| Discovered attack | A piece moves out of the way, and the one behind it gets something to attack | The move leaves the line between an own piece and a target. That piece then takes the target. Or the target is the king, and the piece that moved takes a target of its own |

- **A target** is the king, a piece worth more than the attacker, or a piece that nothing guards.
- **For all:** Lichess has tagged the puzzle with the motif, and the rule agrees. The tag alone is not enough: for pins the rule rejects more than half. The first move takes at most a pawn, the last move takes a piece, the player ends up with more material than before, and there is never a mate in one.
- **One motif each.** A puzzle that fits several is left out, so a mixed session never has two right names for one exercise. That costs at most 2.2 %.
- **What the check found:** the first version let through 33 exercises where the last move took nothing, and some 230 where the player won no material. The rule was fixed and every pack made again before they were published.
- **Seen by eye:** 44 forks, 44 discovered attacks, 45 skewers and 53 pins at random, all right. Claude judged them, so a chess player should look at some too.

### A good move is never called wrong

A rule cannot tell which moves are good in tactics, as it can for mate. So Stockfish 19 judges both of the player's positions when we make the packs, with 300,000 nodes:

- **The solution is at least 2 pawns ahead, and every other move at most half a pawn ahead.** Any other exercise is left out.
- Between 90 and 96 % pass. A separate script searched about 1200 of them seven times deeper. No other move was more than 0.9 pawns ahead, and the solution was always clearly best. The highest we saw, at 20 million nodes, was 0.98.
- A move that wins less can still be up to about half a pawn ahead. For these motifs the app therefore says that there is a better move, not that the move is bad.
- Every mate is right, as before. The player needs no engine.

## How many there are

Each motif and Level has 20 exercises in the app and the rest in packs, at most 10. That is 90,265 in all, with the filters used for mate. More puzzles than this pass for the ones with 10,020.

| | Beginner | Improving | Experienced |
|---|---|---|---|
| Fork | 10,020 | 10,020 | 10,020 |
| Pin | 2156 | 9309 | 4528 |
| Skewer | 4649 | 9185 | 4650 |
| Discovered attack | 5688 | 10,020 | 10,020 |

### Battery, left out

- Lichess has no tag for it. A rule of our own finds real ones (31 of 31), but only 4 for Beginner, 99 for Improving and 318 for Experienced.
- A battery is a slow threat, while puzzles are mostly forced moves. Longer puzzles add nothing for Beginner.

## The page Exercises

Chosen by the owner on 2026-12-27 from three proposals, since rows with text and buttons were hard to look over.

- Each motif is a card, as on Openings: the name, a few words, how many are solved, and how many are due. Two groups, **Mate** and **Tactics**, fit in 1000x600.
- A card opens the page of the motif, with an example on the board, **Train**, **How it works** (**Examples** for mate) and fetching. After a session the player comes back there.
- **Mixed exercises** stands at the top once two motifs are started. It is the only yellow button on the page.

## The packs

- In a release of their own, `exercises-2`: a pre-release, and never the latest one. The files and rows of `exercises-1` are never changed (decided).
- The rows for the new packs in `packs.csv` end with the name of their release. A row without it is in `exercises-1`.
- No puzzle is used twice, also not one from `exercises-1`.

## Left out

- Battery (#37), and pins to a queen or rook. A piece pinned to those can still move, so the rule would be harder to explain.
- Exercises where the tempting fork does not work. A [study](https://journals.plos.org/plosone/article/file?id=10.1371/journal.pone.0075796&type=printable) found that a familiar move hides a better one, but not that such exercises help (#39).
- More variety among the pins (#38). Most are against the queen, which takes the piece that pins her.
- Longer solutions, trades (#34) and candidate moves (#35).
