# Snapshots: play the move from a position in the middle of a Line

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The rest is a proposal that the owner has not yet approved for building.

## Why

A player can know a few Openings well without being ready for many. The app should let them get better at what they have before it offers more. In Practice every Line starts at move 1, so the order of the moves helps the player remember. In a game they must know the move from the board.

- Training must build on research and good pedagogy that we can document (decided).
- Snapshots come first, before levels that build on mastery (decided).

## What the research says

| Finding | Used for | How sure |
|---|---|---|
| [Spaced repetition helps, and extra repetition in the same session did not after 1 to 4 weeks](https://digitalcommons.usf.edu/psy_facpub/1770/) | Short sessions. A missed position returns only until it is right once | Strong, but mathematics |
| [Varied cues when recalling beat the same cue each time](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11536137/) | Asking for the same move in a new way | Good, but vocabulary |
| [Mixing helps most when the material is similar](https://pubmed.ncbi.nlm.nih.gov/31556629/) | Mixing Openings | Good, mostly visual material |
| [Recalling a position seen for 5 seconds was the best predictor of a novice's level](https://www.psypost.org/pattern-recognition-drives-early-chess-skill-development/) | Asking from the board alone | A correlation in 51 players, not proof that training it helps |
| [Time pressure gave no overall gain, and more stress](https://doi.org/10.5964/jnc.7721) | No countdown | Mixed, arithmetic |

Several of these were read only as abstracts or summaries. We found no study of snapshots of chess openings, nor one showing that opening training raises the rating of players below 800. So we measure it ourselves.

## What the player sees

```
[board from the player's Side,      Italian Game
 the opponent's last move marked]   Snapshot 4 of 10

                                    What do you play here?
```

1. A position from a Learned Line appears at once, without the moves before it. The player plays the move on the board.
2. A right move is followed by its explanation and **Next**.
3. A Wrong Move is taken back as in Practice, with the same hints: the second shows which piece to move, the third shows the arrow.
4. A position with a Wrong Move returns once more at the end of the session, and again until it is right without one.
5. The session ends with "8 of 10 right on the first try".

**Where it starts**
- On an Opening with a Learned Line: **Snapshots**, only from that Opening.
- On **Today**, when the player has Learned Lines in at least two Openings: **Mixed snapshots**. The Opening is not named until the move is right.

## Rules

- **Positions:** those where the player is to move, from the Opening's typical position (`shows`) and as far as the Line is learned. The Opening with the fewest has 11 once all its Lines are learned. The same position in several Lines counts once.
- **Mixed:** a position is left out if the player's Learned Lines in different Openings call for different moves there, since the question would have two answers.
- **A session** has up to 10 positions. Never tried come first, then those missed last time, then those tried longest ago. They are shown in random order.
- **The schedule** of the Lines is not changed, and Snapshots add no Wrong Moves to them. Whether they should is decided when we know how the two relate.
- **Stored for each first try in a session:** the Opening, the position, the date, whether it was right, the time used, and when a Learned Line through the position was last seen. It stays on the player's computer, and Reset progress removes it. The time is not shown.

## Does it work?

- **Main number:** the share of first tries that are right when the player has seen neither the position in Snapshots, nor a Learned Line through it in Learn or Practice, for at least 7 days. Tries where the last is not known are left out.
- **In games:** how often the player leaves the Line first, from Your Openings.

These show whether the moves are remembered and used, not whether the rating rises. The numbers get no page of their own yet.

## Approaches

- **A session of its own with single positions (chosen).** Many separate recalls in a short time, and Openings can be mixed.
- **Start Practice in the middle of a Line and play on.** Less to build, but after the first move the order helps again, and each session covers few positions.
- **Build levels on today's Practice.** Leaves out the new training, and overestimates mastery for the same reason.

## Left out

- Levels that build on mastery, and more Lines for the oldest Openings. They get their own designs when we have numbers from Snapshots.
- Choosing the piece and the square as separate questions. It is easier than finding the whole move, so it stays as a hint.
- A countdown, naming the Opening as a question, and the board from the opponent's side.

## For the builder

- The rules live in the Trainer, tested through its public interface with a fixed clock and randomness. The UI measures the time and passes it with the move.
- A new migration adds the table. Never change a released one.
- `GLOSSARY.md` gets the term **Snapshot**.
