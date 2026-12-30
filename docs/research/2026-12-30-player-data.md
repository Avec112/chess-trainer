# Player data from Lichess and Chess.com: what the app can fetch

Researched 2026-12-30 to judge what is possible for a dashboard (history, status now, progress since the player began) and for recommending training. It reports data, not a design. Evaluations and accuracy formulas are in [the game review research](2026-12-28-game-review.md).

Status marks:

- **LIVE**: seen in an unauthenticated response on 2026-12-30.
- **DOCS**: stated by the site's documentation, not tested.
- **SOURCE**: read in Lichess's source code ([lila at `5f3f35d`][lila]). True of that commit, not promised.
- **NOT VERIFIED**: could not be checked.

No request was made with a login, so everything behind one is DOCS or SOURCE. Nothing here is legal advice.

## Summary

| Data | Lichess | Chess.com | History or only now | Login needed | Used by the app today |
|---|---|---|---|---|---|
| Rating per Speed | Yes | Yes | Now; history below | No | Blitz and rapid |
| Rating deviation | `rd`, and `prov` when provisional | `rd`, sometimes missing | Only now | No | Yes, `rd` |
| Rating history, games | One point a day, since the account was made | None; rebuild from games | History | Lichess: in practice yes, or rebuild from games. Chess.com: no | No |
| Puzzle rating | Yes | Only highest and lowest, not the current one | Lichess: history. Chess.com: two dated points | As the rows above | No |
| Best rating | Highest and lowest, with date and game | Best, with date | All time | No | No |
| Won, lost, drawn | All games, and per Speed | Per Speed | Totals now; history from games | No | Yes, from games. Chess.com's record is added up to a number of games |
| Percentile | Per Speed, once the rating is established | No | Only now | No | No |
| Playing time | Total, and per Speed | No total; `time_per_move` for Daily | Only now; estimate from games | No | No |
| Winning and losing streaks | Per Speed | No; from games | Now and longest | No | No |
| Games with moves, result, rating | Yes | Yes | Full history | No | Moves, result, side, Speed, end; Lichess opening name |
| How the game ended | `status` | `result` per player | Per game | No | No (only won, lost or drawn) |
| Clock after each move | On request | In the PGN | Per game | No | No |
| Accuracy | Only analysed games | Only where already calculated | Per game | No | No |
| Evaluations, mistakes | Only analysed games | No | Per game | No | No (own Engine) |
| Each puzzle solved or failed | Yes, with themes | No | History | Lichess: yes (`puzzle:read`) | No |
| Puzzle results by theme | Yes, for the last N days | No | Period of choice | Lichess: yes (`puzzle:read`) | No |
| Puzzle Storm / Puzzle Rush | Storm: per day played | Rush: best score | Storm: history. Rush: only now | No | No |
| Puzzle Racer, Streak | Runs and best score | Not applicable | Only now | No | No |
| Lessons, Insights | No API | No API | – | – | No |

The app calls four addresses: Lichess `/api/user/{name}?profile=false` and `/api/games/user/{name}`, Chess.com `/stats` and `/games/archives` with its months (`accounts.rs`, `games.rs`, `chess_com.rs`). It already receives ratings in every game, but does not read or store them; `kept_game` has only the end, Speed, side, result and moves.

## Lichess

### Status now: `GET /api/user/{username}` — LIVE

[Docs][li-user]. Add `?rank=true` for the world ranking, which only recently active players have.

```json
{"perfs":{"blitz":{"games":12038,"rating":1771,"rd":47,"prog":3,"rank":161125},
          "classical":{"games":25,"rating":1858,"rd":252,"prog":48,"prov":true},
          "puzzle":{"games":6024,"rating":1944,"rd":73,"prog":0},
          "storm":{"runs":44,"score":33},"racer":{"runs":85,"score":51},"streak":{"runs":49,"score":33}},
 "createdAt":1290415680000,"seenAt":1798618257132,"playTime":{"total":6840905,"tv":18024},
 "count":{"all":24176,"rated":21775,"draw":1077,"loss":11551,"win":11543}}
```

