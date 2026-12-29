# An Openings page that explains itself

**Status: approved by the owner and built on 2026-12-29.**

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The rest is a proposal, open to correction. Builds on `2026-12-23-common-moves-design.md` (B and C) and `2026-12-24-opening-guidance-design.md`.

## Why

A beginner who opens the page is not told what the starter course is, why there are groups, whether the order means anything, or which Openings suit them. "0 of 67 learned" is overwhelming, although the app suggests only 5 Lines. The choice between the Scandinavian and the Caro-Kann is hidden in Settings.

## Goals

- The page tells what the Course is, why the groups exist, what the order means, and how much to learn.
- It adapts to the player's Level. Openings for that Level are shown, the rest are folded together (decided).

## What it must not do

- Lock or hide anything for good. Every Opening and every Line can be reached at every Level (decided).
- Show win rates, or ask the player anything at startup.
- Present our selection as the sources' own grading.

## The page, at Beginner

```
Openings        [Search]  [Your games]        Level [Beginner v]

Starter course
One opening for each situation. Start here: the app takes them in turns.

1. As White              2. Against 1. e4         3. Against 1. d4
[Italian Game       ]    [Scandinavian Defense]   [Queen's Pawn Game (1...d5)]
[0 of 4 learned     ]    [0 of 5 learned      ]   [0 of 5 learned            ]
[Other Replies to   ]    Change
[1. e4              ]
[Answers anything but 1...e5]
[0 of 1 learned     ]

More openings for your level
The most played at your level come first. <the sentence about the selection>

White
You choose how the game starts. One opening is enough to begin with.
[London System]

Black vs 1. e4
White starts with the king's pawn. You only need one of these.
[Caro-Kann Defense]

> 23 more openings, for later or if you are curious
```

### Level

A selector with the three names. It is the same setting as in Settings, which keeps it too, with the ratings and "Which level am I?".

### Course

- Each step is headed by its number and the situation it answers, taken from the group of its first Opening.
- Step 1 holds two cards. Each counts its own part of the step's 5 Lines, so they add up: 4 and 1 at Beginner. "Answers anything but 1...e5" says why the second is there.
- **Change** under step 2 opens a dialog with the two Openings, the explanation written in `d7a47b1`, and "Nothing you have learned is lost". It leaves Settings.
- An Opening in the Course is not repeated in its group. The one not chosen in step 2 is in its group.

### Groups

One sentence each. Black must answer White's first move, so Black's Openings are grouped by it:

- **Black vs 1. d4**: "White starts with the queen's pawn. You only need one of these."
- **Black vs other moves**: "White starts with something else. Each of these answers one first move."

A group with nothing to show has no heading. The folded part has the same groups and sentences.

### Cards

- They count against the Lines the app suggests at the player's Level and Amount: "2 of 5 learned".
- Learned Lines beyond those are added: "5 of 5 learned, 2 more". The number to reach never grows because the player is curious.
- With Amount set to Everything, the count is all Lines, since that is what the player asked for.
- The Opening's own page says how many there are: "67 lines. The app suggests 5 of them for you."

### The folded part

- A `<details>` element. It stays as the player left it while the app runs, so the way back from an Opening leads to the same card.
- An Opening with a Learned Line is never in it.
- Search finds every Opening, as today.

## Changed after the owner saw it (2026-12-29)

- **Both Openings against 1. e4 stand in step 2**, with a radio button each, instead of **Change**. The chosen one has a frame, the other is toned down. A click on it chooses it, and the next click opens it. Search opens it without choosing it. Neither is repeated in its group. "Which one should I choose?" opens the explanation.
- **Each card shows the lowest Level the Opening suits**, with one to three steps, the name and a color. The steps and the name tell the same without the color. An answer to particular moves shows what it answers instead, since its Level would say Experienced even in the Course for beginners.
- **The preview beside a card shows the Opening's description** under the board and the moves, for every Opening, by pointer and by keyboard. A note under the card in step 3 was tried and rejected: it belongs to the card but stood outside it. Larger cards would limit every text and make the page longer, and a fixed place for help is far from what it explains. The description of the Queen's Pawn Game (1...d5) begins with what it answers, since the name does not tell.
- **"What do the levels mean?"** defines the three Levels, for the player and for an Opening. It opens from the **?** beside the selector and from Settings. The steps, name and color are one component, `LevelName`, also on the Opening's own page and in the table of ratings.
- **All cards have the same size**, since they now have the same lines.
- **The cards no longer show the learning curve.** It said nearly the same as the Level, and "due" took its place in the Openings the player had started. It is on the Opening's own page.

