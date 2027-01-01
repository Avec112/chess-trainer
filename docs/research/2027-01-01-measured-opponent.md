# How the opponent compares with real players

Measured on 2027-01-01 with `crates/measure-opponent`. It answers "Next: measure it" in `docs/superpowers/specs/2027-01-01-play-on-against-the-engine-design.md`, and #47.

## In short

1. **The opponent in the app is far too strong, and about equally strong at every Level.** It makes a big mistake about once in 300 to 1000 moves. A Beginner makes one in 11.
2. **Stockfish can be made to err as much as players, but not like them.** It then picks the player's move in about 20% of the positions.
3. **Maia-3 errs as much as players, and much more like them:** 34 to 42%. Its smallest model is enough.
4. **The licence of Maia-3's weights is not stated.** That is open, and must be settled before it goes into the app.

## How

- One random move from each of 3000 games at each Level, moves 10 to 40, from the first 1.5 GB of Lichess' November 2026 (CC0). Only Rapid and Classical, both players in the same Level, no bots, and at least 60 seconds left.
- Stockfish 19 valued every legal move, with 1,000,000 positions searched for each position.
- 2000 games at each Level to tune on, and 1000 others to check. The tables show the 1000. ± is the 95% interval.
- **Loss:** points of the chance of winning lost in a move. **Big mistake:** at least 20 points. **Loses a piece:** at least 2.5 pawns worse than the best, so also a piece that is not won or saved.
- **Same move:** how often the player's own move is picked. Always playing the best move gives 32 to 39%, so it says little about those who err less than players. Compare those who err equally much.

## The result

| Beginner | Loss | Big mistakes, % | Loses a piece, % | Allows mate in 1, % | Same move, % |
|---|---|---|---|---|---|
| Players | 7.0 ± 0.9 | 10.7 ± 1.9 | 15.6 ± 2.2 | 2.3 ± 0.9 | |
| Opponent in the app | 0.9 ± 0.1 | 0.2 ± 0.2 | 0.3 ± 0.2 | 0.3 ± 0.3 | 29.2 ± 2.3 |
| Stockfish, tuned | 5.5 ± 0.4 | 8.0 ± 1.0 | 12.4 ± 1.2 | 0.3 ± 0.2 | 18.7 ± 1.5 |
| Maia-3 at 900 | 6.9 ± 0.6 | 11.0 ± 1.2 | 15.7 ± 1.4 | 1.8 ± 0.6 | 34.0 ± 1.8 |
| Maia-3 at 1050 | 6.1 ± 0.5 | 9.5 ± 1.1 | 13.8 ± 1.3 | 1.5 ± 0.5 | 35.1 ± 1.9 |

| Improving | Loss | Big mistakes, % | Loses a piece, % | Allows mate in 1, % | Same move, % |
|---|---|---|---|---|---|
| Players | 4.7 ± 0.6 | 6.2 ± 1.5 | 10.2 ± 1.9 | 1.5 ± 0.8 | |
| Opponent in the app | 1.0 ± 0.1 | 0.2 ± 0.2 | 0.4 ± 0.3 | 0.2 ± 0.2 | 34.9 ± 2.5 |
| Stockfish, tuned | 5.3 ± 0.3 | 6.5 ± 0.8 | 11.0 ± 1.1 | 0.2 ± 0.2 | 21.1 ± 1.5 |
| Maia-3 at 1300 | 5.9 ± 0.4 | 8.2 ± 1.0 | 12.6 ± 1.2 | 0.8 ± 0.4 | 40.5 ± 1.9 |

| Experienced | Loss | Big mistakes, % | Loses a piece, % | Allows mate in 1, % | Same move, % |
|---|---|---|---|---|---|
| Players | 4.4 ± 0.6 | 4.8 ± 1.3 | 6.1 ± 1.5 | 0.6 ± 0.5 | |
| Opponent in the app | 0.9 ± 0.1 | 0.2 ± 0.3 | 0.5 ± 0.4 | 0.1 ± 0.1 | 36.5 ± 2.6 |
| Stockfish, tuned | 4.7 ± 0.2 | 5.1 ± 0.7 | 7.5 ± 0.8 | 0.1 ± 0.1 | 22.8 ± 1.5 |
| Maia-3 at 1750 | 5.4 ± 0.4 | 7.4 ± 0.9 | 9.6 ± 1.0 | 0.4 ± 0.2 | 40.6 ± 1.9 |
| Maia-3 at 2050 | 4.7 ± 0.4 | 6.0 ± 0.9 | 8.0 ± 1.0 | 0.4 ± 0.2 | 42.2 ± 2.0 |

- **Stockfish, tuned** is the best of 48 pairs of margin and steepness (`Weakness`) on the 2000 games: margin 2000 with steepness 4, 6 and 9 from Beginner to Experienced. The app does not use them.
- **Maia-3** is Maia3-5M, which picks a move at random by its chances. It gets only the position, not the moves before it. It was trained on games up to July 2025, so none of these. 900, 1300 and 1750 are the middle of each Level. 1050, 1300 and 2050 fitted best on the 2000 games, in steps of 150.

### Against the bar set beforehand

- *The player's move at least 1.25 times as often as the tuned opponent:* yes, about 1.8 times or more at every Level. Against the opponent as it is now, only 1.1 to 1.2 times, but that one hardly errs.
- *Mistakes at least as close in size:* yes for Beginner. At Improving the tuned Stockfish is nearer in these 1000 games, but in the 2000 Maia-3 is. At Experienced they are about equal with Maia-3 at 2050, and Stockfish is nearer with 1750.

### Not certain

- **Missed mates in one.** There were too few: 3 to 33 at each Level. Maia-3 misses them in about 3 of 10 cases, perhaps more often than players above Beginner.
- The ratings 1050 and 2050 were chosen after the first look at the games to check.
- This measures likeness, not whether the player learns more.

## Maia-3 in the app

- **Without Python: yes, in principle.** Converted to ONNX it is 21 MB, gives the same chances (within 0.00001 in 300 positions), and takes about 5 ms for a move on this computer. It needs a runtime, such as ONNX Runtime. That was tried on Linux only, from Python. The app runs it with its own code instead: the same chances within 0.00001 in 1000 positions, about 35 ms for a move.
- **Licence: open.** The code is AGPL-3.0. Neither the repository nor the model page states a licence for the weights. At least five people have asked since (issues 8, 11, 12 and 28 in CSSLab/maia3), also about paid apps, with no answer by 2027-01-01.
- Stockfish still judges the position, as now.
