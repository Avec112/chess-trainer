# Stockfish as a program the player downloads

Finding the Turning Points in the player's games takes a chess engine. We use Stockfish, which is GPL-3.0, while the app has a noncommercial licence. So the app neither contains Stockfish nor passes on a copy: when the player asks for it, their computer fetches the official program from the Stockfish project, the app checks it against a checksum it knows in advance, and runs it as a program of its own that it talks to with text (UCI).

## Considered

- **Stockfish inside the app or its installer.** No download step, but we would pass on GPL software with its duties, and every player would get about 80 MB they may never use.
- **Stockfish in the web view.** The same duties, and slower.
- **An engine under another licence.** None we know of is as strong, as well kept, and built for every platform we support.

## Consequences

Training that needs the Engine says so and offers the download. Everything else works without it. The app is tied to one version of Stockfish, whose checksums are in the code, and a new version of Stockfish needs a new version of the app. This is our reading of the licence, not legal advice: it must be looked at again before the app is sold.
