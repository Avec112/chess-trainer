# Weekly Plan Implementation Plan (part 5 of the dashboard)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task, on a branch `weekly-plan`. Subagents do all the work, as in parts 3 and 4: the main session reads no source files, and only hands out tasks and takes short reports. Steps use checkbox (`- [ ]`) syntax. A fresh reviewer reads the whole branch before it goes into `main`. The owner approved the plan on 2026-12-31.

**Goal:** The player can choose which days of the week to train, with a time for each if they like, and Today shows how many sessions they have had this week. First, the whole app follows the region of the operating system: the first day of the week, dates, clock and numbers. The player can choose another region in Settings.

**Architecture:** `src-tauri` reads the region from the operating system, and `locale.ts` makes every format from it, or from the region the player has chosen in Settings, with the `Intl` of the webview. The Trainer stores the plan and gives it with the dashboard. The UI counts the sessions from the trained days it already gets, since only the webview knows on which day a week begins in each region.

**Tech Stack:** Rust 2024, rusqlite, jiff, Tauri 2, Svelte 5, TypeScript, `Intl`. `windows-sys` (Windows) and `objc2-foundation` (macOS) become direct dependencies. Both are in `Cargo.lock` already. No new npm packages.

**Spec:** `docs/superpowers/specs/2026-12-30-dashboard-design.md`: "A weekly plan", "What the research says", "For the builder". Read it first.

## Global Constraints

- Everything is in English. Terms follow `GLOSSARY.md`. Texts are short.
- Small and voluntary. Without a plan, the page only offers to make one.
- No streaks, no blame for a missed day, and no notifications. No text, color or mark says that a day was missed.
- A session is a day with any training in the app, also on another day than planned.
- No text says that a plan makes the player better at chess.
- The migrations in `MIGRATIONS` are never changed. Add one entry at the end.
- The language stays English everywhere. Other languages come later (decided), and are not prepared for here beyond keeping every format in `locale.ts`. The region decides only how dates, clock, numbers and weeks are written.
- No text formats a date, a time or a number of its own, and no code assumes which day a week begins on. Weekdays are stored and sent as 1 for Monday to 7 for Sunday, whatever the region.
- The region of the computer is never stored. One the player chooses in Settings is, on their computer. Neither is sent anywhere.
- Numbers are in text. Everything works from the keyboard.
- Commits: one sentence in the imperative. No `Co-Authored-By` line.
- Checks after each task, the independent ones at the same time: `cargo fmt --all --check`, `cargo test --locked -p trainer`, `cargo test --locked -p chess-trainer`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `npm run check`, and from Task 1 `npm test`.

## Calls made in this plan

The spec leaves these open. Numbers 1 to 6 matter most to what the player sees.

1. **The region of the operating system decides until the player chooses another in Settings.** In Norway a week begins on Monday, and it is `30 January`, `18:30` and `12 345,6`. In the USA it begins on Sunday, and it is `January 30`, `6:30 PM` and `12,345.6`. Without a region, it is as today: British dates, and Monday.
2. **One choice, the region, decides all four:** the first day of the week, dates, clock and numbers. They belong together, and nobody has to put them together one by one. The list is the countries by name, with "As on this computer" first.
3. **More sessions than planned** reads "4 sessions this week, 3 planned", not "4 of 3".
4. **"Start small, with two or three days" is only a text.** No day is ticked beforehand, and seven days are allowed.
5. **The box stands above the two calendars**, over the full width. It has no progress bar, and the calendars do not mark planned days, since an empty planned day would look like blame.
6. **Someone who is all new sees no offer**, only the welcome, by the same rule as Focus. A plan that exists is always shown.
7. **Saving with no days ticked removes the plan.** The dialog says so. There is no button of its own for it.
8. **A time is chosen from a list of half hours**, not typed: one control that works the same on Windows, Mac and Linux. It is shown as the region writes it. The app does nothing at that time.
9. **The whole week counts**, also the days before the plan was made or changed. Earlier weeks are not shown: the calendar has them.
10. **Reset progress keeps the plan**, as it keeps the Focus. The count starts again, since the log is gone.
11. **"Any training" is what the calendar counts:** a Line, Snapshot or Exercise completed. A session that is broken off before that does not count.
12. **The region, not the language, is what is read.** The webview only tells the language, and on Windows it uses the region only when the two match. The month names stay English: `30 January` or `January 30`, by what comes first in that region.
13. **On Linux, `LC_TIME` decides for numbers too**, not `LC_NUMERIC`. One region for everything.
14. **Ratings, years and numbers of moves are not grouped:** `1500`, not `1,500`. Counts are, from 1000 up.
15. **Finer settings in the system are not read**, such as another first day or clock chosen in Windows or macOS apart from the region.
16. **The sessions are counted in the UI**, against the rule that the rules live in the Trainer. The alternative is a list of our own over all regions. The count is a small function with a test.

