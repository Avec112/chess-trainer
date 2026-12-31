# The rating chart, by period

Replaces the row "Rating" under "The charts" in `2026-12-30-dashboard-design.md`.

## Why

The chart keeps one point for each day. The owner played five rapid games in a day and saw one point, after a straight line across a break from August 2025 to December 2026. The chart should show every game up close and the long run from afar, like the chart of a share. The owner gave such a chart as the model.

**Must not happen:** a line that looks like steady progress through a break; the word in the heading of "In your games" coming from the rating; a new request to a site; a chart library.

## What the player sees

    ┌ Thursday 31 December, 12:30 ┐
    │ ● 704                       │        ┊            700
    └─────────────────────────────┘ - - - -●- - - - - -
                                      /\  /┊\           650
    ──────────────────────\__________/  \/ ┊            600
    2 Dec        9 Dec        16 Dec       ┊   30 Dec
    [▁▂▃▂▁_______________________________|▃▅|]
    Today  1w   1m   3m   6m   This year  1y   3y   5y   Max
     +30   +68  ...

- **Periods:** Today, 1w, 1m, 3m, 6m, This year, 1y, 3y, 5y and Max. They end now. 1m is chosen when the page opens. One that begins before the first kept game is left out, since Max shows the same. Today and This year are always there.
- **The change under each:** the rating now, less the rating when the period began: that of the last game before it, or of the first game in it if there is none before. In points with a sign, such as `+30`, not in percent.
- **The line:** every game is a point. Where there are more games than room, the last game in every two pixels is drawn, as the closing price of a share. The rating from before the period comes in from the left edge, so a period without games is a flat line and not an empty chart.
- **Breaks:** after more than 7 days without a game the line stays flat until the next game, since the rating did.
- **Pointing:** a dashed vertical line goes to the nearest game and a dashed horizontal one to its rating, with a dot where they meet. A box in the chart has the day, the time, the rating and the change of that game, such as `704 +31`. The change is green when the rating rose and red when it fell (asked for by the owner), and the sign says the same. The arrow keys, Home and End do the same.
- **A period of one's own:** a strip below shows all kept games, with a handle at each end of the period. Drag them, or move them with the arrow keys. No button is then chosen, and the change is shown for that period too.
- **The scales:** ratings to the right. Below, times, days, months or years, by the length of the period, written as the region does.
- "You began" keeps its mark when it is in the period. "The numbers as a table" has every game in the period, the latest first, with its change.

## Approaches

1. **Extend `RatingChart.svelte`, our own SVG (chosen).** Follows the themes, the region and the keyboard as today.
2. A chart library. Zoom comes with it, but the app grows, and themes, region and screen readers must be fitted to it.
3. The same distance between all games. No breaks, but periods by date no longer make sense.

## For the builder

- The Trainer has all that is needed in `kept_game`. `ShownGames::ratings` gets one entry for each rated game, with the local time it ended. `ratings_from` goes away.
- Periods, changes, thinning and breaks are pure functions in a file of their own without imports, tested with `npm test`.
- Calls made here, which the owner can change: 1m first, and not remembered; the changes of a period have no green or red, since a rating also goes up and down by itself; 7 days for a break; periods beyond the history are left out.
- `README.md` says what the periods show, and the row in the dashboard design points here.
