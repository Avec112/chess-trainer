# Menu: choose what to train first

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The rest is a proposal, awaiting approval.

## Why

The app now trains openings and exercises, but the menu shows every opening on every page. Settings looks like something to train, and About and Credits are below the whole list, out of sight.

## Goals

- The player first chooses openings or exercises. The openings are listed only under **Openings** (decided).
- Settings and About are always in sight, and do not look like training.

Not changed: the training rules, what is stored, the size of the board, and the pages for an Opening and for Exercises.

## What the player sees

```
On other pages            Under Openings

Today           2 due     Today           2 due
Openings                  Openings  <
Exercises  <                Search openings
                          +-----------------------+
                          | Your games            |
                          | Starter course        |
                          |   1. Italian Game     |  only this
                          |   2. Scandinavian ... |  part scrolls
                          | > White               |
                          | > Black vs 1. e4      |
                          +-----------------------+
                          Exercises

New in 0.4.0              New in 0.4.0
Settings   About          Settings   About
```

1. **Openings** opens the Opening the player looked at last since the app started. If there is none, it opens the one **Today** suggests learning from, or else the first in the Course.
2. The list is shown while the player is at an Opening or at **Your games**, also during a session started there. A session started from **Today** keeps the menu folded.
3. The list itself is as today: search, the Course, the groups that fold, and what is Due in each Opening.
4. **Your openings** becomes **Your games**, and is first in the list. Under **Openings**, the old name could be read as the openings the player has learned. "From your games", as first suggested, is already a heading on the page of an Opening.
5. **Settings** and **About** are small, muted links at the bottom, outside the part that scrolls. "New in ..." is above them until it is read.
6. **Credits** moves to the end of the page **About**, and is no longer in the menu.
7. **Today** is still the first page.

## Approaches

- **The list unfolds under Openings (chosen by the owner).** Changing Opening takes one click, and what is Due stays in sight. The menu looks different from page to page.
- **Openings as a page of its own, with cards.** Tidiest, and room for more about each Opening. But the player goes back to it for each change, and the Course has them learn several side by side.
- **A narrow menu with icons, and a column for the list.** Takes width from the board in small windows, and icons are harder to understand than words.

## Left out

- Exercises in **Today**. With two equal parts it should show those that have returned. An issue of its own.
- Remembering the last Opening after a restart.

## For the builder

- The change is in `App.svelte`, `Register.svelte`, `About.svelte`, `Credits.svelte`, `YourOpenings.svelte` and `text.ts`. The Trainer needs no new rules.
- `GLOSSARY.md` and `README.md` follow the new name. In the code, rename Your Openings with it, except in what is stored and in released migrations.
- It must work with the keyboard and a screen reader: `aria-current` on the page shown, and `aria-expanded` on **Openings**.
- Check at 1280 x 760 and 1000 x 600: Settings and About are in sight on every page, and at least five Openings fit in the list at the smallest size, also while "New in ..." is shown.
