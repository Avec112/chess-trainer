# Teach what is most common, easiest and most robust

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. Everything else is a proposal from the design work, open to correction.

## Why

The app is a tool for beginners, so what it teaches should follow from what they meet. Today the 27 Lines are chosen by hand, and nothing in the app says how common a move is.

The owner's principles (decided):

- Teach the most common first, combined with the easiest.
- Prefer openings that work against most replies, with moves that can be memorised and played in most cases.
- Openings that are specific and depend on the opponent's moves are not preferred for beginners.
- No Opening is removed, and the player stays free to choose anything.
- The register grows by many Openings, with more Lines and perhaps longer ones. The player can search it.

- The player's rating decides how many Lines to learn and how deep they go, and the player can override it.
- It must be easy, without too much information for a beginner.

The player chooses their own moves, so "common" is about the **opponent's** replies.

## What the numbers say

Measured on the first 387,228 games in the Lichess dump for November 2026 (CC0), without bullet, both players in the same rating band.

If the player follows our moves, the share of games (600-1099) that is still inside our Lines after the opponent's first, second and third move. As Black, White's first move is the first one:

| Opening | 1 | 2 | 3 |
|---|---|---|---|
| Italian Game | 57% | 39% | 22% |
| Ruy Lopez | 57% | 32% | 22% |
| Queen's Gambit | 53% | 37% | 11% |
| London System | 61% | 11% | 2% |
| Black: 1...e5 | 65% | 44% | 23% |
| Black: Scandinavian | 65% | 41% | 23% |
| Black: Caro-Kann | 65% | 20% | 18% |
| Black: 1...d5 | 22% | 13% | 5% |

- The London answers almost everything with the same setup, yet our Lines miss even the most common reply (2...Nc6, 38%).
- As Black, 65% of games start with 1. e4, 22% with 1. d4 and 13% with something else, which the register has no group for.
- 40 opening families cover 92% of the games.
- Few exact positions are common after 8 half-moves. **More Lines help far more than longer ones.**
- The London is not a beginner's favourite: 3.4% of games below 800, rising to 7.1% at 1200-1499 (735,743 games, November 2026, no bullet, at most 200 points apart). White scores about as well with it as with the Italian Game, so it is not a bad choice.
- Below 1000, five Lines cover 63% of the opponent's first two replies if White plays 1. e4, 2. Nf3 and aims for the Italian Game, against 47% for the London. Ten cover 75% and 56%.
- The bands differ. The Sicilian is 4% of games at 600-1099 and 12% at 1500-1999.

## Goals

1. The player sees how common each opponent reply is, for players at their own level.
2. A new player gets one recommended path: one Opening as White, one against 1. e4, one against 1. d4.
3. Those three Openings cover the replies beginners meet most, and give a plan for the rest.
4. The register can hold about 40 Openings and still be easy to use.

## Non-goals

- Letting the player step outside a Line and play on, or a chess engine in the app. Training a setup against any reply may be built on this later.
- Statistics from the player's own games.
- Fetching numbers while the app runs.
- Win rates. They say more about the players than the moves at this level.

## Anti-goals

- Hiding or locking Openings. The path recommends, it never blocks.
- Drowning a beginner. Level is one choice that sets everything else, and a beginner sees words, not numbers.
- Adding Openings faster than their moves and explanations can be checked.

## Approaches

1. **Fill the gaps.** Keep eight equal Openings and add Lines. Least work, but a beginner still has to choose among them.
2. **A starter course (chosen).** One Opening for each situation, taught in a fixed order, with everything else still available. The owner chose this, on the condition that the freedom to choose is kept.
3. **Train setups instead of Lines.** Fits "works against anything" best, but needs new training rules. It can be built on top of 2.

## The parts

Four parts, each planned and released on its own, in this order.

### A. Frequencies

