# Implementation handoff for the review since v0.7.0

Reviewed `v0.7.0..1b37302` across 25 commits. Findings come from code inspection. Reproduce the UI cases in the desktop app before changing behavior. The [play-on design](superpowers/specs/2027-01-01-play-on-against-the-engine-design.md) is the reference for the first three items.

Start with the opening entry behavior and the two measurement fixes. Resolve the two product decisions before changing their behavior. The UI proposals are optional.

## Status on 2027-01-02

The findings were checked against `1b37302`. The descriptions below are of the code at that revision, so line numbers may have moved.

| Finding | Status |
| --- | --- |
| 1. Chosen opening position | Fixed |
| 2. Stockfish is busy | Decided: Maia-3 goes on playing |
| 3. Hints in the player's own exercises | Decided: kept, as a documented exception |
| 4. Move probabilities | Fixed |
| 5. Inconsistent analysis rows | Fixed |
| Optional improvements | Turn and source of the opponent's moves are done. **Try another move** and the promotion code are postponed |

## 1. Preserve the chosen opening position

**Fixed.** Reproduced in a test with both strengths. `fromOpening` now says that the opponent waits at first, and `goOn` decides when it goes on waiting. That also covers Stockfish being found after the board is shown, which would have made the opponent move. One side effect elsewhere: an opponent that waits after **Back** to the start also goes on waiting when Stockfish is downloaded there.

Tests are in [exploring.test.mjs](../src/lib/exploring.test.mjs). In the desktop app on Linux, with Stockfish and Maia-3, it was checked as White after 1.e4 from the Opening page (both strengths, **Back**, switching strength and **Start again**) and from the Opening Tree (**My level**), and as Black from the start position (**My level**). The player's moves were made with **The engine's move**, not on the board. Only the tests cover moves on the board, and going on after a completed Line or Exercise.

With Stockfish installed, select **Show and play** and **My level**. As White, select a position after 1.e4 and click **Play on from here**. Repeat from the Opening page and the Opening Tree. Black can reply immediately, moving the board past the position the player chose.

