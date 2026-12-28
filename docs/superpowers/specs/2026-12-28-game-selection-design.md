# Choosing which games Turning Points uses

Follows `2026-12-28-turning-points-design.md` (#40). Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided in the conversation. The rest is a proposal, and [the calls made without asking](#calls-made-without-asking) are listed so each can be turned down.

## Why

A player can have many Accounts on both sites, and may use one only for bullet, another only for rapid. They may want to get better at one of these, or look at one part of their chess career. Today the page mixes everything, and the player cannot steer it (decided: this must be supported, without a mix of games across Accounts, periods and kinds of games).

The owner tried it and got 6 games and 4 Exercises, from two Accounts mixed. What we found:

1. Only rated blitz and rapid games count. The Lichess Account had 4 in all, from 2021 and 2025.
2. On Chess.com the app stops after the 3 newest months with games. They held 2 such games. About 195 from the summer of 2025 were never reached.
3. A run only takes games newer than the newest one gone through, so older games can never be reached.
4. The page shows all Accounts together.

This changes which games are looked at, not how the player trains. It rests on no research, and makes no claim about learning.

## Goals

- The player chooses which games count: which Accounts, which Speeds, and which period.
- The app fetches, judges and shows only those games.
- Every game in the Selection can be reached, by pressing again.
- On Chess.com, the number of games decides how far back the app looks, not the time (decided).
- What Chess.com has answered is kept on the player's computer, so the same month is not fetched again and again (decided).

Not goals: the same choice for **Your Games** (decided: an issue of its own), and several named Selections to switch between (can be built on this later).

Must not happen: the app asks a site again and again for what it already knows, or a game is judged twice, or a game in the Selection is skipped for good.

## What the player sees

On **Turning points**, above the button:

```
Which games
  Accounts  [x] anna_rapid on Chess.com  [x] anna_bullet on Chess.com  [ ] anna on Lichess
  Speed     [ ] Bullet  [x] Blitz  [x] Rapid  [ ] Classical (Lichess only)  [ ] Daily
  Period    |------o================o|   March 2024 to now

[Go through 20 more games]      63 games gone through, 3 March 2024 to 27 December 2026
Takes the 20 newest games of each account that fit your choice and are not gone through.
```

1. **Accounts:** one checkbox for each Account, all ticked from the start. A new Account is ticked.
2. **Speed:** Bullet, Blitz, Rapid, Classical and Daily. Blitz and Rapid are ticked from the start, as today.
3. **Period:** a slider with a handle at each end, in whole months, from the first month of the ticked Accounts to this month (decided: a slider that can be changed from both sides). A handle at the far end means no limit on that side, so "to now" follows the calendar. The words beside it say the period, such as "March 2024 to now" or "All your games".
4. **The Selection is stored**, and is the same when the player returns.
5. **Everything on the page follows it:** the count of games gone through and their days, What comes back, the list of Turning Points, and From your games.
6. **From your games follows it everywhere:** on Exercises, in Repeat exercises on Today, and in Mixed exercises. An Exercise outside the Selection is not asked. Its tries are kept, and it is back when the Selection covers it again.
7. **The button** needs at least one Account and one Speed ticked. Otherwise the page says what is missing. The Selection cannot be changed while a run goes on.
8. **When nothing is left** in the Selection, the page says so: all games that fit are gone through. If the search stopped at its limit on Chess.com before the start of the period, it says how far back it has looked, and that pressing again goes further.

## Rules

### The Selection

- **Speed** is what the site calls the game.

  | Speed | Lichess | Chess.com |
  |---|---|---|
  | Bullet | ultraBullet, bullet | bullet |
  | Blitz | blitz | blitz |
  | Rapid | rapid | rapid |
  | Classical | classical | none |
  | Daily | correspondence | daily |

- **Still only** rated games of usual chess from the usual start, as today.
- **A game is in the period** by the month it ended, in the player's time zone.
- **A game is in the Selection** when its Account is ticked, its Speed is ticked, and it is in the period.

### A run

- For each ticked Account, on a site that is in use: the **20 newest games in the Selection that are not gone through**. The newest is judged first, so a run that is cancelled has done the newest ones.
- A game is gone through once, whatever the Selection was then. It is known by its Account and the time it ended, as today.
- The run uses the Selection as it was when it started.

### Lichess

- One request for each Account: the chosen Speeds, the period, newest first.
- It asks for 20 more games than the app has gone through of that Account at those Speeds since the start of the period. Then at least 20 of the answer are new, if the Account has that many. Those gone through are dropped, and the 20 newest are kept.
- **Some games cannot be gone through**: one that was aborted, or that the app cannot read. They are not stored, so they take places in the answer every time. If the answer is as long as the app asked for and still has fewer than 20 new games to go through, the app asks again for as many more as are missing, at most twice in a run. An answer that is shorter than asked for holds everything there is, so nothing is skipped for good.
- Lichess counts a game to the period by when it was played, the app by when it ended. A daily game that crosses the edge of the period can be on the wrong side. That is accepted.

### Chess.com

- Chess.com gives whole months, with every kind of game in one file. A month with 300 games would otherwise be fetched 15 times to go through them 20 at a time.
- **The games of a month are kept** on the player's computer when the month is fetched (decided): every rated game of usual chess, at all Speeds, so ticking another Speed fetches nothing.
- **A month that ended at least two days ago is fetched once**, and never again. A newer month is fetched in every run that reaches it, and its games replace those kept. Chess.com can be a day behind, hence the two days.
- **A run** asks for the list of months, and then goes through the months of the period, the newest first. A month that is not kept is fetched. It stops when the kept games of the months so far hold 20 in the Selection that are not gone through, or the period has no more months, or it has fetched **24 months** in this run for this Account. The 20 newest are taken from the kept games.
- So the next press goes on further back, and a press when nothing is new costs the list and the current month.
- A game that cannot be read, or has no time it ended, is not kept and never gone through. Its month is kept all the same.
- The months fetched are those of the period as Chess.com names them, while a game is in the period by the player's own time zone. A game within hours of the edge of the period can be left out. That is accepted, as for Lichess.

### The first month

- The first month is only for where the slider starts. The period that is stored always counts, whether the slider can show it or not.
- The slider starts at the earliest first month that is known among the ticked Accounts, and reaches further back when a run finds an earlier one.
- The app learns the first month of an Account in a run: on Chess.com from the list of months, and on Lichess from what the site says about the user (when the account was made), asked once for each Account.
- Until it is known for any ticked Account, there is no slider, and the page says that the period can be chosen after the first run. With no period stored, that run takes the newest games, as the player most often wants (the owner's own assumption).
- **One period is stored**, and it changes only when the player moves a handle. A handle moved to the far end stores no limit on that side. If the stored month is outside the slider, because the Account with the earliest games was unticked, the handle stands at the end and the words say no limit on that side, which is true for the Accounts that are ticked. The stored month is back when that Account is ticked again.

### How the sites are spared

- Nothing is asked unless the player presses the button.
- One request at a time to each site, and the pause of a minute after a refusal, as today.
- A press costs at most three requests to Lichess for each Account, most often one (and one more the first time), and the list and at most 24 months from Chess.com. A month that is over is asked for once, ever.
- There is no fixed wait between runs, as there is none today. Chess.com says serial requests are not limited, and Lichess slows its own answer down.

## What is stored

New, on the player's computer:

- The Selection: which Accounts are ticked, the Speeds, and the first and last month of the period, each empty when there is no limit.
- For each game gone through: its Speed.
- For each Account: its first month.
- For each Account on Chess.com: which months are kept, and for each rated game of usual chess in them: when it ended, its Speed, the player's side, the result, and the moves. About half a kilobyte a game, so a thousand games take about half a megabyte.

Removing the Account removes all of it. Still not stored: the opponent, clocks, and links to the games, and from Lichess no whole games.

**This changes a promise.** Today the app says that whole games are not stored, and that the games are thrown away once the Engine has judged them. For Chess.com that is no longer so, and `README.md` and the privacy text on the page must say it. The terms of Chess.com were found unclear on what is made from the games (#17). Here the player's own games are kept on the player's own computer, and nothing is passed on.

**The games gone through today are removed** when the app is updated, with their Turning Points and the tries at their Exercises. They have no Speed, and the feature is not released, so only the owner's 6 games are lost, and a run brings them back.

## Approaches

- **One stored Selection that steers fetching, the page and the Exercises (chosen by the owner).** One rule everywhere, and the Engine and the sites are used only for games the player cares about.
- **A filter on the page only.** The app fetches as today and hides the rest. Least work, but the Engine and the sites are spent on games the player does not want, and the games they do want stay few.
- **Several named Selections**, such as "Rapid 2026" and "Bullet". Switching without setting it again, for more screen and storage. Nobody asked for it. It can be built on the first.

## Calls made without asking

1. **Speed follows the site's own names.** A 30 minute game is Rapid on Chess.com and Classical on Lichess. The player sees the same word as on the site. The other way, working out a common Speed from the time on the clock, would differ from what the site shows.
2. **Daily is in**, since both sites have it and it is the slowest chess there is. The owner said "long chess", which may also mean this.
3. **Still rated games only.**
4. **20 for each ticked Account**, not 20 in all, as today.
5. **The newest game is judged first.** Today the oldest of the 20 is first, because of how new games were told from old.
6. **From your games follows the Selection also on Today and in Mixed exercises** (laid out to the owner with the approach).
7. **The old games are removed** (told to the owner).
8. **No fixed wait between runs.** The owner's rule is that the app must not spam the sites. The kept months and the limits above are meant to keep it, without making the player wait after they change the Selection.
9. **The period cannot be chosen before the first run**, since the app asks the sites only when the player presses the button, and does not know how far back the games go before that.
10. **The word is Selection** in the glossary and Speed for the kind of game. On the page: "Which games" and "Speed".
11. **Games from Lichess are not kept.** Lichess answers with just the games asked for, so there is nothing to save by it, and less is stored.
12. **All Speeds of a month are kept**, not only the ticked ones. Otherwise a new Speed would fetch every month again.
13. **Kept games go only when the Account is removed.** No button of their own.
14. **Games at the edge of a period** can be on the wrong side by some hours, on both sites.
15. **A game that cannot be gone through** is never counted or stored. On Lichess the app asks for more when such games take up the answer.
16. **The stored period stays** when Accounts are ticked and unticked.

## Left out

- **Your Games** with the same choice (an issue of its own). It could then count from the kept games. Until then it fetches as today.
- Asking Chess.com only whether the current month has changed (`If-None-Match`), which it supports.
- Unrated games, variants, and games against the computer.
- Named Selections.
- Clocks. In bullet many Turning Points come from the clock, which the app does not read, so it cannot tell them from the others.
- Any change to how a Turning Point is found, named or made an Exercise.

## For the builder

- **A game from a site gets its Speed** (`PlayedGame`). Your Games still counts blitz and rapid only: the filter moves from the reading to the one who asks. On Lichess the address takes the Speeds and the period (`perfType`, `since`, `until`), and its game has `speed`. On Chess.com it is `time_class`.
- **The rules live in the Trainer**: what is in the Selection, which games to take, which months to fetch next, and when a month is kept for good. Tested through its public interface. `src-tauri` fetches and asks.
- **`has_newest` and `MOST_NEW_MONTHS`** in `chess_com.rs` and `games_gone_through_to` go away. Turning Points asks Chess.com for one month at a time, as the Trainer says, and stores it before the next. Your Games keeps `chess_com::fetch` as it is.
- **Kept games** need new tables: the months kept for an Account, and the games in them. A game kept is the same one as a game gone through when the Account and the time it ended are the same.
- **Migration:** new, never a change to a released one. The tables for games gone through and Turning Points are not released, and may be emptied and made again with Speed as a column that is never empty. The tries at Exercises from the player's games go too, as when an Account is removed. `remove_account` removes the new rows.
- **Exercises:** `read_game_exercises` reads only what is in the Selection, and is read again when the Selection changes, as when an Account is removed. A session that is going on is dropped then, in the same way.
- **What comes back** counts the 40 newest games in the Selection.
- **The slider** is two range inputs on one track, each with its own label, From and To, and the first cannot pass the last. It is stored when the player lets go, not while they drag. Keys work as for any range input.
- **Texts:** the hint, the button, the outcome of a run, and the new states in [What the player sees](#what-the-player-sees). Short, as the others.
- `GLOSSARY.md` gets **Selection** and **Speed**, and **Turning Point** and **Account** follow. `README.md` and the privacy text follow: which games are fetched, the 24 months, what is stored. The turning points design gets the lines that this changes: which games a run takes, and "choosing which games" under Left out.
- **Check against the real sites** by hand, with the ignored network tests as today: one Account on each, a Speed other than blitz and rapid, and a period in the past.
