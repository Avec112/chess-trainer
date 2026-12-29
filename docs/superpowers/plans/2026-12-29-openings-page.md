# Openings Page Implementation Plan

**Goal:** An Openings page that explains itself and fits the player's Level.
**Spec:** `docs/superpowers/specs/2026-12-29-openings-page-design.md`. Its constraints apply to every task.
**Architecture:** `Trainer::openings()` returns the summaries in page order with what the page needs. The page only divides them into sections.
**Execution:** in one session, by the one who wrote the plan.

## Review focus

- More learned than suggested, with Lines outside the suggested ones: the count must not pass its goal.
- Level changed after learning: started Openings stay out of the fold.
- The Caro-Kann chosen: the Scandinavian moves to its group, and nothing is shown twice.
- Amount set to Everything at Beginner: all Lines count, and the fold does not change.
- An Opening that shares a step and has no suggested Lines: no division by zero.

## Task 1: Rules in `trainer`

Files: `content.rs`, `guidance.rs`, `frequencies.rs`, `plan.rs`, `guide.rs`, `lib.rs`, the eight answers in `content/`. Tests: `crates/trainer/tests/openings_page.rs` (new), `course.rs`.

- [x] Tests: the Openings shown per Level, started ones, counts, order, search, and what comes after the Course.
- [x] `answers: Option<String>` in an Opening's file.
- [x] `guidance::suits(&Opening) -> Level`.
- [x] `Frequencies::games_reaching(Level, &Opening) -> u32`.
- [x] `Plan::page_order() -> Vec<&Opening>`, `Plan::is_folded(&Opening) -> bool`, `Plan::suggested(&Opening) -> (usize, usize)` (suggested, learned of those). `line_to_learn` uses the page order after the Course, those that suit the Level first.
- [x] `OpeningSummary` gets `suggested_lines`, `learned_suggested`, `is_folded`, `answers`. `Guide` gets `suggested_lines`.

## Task 2: The page

Files: `Openings.svelte`, `AgainstE4.svelte` (new, the dialog), `Settings.svelte`, `Browse.svelte`, `App.svelte`, `app.css`, `text.ts`, `trainer.ts`.

- [x] Level selector, course steps, groups with a sentence, the fold, cards with the new count.
- [x] The choice against 1. e4 moves from Settings to the dialog.
- [x] The Opening's own page tells how many Lines there are.

## Task 3: Documents and checks

- [x] `GLOSSARY.md`, `course.toml`, the specs.
- [x] `cargo fmt`, `clippy`, `cargo test`, `npm run check`, `npm run build`.
- [x] Look at the page at each Level, on a copy of the progress database.