[PlayOn](../src/lib/PlayOn.svelte#L41) calls `goOn(false)` on first display. [Exploring](../src/lib/exploring.svelte.ts#L205) then allows automatic play. Both opening entry points use [fromOpening](../src/lib/exploring.svelte.ts#L75). Carry the initial wait preference from that entry point into the first call. The design says “Where the player has gone all the way back, or a button has led to the position, the opponent shows its moves but waits.”

Acceptance checks

- The exact selected position stays on the board after analysis finishes. On the opponent's turn, suggestions appear and **The engine's move** plays one reply.
- Repeat as Black with White to move, and with **Best moves**. On the player's turn, a legal move still triggers the automatic reply.
- Check **Back** to the start, switching strength while waiting, and **Start again**. Keep the existing behavior when continuing after a completed Line or Exercise.

## 2. Decide what happens when Stockfish is busy

**Decided and done.** Maia-3 goes on playing at **My level**, since it runs inside the app and does not need Stockfish. The app already did so. Now it also says that the moves are not judged but the opponent still plays, and the design says the same. With **Best moves**, or without Maia-3, the player moves for both sides. Tests cover Stockfish being busy with and without Maia-3 and with **Best moves**, and a late reply after **Back** or after leaving. The requests are asked one at a time, the opponent's first, so for one position they cannot answer in the other order. It was not tried in the desktop app.

Install both engines, start a game review and play on with **My level** and **Show and play**. [opponent_moves](../src-tauri/src/play_on.rs#L74) can return a Maia-3 choice before checking Stockfish availability. [Exploring](../src/lib/exploring.svelte.ts#L281) can play it while the separate evaluation reports **Busy**.

The design says “While it is busy, say so, and let the player move for both Sides.” Confirm whether this applies to Maia-3 as well.

- If it does, coordinate the two requests so a busy result prevents automatic play even when Maia finishes first. Show the busy message and allow both sides to move.
- If Maia may continue, update the design and explain in the UI that Maia can play while Stockfish evaluation is unavailable.

Test both response orders, with and without Maia, and with **Best moves**. Going back or leaving during either request must prevent a late reply from changing the board.

## 3. Clarify hints in exercises from the player's own games

**Decided, no change in the code.** The piece is still marked after two wrong moves, since that does not show where it goes, and the design now says so as an exception. The arrow stays behind the box. This is a judgement: the repository has no research on hints to support either choice.

Leave the answer checkbox unchecked and make two wrong moves at the same step. [ExerciseView](../crates/trainer/src/exercise.rs#L512) supplies a highlight and [Exercise](../src/lib/Exercise.svelte#L296) marks the correct piece. This predates the new requirement “Nothing else is pointed out or played then.”

Confirm whether the existing progressive hints are intended. If the checkbox should be the only source of help, suppress the automatic highlight, arrow and associated hint text for these exercises until the player opts in. Otherwise document the exception. Check that the box starts unchecked, revealing the answer counts as a wrong move, and ordinary exercises retain their hints.

## 4. Validate external move probabilities

**Fixed.** The chance of each move must be from 0 to 1, and a row must add up to 1 within 0.0002. The script that wrote the Maia-3 files used six decimals. Each is off by at most 0.0000005, so the 218 legal moves a position can have are off by at most 0.00011. The files themselves are no longer on the computer, so the tolerance was not tried on them. The error names the file, the row and the reason. The README tells how many decimals to write.

[read_moves](../crates/measure-opponent/src/report.rs#L84) parses weights that [measure](../crates/measure-opponent/src/report.rs#L107) uses directly. A row containing only `e2e4:2` contributes 200% to **Same move** if the player chose e2e4.

Reject non-finite values, weights outside zero to one and totals outside a documented rounding tolerance. Check the precision of the existing exports when choosing the tolerance. Report the row and reason. Test negative values, NaN, infinity, totals below and above one, a valid single move and a rounded distribution from an existing exporter.

## 5. Reject inconsistent analysis rows

**Fixed.** `read_judged` names the row, and the move that is missing from the full analysis. It also rejects moves that are not legal, empty lists, positions that are not legal and games that are over. It does not require that every legal move is judged. All 9000 rows in the existing `measured-2.tsv` load, and `report check` gives the same numbers as before.

[Judged input](../crates/measure-opponent/src/lib.rs#L89) checks that the player's move occurs in the full analysis. A legal move present only in the shallow analysis can reach [opponent](../crates/measure-opponent/src/report.rs#L69) and panic when selected.

Use a fixture after the initial position with e2e4 as the played and fully judged move and d2d4 as the sole shallow candidate. Reject the row at import with the missing UCI move and row number. Verify that a shallow subset of the full list still loads. Also check empty candidate lists and invalid or terminal positions before the simulation reaches its assumptions.

## Optional improvements

- [Opponent selection](../crates/trainer/src/opponent.rs#L157) repeats the same promotion grouping in both selection paths. Consider extracting the shared square-pair check. Preserve the chosen promotion and the order of candidates.
- Show the actual opponent source next to **My level**, for example **Maia-3 · 1300** for Improving, and label the evaluation bar **Stockfish**. Use the [configured rating](../crates/trainer/src/opponent.rs#L186) and the source that supplied the move. Check fallback when Maia is installed but unavailable.
- In [PlayOn](../src/lib/PlayOn.svelte#L70), show whose turn it is and use **Play opponent's move** when the opponent is waiting. Keep the accessible name and waiting message consistent with the button.
- At a Turning Point, offer **Try another move**. Return to the original position and retain the first move and its evaluation beside the new attempt. Compare evaluations from the same side's perspective. Clear the comparison when changing positions and keep practice results intact.

## Verification

On 2027-01-02, with the fixes: all three commands below passed, with 20 Rust tests ignored as before, and so did clippy.

Run `npm run check`, `npm test` and `cargo test --workspace --offline`. These passed at the reviewed revision, with some Rust tests ignored. Add focused regression cases for the changed behavior and exercise the desktop flows above. Keep documentation, code and commit messages in English as specified in [CLAUDE.md](../CLAUDE.md).
