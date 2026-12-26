# Exercises: mate, and later tactics

Issue: #26. Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The rest is a proposal that the owner approved on 2026-12-26.

## Why

The app teaches openings only. The owner wants it to train the rest of the game too: mate, tactics, trades, and finding the best move. Mate comes first because its answers are never in doubt.

- The first version has mate in one, mate in two and defending against mate. Fork, pin, skewer, discovered attack and battery follow with the same solution, in a design of their own (order decided).
- The app stays small. It ships with a few exercises, and the player fetches more only for what they want to train (decided).
- The app must not be able to burden other sites. After fetching, the player has to wait before fetching again (decided).
- The packs are ones we make, on GitHub (decided).
- Training must build on research that we can document (decided).

## What the research says

| Finding | Used for | How sure |
|---|---|---|
| [Mixing types beats one type at a time, most when they look alike](https://pubmed.ncbi.nlm.nih.gov/31556629/) | Mixed sessions that do not name the motif | Good (59 studies), but none we found was about chess |
| [Spaced repetition helps memory](https://pubmed.ncbi.nlm.nih.gov/19076480/) | Missed exercises return after some days | Strong, but facts, not chess |
| [Beginners often learn more from solved examples first](https://en.wikipedia.org/wiki/Worked-example_effect) | Each motif starts with a shown example | Good, but other subjects, and weaker for the experienced |
| [A study of about 44,000 players is said to rank puzzles last in rating gained per hour](https://www.democraticchess.com/chess-stories/do-chess-puzzles-help) | Short sessions. Exercises add to the openings, and do not replace them | Weak: only read in blogs, original not found |

These were read as summaries, not in full. We found no study showing which kind of chess exercise works best, so we measure it ourselves.

## What the player sees

A new page, **Exercises**:

```
Mate in one                                Fetched: 1000
  640 solved, 360 left.
  [Train]   [Fetch 1000 more, about 40 kB]

Mate in two                                20 included
  You move, the opponent answers, and you mate.
  Recommended: fetch 1000 at your Level.
  [Train]   [Fetch 1000, about 50 kB]

[Mixed exercises]
```

1. **The first time** a motif is opened, the app shows two solved examples with arrows and a short explanation.
2. **Train** gives 10 exercises with that motif. **Mixed exercises** gives 10 from all motifs the player has started, and does not name the motif until the exercise is solved.
3. The player sees the board from their own side, with the opponent's last move marked when it is known, and plays the move on the board.
4. A wrong move is taken back, with the same hints as in Snapshots: the second shows which piece to move, the third shows the arrow.
5. A missed exercise returns at the end of the session until it is right. Then it returns after 1, 3 and 7 days, and is done when it has been right each time. A miss starts this over.
6. The session ends with "8 of 10 right on the first try".

## Rules for the exercises

- **Mate in one:** every move that mates is right.
- **Mate in two:** the app plays the opponent's stored answer. We leave out exercises where more than one first move forces mate in two, so a good move is never called wrong. Every mating last move is right.
- **Defend against mate:** the opponent threatens mate in one, and only one move is good. We find these ourselves, since the Lichess theme `defensiveMove` is wider: the player is not in check, and if they could pass, the opponent would have mate in one. The player plays one move, and it must be the only one that stops the mate, checked with the rules. That gives 579 for Beginner, 583 for Improving and 372 for Experienced, so there is one pack at each Level. [What we measured](#defending-against-mate-measured).
- **Level:** Lichess rates its puzzles on a scale of their own, not the same as for games. Beginner gets below 1000, Improving 1000 to 1399 and Experienced 1400 to 1799. To be adjusted when we see how many are right.

## The packs

- **Source:** the [Lichess puzzle database](https://database.lichess.org/), 6.2 million puzzles under CC0. We download it once by hand when making packs. The app never asks Lichess for exercises: its API gives at most 50 at a time and asks not to be used for mass download.
- **Choice:** rating deviation at most 90, popularity at least 90 and at least 500 plays. In 90 % of the database that leaves 51,851 mates in one and 39,003 mates in two below 1000, 65,667 and 108,493 from 1000 to 1399, and 19,581 and 63,830 from 1400 to 1799.
- **A pack** has 1000 exercises with one motif at one Level, and there are at most 10 for each. Compressed, 1000 rows took 38 to 47 kB in a test. No exercise is in two packs.
- **In the app:** 20 exercises per motif and Level, and the solved examples.
- **Where:** files on a GitHub release of their own, such as `exercises-1`. It must never be marked as the latest release, because installed apps look for updates there. A published pack is never changed.
- **Known in advance:** the app has a list of the packs with address, size and checksum, so it needs no request to know what exists. A file that does not match its checksum is thrown away.

### Defending against mate, measured

Counted in the whole database of December 2026, with the filters above:

| | Beginner | Improving | Experienced |
|---|---|---|---|
| The opponent threatens mate in one, and the solution stops it (no mate puzzles) | 1615 | 10,436 | 15,450 |
| The same, and the solution is not a check | 210 | 2055 | 4449 |
| Only one move stops the mate, also in longer mates (chosen) | 41 | 169 | 173 |
| Together with the threats that somebody missed (chosen) | 579 | 583 | 372 |

- **The wide rules teach something else.** In most of these puzzles many moves stop the mate, and the solution is the one that also wins material. A player who stops the mate would often be told they are wrong.
- **Threats that somebody missed:** in a mate in one, we take the position before the mistake that allowed it, when the same mate was already threatened and only one move stops it. Many of those moves only delay the mate, so Stockfish 19 judges them when we make the packs. A move counts when the opponent is at most 2 pawns ahead after it. The player needs no engine.
- **What is missing in them:** the opponent's last move is not known, so the board cannot mark it. The rating is that of the mate, which is as hard to see. The puzzle's popularity and number of plays are not used, since they are about the mate.
- **Training that needs an engine on the player's computer** (decided): the app says which engine it needs, and the player chooses whether to download it (#22).

## Rules for fetching

- Only when the player presses the button, never by itself, and one pack at a time.
- A fetched pack is stored and never fetched again. The next press fetches the next pack.
- After a fetch there is a wait of 10 minutes. It is stored, so restarting the app does not end it. The button shows when it opens again.
- After a failure the wait is 10 minutes, then 20, 40 and so on, up to a day. A fetch that works sets it back.
- The app recommends more when fewer than 200 are unsolved. The player may fetch before that.
- Without a network, everything already fetched works.

## Does it work?

Stored for each first try: the exercise, the date, whether it was right, and the time used. It stays on the player's computer, and Reset progress removes it, but keeps the packs. The main number is the share of new exercises that are right on the first try, per motif and month. It gets no page yet. It shows whether the player finds more mates here, not whether the rating rises.

## Approaches

- **Our own packs, fetched on request (chosen).** The app stays small, Lichess is left alone, and the player decides. We have to make and publish the packs.
- **A selection of thousands inside the app.** Simplest, and about 0.5 MB for 12,600, but everybody gets everything, and more needs a new version.
- **Let the app download the Lichess database.** About 310 MB, most of it never used.
- **Ask the Lichess API.** Not allowed for this use.
- **Make exercises from the player's games.** Most personal, but needs Stockfish (#22). A later addition.

## Left out

- Tactics, trades, endgames, safe moves and candidate moves. Each gets its own design.
- A rating for the player, a countdown and streaks.
- Exercises in **Today**. Decided when we know whether they are used.

## For the builder

- The rules live in the Trainer, tested through its public interface with a fixed clock and randomness, as for Snapshots. The network code stays in `src-tauri`, beside `sites.rs`.
- Lichess stores the position before the opponent's last move. The first move in `Moves` is the opponent's.
- The tool that makes packs is a small program in `crates/`, like `count-moves`, with the filters above and a check of every solution with the chess rules.
- New migrations add the tables. Never change a released one.
- `GLOSSARY.md` gets **Exercise**, **Motif** and **Pack**. Credit Lichess on the credits page.
