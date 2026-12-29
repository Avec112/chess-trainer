# Say how hard an opening is to learn, and who it suits

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The rest is a proposal that the owner has not yet approved for building.

## Why

The owner wants each Opening to say what it is about, how hard it is to learn, and which ratings it suits. It must build on published advice, not on our own opinions or research (decided). If something would mislead, or we do not agree on what it means, it is left out (decided).

## What each Opening shows

- A short, neutral description of what the Opening is about, in our own words.
- **Learning curve** and **suited for** a rating range, shown as the assessment of GM David Howell at Take Take Take, with a link.
- **Recommended for beginners by**, with the names of the sources and links.
- Where a source is missing, nothing is shown. No stars and no grades of our own.
- The register shows the learning curve as one word. **Changed on 2026-12-29 (decided):** it shows the Level the Opening suits instead. See `2026-12-29-openings-page-design.md`.

All of it lives in the Opening's file in `content`, is checked when loaded, and links open only on a fixed list of sites, as articles do today.

## The sources

Read on 2026-12-24.

| Opening | Learning curve (Howell) | Suited for (Howell) | For beginners? (Howell) | Recommended for beginners by |
|---|---|---|---|---|
| Italian Game | Easy to medium | 400-2000 | Yes | Chess.com, Chessreps, Theoria, 365Chess |
| London System | Easy | 500-1800 | Yes | Chessreps, Theoria, 365Chess |
| Queen's Gambit | Easy | 700-2200 | Yes and no | |
| Ruy Lopez | High | 900-2400 | Yes, with a warning: a lot of theory | Chess.com |
| Scandinavian Defense | Moderate | 500-2200 | Yes and no: do not move the queen too often | Chess.com, Chessreps, 365Chess |
| Caro-Kann Defense | Moderate | 600-1800 | Yes | Chess.com, Chessreps, Theoria |
| Queen's Pawn Game (1...d5) | | | | Chess.com, Chessreps, Theoria (as the Queen's Gambit Declined) |
| King's Pawn Game (1...e5) | | | | Theoria |
| Slav Defense | Moderate to high (Eirik Aarnes) | 1000-2800 (Eirik Aarnes) | | Chess.com, 365Chess |
| Scotch Game | Moderate | 500-2200 | Yes | Chessreps |
| Sicilian Defense (Accelerated Dragon) | High | 800-1800 | Yes, with a warning: a lot of theory | Chess.com. Chessreps and Theoria save it for later |
| French Defense | Moderate | 700-2000 | That depends: the bishop on c8 can become a problem | Chessreps, as an alternative to the Caro-Kann |
| Other Replies to 1. e4 | | | | our own collection, so none |

- Howell: `https://taketaketake.com/openings/` + `italian-game`, `london-system`, `queens-gambit`, `ruy-lopez`, `scandinavian-defence`, `caro-kann`, `scotch-game`, `sicilian-defence`, `french-defence`
- Eirik Aarnes: `https://taketaketake.com/openings/slav-defence`, the only one of these pages that Howell did not write. The app names the author of each page.
- Chess.com: `https://www.chess.com/article/view/the-best-chess-openings-for-beginners` and, for Black, `https://www.chess.com/article/view/black-chess-openings-for-beginners`
- Chessreps: `https://www.chessreps.com/openings/best-for-beginners`
- Theoria: `https://theoriachess.app/articles/best-chess-openings-for-beginners`
- 365Chess: `https://www.365chess.com/view/?p=17534`
- Could not be read: Chessable, and two blogs by coaches on Lichess.

Limits:
- Take Take Take does not say how its assessments are made, or which rating it means. Show them as Howell's, not as facts.
- Its terms do not allow copying content. We cite a few facts with the source, never its text. The owner may ask them before a release.

## Tried and rejected

We measured difficulty ourselves on 2.29 million Lichess games: how often both sides make big mistakes, how many replies there are to know, and results against rating. It did not hold up. The Ruy Lopez came out easier than the Italian Game, since those who choose it may be better prepared, and an early table based only on our own Lines was plainly misleading. Do not try this again without a new idea.

## Next openings

Slav Defense (recommended by Chess.com and 365Chess, with a pawn structure like the Caro-Kann) and Scotch Game (Chessreps, with the same first moves as the Italian Game). Same quality rules as in `2026-12-23-common-moves-design.md`: Stockfish check, an explanation for every move, and the owner reads them before a release.

The starter course stays as it is.

## Later

A player who has been away meets many Due Lines at once. A short session with the most important ones first may help.

## For the maintainer

`~/.cache/chess-trainer` holds Stockfish 19 (`stockfish`) and the part of the Lichess dump used for `content/frequencies.toml`. Count again after adding Lines, as the README says.
