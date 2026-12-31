# Rating Chart Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task, on the branch `rating-chart`. Steps use checkbox (`- [ ]`) syntax.

**Goal:** The rating chart on Today shows every game up close and the long run from afar, with periods, a crosshair and a period of the player's own.

**Architecture:** The Trainer sends every rated game with its local time. A new file of pure functions, `ratingPeriods.ts`, works out periods, changes, thinning, breaks and the marks on the time scale. `RatingChart.svelte` draws them in our own SVG. The strip below shares its two handles with `MonthRange.svelte`.

**Tech Stack:** Rust 2024, jiff, Svelte 5, TypeScript, `node --test`. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-31-rating-chart-design.md`. Read it first.

## Global Constraints

- Everything is in English. Terms follow `GLOSSARY.md`. Texts are short.
- No chart library, no new request to a site, and no migration.
- The word in the heading of "In your games" does not come from the rating.
- The changes have a sign and no green or red.
- No text formats a date or a time of its own: it goes through `inUse.formats`, read when rendering. Ratings are not grouped.
- Everything works from the keyboard and in every theme, and numbers are in text.
- Times are the player's wall clock read as UTC, as in `days.ts`, so that summer time moves nothing.
- Never open or change `~/.local/share/io.github.avec112.chess-trainer`. Run the app only with `XDG_DATA_HOME` in a temporary folder.
- Commits: one sentence in the imperative. No `Co-Authored-By` line.
- Checks after each task, the independent ones at the same time: `cargo fmt --all --check`, `cargo test --locked -p trainer`, `cargo test --locked -p chess-trainer`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `npm run check`, `npm test`, `npm run build`.

## Review Focus

1. **No games in the period**, such as Today on a day without play: a flat line at the rating from before, and no crash when pointing. (Tasks 1 and 2)
2. **One single rated game, or all games within an hour:** the chart, the strip and Max still work, without dividing by zero. (Tasks 1 to 3)
3. **The last day of a month:** a month before 31 December is 30 November, not 1 December. (Task 1)
4. **Thousands of games:** no more points than there is room for, and the last one is always the latest game. (Task 1)
5. **Another account or speed is chosen, or new games arrive while the page is open:** the first starts over at 1m, the second keeps the period. (Task 2)

## File Structure

- `src/lib/ratingPeriods.ts`, `ratingPeriods.test.mjs` (new): the pure functions. No imports, so that Node can test them.
- `src/lib/locale.ts`, `locale.test.mjs`: two short formats for the scale.
- `crates/trainer/src/dashboard.rs`, `tests/dashboard.rs`, `src/lib/trainer.ts`: every game with its time.
- `src/lib/RatingChart.svelte`: the chart, rewritten. `Dashboard.svelte`, `text.ts` follow.
- `src/lib/RangeTrack.svelte` (new): the track with two handles, taken out of `MonthRange.svelte`.
- `README.md`, `docs/superpowers/specs/2026-12-30-dashboard-design.md`.

---

### Task 1: Periods, changes and points

**Files:** Create `src/lib/ratingPeriods.ts`, `src/lib/ratingPeriods.test.mjs`. Modify `src/lib/locale.ts`, `src/lib/locale.test.mjs`.

**Interfaces, produces:**

```ts
/** `time` is the wall clock where the player is, read as UTC. */
export interface Rated { time: number; rating: number }
/** For `2026-12-31T12:30`. */
export const clockTime: (at: string) => number;
export type Period = "today" | "week" | "month" | "threeMonths" | "sixMonths" | "thisYear" | "year" | "threeYears" | "fiveYears" | "max";
/** `games` has the oldest first, and at least one. In the order above. */
export function periodsOf(games: Rated[], now: number): { period: Period; from: number; change: number }[];
export function changeIn(games: Rated[], from: number, to: number): number;
/** `points` are the games to point at, at most one in each of `room` equal parts. `line` is what to draw. */
export function drawn(games: Rated[], from: number, to: number, room: number): { points: Rated[]; line: Rated[] };
/** At most `most` marks, on round times. */
export function marks(from: number, to: number, most: number): { time: number; unit: "hour" | "day" | "month" | "year" }[];
// Formats in locale.ts
shortDay: (day: string) => string;      // 30 Jan
shortMonth: (month: string) => string;  // Jan 2026
```

- `today` begins at midnight and `thisYear` on 1 January. `week` is 7 days before `now`, to the minute. Months and years go back by the calendar, to the last day of the month when the day does not exist. `max` begins at the first game.
- Left out: each period but `today`, `thisYear` and `max` that begins at or before the first game.
- `changeIn`: the last rating up to and including `to`, less that of the last game before `from`, or of the first game from `from` if there is none before.
- `line` begins at `from` with the rating from before, if there is one, and ends at `to` with the last rating. When more than 7 days pass between a game and the next in `games`, a point at the time of the next with the old rating comes before it. This counts for the game before `from` too.
- `marks` steps: 1, 2, 3, 6 or 12 hours; 1, 2, 7 or 14 days; 1, 3 or 6 months; 1, 2, 5 or 10 years. The smallest step that gives at most `most`. Days count from the first midnight in the period, months from January, and years by what the step divides. A period too short for two marks gives one or none.

- [ ] **Step 1: Write the failing tests.** The games, `now` being `2026-12-31T14:13`:

```js
const games = [
  ["2025-08-01T13:55", 549], ["2026-12-23T21:00", 607], ["2026-12-23T21:21", 645],
  ["2026-12-31T05:23", 608], ["2026-12-31T11:39", 641], ["2026-12-31T11:51", 673],
  ["2026-12-31T12:30", 704], ["2026-12-31T13:09", 675],
].map(([at, rating]) => ({ time: clockTime(at), rating }));
```

  - `each period has its change, and those beyond the first game are left out`: `today` +30, `week` +30, then `month`, `threeMonths`, `sixMonths`, `thisYear`, `year` and `max` +126. No `threeYears` or `fiveYears`.
  - `a month before the last day of a month is in the month before`: `month` begins `2026-11-30T14:13`, and `threeMonths` `2026-09-30T14:13`.
  - `every game is a point when there is room`: `drawn` for today with room 1000 has the five games. Its line is midnight 645, 05:23 645, 05:23 608, 11:39 641, 11:51 673, 12:30 704, 13:09 675, 14:13 675.
  - `without room, the last game in each part is left`: the same with room 2 has the points 608 and 675.
  - `a period without games is a flat line`: from `2026-12-25T00:00` to `2026-12-26T00:00`, no points, and the line is 645 at both ends. `changeIn` is 0.
  - `one game is enough`: with only the last game, `periodsOf` gives `today`, `thisYear` and `max`, all 0, and `drawn` from its time to its time does not throw and has one point.
  - `ten thousand games give no more points than there is room for`: one each hour, room 300: at most 300 points, the last of them the last game.
  - `the marks are round and few`: today with 6 gives 00:00, 03:00, 06:00, 09:00 and 12:00 as `hour`; the month to `now` with 6 gives 1, 8, 15, 22 and 29 December as `day`; `2016-03-01T00:00` to `now` with 6 gives 2018, 2020, 2022, 2024 and 2026 as `year`.
  - In `locale.test.mjs`, `shortDay` and `shortMonth`: `30 Jan` and `Jan 2026` for `NO`, `Jan 30` and `Jan 2026` for `US`.
- [ ] **Step 2:** Run `npm test`. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** All checks pass. Commit: `Work out the periods and points of the rating chart`.

### Task 2: The chart

**Files:** Modify `crates/trainer/src/dashboard.rs`, `crates/trainer/tests/dashboard.rs`, `src/lib/trainer.ts`, `src/lib/RatingChart.svelte`, `src/lib/Dashboard.svelte`, `src/lib/text.ts`.

**Interfaces, consumes:** all of Task 1. **Produces:**

```rust
pub struct RatingPoint {
    /// When the game ended, where the player is: `2026-12-31T12:30`.
    pub at: String,
    pub rating: u32,
}
// ShownGames::ratings: every game with a rating, the oldest first. `ratings_from` goes away.
```

`RatingChart` takes `ratings: RatingPoint[]` and `beganOn: string`. `trainer.ts` follows the struct.

- **Periods:** a row of buttons with `aria-pressed`, below the chart. Each has its name and, under it, the change. They wrap when there is no room. `month` is chosen first, or `max` when it is left out.
- **The end** of every period is now, by the webview's clock, or the last game if that is later. It is read again when `ratings` changes.
- **State:** `Dashboard.svelte` puts the chart in a `{#key}` of site, username and speed.
- **Drawing:** height 220. Room for the ratings to the right, not to the left. `room` is half the width of the plot in pixels. A dot on each game when there are 12 px or more for each, otherwise only on the last. The rating scale keeps its round steps, now from `line`.
- **Pointing:** the nearest point to the pointer, or the arrow keys, Home and End as today. Dashed lines across the whole plot, a dot where they meet, and a box at the top, on the side away from the pointer. Nothing is shown when nothing is pointed at. It stays a `role="slider"` with the text of the box as `aria-valuetext`.
- **Without points:** no crosshair, and the slider has the text for no games.
- **"You began"** is drawn at midnight of `beganOn` when that is in the period.
- **The table** has `points`, with day and time.

Texts:

- Periods: `Today`, `1w`, `1m`, `3m`, `6m`, `This year`, `1y`, `3y`, `5y`, `Max`. For screen readers `1 week`, `1 month`, and so on, `All games` for `Max`, each with the change after it.
- Changes: `+30`, `−12` with U+2212, and `0`
- Box: `Thursday 31 December, 12:30` and under it `704`. As `aria-valuetext`: `Thursday 31 December, 12:30: 704`
- `No games in this period`
- `ratingsFromBefore` and `allRatings` go away.

- [ ] **Step 1: Write the failing test.** In `tests/dashboard.rs`, `a_day_has_its_last_rating` becomes `every_game_has_its_rating_and_local_time`, in Oslo with the same games: `2026-01-09T23:30` 810, `2026-01-10T00:30` 820, `2026-01-12T11:00` 830 and then 840. Any other game in its list is there too, at its own time. `rating.now` is still 840. The tests that use `ratings_from` lose it.
- [ ] **Step 2:** Run `cargo test --locked -p trainer --test dashboard`. Expected: it does not compile.
- [ ] **Step 3:** Implement the Trainer, then the chart.
- [ ] **Step 4:** All checks pass. Look at Today in headless Chromium with invented answers: the games of Task 1; one game; no games today; 5000 games over six years; each period; pointing at the first and the last game; the keyboard; another speed, which starts over at 1m; new games, which keep the period; regions `NO` and `US`; 1000 x 600 and 1920 wide; a dark, a light and a Contrast theme.
- [ ] **Step 5:** Commit: `Show every game in the rating chart and let the player choose the period`.

### Task 3: A period of the player's own, and the real app

**Files:** Create `src/lib/RangeTrack.svelte`. Modify `src/lib/MonthRange.svelte`, `src/lib/RatingChart.svelte`, `src/lib/text.ts`, `README.md`, `docs/superpowers/specs/2026-12-30-dashboard-design.md`.

**Interfaces, produces:**

```ts
// RangeTrack.svelte: two handles that cannot pass each other, from 0 to `span`
interface Props {
  span: number; from: number; to: number; disabled?: boolean;
  fromLabel: string; toLabel: string;
  valueText: (at: number) => string;
  oninput: (from: number, to: number) => void;   // while dragging
  onchange?: (from: number, to: number) => void; // when let go
}
```

- `MonthRange.svelte` uses it and behaves exactly as before.
- **The strip** stands between the chart and the periods, over the same width as the plot. Its line is `drawn` over all games up to now, without a scale and hidden from screen readers. What is outside the period is dimmed.
- **Handles** move a day at a time, from the day of the first game to today. The period is from the beginning of the first day to the end of the last, but not later than now. The two may be the same day.
- Moving a handle draws the chart at once, no period button is pressed, and `31 July to 23 December: +96` stands beside the strip. A period button moves the handles to its days.
- With all games on one day there is nothing to choose, and the strip is not shown.

Texts: `First day`, `Last day`, `Choose a period of your own`, and the line above, with the days through `text.daysFromTo`.

- [ ] **Step 1:** Take `RangeTrack` out of `MonthRange`. Look at Turning Points and Your Games before and after in headless Chromium: the same picture, and the same calls when a handle is dragged and moved with the keys.
- [ ] **Step 2:** Build the strip. Look at it as in Task 2, Step 4, and also: both handles at the right end, both on one day, and a drag that goes past the other handle.
- [ ] **Step 3:** `README.md`, under In your games: what the chart shows, that zoomed out it has the last game of each short time, that the line is flat through a break, and that the change is in rating points. The row "Rating" in the dashboard design points to the new design.
- [ ] **Step 4: Try the real app** in a display of its own without a network, on a temporary copy of the user's folder, with checksums of the original before and after. Look at rapid: five games today, the break from August 2025 to December 2026 flat, drag both handles, and the keyboard. Delete the copy and the pictures afterwards.
- [ ] **Step 5:** All checks pass. Commit the track on its own first: `Share the track with two handles`, then `Let the player drag a period of their own in the rating chart`.

Then a fresh reviewer reads the whole branch against the spec and this plan. Fix what is real, merge to `main` and push. No release.

## Known limits

- The UI has no automatic tests, as before. Only the pure functions have.
- An hour that comes twice when summer time ends may put two games in the wrong order on the chart. They are drawn in the order they were played.
- A page left open shows the periods up to when it was last loaded.