## Review Focus

1. **A region without an English of its own, such as Norway.** Asked for `en-NO`, WebKitGTK answers with American dates and numbers. The formats must come from the region's own language. (Task 1)
2. **No region, or one that cannot be read**, such as `C.UTF-8`. The app starts, with the formats it has today. A stored region that the app does not know counts as not chosen. (Tasks 1 and 3)
3. **The week changes on the right day**, also where it begins on Sunday or Saturday, and across a new year. Much training on one day is one session. (Tasks 1 and 5)
4. **A plan that cannot be saved**, such as a time that does not exist. The old plan is still there. (Task 4)
5. **Reset progress with a plan, or the plan is removed.** The page shows 0 sessions, or the offer again, and the keyboard focus is not lost. (Tasks 4 and 5)

## File Structure

- `src-tauri/src/region.rs` (new): the region from Linux, Windows or macOS.
- `src/lib/locale.ts` (new): every format, and the first day of the week. No imports, so that Node can test it.
- `src/lib/days.ts`: where a week begins, and the sessions in it. No imports.
- `src/lib/locale.test.mjs`, `days.test.mjs` (new): run by Node itself, which reads TypeScript. `package.json` and `ci.yml` get `npm test`.
- `src/lib/formats.svelte.ts` (new): the formats in use, so that a choice in Settings shows at once.
- `src/main.ts`, `text.ts`, `Calendars.svelte`: use them.
- `src/lib/RegionPicker.svelte` (new): the choice of region, in a box in `Settings.svelte`.
- `crates/trainer/src/storage.rs`, `dashboard.rs`, `lib.rs`: two migrations, `chosen_region` and `set_chosen_region`, and `PlannedDay` with `Dashboard::planned_days` and `set_planned_days`.
- `crates/trainer/tests/settings.rs`, `dashboard.rs`: the tests of the chosen region, and of the plan.
- `src-tauri/src/games.rs`, `main.rs`: the commands.
- `src/lib/WeekBox.svelte` (new): the box on Today and its dialog.
- `Dashboard.svelte`, `trainer.ts`, `README.md`, `GLOSSARY.md`.

---

### Task 1: The region, and the formats it gives

**Files:** Create `region.rs`, `locale.ts`, `formats.svelte.ts`, `locale.test.mjs`, `days.test.mjs`. Modify `src-tauri/Cargo.toml`, `src-tauri/src/main.rs`, `days.ts`, `trainer.ts`, `src/main.ts`, `package.json`, `.github/workflows/ci.yml`.

**Interfaces, produces:**

```rust
/// Two letters or three digits, such as `NO` or `150`. `None` if the system has none.
#[tauri::command] system_region() -> Option<String>
/// From `nb_NO.UTF-8`, `nb-NO`, `zh-Hant-TW` or `en_GB@rg=nozzzz`.
fn region_of(locale: &str) -> Option<String>
```

```ts
// locale.ts. A day is `2026-01-30`, a month `2026-01`, and a time `18:30`.
export interface Formats {
  day: (day: string) => string;          // 30 January
  dayAndYear: (day: string) => string;   // 30 January 2026
  monthAndYear: (month: string) => string;
  time: (time: string) => string;
  number: (value: number, decimals?: number) => string;  // 0 decimals by default
  firstWeekday: number;                  // 1 is Monday, and 7 is Sunday
}
export function formatsFor(region: string | null): Formats;
// formats.svelte.ts, a `$state` as in look.svelte.ts
export const inUse: { formats: Formats };  // formatsFor(null) until useRegion
export function useRegion(region: string | null): void;
// days.ts
/** The first day of the week that `time` is in. */
export const weekStart = (time: number, firstWeekday: number) => number;
```

