# Opening Guidance, Slav Defense and Scotch Game: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Each Opening says what it is about, how hard it is to learn and who recommends it, with links to the sources. Two new Openings follow: the Slav Defense and the Scotch Game.

**Architecture:** The guidance lives in each Opening's file and is checked by `content.rs` when loaded. The Trainer hands it to the UI as part of `Opening`, and the learning curve as part of `OpeningSummary`. One Tauri command opens any page that belongs to an Opening, and no others.

**Tech Stack:** Rust 2024, toml, Tauri 2, Svelte 5, TypeScript. Stockfish 19 and the Lichess dump for the new Lines.

**Spec:** `docs/superpowers/specs/2026-12-24-opening-guidance-design.md`, and "Quality of content" in `2026-12-23-common-moves-design.md`.

## Global Constraints

- Branches: `opening-guidance` from `other-replies` (Tasks 1-3), then `slav-and-scotch` from `opening-guidance` (Tasks 4-5).
- Terms follow `GLOSSARY.md`. Code, comments, commits and docs are in English.
- The assessment is shown as its author's, never as a fact. Descriptions are our own words, never the sources' text.
- Where a source is missing, nothing is shown. No stars and no grades of our own.
- Links open only on a fixed list of sites.
- The starter course stays as it is. The app works offline. Line ids never change after a release.
- A player move after the Opening begins is at most 0.5 pawns worse than the best move. An opponent's clear error is named in its explanation. Lines are 6 to 14 half-moves and end on a player move, and every move is explained.
- Test first. Commit per task, without `Co-Authored-By`. No push, release or opening of the app without the owner's word.

## Decisions the spec leaves open

- **The author is a field.** The Slav page at Take Take Take is written by Eirik Aarnes, not GM David Howell (read 2026-12-24). The other seven pages are Howell's. The app names whoever wrote the page.
- **"One word" in the register.** Howell says "easy to medium" about the Italian Game. Choosing one of the two would be our own grade, so the register shows `Easy–medium` and `Moderate–high`.
- **The name of a source follows from its address,** so a link cannot carry another site's name.
- **1...d5 is recommended as the Queen's Gambit Declined** by all three of its sources, so the app says so.
- Howell's answer to "good for beginners?" is not shown: the spec does not list it, and "yes and no" needs his text to make sense.
- The Slav is only for 2. c4. Its description says so, since the Queen's Pawn Game answers other second moves.

## Review Focus

1. The window at its smallest (1000 x 600): the buttons and the move tree can still be reached below the new text. (Task 3)
2. The register is 210 px wide: name, ECO code, learned count, learning curve and Due count do not collide. (Task 3)
3. The browser cannot be opened: the player sees the address of the link they chose, not another one. (Task 3)
4. An Opening without an assessment or recommendations shows no empty labels. (Task 3)
5. White reaches the same Slav position in another move order: the correct move is the same. (Task 4, checked by the content rules)

## Files

| File | Responsibility |
|---|---|
| `crates/trainer/src/guidance.rs` (new) | `Assessment`, `LearningCurve`, `Recommendation`, trusted sites and their checks |
| `crates/trainer/src/{content,lib}.rs` | reading the new fields, `Opening::pages`, the curve in the summary |
| `crates/trainer/tests/{reject_content,shipped_content,browse_register}.rs`, `tests/common/mod.rs` | tests |
| `content/*.toml` | descriptions, assessments, recommendations; `slav-defense.toml` and `scotch-game.toml` are new |
| `src-tauri/src/main.rs` | `open_page` replaces `open_article` |
| `src/lib/{Browse,Register}.svelte`, `src/lib/{trainer,text}.ts` | showing it |

---

## Part 1: Guidance (branch `opening-guidance`)

### Task 1: The content format

**Interfaces — Produces** (in `guidance.rs`, exported from `lib.rs`, serialized as camelCase; `LearningCurve` as kebab-case):
```rust
pub enum LearningCurve { Easy, EasyToMedium, Moderate, ModerateToHigh, High }
pub struct Assessment { pub author: String, pub learning_curve: LearningCurve, pub ratings: [u32; 2], pub page: String }
pub struct Recommendation { pub source: String, pub page: String }
// Opening gets:
pub description: String,
pub assessment: Option<Assessment>,
pub recommendations: Vec<Recommendation>,
pub recommended_as: Option<String>,
```
In a file:
```toml
description = "..."                     # required
recommended_by = ["https://..."]        # optional, addresses only
recommended_as = "Queen's Gambit Declined"  # optional
[assessment]                            # optional, all four keys required
author = "GM David Howell"
learning_curve = "easy-to-medium"
ratings = [400, 2000]
page = "https://taketaketake.com/openings/italian-game"
```
Trusted sites, matched as a prefix with something after it: `https://taketaketake.com/openings/` for assessments; for recommendations `https://www.chess.com/article/view/` (Chess.com), `https://www.chessreps.com/openings/` (Chessreps), `https://theoriachess.app/articles/` (Theoria), `https://www.365chess.com/view/` (365Chess).

