# Chess Trainer

A free desktop app for Linux, macOS and Windows that helps beginners learn common chess openings by repetition. It works offline.

The app is under development and has no release yet. See the [plan for the first release](https://github.com/Avec112/chess-trainer/issues/1).

## Development

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22 or later, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.

```sh
npm install
npm run tauri dev     # run the app
cargo test            # test the training rules and opening content
npm run check         # type-check the UI
```

- `crates/trainer`: all training rules, tested through the public interface of `Trainer`
- `content`: the openings, as readable text files built into the app
- `src`: the Svelte UI
- `src-tauri`: the desktop shell connecting the two

Terms are defined in [GLOSSARY.md](GLOSSARY.md), and decisions in [docs/adr](docs/adr).

## Licence

The code is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE.md). You may use, change and share it, but not commercially.

The chess pieces are the Staunty set by sadsnake1, licensed separately under [CC BY-NC-SA 4.0](public/pieces/LICENSE.md).

The sounds of moves and captures come from recordings by simone_ds and el_boss on Freesound (CC0). See [their sources and licences](public/sounds/LICENSE.md).

Opening names and ECO codes come from [lichess-org/chess-openings](https://github.com/lichess-org/chess-openings) (CC0).