## Which Openings suit which Level

From `recommended_by` and `assessment.learning_curve`. Checked against the content on 2026-12-29:

| Level | Rule | Openings |
|---|---|---|
| Beginner | At least two recommendations, and no learning curve above moderate | Italian, London, Scandinavian, Caro-Kann, Queen's Pawn Game (1...d5) |
| Improving adds | A learning curve up to moderate (easy to start counts), or no assessment but a recommendation | Scotch, Vienna, Queen's Gambit, English, French, King's Pawn Game (1...e5) |
| Experienced adds | The rest | Ruy Lopez, King's Gambit, Bishop's Opening, Pirc, Modern, Sicilian, Slav, King's Indian, Nimzo-Indian, Dutch, and the eight answers below |

At Experienced, nothing is folded. The page says: "The level on each card is our choice, based on what published sources recommend for beginners and how hard they say the opening is to learn."

### Answers

Eight Openings answer particular moves and are not something to pick first. The present fields cannot tell them from the Bishop's Opening, which has no assessment either. So their files get a field, `answers`, with the moves they answer. The card shows it, and they come last in their group.

| Opening | `answers` |
|---|---|
| Other Replies to 1. e4 | anything but 1...e5 |
| Alapin | 1. e4 c5 |
| Philidor | 1. e4 e5 2. Nf3 d6 |
| Petrov | 1. e4 e5 2. Nf3 Nf6 |
| Englund Gambit | 1. d4 e5 |
| Replies to 1. c4, 1. Nf3, 1. e3 | 1. c4, 1. Nf3, 1. e3 |

They need no rule of their own for Level: without assessments and recommendations, they end up at Experienced.

## The order (differs from the common-moves spec)

That spec says an Opening is common when the opponent often allows it. Measured, this cannot sort the page: all seven Openings against 1. e4 get the same number (67% at Beginner), and so do the Vienna, the Bishop's Opening and the King's Gambit (60%).

Proposal: sort by **how many games at the Level reach the Opening's typical position**. `frequencies.toml` has these counts already, and they give no ties at any Level. "The most played at your level come first" is then true, and easy to understand. For Black vs 1. e4:

- Beginner: 1...e5, Scandinavian, French, Sicilian, Caro-Kann, Pirc, Modern
- Experienced: 1...e5, Sicilian, French, Scandinavian, Caro-Kann, Pirc, Modern

It says what is played, not what is good. It is also rough where Openings share first moves: the King's Indian counts every game with 1. d4 Nf6.

## What to learn next

After the Course, the start screen suggests Openings in the order of the list in `lib.rs`, which gives a beginner the Ruy Lopez, folded away as Experienced on this page. Proposal: suggest those that suit the Level first, in the page's order, and then the rest. Openings the player has started still come before both.

## Approaches

- **One list from the Trainer, in page order (chosen).** `openings()` returns the summaries sorted, with new fields: Lines suggested, how many of those are learned, whether it is folded, and what it answers. The page only divides them into sections. Smallest change, and all rules are tested through the present interface.
- **A new structure for the whole page**, with steps, groups and the fold. The page would have less to do, but it duplicates the list that search and other pages use.
- **Rules in the UI.** Rejected: rules live in `trainer`.

## For the builder

- Reuse the `level`, `amount` and `against_e4` settings. No migration.
- `Plan` already knows the first Lines of a place. The count must use the same Lines as the start screen, but without those started beyond them.
- If an Opening that shares a step has no suggested Lines, the card must not divide by zero.
- At 1000 x 600 the page is 714 px wide. If the Level selector does not fit in the header, it goes below it.
- Texts live in `src/lib/text.ts`. `againstE4Hint` ("step 2 of the course") changes with the move. `allLearnedHint` still fits, since Amount stays in Settings. `levelHint` also mentions which Openings are shown.
- Update `GLOSSARY.md` (Register, Course, Frequency), the comment in `course.toml`, and parts B and C of the common-moves spec.

## Tests

Through the public interface of `trainer`:

- the Openings shown at each Level, with the shipped content;
- a started Opening is not folded, at any Level;
- counts for each Level and Amount, for step 1, and with more learned than suggested;
- the order in each group at each Level, with answers last;
- search finds folded Openings;
- what is suggested after the Course suits the Level.

The page is also looked at in the running app at each Level, by keyboard and in the smallest window, on a copy of the progress database.

## Left out

Sorting by name (part C of the common-moves spec), a filter separate from Level, and remembering the fold after a restart.