- [ ] **Step 1: Failing tests** in `tests/reject_content.rs`. `common::opening` gets `description = "About."`. Each asserts the whole message, for an Opening with id `e4`:
  - `an_opening_without_a_description_is_rejected`: blank gives `opening e4: has no description`.
  - `an_assessment_from_an_unknown_site_is_rejected` (http, lookalike domain, bare prefix): `opening e4: its assessment is not from Take Take Take`.
  - `an_assessment_without_an_author_is_rejected`: `opening e4: its assessment has no author`.
  - `ratings_that_do_not_go_up_are_rejected` (`[2000, 400]`, `[400, 400]`): `opening e4: its ratings do not go from low to high`.
  - `an_unknown_learning_curve_is_rejected`: starts with `malformed content file`.
  - `a_recommendation_from_an_unknown_site_is_rejected`: `opening e4: recommended by an unknown site: <address>`.
  - `a_source_that_recommends_an_opening_twice_is_rejected`: `opening e4: Chess.com recommends it more than once`.
  - `a_recommended_name_without_a_source_is_rejected`: `opening e4: recommended under another name, but by nobody`.
- [ ] **Step 2: Failing tests** in `tests/browse_register.rs`:
  - `an_opening_has_its_guidance`: a file with all fields gives them back, with source names `Chess.com` and `365Chess` in the order of the file.
  - `an_opening_may_lack_an_assessment_and_recommendations`: `None`, empty and `None`.
- [ ] **Step 3:** `cargo test -p trainer` fails to compile or fails. Implement, and give every shipped file its description (see Task 2). All tests pass.
- [ ] **Step 4: Commit** `Read what an opening is about and who assesses it`.

### Task 2: The guidance of the nine Openings

- [ ] **Step 1: Failing tests** in `tests/shipped_content.rs`:
  - `every_opening_has_the_assessment_of_its_source`: id, author, curve, ratings and page, exactly as the spec's table, `None` for `queens-pawn-game`, `kings-pawn-game` and `e4-other-replies`. The count of rows equals the count of Openings.
  - `every_opening_names_who_recommends_it`: id, `(source, page)` pairs and `recommended_as`, as the spec's table. The Italian Game and the Ruy Lopez link to Chess.com's general article, the Black Openings to the one for Black.
- [ ] **Step 2:** They fail. Fill in `content/*.toml`, and explain the fields in the header of `italian-game.toml`. They pass.
- [ ] **Step 3: Commit** `Say how hard each opening is to learn, and who recommends it`.

### Task 3: Showing it

**Interfaces — Produces:**
```rust
OpeningSummary.learning_curve: Option<LearningCurve>
impl Opening { /** Every page the app may open for this Opening. */ pub fn pages(&self) -> impl Iterator<Item = &str> }
#[tauri::command] fn open_page(app, trainer, opening_id: &str, address: &str) -> Result<(), Failure>   // replaces open_article
```
```ts
export const openPage = (openingId: string, address: string) => invoke<void>("open_page", { openingId, address });
```

- [ ] **Step 1: Failing tests** in `tests/browse_register.rs`:
  - `the_register_tells_the_learning_curve`: Italian Game `Some(EasyToMedium)`, King's Pawn Game `None`.
  - `an_opening_lists_every_page_it_links_to`: article, assessment and recommendations, in that order.
- [ ] **Step 2:** They fail. Implement in Rust. They pass.
- [ ] **Step 3: UI.**
  - `Browse`, below the name: the description; then "Learning curve: easy to medium. Suited for ratings 400 to 2000." with the link "GM David Howell at Take Take Take"; then "Recommended for beginners by" and one link per source, with "as the Queen's Gambit Declined" where that applies; then the Wikipedia link. Labels only when there is something to show.
  - A failed link shows its own address.
  - The pane to the right scrolls when it is too low, and the move tree keeps a height of at least 8em.
  - `Register`: the learning curve as one word on its own line, with "Learning curve" as its tooltip and for screen readers.
