# Basics: a page with advice for beginners

**Status: approved by the owner on 2026-12-29.** The owner chose a page of its own, and wrote the first list. Terms follow `GLOSSARY.md`.

## Why

The app trains openings, mate and tactics, but nowhere gathers the simple advice a beginner needs in every game.

## What the player sees

**Basics** is a new page in the menu, under Exercises. It is for everybody. On Today, players at the Level Beginner also get a link to it: "New to chess? Read the basics."

The whole text, in this order:

> # Basics
> **Protect your king. Don't leave pieces hanging. Punish your opponent's mistakes.**
> These are rules of thumb, not laws. All of them have exceptions. Read them between your games, not during one.
>
> ## Before every move
> 1. What is my opponent threatening?
> 2. Can any of my pieces be taken for free?
> 3. Do I have any checks, captures or threats?
> 4. What can my opponent do after the move I want to play?
> 5. Is there a better move?
>
> ## What the pieces are worth
> Pawn 1, knight 3, bishop 3, rook 5, queen 9 *(with the player's own piece set)*
> The king has no number, since losing it loses the game.
>
> ## Opening · *Openings ›*
> - Fight for the center: e4, d4, e5 and d5.
> - Bring out your knights and bishops early.
> - Castle early, to get your king safe.
> - Don't move the same piece twice without a good reason.
> - Don't bring your queen out too early.
> - Connect your rooks: clear the squares between them.
>
> ## Middlegame · *Tactics ›*
> - Look for forks, pins, skewers and discovered attacks.
> - No tactic to play? Improve the piece that does the least.
> - Put your rooks on open files, where there are no pawns.
> - Trade pieces when you are ahead in material.
> - Don't attack before you have enough pieces with you.
> - Before you take back, see if there is something even better.
>
> ## Endgame · *Mate ›*
> - Bring your king out. With few pieces left, it is strong.
> - Make a passed pawn, one that no enemy pawn can stop, and push it.
> - Put your rook behind a passed pawn.
> - Learn the basic checkmates.
> - When you are winning, watch out for stalemate.
>
> ## Good habits · *Turning points ›*
> - Expect your opponent to see your threat.
> - Take your time when the position is difficult.
> - Look at your mistakes after each game.
>
> ## Sources
> Chess Fundamentals (Capablanca), and three articles on Chess.com: opening principles, endgame principles, and the value of the pieces.

## What changed from the owner's list

- **Merged:** undefended pieces, not giving away material, and keeping pieces protected say the same, and are question 2 and the line at the top. King safety is the line at the top and castling.
- **Left out:** "At 500 to 800 Elo, avoiding blunders is more important than opening theory". The owner calls it a judgement, not a documented fact, and we found no source for it.
- **Half-open files:** left out. The source only names open files, and it is one term less to explain.
- **"Cheat sheet"** is not used, since the app is not for use during games.

## Sources, point by point

| Advice | Source |
|---|---|
| Center, develop quickly, don't move a piece twice, enough force before an attack, king and passed pawns in the endgame, stalemate | [Capablanca, Chess Fundamentals](https://www.gutenberg.org/ebooks/33870): parts 6, 7 and 21, and the endings |
| Castle, queen, connect the rooks, open files | [Rensch, The Principles of the Opening](https://www.chess.com/article/view/the-principles-of-the-opening) |
| What the opponent threatens; checks, captures and threats | [Learn Chess Opening Principles](https://www.chess.com/article/view/learn-chess-opening-principles), for the opponent's. Looking for your own is the same habit |
| Trade when ahead, king, push passed pawns, basic checkmates | [Rensch, Chess Endgames](https://www.chess.com/article/view/chess-endgames) |
| Rook behind a passed pawn | [Rook Endgame: The Principles](https://www.chess.com/article/view/rook-endgame-the-principles) |
| Values | [Chess Piece Value](https://www.chess.com/terms/chess-piece-value) |

Known from search results only, not read in full:

| Advice | Source |
|---|---|
| Improve the piece that does the least | [Serper, The Biggest Secret Of Positional Chess](https://www.chess.com/article/view/the-biggest-secret-of-positional-chess) |
| Look before you take back | [What is Zwischenzug?](https://www.chess.com/article/view/zwischenzug-chess) |
| Expect the opponent to see your threat | Heisman's "hope chess", as [retold on Lichess](https://lichess.org/@/TomEaton/blog/hope-chess/SxRLomNz). His point is wider: check what the opponent can answer |
| Look at your mistakes after each game | [How To Analyze Your Games](https://www.chess.com/article/view/how-to-analyze-your-chess-games) |

Questions 4 and 5, and taking your time, are common advice without a source that says exactly that. The sources are chess teachers' experience, not studies of what makes beginners better. The page therefore calls the points rules of thumb, and gives no numbers for their effect.

## Approaches

- **A page of its own (chosen).** Easy to find again, with room for everything. One more entry in the menu.
- **A dialog behind a link.** Least work, but the text is too long and few would find it.
- **One tip at a time on Today.** Easy to read, but cannot be looked up, and competes with what is Due.

## Left out

Training of pawn and rook endgames, tips shown during training, and ticking off what is read.

## For the builder

- `Basics.svelte`, with the text in `text.ts`. Entries in `Menu.svelte` and `App.svelte`, and the link in `Start.svelte`. Nothing is stored, and the Trainer needs no new rules.
- Everything is in sight, nothing folded: the merged text is short enough.
- The parts are boxes that use the whole width: two beside each other, and four in wide windows (asked for by the owner on 2026-12-30).
- The links to Openings, Tactics, Mate and Turning points open those pages as the menu does.
- The addresses of the sources go in `PAGES` in `main.rs`, which a test compares with `text.ts`.
- The pictures of the pieces need names for screen readers.
- Check at 1280 x 760 and 1000 x 600 that the menu does not scroll, also with Exercises unfolded and "New in ...".