- **The system:** Linux: the first of `LC_ALL`, `LC_TIME` and `LANG` that is not empty. Windows: `GetUserDefaultLocaleName`, which is the regional format and not the language. macOS: `NSLocale.currentLocale.localeIdentifier`. In `region_of`, `rg=` wins, since macOS uses it when the region is not that of the language.
- **`formatsFor`**, tried in WebKitGTK 2.52 with ICU 74 for 20 regions:
  - The region's own locale is `new Intl.Locale("und-NO").maximize().language` with the region: `nb-NO`. Without the script, since `en-Latn-GB` gives American formats.
  - Numbers, the 12 or 24 hour clock and `getWeekInfo()` come from it, with the numerals `latn` and the calendar `gregory`. `weekInfo` is the older name of `getWeekInfo()`, and Node 22 has only that. Without either, Monday.
  - Dates are written with `en-GB` when the day comes before the month in it (`formatToParts`), otherwise with `en-US`.
  - `null`, or anything `Intl` refuses, gives the same as `GB`.
- `main.ts` waits for `system_region`, calls `useRegion` and then mounts the app. If it fails, the app starts without a region.

- [ ] **Step 1: Write the failing tests.** `npm test` is `node --test src/lib/*.test.mjs`, and `ci.yml` runs it after `npm run check`.
  - `region.rs`, `the_region_is_read_from_every_kind_of_name`: the four above give `NO`, `NO`, `TW` and `NO`; `ca_ES@valencia` gives `ES`, `es-419` gives `419`; `C.UTF-8`, `POSIX`, `nb` and an empty text give `None`.
  - `locale.test.mjs`: for `NO`, `US`, `DE`, `SA` and `null`, the exact text of 2026-01-30, 18:30 and 12345.6 with one decimal, and the first weekday: 1, 7, 1, 7 and 1. `NO` has `30 January` and `18:30`, and its number has a comma. `ZZ` and `not a region` do not throw.
  - `days.test.mjs`: Friday 2026-01-30 is in the week from 26 January with 1, 25 January with 7, and 24 January with 6. The first day of a week is its own start. 1 January 2027 with 1 is in the week from 28 December.