- [ ] **Step 4: Verify** without opening the app: `npm run check`, `npm run build`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`. Render the built UI in a headless browser with the Tauri calls answered from the real Trainer's JSON, at 1280 x 760 and 1000 x 600, and look at Review Focus 1, 2 and 4.
- [ ] **Step 5:** Add **Learning Curve** to `GLOSSARY.md`. Commit `Show how hard an opening is to learn, with links to the sources`.

---

## Part 2: Slav Defense and Scotch Game (branch `slav-and-scotch`)

The Lines were chosen on 91,000 Lichess games in the two Openings from the November 2026 dump, at the Trainer's three Levels, and Stockfish 19 at depth 20.

### Task 4: The two Openings

| | Slav Defense | Scotch Game |
|---|---|---|
| id, ECO | `slav-defense`, D10 | `scotch-game`, C44 |
| Article | `Slav_Defense` | `Scotch_Game` |
| Group, shows | `black-vs-d4`, 4 (c6) | `white`, 5 (d4) |
| Assessment | Eirik Aarnes, moderate to high, 1000-2800, `slav-defence` | GM David Howell, moderate, 500-2200, `scotch-game` |
| Recommended by | Chess.com (for Black), 365Chess | Chessreps |

Slav Defense, all starting `d4 d5 c4 c6`:

- `slav-main-line`, Main Line: `Nc3 Nf6 Nf3 dxc4 a4 Bf5 e3 e6`
- `slav-geller-gambit`, Geller Gambit: `Nf3 Nf6 Nc3 dxc4 e4 b5 e5 Nd5`
- `slav-bg5`, Slav Defense, with Bg5: `Nc3 Nf6 Bg5 dxc4 e4 b5 e5 Nd5`
- `slav-exchange`, Exchange Variation: `cxd5 cxd5 Nc3 Nf6 Nf3 Nc6 Bf4 Bf5`
- `slav-e3`, Slav Defense, with e3: `e3 Nf6 Nf3 Bf5 Nc3 e6`
- `slav-c5`, Slav Defense, with c5: `c5 e5 e3 Nd7`

Scotch Game, all starting `e4 e5 Nf3 Nc6 d4`:

- `scotch-trade-d6`, Knight Trade, with d6: `exd4 Nxd4 Nxd4 Qxd4 d6 Nc3 Nf6 Bf4`
- `scotch-trade-nf6`, Knight Trade, with Nf6: `exd4 Nxd4 Nxd4 Qxd4 Nf6 e5 Nh5 g4`
- `scotch-classical`, Classical Variation: `exd4 Nxd4 Bc5 Be3 Qf6 c3 Nge7 Bc4`
- `scotch-classical-nf6`, Classical Variation, with Nf6: `exd4 Nxd4 Bc5 Be3 Nf6 Nxc6 bxc6 Bxc5`
- `scotch-four-knights`, Scotch Four Knights: `exd4 Nxd4 Nf6 Nc3 Bb4 Nxc6 bxc6 Bd3`
- `scotch-d6`, Scotch Game, with d6: `d6 dxe5 dxe5 Qxd8+ Nxd8 Nxe5`
- `scotch-nf6`, Scotch Game, with Nf6: `Nf6 dxe5 Nxe4 Bc4`

- [ ] **Step 1: Failing tests** in `tests/shipped_content.rs`: `the_slav_defense_has_its_lines` and `the_scotch_game_has_its_lines` with the moves above, and the new rows in the tests of articles, typical positions, assessments and recommendations. `lines_that_rely_on_an_opponents_error_say_so` gets "mistake" for `slav-c5` c5, `scotch-trade-nf6` Nf6 and Nh5, `scotch-classical-nf6` Nf6 and `scotch-d6` Nxd8.
- [ ] **Step 2:** They fail. Write both files and add them to `SHIPPED_CONTENT` and `common::SHIPPED_OPENINGS`: Scotch Game after Ruy Lopez, Slav Defense last. They pass, and so do all others.
- [ ] **Step 3: Check with Stockfish.** For every position in the 13 Lines at depth 20: list each player move after the Opening begins that is more than 0.5 pawns worse than the best, and each opponent move that loses 1 pawn or more. The first list is empty, and every move in the second is named as an error in its text. Also check each threat or tactic an explanation claims.
- [ ] **Step 4: Commit** `Teach the Slav Defense and the Scotch Game`.

### Task 5: Count again, and verify

- [ ] **Step 1:** Count as the README says, from `~/.cache/chess-trainer/lichess-2026-11.pgn.zst`, writing to a temporary file before moving it. `games` and the numbers of the old positions are unchanged. Every Opening has numbers (`every_opening_has_numbers`).
- [ ] **Step 2:** Add the two rows to the spec's table of sources, with the author of the Slav page. Commit `Count how often the new replies are played`.
- [ ] **Step 3:** All CI commands pass. One independent review of both branches; fix what holds up.
- [ ] With the owner's word only: read the texts, try the app on Linux, push.
