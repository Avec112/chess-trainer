# Menu: choose what to train first

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The rest is a proposal that the owner approved on 2026-12-26, after seeing a draft.

## Why

The app now trains openings and exercises, but the menu shows every opening on every page. Settings looks like something to train, and About and Credits are below the whole list, out of sight.

## Goals

- The player first chooses openings or exercises. The openings are listed only under **Openings** (decided).
- With **Openings** chosen, the player sees many of them at once, never through a small scrolling list (decided).
- Settings and About are always in sight, and do not look like training.

Not changed: the training rules, what is stored, and the size of the board.

## What the player sees

```
Today      3 due   Openings              [Search openings] [Your games]
Openings  <
Exercises          Starter course
                   [1. Italian Game ] [1. Other Replies] [2. Scandinavian]
                   [14 of 30   2 due] [0 of 34         ] [6 of 37        ]

                   White
                   [Italian Game    ] [Ruy Lopez       ] [Scotch Game    ]
New in 0.4.0       [London System   ] [Vienna Game     ] [...            ]
Settings
About              Black vs 1. e4 ...
```

1. **The menu** is the same on every page and never scrolls: Today, Openings and Exercises at the top, and Settings and About as small, muted links at the bottom. "New in ..." is above those until it is read.
2. **The page Openings** shows every Opening as a card, in as many columns as fit: the Course first, then the groups, none folded. An Opening in the Course is also in its group, as today.
3. **A card** has the name, a bar and a count for the Lines learned, and what is Due, or else the Learning Curve. The ECO code is on the page of the Opening. In the Course, Openings that share a place show the same number.
4. **Search** is at the top of the page and replaces the cards with what it finds. It works as today.
5. **An Opening** opens as today, with the board. "All openings" above its name goes back to the same place on the page, with the same search.
6. **Openings** in the menu always goes to that page.
7. **Your openings** becomes **Your games**, a button on the page Openings. Under **Openings**, the old name could be read as those the player has learned. It has the same way back.
8. **Credits** moves to the end of the page **About**, and is no longer in the menu.
9. **Today** is still the first page.

## Approaches

- **Openings as a page of its own, with cards (chosen).** Many openings in sight, and one thing at a time. Changing Opening takes two clicks instead of one. That matters less than it seems, since Today already gathers what is Due in all Openings.
- **The list unfolds in the menu, under Openings.** One click to change Opening. Turned down by the owner: in the smallest window the list gets less than half the height.
- **A narrow menu with icons, and a column for the list.** Takes width from the board in small windows, and icons are harder to understand than words.

## Left out

- Exercises in **Today**. With two equal parts it should show those that have returned. An issue of its own.
- Sorting and filtering the cards.

## For the builder

- `Register.svelte` is replaced by a menu and a page with the cards. The Trainer needs no new rules.
- `GLOSSARY.md` and `README.md` follow the new name. In the code, rename Your Openings with it, except in what is stored and in released migrations.
- It must work with the keyboard and a screen reader. The arrow keys and Escape in the search field must work as today.
- Check at 1280 x 760 and 1000 x 600: the menu fits without scrolling, also with "New in ...", and at least nine cards are in sight on the page Openings.