- [ ] **Step 2:** Run `npm test` and `cargo test --locked -p chess-trainer region`. Expected: FAIL.
- [ ] **Step 3:** Implement. Update `Cargo.lock` and the list of licenses with `node .github/scripts/third-party-licenses.mjs`.
- [ ] **Step 4:** Check that the code for Windows and macOS compiles, which nothing here does otherwise: copy `region.rs` to a small crate in a temporary folder with only its dependencies, and run `cargo check` for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin`.
- [ ] **Step 5:** All checks pass. Commit: `Read the region from the operating system and make the formats from it`.

### Task 2: The region in the whole app

**Files:** Modify `text.ts`, `Calendars.svelte`, and any component that writes a count of its own.

- `dayName` and `monthName` in `text.ts` use `inUse.formats`, when they are called and not when the file is read. The three `Intl.DateTimeFormat("en-GB")` go away.
- Counts that can pass 999 go through `inUse.formats.number`: `countOfGames`, `counted`, the other counts of games, exercises and moves in `text.ts`, and `1 of 1,200 games`. The score in the bar beside the board (`lead`) gets one decimal from it, so it is `0,4` in Norway.
- `Calendars.svelte` uses `weekStart` with `inUse.formats.firstWeekday` in place of its own Monday. The top row is then the first day of the week there.
- Left as they are: the numbers in SVG paths (`geometry.ts`), days and months sent to and from Rust, ratings, years and move numbers.

- [ ] **Step 1:** Implement. Search `src` for `en-GB`, `toFixed`, `getUTCDay` and `Monday`: what is left must be in the list above, in `locale.ts` or `days.ts`, or in a test.
- [ ] **Step 2:** All checks and `npm run build` pass. Look at Today, Your Games, Turning Points and a board with the bar in headless Chromium, with invented answers and the regions `NO`, `US` and `SA`, and 12345 games. The calendar must put the same day on the same date in all three.
- [ ] **Step 3:** Commit: `Write dates, times and numbers and begin the week as the region does`.

### Task 3: Another region than the computer's

**Files:** Create `RegionPicker.svelte`. Modify `storage.rs`, `lib.rs`, `tests/settings.rs`, `tests/common/mod.rs`, `src-tauri/src/main.rs`, `locale.ts`, `formats.svelte.ts`, `locale.test.mjs`, `trainer.ts`, `src/main.ts`, `Settings.svelte`, `text.ts`.

**Interfaces, produces:**

```rust
impl Trainer {
    /// Such as `NO`. Empty until the player chooses one, and then again if they follow the computer.
    pub fn chosen_region(&self) -> Result<String, TrainerError>;
    pub fn set_chosen_region(&mut self, region: &str) -> Result<(), TrainerError>;
}
#[tauri::command] chosen_region() -> String
#[tauri::command] set_chosen_region(region: String)
```

```ts
// locale.ts: by name
export const regions: () => { code: string; name: string }[];
// formats.svelte.ts: `chosen` wins when `regions` has it, otherwise `system`
export function useRegion(system: string | null, chosen: string): void;
```

- One migration adds `region TEXT NOT NULL DEFAULT ''` to `settings`. Reset progress keeps it, as it keeps all settings.
- **The list needs no table of ours:** every pair of letters for which `new Intl.DisplayNames("en", { type: "region", fallback: "none" })` has a name. Left out are the retired codes `AN BU CS DD DY FX HV NH RH SU TP UK VD YD YU ZR`, which WebKitGTK gives as well and which would show Germany twice, and `EU EZ QO UN XA XB ZZ`, which are no countries. Sorted by name.
- `main.ts` waits for both regions together before it mounts the app, so nothing changes form after it is shown. If one fails, the other still counts.
- `RegionPicker.svelte` is a box after Updates in Settings, with one `<select>`, in which typing a name finds it. Under it, one line shows what the region gives. A change is saved, and then used at once, as `changeLook` does.

Texts:

- Heading `Region`; hint `Decides how dates, times and numbers are written, and which day a week begins on.`
- First option: `As on this computer (United States)`; without a region, `As on this computer`
- The line: `30 January, 18:30 and 12 345,6. The week begins on Monday.`, `role="status"`

- [ ] **Step 1:** Extend `back_to_0_6_0` in `tests/common/mod.rs` to drop the column.
- [ ] **Step 2: Write the failing tests:**
  - `the_region_is_not_chosen_until_the_player_does_it` in `tests/settings.rs`: empty, then `NO`, also after a restart and after Reset progress, and empty again. A database from 0.6.0 gives empty.
  - `locale.test.mjs`: `regions` has Norway, the United States and Egypt, no name twice, and none of the codes left out. `formatsFor` does not throw for any of them.
- [ ] **Step 3:** Run both. Expected: FAIL. Then implement.
- [ ] **Step 4:** All checks and `npm run build` pass. Look at Settings and Today in headless Chromium: the region `US` with Norway chosen, that Today follows it without a restart, and back to the computer's; a stored region that does not exist; 1000 and 1920 px wide.
- [ ] **Step 5:** Commit: `Let the player choose another region than the computer's`.

### Task 4: The plan is remembered

**Files:** Modify `storage.rs`, `lib.rs`, `dashboard.rs`, `tests/dashboard.rs`, `tests/common/mod.rs`.

**Interfaces, produces:**

```rust
/// Both ways through JSON, camelCase.
pub struct PlannedDay {
    /// 1 is Monday, and 7 is Sunday, in every region.
    pub weekday: u8,
    /// `18:30`, where the player is. `None` if they chose no time.
    pub time: Option<String>,
}
// in Dashboard:
//   /// From Monday to Sunday. Empty without a plan.
//   pub planned_days: Vec<PlannedDay>

impl Trainer {
    /// Replaces the whole plan. No days is no plan.
    pub fn set_planned_days(&mut self, days: &[PlannedDay]) -> Result<(), TrainerError>;
}
```