- `prov` is only there when the rating is provisional ([schema][li-perf-schema]).
- `prog` is a recent change in rating; the period is not documented. NOT VERIFIED.
- `playTime` is in seconds. `storm`, `racer` and `streak` give the number of runs and the best score.

### Statistics per Speed: `GET /api/user/{username}/perf/{perf}` — LIVE

[Docs][li-perf]. One request per Speed. Puzzles answer 404.

```json
{"perf":{"glicko":{"rating":1771.23,"deviation":47.51},"nb":12038,"progress":3},
 "rank":161125,"percentile":78.5,
 "stat":{"highest":{"int":1970,"at":"2022-02-23T13:44:54.633Z","gameId":"Blpjmhnf"},"lowest":{"int":1385,"…":"…"},
  "bestWins":{"results":["…5 games…"]},"worstLosses":{"results":["…5 games…"]},
  "count":{"all":12528,"rated":11916,"win":5920,"loss":6006,"draw":602,"tour":1613,"berserk":52,
           "opAvg":1707.88,"seconds":4004494,"disconnects":9},
  "resultStreak":{"win":{"cur":{"v":0},"max":{"v":11,"…":"…"}},"loss":{"cur":{"v":1},"max":{"v":19}}},
  "playStreak":{"nb":{"max":{"v":115}},"time":{"max":{"v":23231}}}}}
```

- `percentile` is only calculated for an established rating ([SOURCE][s-perfstat]).
- **It can be empty.** Lichess calculates `stat` the first time somebody signed in asks on the website, or the player asks through the API with their own login. Others get what is stored, or an empty `stat` ([SOURCE][s-api], [SOURCE][s-perfstat]). Both accounts tested had one, but a new beginner may not. Once made, it is updated after each game ([SOURCE][s-perfindex]).

### Rating history: `GET /api/user/{username}/rating-history` — LIVE

[Docs][li-history]. Every Speed, variant and puzzles in one answer, at most one point a day, from the start of the account.

```json
[{"name":"rapid","points":[[2017,11,7,1835],"…",[2026,11,29,1839]]}, {"name":"puzzle","points":["…"]}]
```

- A point is `[year, month, day, rating]`, and **January is month 0**. Days without a game are left out.
- **Without a login it is unreliable.** "Unauthenticated requests will return a cached version of the rating history if present, otherwise an empty array" ([docs][li-history]). LIVE: `thibault` gave `[]`, and four minutes later the full history (blitz: 1508 points since 2010). The cache lasts 10 minutes ([SOURCE][s-chart]). So `[]` does not mean that there is no history.
- Any login is enough, for any player. The docs name no scope.
- There is no `rd` in it, and no number of games.

Without a login, the history of game ratings can be rebuilt from the games (`rating` + `ratingDiff`), but not that of puzzles.

### Activity: `GET /api/user/{username}/activity` — LIVE

[Docs][li-activity]. Per day: won, lost and drawn with the rating before and after for each Speed, and the same for puzzles. **At most 7 active days** ([SOURCE][s-activity]; older ones are [deleted][s-activity-write]). It is the only source of puzzle results without a login.

```json
{"interval":{"start":1798329600000,"end":1798416000000},
 "games":{"rapid":{"win":3,"loss":3,"draw":1,"rp":{"before":1850,"after":1850}}},
 "puzzles":{"score":{"win":1,"loss":0,"draw":0,"rp":{"before":1928,"after":1944}}}}
```

### Games: `GET /api/games/user/{username}` — LIVE

[Docs][li-games]. One JSON object per line with `Accept: application/x-ndjson`, the newest first.

