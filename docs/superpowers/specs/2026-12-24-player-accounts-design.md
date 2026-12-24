# Find the Level from the player's Accounts

Terms follow `GLOSSARY.md`. "Decided" marks what the owner decided. The owner approved the rest as a plan on 2026-12-24.

## Why

The app should fit the player without asking them to compare ratings by hand. Later, the games played from the same Accounts can show which Openings the player uses and meets, and what to focus on. That is a separate step.

## Design

- Under "Which level am I?" in Settings, above the table of ratings, the player adds Accounts on Lichess and Chess.com, and can remove them.
- A player can have several Accounts, also on the same site (decided). Names that differ only in upper and lower case are the same Account.
- "Find my level" looks up every Account, one at a time, and shows the rating and Level of each.
- Of blitz and rapid, the one with the most games counts. Chess.com ratings use the limits in the table that the app already shows.
- The suggestion is the highest Level among the certain ratings, since an old or little used Account is often rated too low.
- A rating is uncertain when its deviation is above 110, or when the site does not give one. If all are, the suggestion is shown as uncertain.
- The Level only changes when the player chooses "Use this level".
- If one Account fails, the others are still shown. There are separate messages for an unknown name, no rating, too many requests and no connection. After "too many requests", the site is not asked again in the same search, and Lichess not for at least a minute, also in a new search.
- Accounts are stored on the computer and kept by "Reset progress". Ratings are not stored.
- The app contacts the sites only when the player chooses "Find my level". It sends the username, and the app's name, version and web address.

## Approaches

- **A username and the public APIs (chosen).** Works the same way for both sites and needs no login.
- **Login with Lichess.** Adds little, since ratings are public, and we found no such login in Chess.com's documentation.

## The sites

Read and tried on 2026-12-24.

- `https://lichess.org/api/user/{username}?profile=false`: rating, deviation and games for each speed, without a login. One request at a time, and a User-Agent is required. Six in a row were answered, but asking for several players in one request was refused the second time, so the app asks for one at a time. A refusal can last several minutes.
- `https://api.chess.com/pub/player/{username}/stats`: the same, with games as wins, losses and draws. The deviation is sometimes missing. Ratings may be 12 hours old.
- [Chess.com's help article](https://support.chess.com/en/articles/9650547-published-data-api) allows use of the API, but the app must say that it is not affiliated with Chess.com. We use no logos.
- **Before a release:** the [terms of Lichess](https://lichess.org/terms-of-service) could not be read by a tool, so the owner must read them.
- **Before games are fetched:** ask Chess.com. Its user agreement is unclear about storing them.