```sql
CREATE TABLE planned_day (
    weekday INTEGER PRIMARY KEY CHECK (weekday BETWEEN 1 AND 7),
    time TEXT CHECK (time IS NULL OR time IS strftime('%H:%M', time))
) STRICT;
```

- The table refuses a wrong weekday, the same day twice, and a time such as `29:00` or `8:00`. That is `TrainerError::Database`, and no new error is needed. (Tried in SQLite 3.45.)
- `set_planned_days` deletes and inserts in one transaction, so a refused plan changes nothing.
- `remove_progress` does not touch the table. The comment on `reset_progress` says that the plan is kept.

- [ ] **Step 1:** Extend `back_to_0_6_0` in `tests/common/mod.rs` to drop the table.
- [ ] **Step 2: Write the failing tests** in `tests/dashboard.rs`:
  - `there_is_no_plan_until_the_player_makes_one`.
  - `the_plan_is_remembered_from_monday`: Saturday, Monday at `18:30` and Wednesday are saved in that order; after a restart they are Monday, Wednesday, Saturday, with the time on Monday only.
  - `a_new_plan_replaces_the_old`, and an empty one leaves none.
  - `a_plan_that_cannot_be_right_changes_nothing`: weekday 0 and 8, the same day twice, `29:00`, `8:00` and an empty time each give an error, and the old plan is as before.
  - `reset_progress_keeps_the_plan`.
  - `a_database_from_0_6_0_gets_no_plan`, and one can be saved in it.
- [ ] **Step 3:** Run `cargo test --locked -p trainer --test dashboard`. Expected: it does not compile.
- [ ] **Step 4:** Implement.
- [ ] **Step 5:** All checks pass. Commit: `Remember which days the player plans to train`.

### Task 5: The plan on Today

**Files:** Create `WeekBox.svelte`. Modify `src-tauri/src/games.rs`, `main.rs`, `Dashboard.svelte`, `days.ts`, `days.test.mjs`, `trainer.ts`, `text.ts`.

**Interfaces, consumes:** `inUse.formats` and `weekStart` from Task 1, `Dashboard::planned_days` and `set_planned_days` from Task 4. **Produces:**

```rust
#[tauri::command] set_planned_days(days: Vec<PlannedDay>)
```

```ts
export const setPlannedDays = (days: PlannedDay[]) => invoke<void>("set_planned_days", { days });
// days.ts
/** How many of the days are in the week with today, up to today. */
export const sessionsThisWeek = (trainedDays: { day: string }[], today: string, firstWeekday: number) => number;
```

- `WeekBox` takes `plannedDays`, `trainedDays`, `today` and `onsave: (days: PlannedDay[]) => void`. It stands right before `Calendars`, outside its condition.
- It is shown by the rule that shows Focus, and also when there is a plan. Once shown it stays while the page is open, so that removing the plan does not remove the box. A plan alone does not show Focus.
- **Without a plan:** the heading, one line and the button. **With one:** the sessions, the planned days, one line on what counts, and the button to change it. The same `<button>` element in both, so that it keeps the keyboard focus when the dialog closes.
- **The dialog** is a native `<dialog>` like the one in `ChooseFocus.svelte`. A row for each day, from `inUse.formats.firstWeekday`: a checkbox with the name of the day, and a `<select>` with `No time` and then every half hour, written by `inUse.formats.time` with `18:30` as the value. The select is disabled until the day is ticked, and its name for screen readers has the day in it. It opens with the saved plan, and Cancel changes nothing.
- Saving goes through `asked` and `load()` in `Dashboard.svelte`, as `keepUpToDate` does, so that a slow answer never brings back the old plan.

Texts:

- Heading: `Your week`
- Without a plan: `Choose which days you want to train.` Button: `Make a weekly plan`
- Sessions: `2 of 3 sessions this week`; with more than planned, `4 sessions this week, 3 planned`
- Days: `Planned: Monday at 18:30, Wednesday and Saturday`, in the order of the region's week
- What counts: `A day with any training is a session, also when it is not a planned day.`
- Button: `Change the plan`
- Dialog: heading `Your weekly plan`; hint `Start small, with two or three days. Choose a time too if you like. The app does not remind you.`; `No time`; `Time on Monday`; `With no days, there is no plan.`; `Save`; `text.cancel`