```json
{"id":"u4DlTl11","rated":true,"variant":"standard","speed":"rapid","perf":"rapid",
 "createdAt":1798496376404,"lastMoveAt":1798497271978,"status":"resign","source":"pool","winner":"white",
 "players":{"white":{"user":{"id":"thibault"},"rating":1826,"ratingDiff":6,
   "analysis":{"inaccuracy":3,"mistake":1,"blunder":2,"acpl":57,"accuracy":79,
               "phases":{"opening":95,"middlegame":71,"endgame":100}}},"black":{"…":"…"}},
 "opening":{"eco":"C10","name":"French Defense: Rubinstein Variation","ply":6},"moves":"e4 e6 d4 d5 …",
 "clocks":[60003,60003,59475,59867],"analysis":[{"eval":18},{"eval":54,"best":"d6d5","variation":"…","judgment":{"name":"Inaccuracy"}}],
 "clock":{"initial":600,"increment":0,"totalTime":600},"division":{"middle":23,"end":72}}
```

| Field | When it is there |
|---|---|
| `id`, `rated`, `variant`, `speed`, `perf`, `createdAt`, `lastMoveAt`, `status`, `players` | Always ([schema][li-game-schema]). Times are in milliseconds, UTC |
| `rating` | **Before** the game. LIVE: 1826 + 6 is the 1832 of the next game |
| `ratingDiff` | Rated games; missing in the casual ones seen |
| `winner` | Missing in a draw |
| `opening` | With `opening=true`. Missing in games from another start position (LIVE) |
| `clocks` | With `clocks=true`, "when available". Hundredths of a second left after each move, both players in turn |
| `clock` / `daysPerTurn` | Real time / correspondence |
| `division` | With `division=true`: where the middlegame and endgame begin. **Also in games without analysis** (LIVE) |
| `players.*.analysis`, `analysis` | **Only games somebody had analysed on Lichess** (2 of 5 seen). `accuracy` and `phases` need `accuracy=true`, `analysis` needs `evals=true` |
| `best`, `variation`, `judgment` | Only for moves judged as an inaccuracy, mistake or blunder ([schema][li-move-schema]) |
| `provisional`, `berserk`, `arenaTour`, `swissTour`, `initialFen` | When they apply |

`status` is one of [`mate`, `resign`, `outoftime`, `timeout`, `draw`, `stalemate`, `aborted`, `noStart`, `cheat` and a few more][li-status].

| | |
|---|---|
| Filters | `since`, `until`, `max`, `vs`, `rated`, `perfType`, `color`, `analysed`, `sort` ([docs][li-games]) |
| Paging | None. Ask again with `until` or `since`, which go by when the game **started** ([SOURCE][s-query]) |
| How far back | "Defaults to account creation date" ([docs][li-games]) |
| Speed | 25 games a second, 30 with a login, 60 for the player's own games with a login ([docs][li-games]). At best 1000 games take 40 s, 33 s or 17 s |
| Size | About 2.5 kB a game with everything on (LIVE, 5 games) |

The API docs have no call that starts an analysis on Lichess.

### Puzzles

| Data | Address | Login |
|---|---|---|
| Rating and number played | `/api/user/{name}` | No (LIVE) |
| Rating history | `/rating-history` | In practice yes |
| Results of the last active days | `/activity` | No (LIVE) |
| **Every puzzle**: date, `win`, puzzle rating, themes | [`/api/puzzle/activity`][li-pz-activity] with `max`, `before`, `since` | `puzzle:read`. LIVE without it: 401 |
| **Results by theme** over the last N days | [`/api/puzzle/dashboard/{days}`][li-pz-dash] | `puzzle:read`. LIVE without it: 303 to the sign-up page, not 401 |
| Failed puzzles to replay, by theme | [`/api/puzzle/replay/{days}/{theme}`][li-pz-replay] | `puzzle:read` |
| Storm: best scores, and a summary of each day played | [`/api/storm/dashboard/{name}?days=N`][li-storm] | No (LIVE) |
| Racer, Streak | Only runs and best score in `/api/user` | No (LIVE) |

