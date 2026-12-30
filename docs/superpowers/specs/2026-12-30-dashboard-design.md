# A dashboard: have I become better, and what should I focus on?

Approved by the owner on 2026-12-30. Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided in the conversation. The rest is a proposal, and [the calls made without asking](#calls-made-without-asking) are listed so each can be turned down. What the sites offer is in [the research on player data](../../research/2026-12-30-player-data.md).

## Why

When the player opens the app, it should answer two questions first (decided): **have I become better since I began to train, and what should I focus on?** The rest of the page is the evidence. The same games are behind the figures and the recommendations, so a recommendation always has a reason the player can see.

Today the front page only says what is Due. Your Games and Turning Points fetch games separately, the ratings are thrown away, and nothing says when the player began.

## Goals

- The page answers the two questions at a glance, with history, status and progress as charts (decided).
- An honest answer, also when it is "no clear change", "lower" or "too early to say" (decided).
- The player chooses what to focus on. The app recommends, and follows the progress in both (decided).
- Games are stored on the player's computer, and new ones are fetched without bothering the player or the sites (decided).

**Not goals now:** studying other players (next, decided), an analysis page for whole games (a part of its own, see [Later](#later)), login with Lichess (later and optional, decided), clocks, unrated games and variants.

**Must not happen:** the app says "better" about chance; claims that training was the cause; forces a course on the player (decided); adds ratings of different sites or Speeds together; asks a site again for what it has; or helps during a game.

## What the player sees

The layout is the sketch the owner approved. **Today** becomes this page. With made-up numbers:

```
3 lines and 2 exercises are due            [Practice due lines] [Repeat exercises]

Account [anna_rapid on Chess.com v]  Speed [Rapid v]     Checked today [Check now]

SINCE YOU BEGAN ON 28 OCTOBER: looks better, but not certain yet
  In your games                             In what you have trained   o before  * now
  +74   Rating 864 -> 938, 61 games         Stayed in the Italian Game  30% o----* 68%
  [line chart, a mark where you began]      Forks, right first time     55% o--* 78%
                                            Stayed in the Caro-Kann     No clear change

FOCUS ON NOW
  Chosen by you
    King's Gambit, as White     4 of 7 lines learned  [bar]    [Continue] [Remove]
    + Choose something yourself
  Recommended
    Caro-Kann Defense, as Black                      [Add] [Not for me]
    You left the lines first in 14 of 21 games.

YOUR OPENINGS  [bars: won, drawn, lost]     HOW YOU LOSE  [bars]

DAYS YOU TRAINED   [calendar]
DAYS YOU PLAYED    [calendar, the same weeks]
```

1. **What is Due stays on top**, with the buttons and texts Today has now, also the one that suggests a Line to learn and the link to the Basics.
2. **Account and Speed.** One of each at a time, since ratings cannot be added together. The first time, the pair with the most kept games in the last 12 months is shown. Then the player's choice is remembered.
3. **The player's own choices come before the recommendations** (decided).
4. **Without an Account**, or without games, the page has everything that comes from training in the app, and one line that offers to add an Account.

## Rules

### When the player began

- `began_on` is one date for the whole app. For those who already use it, it is the earliest date among learned Lines, Snapshots and Exercises tried. Otherwise it is the day this version is first opened.
- **Reset progress** sets it to that day, and removes the log of training. Games, Focus and what was turned down are kept.

### Have I become better, in the games

The rating is shown as it is: at the last game before `began_on` (or the first game after, if there is none), and now. **The word in the heading does not come from the rating**, since a rating goes up and down by itself.

- Compare the newest 100 games before `began_on` with the newest 100 since. Same Account and Speed.
- For each group, find the strength that best explains the results against the opponents' ratings: the rating at which the expected score, `1 / (1 + 10^((opponent - r) / 400))`, summed over the games, equals the actual score. Add one win and one loss against the average opponent, so it is finite when all games are won or lost. Its uncertainty is `1 / (ln(10)/400 * sqrt(sum p(1-p)))`.
- `z` is the difference divided by the two uncertainties together (the root of the sum of their squares).

| | Heading |
|---|---|
| Fewer than 30 games in one of the groups | Too early to say, with "6 of 30 games" and a bar. If it is the games before that are too few, it says that there is nothing to compare with |
| `z` above 1.645 | Better |
| `z` from 1 to 1.645 | Looks better, but not certain yet |
| `z` between -1 and 1 | No clear change |
| `z` from -1.645 to -1 | Looks lower, but not certain yet |
| `z` below -1.645 | Lower |

**Why so strict.** We simulated 3000 players for each row, with ratings that move as after rated games:

| Real gain | Games before and since | Says "Better" | The rating itself rose by 50 or more |
|---|---|---|---|
| None | 60 and 60 | 5% | 14% |
| None | 100 and 100 | 4% | 16% |
| 100 points | 30 and 30 | 26% | 47% |
| 100 points | 60 and 60 | 45% | 69% |
| 100 points | 100 and 100 | 62% | 78% |
| 200 points | 60 and 60 | 92% | 98% |

So a word based on the rating would praise one in seven who had not improved. The price is that a real gain often takes more than 60 games to be called certain. The simulation is simple: evenly matched opponents, a player who does not change within a group, and one look. Someone who looks every day will meet a chance "Better" more often than 5%. The page says what the word is based on, behind "How do we know?".

### Have I become better, in what is trained

A share before and a share now, for each thing trained:

| | Counted | Before | Now |
|---|---|---|---|
| An Opening | Games in it, by the rules of Your Games, where the player did **not** leave the Lines first. Leaving first is the player's own choice; the opponent's is not counted against them | Games before the first of its Lines was learned | Games after that day |
| A Motif | Exercises right on the first try, the first time each was met, at the player's Level now | The first 20 | The latest 20 |

- The games of an Opening are those of **all kept Accounts and Speeds**: this is about what was learned, and a share can be added together where ratings cannot. The rows do not change with the shown Account, and say so.
- At least 10 games on each side for an Opening, and 40 different Exercises for a Motif. Otherwise the row says how far it is: "4 of 10 games".
- An Opening with too few games before has only "now".
- Changed or not: the difference between two shares, divided by its uncertainty, with the same limits as above. Uncertain or no change is "No clear change".
- Three rows at most: the Focus first, then what was trained most in the last 30 days. "Show all" has the rest. **Everything trained is followed, whoever chose it** (decided).
- From your games is not a row, since its Exercises are not of even difficulty.

### Focus

- **Chosen by the player:** any Opening or any Motif, also From your games. At most three (a call). Chosen with "Choose something yourself", or "Add to focus" on the page of an Opening or Motif. When there are three, one must be removed first.
- Removing one keeps its history. All other training is as open as today.
- An Opening shows how many of its Lines are learned, of those the Amount suggests, and its button learns the next Line, or practises when all are learned. A Motif shows how many Exercises are done, and its button trains it.
- **Recommended:** at most two, or three when the player has chosen nothing. Not what is chosen already. In this order, one of each before a second of any:
  1. An Opening from the advice Your Games gives already: what the player meets most of those whose Lines they often leave. Made from the same games as the chart Your openings: the shown Account and Speed, in the period of the chart. Only Openings the app teaches.
  2. A Motif from What comes back on Turning Points, if the player uses it.
  3. The Motif with the lowest share right on the first try among the latest 20, if it is below 70% and at least 20 were tried.
  4. The next Line in the Course.
- **Balance** (decided): when there is enough data for one, at least one recommendation is a Motif or From your games, not only Openings. If rules 2 and 3 give none, the Motif with the lowest share right on the first try is taken also when it is 70% or more, if at least 20 were tried. It then takes the place of a second Opening or the Course, not of the first Opening.
- Each has its reason in one sentence with the numbers, and a button. When there are too few games, it says that the games will steer this later.
- **Not for me** stops the app from recommending it. It can be undone at once, and later under "Choose something yourself", where it still can be chosen.
- What the app cannot train, such as losing on time, is only shown as an observation.

### The charts

| Chart | Form | Rules |
|---|---|---|
| Rating | Line, with a mark at `began_on` | The last point of each day. From 6 months before `began_on`, or all, as the player chooses. The scale does not start at 0, and says so by its numbers |
| Before and now | Two dots on a line from 0 to 100% | |
| Lines learned, games until an answer | Progress bar | Only where there is an end to reach |
| Your openings | One bar for each, split into won, drawn, lost | The five most played, then "Other openings". Since `began_on`, or all kept games as the player chooses; if there are fewer than 20 since, all. The score in percent only from 20 games in the opening, as in Your Games |
| How you lose | Bars: checkmated, resigned, out of time, left the game, other | The same games. Fewer than 10 losses are a sentence, not a chart |
| Days you trained, days you played | Two calendars with the same 26 weeks, and arrows to go back | Trained: Lines, Snapshots and Exercises completed that day. Played: rated games that day in all kept Accounts and Speeds, also before `began_on` |

- **How the training was split** (decided): one bar for the last 30 days, by time spent, divided into Openings (Lines and Snapshots), Exercises, and From your games. It has no target and no judgement. Lines completed before the log began have no time and are left out.
- Drawn as SVG and HTML in our own Svelte components, with no library (decided). No pie charts (decided).
- Numbers are always in text too, and color is never the only difference. Each chart has a name for screen readers and its numbers as a table. The line chart can be read with the arrow keys.
- Won is blue, lost amber and drawn gray, not green and red, so that color-blind players can tell them apart. Every theme needs its own versions, dark and light, checked for contrast and color blindness.

### Fetching games

- **Which Accounts are kept up to date** is a checkbox for each (decided), on the page and in Settings. It is not the same as which Account is shown: an old one can be looked at without being asked for.
- The first Account is ticked, and later ones are not until the player ticks them (decided). When the first is added, the app says that it will look for new games when it opens, and that this can be turned off.
- **Those who upgrade** have been told that the app asks only when they press. So nothing is asked before they have answered one question on the page: keep the Accounts up to date? With one Account it is ticked beforehand, with several none is.
- **When:** when the app starts or Today is opened, at most once a calendar day for each ticked Account. A failed check counts. The page does not wait for it.
- **Check and fetch are one request** (decided). Nothing new means the app stops there:
  - *Lichess:* goes by when a game started, so it is asked for games started since one day before the last check that succeeded, and those already kept are dropped. Then a game that was going on during a check is not lost. Daily games can last for weeks: a second request asks for those started in the last 90 days, at every check if the Account has kept Daily games, and otherwise once a week. A Daily game that lasts longer than that can be missed, which is accepted.
  - *Chess.com:* the current month is asked for with the `ETag` from last time; `304` is nothing new. Otherwise the whole month comes, and only what is new is added. In a new month, the list of months is asked for first, and the months since the last check are fetched to their end.
- **Check now** does the same for the shown Account, ticked or not, with 10 minutes between.
- **The first fetch** is the last 12 months (decided), the newest first, at most 1000 games in one go. **Fetch older games** takes the next 12 months or 1000 games. On Chess.com a month is never split, so it stops after the month that passes 1000. If there are fewer than 30 games before `began_on` at the shown Speed and the site may have more, "too early to say" points to that button. The app does not go on by itself.
- One request at a time to each site, and the pause after "too many requests", as today. The page says how far back the games go. Charts only use games from the unbroken period up to now.
- A fetch that is broken off keeps what is complete, and never leaves a hole that looks like "no games".

### What is stored

For each rated game of usual chess, at every Speed, from both sites: the Account, when it ended, the Speed, the player's side, the result, **how it ended, the player's rating after the game, the opponent's rating, the name of the opening, the address of the game** and all the moves. The new ones are in bold. About half to one kilobyte a game.

- Lichess gives the rating before the game and the change, Chess.com the rating after. It is stored as after.
- Not stored: the opponent's name, clocks, evaluations.
- Also new: `began_on`, the Focus and what was turned down, the shown Account and Speed, which Accounts are kept up to date and when each was checked, and **a log with one row for each Line completed**: the Line, the day, Learn or Practice, whether it returned in the same session after a Wrong Move, the number of Wrong Moves, and **how long it took** (decided). A pause between two moves counts at most two minutes, an estimate, so that an app left open does not become hours of training. Snapshots and Exercises already store their time.
- Removing an Account removes its games. The openings are worked out from the moves when they are shown, so a new version of the app with more Openings also works on old games.

### Your Games and Turning Points

- **Your Games** no longer has a way of its own to fetch. It counts the kept games of the **Selection**, the same as Turning Points, which settles #41. The choice between 3 months, 12 months and all goes away, with the stored counts.
- **Both can get new games for Accounts that are not ticked.** Your Games has Check now for the Accounts in the Selection, and a run in Turning Points starts with the same check, as it finds the newest games today. The player pressed, so it is not by itself. The 10 minutes count here too: a run within them uses the kept games.
- **Turning Points** keeps its runs and its Selection. It uses kept games first, and asks a site only when the Selection reaches further back than they do. Months from Chess.com are kept as today. Games it fetches from Lichess for such a period are thrown away as today, since they would leave holes.

### A weekly plan

Small and voluntary (decided), beside the calendars:

- The player chooses days of the week and, if they like, a time for each. The app suggests starting small, with two or three days. Without a plan, the page only offers to make one.
- Today shows "2 of 3 sessions this week". A session is a day with any training in the app, also on another day than planned.
- No streaks, no blame for a missed day, and no notifications.

## Approaches

- **Keep the games, work out the figures when shown (chosen by the owner).** New charts and Openings work on old games, and everything works offline. It extends what Turning Points does for Chess.com. It stores the most.
- **Store only finished figures**, such as the rating for each day. Small, but every new question means fetching everything again.
- **Fetch each time.** Nothing stored, but slow, and it burdens the sites.

## Built in five parts

Each is useful by itself, and gets its own plan (order decided).

1. **Start the log:** `began_on` and the log of Lines. First, since what is not logged is lost.
2. **The games:** fetching, keeping, the checkboxes, and Your Games on top of it. Until part 3, the checkboxes are in Settings with the Accounts, Check now and Fetch older games are on Your Games, and the question to those who upgrade is on Today.
3. **The dashboard:** progress, the charts and the calendars.
4. **Focus:** the player's choices and the recommendations. Until then, part 3 has the present suggestion of what to learn.
5. **The weekly plan.** It needs only the log from part 1.

## What the research says

| Finding | Used for | How sure |
|---|---|---|
| [Being given a choice raises motivation, effort and performance](https://pubmed.ncbi.nlm.nih.gov/18298272/) (41 studies) | The player's own Focus first | Abstract only; not chess |
| [Letting learners control educational programs had almost no effect on learning over all](https://edweek.org/leadership/review-casts-doubt-on-importance-of-learner-control-in-computerized-instruction/2014/05) (18 studies) | Recommendations stay, and we do not promise faster progress from choosing | A news article about it; not chess |
| [Planning when and where one will act had a medium to large effect on reaching goals](https://cancercontrol.cancer.gov/brp/research/constructs/implementation-intentions) (94 studies, d = 0.65) | The weekly plan, with days and times | A summary by the National Cancer Institute; not chess |
| [Getting people to follow their own progress helped them reach their goals](https://eprints.whiterose.ac.uk/id/eprint/87431/) (138 randomised studies) | Showing progress at all, and the sessions of the week | Abstract only; not chess |

The balance between kinds of training comes from advice in *The Art of Chess Training 2.0* by GM Noël Studer. That is a trainer's rule of thumb, not research, so the app shows no ideal split.

We looked for no research on whether a dashboard makes players better, and the texts do not claim it.

## Calls made without asking

1. **The word in the heading comes from the results, not the rating**, and is strict. The owner's sketch said "better" at +74 over 61 games. By this rule that is most likely "Looks better, but not certain yet".
2. **30 games** is the least on each side, and the comparison uses at most 100.
3. **The recommended Opening is the one whose Lines are left most**, by the same rule as in Your Games, not the one with the lowest score as in the sketch. With 9 or 20 games the score is mostly chance. The two pages can still name different Openings, since Your Games counts the Selection. Each says which games it is about.
4. At most **three** in Focus, at most **1000** games in one go, **10 minutes** between presses, **26 weeks** in the calendars, **70%** for a weak Motif. None of these rests on research.
5. **Your Games follows the Selection**, while the dashboard shows one Account and Speed.
6. **Played days are for all kept Accounts**, since they are about habit.
7. **The address of the game** is stored, so it can be opened on the site. The opponent's name is not.
8. **Those who upgrade are asked once** before anything is fetched by itself.
9. **Reset progress** starts a new "since you began".
10. **Opening rows under "what you have trained" count all kept Accounts and Speeds.**
11. **An overlap of one day** on Lichess, and 90 days for Daily games.

## Later

- **Study other players:** the same page for an Account that is not the player's. Such an Account must never count for the Level, Your Games, Turning Points, Focus or the played days. Nothing now should assume that a kept game is the player's own, beyond its Account.
- **Go through a whole game:** a list of the kept games, and a page to replay one move by move and judge it with the Engine (the owner's idea). All moves are kept, and the board for trying moves and the Engine exist, so nothing more has to be fetched. A design of its own.
- **Login with Lichess**, for Puzzles solved and results by theme.

## For the builder

- **The rules live in the Trainer**, tested through its public interface: the comparison, before and now, the recommendations, which months or games to ask for next. `src-tauri` fetches and asks. `ts` only draws.
- **Tests worth having:** the comparison with known results, all won, all lost, 29 and 30 games; a player who began before any game; two games that ended at the same time; a day that changes at midnight in the player's time zone; and a fetch broken off half way.
- `kept_game`, `kept_month` and Turning Points are released with 0.6.0, before part 2. So the migrations that made them must never change. A new migration adds the columns, and forgets which months are kept so that they are fetched again. Games gone through and their Turning Points must stay.
- `game_count` and `game_departure` are released. They go away with part 2, together with `games_period`. Until an Account's games are fetched, Your Games says that they must be.
- `Focus` is already the name of a type for advice in `games.rs`. Rename that one.
- `GLOSSARY.md` gets **Focus** (and it leaves the words to avoid under Selection) and **Dashboard** if the texts use it; **Account**, **Your Games** and **Selection** follow.
- `README.md` and the privacy texts must follow each part when it comes: the app now asks the sites by itself for ticked Accounts, and keeps games from both, with ratings and addresses.
- **Check against the real sites** before relying on it: that Chess.com answers `304` for a current month, what it answers for a month without games, and how often Lichess leaves out the rating change. Found on 2026-12-30: Chess.com answers `304` without a body, and `200` with `{"games":[]}` for a month without games. Lichess left out the change in 0 of 504 rated games. It can give a few more games than asked for (304 for `max=300`), and sends about 8 games a second.
- **Before the app earns money:** ask Chess.com, whose agreement and API article disagree on commercial use.
- Left to the builder: names, tables, file layout, texts, and how the page adapts to narrow windows.