- [ ] **Step 1: Write the failing tests:**
  - `the_ui_gets_the_plan_as_it_expects` in `src-tauri/src/games.rs`: after `set_planned_days`, `plannedDays` in the JSON of the dashboard is `[{"weekday":1,"time":"18:30"},{"weekday":3,"time":null}]`, and the same JSON reads as `Vec<PlannedDay>`.
  - `sessionsThisWeek` in `days.test.mjs`, with training on 24, 25, 26 and 30 January 2026 and today the 30th: 2 when the week begins on Monday, 3 on Sunday, 4 on Saturday. A day after today does not count. No training is 0.
- [ ] **Step 2:** Implement the command, the types in `trainer.ts` under the same names as in Rust, and the box with the texts above.
- [ ] **Step 3:** All checks and `npm run build` pass. Look at the page in headless Chromium with invented answers: no plan; 0 of 3; 1 of 1; 4 with 3 planned; all seven days with times; someone all new; a plan after Reset progress; the keyboard focus after Save, Cancel, Escape and removing the plan; the regions `NO` and `US`; 1000 and 1920 px wide.
- [ ] **Step 4:** Commit: `Let the player plan which days to train and show the sessions of the week`.

### Task 6: Words, privacy, and the real app

**Files:** Modify `README.md`, `GLOSSARY.md`, `src/lib/text.ts`.

- [ ] **Step 1: `GLOSSARY.md`:** **Weekly Plan**, the days of the week the player has chosen to train, with a time for each if they like. It counts the days with any training this week, and never says that one was missed. To avoid: schedule, streak, goal. **Dashboard** also has the plan.
- [ ] **Step 2: `README.md`:** under Today, what the plan is, what a session is, and that the app sends no reminders. Link the summary of 94 studies from the spec for planning when to act, and say that it is not about chess, and that "two or three days" is our own choice. Under Your progress, that the plan is stored only on the player's computer and that Reset progress keeps it. Also that dates, clock, numbers and the first day of the week follow the region of the computer, which is read at start, and neither stored nor sent, and that another region can be chosen in Settings, which is stored only on the player's computer.
- [ ] **Step 3: `text.ts`:** `resetHint` says that the weekly plan is kept too.
- [ ] **Step 4: Try the app on a copy.** Never open the user's own database: copy the folder `io.github.avec112.chess-trainer` from `~/.local/share` to a temporary folder and start with `XDG_DATA_HOME` set to that, in a display of its own. Check with checksums that the original is unchanged. Do not fetch from the sites. Look at it at 1000 x 600 and 1920 wide, in a dark, a light and a Contrast theme. Check: an empty database; make a plan, restart, change it and remove it; complete an Exercise and see the count go up once, and not again after a second; Reset progress; all of it with the keyboard only, also the list of times. Start it with `LC_TIME` as `nb_NO.UTF-8`, `en_US.UTF-8` and `C.UTF-8`, and see that a plan made in one is the same days in the other. Choose Norway in Settings with `en_US.UTF-8`, look at the list of countries in the real window, restart, and see that it is kept and that the calendar and the plan follow it.
- [ ] **Step 5:** All checks pass. Commit: `Tell what the weekly plan is and what it stores`.
- [ ] **Step 6:** A fresh reviewer reads the whole branch against the spec and this plan. Fix what is real, then merge to `main` and push. No release. This was the last part of the dashboard.

## Known limits

- The UI has no automatic tests, as before. Only `locale.ts` and `days.ts` have. Step 2 of Task 2, Step 4 of Task 3, Step 3 of Task 5 and Step 4 of Task 6 take their place.
- The region on Windows and macOS was first only checked to compile. On 2026-12-31 it was seen in the real app on both (Windows Server 2025 and macOS 15): the right region, formats and first weekday, and a chosen region kept after a restart.
- A new region in the system counts from the next time the app starts.
- In a country with several languages, the numbers follow the most used one.
- A page left open over midnight shows the old week until it is loaded again, as the calendars do.
- A Line learned again and again before the log began counts only on the day the app remembers, as in the calendar.