From the [docs' example][li-pz-dash-ex] of the dashboard:

```json
{"days":30,"global":{"nb":2184,"firstWins":1091,"replayWins":1,"puzzleRatingAvg":1546,"performance":1546},
 "themes":{"fork":{"theme":"Fork","results":{"nb":523,"firstWins":271,"replayWins":1,"puzzleRatingAvg":1404,"performance":1422}}}}
```

- The dashboard covers at most the 10,000 latest puzzles of the period ([SOURCE][s-pz-dash]).
- Each puzzle is stored once per player: `date` is the first try, `win` the **last** result ([SOURCE][s-pz-round]). A puzzle that was failed and later replayed can thus change in the history.
- The activity has no rating of the player and no time used ([schema][li-pz-schema]).
- `days` in Storm counts days **with runs**, not calendar days: `days=3` gave days from February 2025, January 2025 and December 2024 (LIVE). The maximum is 365 (LIVE: 366 is refused).

### Login (OAuth) — DOCS

- An open source desktop app can use it without registration or a secret: "Lichess supports unregistered and public clients (no client authentication, choose any unique client id)". PKCE with `S256` is required ([docs][li-auth]).
- The answer may go to `http://localhost` or `http://127.0.0.1`, or to a scheme of our own with a dot in it, such as `com.example.app://` ([SOURCE][s-oauth]).
- Tokens are "long-lived (expect one year)" and there are no refresh tokens, so the player signs in again. Tokens should be kept in "secure storage" ([docs][li-auth]).

| Scope | Opens |
|---|---|
| None | Reliable rating history, faster games; for the player's own account also `stat` when it is missing |
| `puzzle:read` | Puzzle activity, dashboard, replay, and new puzzles they have not solved |
| `puzzle:write` | Reporting puzzles as solved, which **changes the puzzle rating** ([docs][li-pz-batch]) |

The other [scopes][li-scopes] are about playing, studies, teams, messages and preferences.

## Chess.com

Everything is in the read-only [Published-Data API][cc-api], without a login. It has what is "available to people who are not logged in".

### Status now: `GET /pub/player/{username}/stats` — LIVE

```json
{"chess_rapid":{"last":{"rating":2838,"date":1797608835,"rd":50},
                "best":{"rating":2927,"date":1645902514,"game":"https://www.chess.com/game/live/…"},
                "record":{"win":206,"loss":69,"draw":220}},
 "chess_daily":{"last":{"…":"…"},"record":{"win":73,"loss":11,"draw":4,"time_per_move":32755,"timeout_percent":0}},
 "tactics":{"highest":{"rating":2746,"date":1796739429},"lowest":{"rating":2658,"date":1798368726}},
 "puzzle_rush":{"best":{"total_attempts":126,"score":123}},"fide":2814}
```

- `last` is after the last rated game. LIVE: the same as in the newest game of the archive, for four of four checked.
- `rd` can be missing: `erik` has none for rapid (LIVE).
- **`tactics` has no current puzzle rating**, only the highest and lowest with dates, and no number of puzzles.
- `best` is the "best rating achieved by a win" ([docs][cc-api]). The date and rating fitted the archive in the one case checked, but `best.game` pointed to another game in both cases checked. Do not link to it.
- `puzzle_rush.daily` and `lessons` are in the docs, but were not in any of the three answers seen.
- `timeout_percent` is about the last 90 days, `time_per_move` in seconds ([docs][cc-api]).
- No percentile, streaks, total playing time or provisional flag.

`/pub/player/{username}` adds `joined`, `last_online`, `status` and `league` (LIVE; `league` is not in the docs).

### Rating history: not offered, but it can be rebuilt

The docs list no such address. The monthly archives have the player's rating **after** each game ([docs][cc-api]). In 604 blitz games of one player in a month, the rating never moved against the result and never by more than 16 points (LIVE).

| Limit | |
|---|---|
| Change per game | Not given. It is the difference from the previous rated game with the same `time_class` and `rules`; the first game in a month needs the month before |
| Other changes, such as refunds after cheating | Not marked. They would show as part of the next game's change. NOT VERIFIED |
| Puzzles | Not possible |
| `rd` | Not in games |
| Unrated games and variants | Must be left out (`rated`, `rules`) |
| Cost | Every month must be fetched once: `erik` has 234 months since 2007, `gothamchess` 116 (LIVE) |

### Games: `/games/archives`, then `/games/{YYYY}/{MM}` — LIVE

```json
{"url":"https://www.chess.com/game/daily/1034198172","uuid":"ee87…","rated":true,"rules":"chess",
 "time_class":"daily","time_control":"1/604800","start_time":1790270726,"end_time":1793540394,
 "white":{"username":"erik","rating":1493,"result":"resigned"},"black":{"username":"crkanoff","rating":1489,"result":"win"},
 "accuracies":{"white":75.66,"black":75.37},"eco":"https://www.chess.com/openings/Four-Knights-Game-Glek-Variation-4...Bb4-5.Bg2",
 "initial_setup":"…","fen":"…","tcn":"…","pgn":"[ECO \"C47\"] … 1. e4 {[%clk 0:00:00.2]} 1... e5 …"}
```

| Field | When it is there |
|---|---|
| `url`, `uuid`, `rated`, `rules`, `time_class`, `time_control`, `end_time`, players with `rating` and `result` | In all 2778 games seen. Times are in seconds, UTC |
| `start_time` | Only Daily. The PGN of a live game has `UTCDate`, `UTCTime` and `EndTime` |
| `eco` | An address with the opening's name in it. The code itself is in the PGN's `ECO` |
| `pgn` | The app's own code says that it is missing in some games without moves |
| Clock | `[%clk]` in the PGN, in tenths of a second. Missing in all 103 Daily games of the oldest month (2007). In Daily games the values look like time used, not time left. NOT VERIFIED |
| `accuracies` | "If they were previously calculated" ([docs][cc-api]). 39 of 103 in an old month, nearly all in recent months of titled players. **How common it is for beginners is NOT VERIFIED**, and there is no way to ask for it |
| `tournament`, `match` | When they apply |
| Evaluations, mistakes, game phases | Never |

`result` is `win`, or how the player lost or drew: [`checkmated`, `resigned`, `timeout`, `abandoned`, `stalemate`, `agreed`, `repetition`, `insufficient`, `50move`, `timevsinsufficient`][cc-api] and a few for variants. `aborted` also occurs (LIVE), but is not in the docs.

| | |
|---|---|
| Filters | None. A month is the smallest portion, with every Speed, the oldest first |
| How far back | All months with games. The first is from 2007 for `erik` |
| Size and time | About 4 kB a game, 1 kB compressed. 925 games: 3.9 MB, 0.9 MB sent, 0.4 s. An older month took 2.0 s |
| By time control | [`/games/live/{base}/{increment}`][cc-api] gave 90 games from 2010 to 2024 for `erik`, but failed with an internal error for `hikaru`. Not dependable |

### Puzzles

Only `tactics` and `puzzle_rush` above. No puzzle history, themes, or results per day.

### Login — DOCS

There is no open sign-up. Whoever "would like to authenticate users, access public user data, or set up a connected board" is asked to fill out [a form][cc-form] and wait for instructions ([help article][cc-help]). What a login would open, and whether it needs a secret, is NOT VERIFIED.

## What needs our own dated snapshots

These have only a current value. What is not stored from the first day cannot be found later.

| Site | Only now |
|---|---|
| Both | Rating deviation |
| Lichess | Percentile, rank, playing time, number of puzzles, runs and best score in Racer and Streak, Storm runs beyond the last 365 days played |
| Lichess without a login | Puzzle rating, and puzzle results older than 7 active days |
| Chess.com | Highest and lowest puzzle rating, best Puzzle Rush, `league`, `timeout_percent`, `time_per_move` |

These need no snapshot, because they can be fetched later for any date: ratings in games, results, openings, clocks, and on Lichess with a login the puzzle rating and every puzzle. "Since the player started using the app" then only needs the date.

Three cautions:

- A closed account gives nothing on Lichess ([SOURCE][s-game]), and usernames can change on Chess.com ([docs][cc-api]). What we want to keep, we must store.
- Accuracy can appear later, when somebody analyses an old game. A month fetched once will not show it.
- Months in `kept_month` are never fetched again by the app, and have no ratings or clocks. Those need a new fetch.

## What can be computed from the games

| Without an engine | From | Lichess | Chess.com |
|---|---|---|---|
| Rating over time | Rating per game | Yes | Yes |
| Results by opening | Moves or opening name | Yes | Yes |
| Results by colour, Speed, weekday, time of day | Side, start or end in local time | Yes | Yes |
| Results by opponent strength, expected against actual score | Both ratings | Yes | Yes |
| Way of losing: mated, resigned, out of time, left | `status` / `result` | Yes | Yes |
| Length of games | Moves | Yes | Yes |
| Time trouble, time per move, losing on time | Clocks | With `clocks=true` | From the PGN |
| Results by phase reached | `division` | Yes | Our own rule is needed |
| Streaks, breaks, games in a row, playing time | Start and end | Yes | Yes; the start is in the PGN |

| Needs an engine or the site's analysis | Lichess | Chess.com |
|---|---|---|
| Mistakes and blunders, average loss | Analysed games, or our Engine | Our Engine |
| Accuracy | Analysed games, or our Engine with the public formula | Some games, by an unpublished formula |
| Accuracy by phase | Analysed games | Our Engine, and our own rule for phases |
| Won positions lost, lost positions saved, missed chances | Evaluations, or our Engine | Our Engine |
| Tactical motifs missed in games | Our Engine and rules (Turning Points) | The same |

Games that are analysed on the site are not a random sample: somebody chose them. An average over them does not describe all the player's games. Ratings and accuracy from the two sites are different scales, and should not be joined in one line.

## What is not available

| Expected | Lichess | Chess.com |
|---|---|---|
| Insights | No documented API. The website's own address checks the player's sharing setting, which is friends only by default ([SOURCE][s-insight], [SOURCE][s-pref]) | Not in the docs |
| Lessons, Learn, Practice | No documented API for progress. Practice can appear in `/activity` for the last 7 active days ([SOURCE][s-activity]) | `lessons` in the docs, but not seen in a response |
| Tutor reports | No documented API; the pages need a login ([SOURCE][s-tutor]) | – |
| Puzzle history | Login only | No |
| Current puzzle rating | Yes | No |
| Percentile | Yes | No |
| Mistakes in Game Review | Analysed games | Only `accuracies` |
| Time used per puzzle | No | No |

## Limits and terms

| | Lichess | Chess.com |
|---|---|---|
| Requests | "Only make one request at a time." After 429, "waiting one minute before retrying will be sufficient" in most cases, "but some limits may require longer" ([docs][li-rate]) | "Your serial access rate is unlimited"; parallel requests may give 429 ([docs][cc-api]) |
| Specific limits | Activity: 15 requests in 2 minutes per IP address. `/api/user`: roughly 2500 to 5000 a day. Two game downloads at once without a login ([SOURCE][s-limits], [SOURCE][s-lilactrl]) | "Abnormal or suspicious activity" may block the whole app ([docs][cc-api]) |
| User-Agent | Required: website, app name or contact email ([docs][li-ua]) | Recommended, with contact information ([docs][cc-api]) |
| Caching | No `ETag`, `Last-Modified` or `Cache-Control` in any answer (LIVE). Ask with `since` | `ETag` and `Last-Modified`. LIVE: a month asked again with `If-None-Match` gave 304 and no body |
| Freshness | Rating history: up to 10 minutes old | The docs say refreshed at most every 24 hours, and also 12. LIVE: `stats` had changed 5 minutes after the last game. Do not promise the player either |
| Commercial use | Allowed: "You can use our services for your own personal or commercial use, such as in your own applications, projects, research, or products", and API access is named as a service ([terms][li-terms]). The [open database][li-db] is CC0, but has no lookup by player | "You may use our API, including for commercial purposes, as long as you do not abuse/spam our users, disrupt/harm our service, or copy our features or IP" ([help article][cc-help]) |
| Notice | None found in the API docs or the [terms][li-terms] | "You must also clearly state that your product and/or service is not affiliated with Chess.com" ([help article][cc-help]) |
| Names and design | – | Do not copy board colours, pieces, sounds, move classification glyphs or "feature names ('Game Review', etc)" ([help article][cc-help]) |
| Storage | No rule found in the API docs or the [terms][li-terms]. The privacy policy was not read | No rule found in the API docs. See below |

**Other points in the [Lichess terms][li-terms]:**

- Access may be limited or withdrawn at any time, "potentially without any advance warning". Abuse of the API, or getting around its limits, can lead to a ban.
- Parts have licences of their own, which we must check ourselves. Most of the source code is AGPL, so we should not copy code from it into the app without looking at what that requires.
- Help from engines, opening books or other software during a game is cheating. In correspondence games, opening books and databases are allowed.

**An unclear point for Chess.com:** the general [User Agreement][cc-terms] is much stricter than the API's article. It limits use to "personal, noncommercial use", and forbids using AI tools on its content for a "competitive product or service", with "educational tools" as an example. The article is specific to the API and allows commercial use, but we found no text that says which one goes first. If the app is to earn money, ask Chess.com (`legal@chess.com` is given in the [API docs][cc-api]).

## Sources

| Read | How |
|---|---|
| [Lichess API][li-api], OpenAPI spec 2.0.192 | [Repository][li-repo] at `96cb4b2`, 2026-12-28 |
| [lila][lila] | Commit `5f3f35d`: the files linked above |
| Lichess answers | Public accounts `thibault`, `german11` and `drnykterstein`: user, perf, rating history, activity, Storm, and at most 5 games at a time |
| [lichess.org open database][li-db] | The page |
| [Lichess Terms of Service][li-terms], last modified 2026-08-01 | All of it, in a PDF the owner saved from the browser on 2026-12-30 |
| [Published-Data API][cc-api] | The page, updated 2026-04-22 |
| [What is the PubAPI and how do I use it?][cc-help] (article 9650547) | The page, dated 2026-10-27 |
| [Chess.com User Agreement][cc-terms] | Searched for automation, API and commercial use, not read in full |
| Chess.com answers | Public accounts `erik`, `hikaru` and `gothamchess`: profile, stats, archives, five months of games, tournaments |

| Could not be read or tested | |
|---|---|
| <https://lichess.org/faq> | 403 to automated requests; not tried again |
| Lichess's privacy policy, which the terms refer to | Not read |
| Anything with a Lichess login | No account was used. Test the puzzle addresses and sign-in from the app before planning on them |
| Chess.com's login | Behind the form |
| Accounts of beginners | Only famous accounts were asked. How often `accuracies`, analysis, `rd` and Lichess `stat` are missing for beginners is unknown |

[li-api]: https://lichess.org/api
[li-repo]: https://github.com/lichess-org/api/tree/96cb4b27d944fe006f2f9043a127c6af7901c4c9
[li-user]: https://lichess.org/api#tag/users/GET/api/user/{username}
[li-perf]: https://lichess.org/api#tag/users/GET/api/user/{username}/perf/{perf}
[li-history]: https://lichess.org/api#tag/users/GET/api/user/{username}/rating-history
[li-activity]: https://lichess.org/api#tag/users/GET/api/user/{username}/activity
[li-games]: https://lichess.org/api#tag/games/GET/api/games/user/{username}
[li-pz-activity]: https://lichess.org/api#tag/puzzles/GET/api/puzzle/activity
[li-pz-dash]: https://lichess.org/api#tag/puzzles/GET/api/puzzle/dashboard/{days}
[li-pz-replay]: https://lichess.org/api#tag/puzzles/GET/api/puzzle/replay/{days}/{theme}
[li-pz-batch]: https://lichess.org/api#tag/puzzles/POST/api/puzzle/batch/{angle}
[li-storm]: https://lichess.org/api#tag/puzzles/GET/api/storm/dashboard/{username}
[li-auth]: https://lichess.org/api#description/authentication
[li-rate]: https://lichess.org/api#description/rate-limiting
[li-ua]: https://lichess.org/api#description/user-agent-header
[li-scopes]: https://github.com/lichess-org/api/blob/96cb4b27d944fe006f2f9043a127c6af7901c4c9/doc/specs/lichess-api.yaml#L842
[li-perf-schema]: https://github.com/lichess-org/api/blob/96cb4b27d944fe006f2f9043a127c6af7901c4c9/doc/specs/schemas/Perf.yaml
[li-game-schema]: https://github.com/lichess-org/api/blob/96cb4b27d944fe006f2f9043a127c6af7901c4c9/doc/specs/schemas/GameJson.yaml
[li-move-schema]: https://github.com/lichess-org/api/blob/96cb4b27d944fe006f2f9043a127c6af7901c4c9/doc/specs/schemas/GameMoveAnalysis.yaml
[li-status]: https://github.com/lichess-org/api/blob/96cb4b27d944fe006f2f9043a127c6af7901c4c9/doc/specs/schemas/GameStatusName.yaml
[li-pz-schema]: https://github.com/lichess-org/api/blob/96cb4b27d944fe006f2f9043a127c6af7901c4c9/doc/specs/schemas/PuzzleActivity.yaml
[li-pz-dash-ex]: https://github.com/lichess-org/api/blob/96cb4b27d944fe006f2f9043a127c6af7901c4c9/doc/specs/examples/puzzles-getYourPuzzleDashboard.json.yaml
[li-terms]: https://lichess.org/terms-of-service
[li-db]: https://database.lichess.org/
[lila]: https://github.com/lichess-org/lila/tree/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e
[s-api]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/app/controllers/Api.scala#L251
[s-game]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/app/controllers/Game.scala#L57
[s-insight]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/insight/src/main/Share.scala
[s-pref]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/pref/src/main/Pref.scala#L486
[s-tutor]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/app/controllers/Tutor.scala
[s-lilactrl]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/app/controllers/LilaController.scala#L54
[s-perfstat]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/perfStat/src/main/PerfStatApi.scala
[s-perfindex]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/perfStat/src/main/PerfStatIndexer.scala
[s-chart]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/history/src/main/RatingChartApi.scala
[s-activity]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/activity/src/main/ActivityReadApi.scala
[s-activity-write]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/activity/src/main/ActivityWriteApi.scala#L145
[s-query]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/game/src/main/Query.scala#L126
[s-pz-dash]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/puzzle/src/main/PuzzleDashboard.scala
[s-pz-round]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/puzzle/src/main/PuzzleRound.scala
[s-oauth]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/oauth/src/main/Protocol.scala
[s-limits]: https://github.com/lichess-org/lila/blob/5f3f35dcf0f7adc07092e204c67b1e4cfbef033e/modules/web/src/main/Limiters.scala
[cc-api]: https://www.chess.com/news/view/published-data-api
[cc-help]: https://support.chess.com/en/articles/9650547-what-is-the-pubapi-and-how-do-i-use-it
[cc-form]: https://docs.google.com/forms/d/e/1FAIpQLSds2AeKLj9xqgu96Pu-rEAS0ItyqDbZbSgUFer0Mo6qMRx4Jg/viewform
[cc-terms]: https://www.chess.com/legal/user-agreement
