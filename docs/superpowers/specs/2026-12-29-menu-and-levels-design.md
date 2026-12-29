# Submenus, one way to choose Level, and previews in Your games

**Status: approved by the owner on 2026-12-29.** Terms follow `GLOSSARY.md`.

## Why

Pages under Openings and Exercises are only reached through buttons, the Level is chosen in two different ways, and Your Games lists Openings without showing them.

## What the player sees

1. **Your games:** pointing at an Opening in the table, or reaching it with the Tab key, shows the same preview as a card on the Openings page. Openings that are not in the app have none.
2. **Level:** the three buttons from the Opening Tree, with steps, name and color, are used on the Openings page and in Settings too. On the Openings page they are to the right of the heading, since they do not fit beside the search in the smallest window.
3. **The buttons do the same everywhere:** they change the player's Level. In the Opening Tree the choice was only for that page.
4. **The menu** unfolds the part the player is in: Your games and Opening tree under Openings; Turning points, Mate and Tactics under Exercises. Openings and Exercises still open their own pages, and the buttons there stay.
5. **Mate** and **Tactics** are the Exercises page with only that group.

## Approaches

- **Unfold only the current part (chosen).** The menu starts with one level and stays short.
- **Always unfolded.** Everything in sight, but a long menu.
- **A drop-down for Level everywhere.** Takes the least room, but loses the color and the steps.

## Left out

Mixed exercises in the menu: it would start a session, while everything else there opens a page.

## Tasks

- [x] `preview.svelte.ts`: when to show the preview, moved from `Openings.svelte` and used in `YourGames.svelte`.
- [x] `LevelPicker.svelte`, used in `Openings`, `OpeningTree` and `Settings`.
- [x] `Menu.svelte`, `App.svelte`, `Exercises.svelte`, `MotifPage.svelte`: the submenus and the two groups. The way back must lead right, and the focus must not get lost, when a page was opened from the menu.
- [x] `npm run check`, `npm run build`, and a look at the pages at 1280 x 760 and 1000 x 600.
