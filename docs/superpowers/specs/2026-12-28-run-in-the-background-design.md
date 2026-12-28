# Going through games in the background, and how hard the computer works

**Status: approved by the owner on 2026-12-28, with the calls below, and built on the branch `game-review`.**

Follows `2026-12-28-turning-points-design.md` and `2026-12-28-game-selection-design.md`. Terms follow `GLOSSARY.md`.

## Why

The owner tried a run of 20 games. The progress bar moved very slowly, the button said "Going through…", and nothing said why it takes time. The computer worked hard and was loud. The owner asked whether the player has to sit and wait, or whether it could go on beside other things and say when it is done.

What we found:

- A run already goes on a thread of its own, and goes on when the player leaves the page. The app does not say so, and nothing tells when it is done.
- The progress moves once a game.
- The Engine uses half the processor's threads, at most 4, each at full speed, whether the player waits or not (`src-tauri/src/engine.rs`).

## What the player sees

1. **How many cores (decided).** A choice of 1, 2, 4 or 8, up to half the threads of the computer, so a laptop with 4 threads gets 1 and 2. Stored. From the start it is what the app uses today.

   ```
   How hard may Stockfish work? Your computer has 24 cores.
   ( ) 1 core    takes about 8 times as long
   ( ) 2 cores   about 4 times as long
   (•) 4 cores   about twice as long
   ( ) 8 cores   fastest
   Fewer cores make less heat. Whether the fan stays quiet depends on your computer.
   ```

2. **Why it takes time**, beside the button: Stockfish looks at every move of each game, it takes some minutes, and the player can train meanwhile.
3. **Progress that moves:** `Game 7 of 20 · about 5 minutes left`, and a bar that moves within each game. The time left is worked out from the games that are done, and shown when one is. No move number, see call 8.
4. **In the menu**, on every page: `Exercises · going through games, 7 of 20`, and then `Exercises · 12 new turning points` until the player opens Turning points.

## What we measured

On the owner's computer, a Ryzen 9 5900X with 12 cores and 24 threads, Stockfish 19.

One careful judgement (1,500,000 positions, two lines), one position:

| Threads | Time | Depth |
|---|---|---|
| 1 | 1.47 s | 21 |
| 2 | 0.77 s | 19 |
| 4 (today) | 0.37 s | 17 |
| 8 | 0.20 s | 16 |
| 12 | 0.15 s | 16 |

More threads are faster and look a little less deep for the same work. The depth varies from one time to the next.

Temperature after 15 seconds of work, from 59 °C at rest: 78 °C with 1 thread, 81 with 2, 86 with 4, 76 with 8. One busy core alone raised it almost 20 degrees. The number for 8 is probably lower because the fan had started, which we could not read. **So fewer cores is not shown to keep the fan quiet, and the app must not promise it.** That is why the choice names cores and time, and not "quiet" and "fast".

Not measured: where the temperature settles after minutes, pauses between positions, and any other computer.

## Calls made without asking, approved since

1. **The choice is under Settings > Chess engine, and opens in place beside the button.** Beside the button is one line, "Uses 4 of your 24 cores. Change". `Change` opens the same choice right there and closes it again. The owner first chose a link to Settings, tried it, and expected the choice in the same view.
2. **Trying moves at a Turning Point does not follow the choice.** It is one position the player waits for, and keeps the speed of today.
3. **No notice from the operating system.** The menu needs no new plugin and no permission.
4. **The steps are 1, 2, 4 and 8**, and the words give time against the fastest step the computer has.
5. **"Train meanwhile" means Lines and Exercises.** One thing uses the Engine at a time (`EngineUse`), so a move the player tries at a Turning Point during a run is judged only if its position is stored, and otherwise the page says "Stockfish is busy", as today. The text beside the button says so. Not built: a second Engine beside the run.
6. **Progress and time left are for one Account at a time.** A run takes 20 games of each Account, and fetches the games of the next Account when the one before is done, so the total is not known before the end. With several Accounts the line names the Account, as today, and the time left is for its games.
7. **From the start: the largest step that is not above what the app uses today.** A computer with 6 threads uses 3 today and gets 2. A computer with fewer than 4 threads has one step only, so it is shown no choice, only that Stockfish uses 1 core.
8. **No move number in the progress.** A game is judged twice: every position quickly, then the moves that look like Turning Points carefully (`turning_points` in `crates/trainer/src/turning_point.rs`). A move number would run to the end and jump back. The bar moves within the game instead, and never backwards.
9. **What the menu says after a run.** `12 new turning points` counts those the page shows at the player's Level. When there are none, or the Engine or a site failed, it says `Exercises · games gone through`, and the page tells how it went, as today. After the player's own Cancel it says nothing. All of it is gone when the player opens Turning points.
10. **A change of cores during a run counts from the next game.** The likely time to lower it is when the fan gets loud. Cancelling and pressing again would ask the sites once more.

## Left out

- Sound on the board of Turning points. It never had any: only Lines and Exercises play sound. The owner said the sound seemed gone and has not yet said where.
- Pauses between positions to keep the temperature down. Not shown to help.

## Approaches

- **The player chooses the cores, and the app says when it is done in its own menu (chosen).** No new dependency.
- **A notice from the operating system.** Reaches the player outside the app, for a plugin and a permission.
- **Two words, Quiet and Fast.** Simpler to read, but the app cannot stand by "Quiet".

## For the builder

- The run's state is already shared between pages: `run` in `src/lib/engine.svelte.ts`. The menu reads it.
- `Progress` and `Run` are in `src-tauri/src/turning_points.rs`. The run needs to tell how far it is within a game, and how many Turning Points it found that the player's Level shows. Between games it reads the setting and gives the Engine its threads again (`setoption name Threads`).
- The threads are set in `Engine::start` in `src-tauri/src/engine.rs` (`MOST_THREADS`).
- A new setting needs a new migration, last in `MIGRATIONS`.
- Trying moves starts an Engine of its own in `judge_once` (`src-tauri/src/turning_points.rs`). `Engine::start` takes the number of threads, and `judge_once` gives what the app uses today.
- The page needs the number of threads of the computer. `EngineStatus` in `src-tauri/src/stockfish.rs` can carry it.
- The time left can be worked out in the page, from when the progress arrives. What the menu says after a run lives in `run`, and is gone when the app is closed.