- A maintainer's tool reads a Lichess dump and counts, for every position in our Opening trees, how often each next move is played, in three bands of Lichess rating: 600-1099, 1100-1499 and 1500-1999. Both players must be in the band. Bullet is left out.
- Moves that are common but missing from our trees are counted too. The tool lists them by how often a player would meet them. That list drives parts B and D.
- An Opening's file says where the Opening begins, as a number of half-moves shared by its Lines (London: 1. d4; Italian Game: 1. e4 e5). How common an **Opening** is means how often the opponent allows that position when the player aims for it. This favours Openings that work against most replies, and is what part D chooses by. Part C sorts by something else since 2026-12-29.
- The result is a small readable file in `content`, built into the app. It records its source and the number of games. Positions with fewer than 100 games in a band have no number there.
- The register's move tree lists the **opponent's** replies in order of frequency. At Beginner, the first one is marked "Most common" and there are no numbers. At the other levels, each reply has its percentage. Learn and Practice show neither.
- A **Level** setting chooses the band, named Beginner, Improving and Experienced with the Lichess ratings shown. Beginner until changed. The app never asks for it at the start.
- When an Opening is chosen in the register, the board shows its typical position instead of the starting position (owner's request). The Opening's file says how many half-moves into its first Line that is, such as 3. Bc4 for the Italian Game and 2. Bf4 for the London. The move tree marks the move, and Back and Forward step through the moves as today. It is the app's own board, not a picture, so it follows any later choice of board and pieces.
- In Practice of an Opening, Lines are still weighted by Wrong Moves, and now also by how common they are. No Learned Line's chance becomes zero.

### B. Starter course

- An ordered list of Openings in `content`: Italian Game, Scandinavian Defense, Queen's Pawn Game (1...d5). The owner questioned the London as a first opening, and the numbers above agree. The London stays in the register as the simple alternative for players who want one setup against everything.
- **Changed on 2026-12-29 (decided):** The player can choose the Caro-Kann instead of the Scandinavian in the course, with a radio button at step 2 on the Openings page (first under Settings). The Scandinavian stays the default, because its first five Lines cover a little more: 28% of games at Beginner after White's next three moves, against 17%. With all Lines they are about equal (51% and 52%). Measured on 2.3 million games (November 2026, no bullet), against the average for the same rating and rating gap, 1...c6 scores +1.8 points per 100 games at 1100-1499 and 1...d5 +0.2. Above 1500 they are about equal. This shows who wins, not why, so the app shows no win rates.
- 1. e4 also meets 1...d5, 1...c5, 1...e6 and 1...c6, which the Italian Game does not cover. A companion Opening, "1. e4 against other replies", holds the most common Lines against them. In the course, the two count as one, and share its number of Lines.
- Lines within an Opening are ordered by how common they are at the player's Level. The start screen suggests one Line at a time and takes turns: the most common unlearned Line for White, then in the Scandinavian, then in 1...d5, and round again. After three Lines, the player has an answer in every situation.
- **Changed on 2026-12-24 (decided):** Lines are no longer cut. The owner tried the app, and Lines that stopped after four moves never reached the point of the opening. Every Line is now taught until its idea is complete, at every Level. Level only decides how many Lines the app suggests, so the "Longest Line" column below and what follows about cutting no longer apply.
- Level sets how much the course contains:

  | Level | Lines per Opening | Longest Line |
  |---|---|---|
  | Beginner | 5 | 8 half-moves |
  | Improving | 10 | 10 half-moves |
  | Experienced | all | whole Line |

- One more setting, "How much to learn", overrides this: Follow my level (default), A little, More, Everything. It uses the same three rows.
- A longer Line is cut at the player's last move within the limit. Lines that become equal when cut count as one, the most common of them.
- When the limit is raised, Learned Lines stay learned with their schedule. The start screen offers the rest of a longer Line as something to learn, and Practice includes it only after that. When the limit is lowered, nothing learned is lost.
- The limits apply to what the app suggests and to how long Lines are. The player can still open and learn any Line in the register.
- The course stands at the top of the register, numbered. **Changed on 2026-12-29 (decided):** its Openings are not repeated in their groups. See `2026-12-29-openings-page-design.md`.
- Each course Opening grows to about ten Lines, chosen by how many games they cover. Coverage is counted over the opponent's next two moves after the Opening begins (1. e4, 1. e4 d5 and 1. d4 d5). Five Lines cover 34-63% of them at Beginner, and ten cover 51-75%. Covering 80% as Black would take 30-40 Lines each, too much for a beginner.
- Each course Opening also gets a short plan, "Your setup": the moves to aim for, in order, when the opponent plays something the Lines do not cover. It is text with a position, shown when browsing the Opening.
- Every new Line follows the setup where the position allows it. A move that depends on the reply gets an explanation that says why.

### C. Finding openings

- A search field above the register matches name, ECO code, Line name and moves (`fried`, `C50`, `e4 c5`). It ignores case, move numbers and check signs. Results replace the groups while there is text in the field.
- Sorting: by how common at the chosen Level (default), or by name. **Changed on 2026-12-29 (decided):** by how many games at the Level reach the Opening's typical position, since the definition in part A gives most Openings in a group the same number. Sorting by name is left out.
- A fourth register group, "Black vs other", for first moves other than 1. e4 and 1. d4. It holds one Opening that plays the 1...d5 setup against all of them, so the rule that all Lines in an Opening start with the same move is relaxed for this group.

### D. More openings

- Grow towards about 40 Openings in batches of three to five, chosen by frequency at Beginner and by how simple and robust they are.
- Lines are 6 to 14 half-moves. Go beyond 10 only where the position is still common or a well-known trap needs it.

## Quality of content

- Every position in a new Line is checked with Stockfish. A player move after the Opening begins is accepted if it is at most 0.5 pawns worse than the best move. The moves that define the Opening are exempt, since the player chose them. An opponent move may be a mistake if it is common, and the explanation says so.
- Claude drafts the explanations. The owner reads each batch before it is released.
- Existing rules hold: one correct player move per position within an Opening, every Line ends on a player move, every move is explained, and line ids never change after a release.

## Constraints

- The app works offline. All rules live in the Trainer and are tested through its public interface. The UI only renders what it returns.
- Progress and settings from earlier versions are kept, through a database migration for Level, how much to learn, and how far each Line is learned. Lines learned before this count as learned to their end.
- Lichess ratings are often higher than ratings elsewhere, so the UI says "Lichess rating".
- Stockfish and the Lichess dumps are maintainer's tools. Neither is shipped.

## Left to the builder

- The language and place of the tool, the file format, and how large a sample is needed for stable numbers.
- The exact weighting in Practice.
- The look of the percentages, the course and the search field, within the app's current style.
