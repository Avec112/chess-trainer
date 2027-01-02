# Chess Trainer

A free desktop app for Linux, macOS and Windows that helps beginners learn common chess openings by repetition, and practice finding checkmate, stopping it, and winning pieces with forks, pins, skewers and discovered attacks. It can also find the turning points in your own games, and make exercises of them. It works offline. By itself, it only uses the network to [look for new versions](#updating), and for [new games of the accounts you choose](#your-games). If you ask for it, it also uses it to [find your level](#finding-your-level), [fetch your games](#your-games), [fetch more exercises](#more-exercises), and [fetch a chess engine and go through your games](#turning-points).

## Installation

Download the package for your computer from [GitHub Releases](https://github.com/Avec112/chess-trainer/releases):

| Computer | Package |
|---|---|
| Windows 10 or 11 | `chess-trainer_<version>_windows_x64-setup.exe` |
| Mac with Apple Silicon (M1 or later) | `chess-trainer_<version>_macos_apple-silicon.dmg` |
| Mac with an Intel processor | `chess-trainer_<version>_macos_intel.dmg` |
| Linux | `chess-trainer_<version>_linux_x64.AppImage` |
| Debian, Ubuntu and relatives | `chess-trainer_<version>_linux_x64.deb` |

The other files on the page are used by the app to update itself.

The packages are not signed with a paid certificate, so Windows and macOS warn you the first time you open the app. Only continue if you downloaded it from the page above.

### Windows

1. Open the installer. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**.
2. Follow the steps. The app is installed for your user only, so you do not need administrator rights.
3. Open Chess Trainer from the Start menu.

The app needs the Microsoft Edge WebView2 Runtime. It is part of Windows 11 and already on most Windows 10 computers. If it is missing, the installer downloads it from Microsoft.

### macOS

1. Open the `.dmg` and drag Chess Trainer to Applications.
2. Open Chess Trainer. macOS says it cannot check the app, so close the message with **Done**.
3. Open **System Settings > Privacy & Security**, scroll down and click **Open Anyway**.
4. Confirm that you want to open the app. macOS remembers your choice.

### Linux

Both packages need a distribution at least as new as Ubuntu 24.04 or Debian 13, on a 64-bit Intel or AMD processor.

The AppImage includes what it needs, which makes it much larger than the `.deb`. Make it executable and run it:

```sh
chmod +x chess-trainer_*_linux_x64.AppImage
./chess-trainer_*_linux_x64.AppImage
```

If it complains about FUSE, install `libfuse2t64` (`libfuse2` on some distributions), or run it with `--appimage-extract-and-run`.

The `.deb` uses the system's WebKitGTK 4.1 (`libwebkit2gtk-4.1-0`). Install it with `apt`, which fetches WebKitGTK if it is missing:

```sh
sudo apt install ./chess-trainer_*_linux_x64.deb
```

### Updating

The app looks for a new version when it starts and, if it stays open, every day at 20:00. When there is one, choose **Update now** or **Later**. Nothing is downloaded before you agree, and your progress and settings are kept.

- With the `.deb`, Linux asks for your password, since the app is installed for the whole computer.
- If an update fails, the version you have still works. Download the new one from [GitHub Releases](https://github.com/Avec112/chess-trainer/releases/latest) and install it over the old one.

To find new versions, the app contacts GitHub, which sees your IP address as with any download. It sends nothing about you or your progress. You can turn this off under **Settings > Updates**.

### Finding your level

The app has three levels, by the rating of the opponents you meet:

| Level | Lichess | Chess.com blitz | Chess.com rapid |
|---|---|---|---|
| **Beginner** | Below 1100 | Below 500 | Below 800 |
| **Improving** | 1100 to 1499 | 500 to 1099 | 800 to 1349 |
| **Experienced** | 1500 and up | 1100 and up | 1350 and up |

Lichess and Chess.com count ratings in different ways. At these levels, the same player usually has a lower number on Chess.com. The limits are set on Lichess, and those for Chess.com are approximate, rounded from [the tables by ChessGoals](https://chessgoals.com/rating-comparison/).

The **?** beside **Level** on the Openings page tells what they decide. The menu always shows your level, and leads to **Settings**, where you can change it.

Under **Settings > Level > Which level am I?**, you can add your accounts on Lichess and Chess.com and let the app find your level from your blitz or rapid ratings.

For this, the app contacts the two sites only when you choose **Find my level**. It sends them your usernames, and its own name, version and web address, and they see your IP address. The usernames are stored on your computer, and the ratings it finds this way are not stored. The accounts are also used for [Today](#today) and [your games](#your-games), which the app can look for by itself.

### Today

**Today**, the first page, tells what is due, whether you do better since you began to train, and what to focus on. For your games it needs an account on Lichess or Chess.com, added as above. Everything is worked out on your computer, from your training and the games the app keeps.

**In your games** is about one account and one speed at a time, since ratings of different sites and speeds cannot be added together. You choose which at the top. Your rating is shown, but the word in the heading does not come from it, since a rating goes up and down by itself:

- The app compares up to 100 games from just before you began with up to 100 of the latest since.
- For each group, it finds the strength that best explains your results against the ratings of your opponents, and how uncertain that is.
- It says "better" or "lower" only when chance alone rarely gives so large a difference, about 1 time in 20. A smaller one "looks better" or "looks lower, but not certain yet", or is "no clear change".
- With fewer than 30 games in one of the groups, it is too early to say.

The chart shows your rating after every game. Point at a game to see the rating and how much the game changed it. Choose a period from today to all your games, or drag the handles below the chart to choose your own. Under each period is the change in rating points, from your last game before it. Over a long time there is not room for every game, so the chart shows the last one in each short part. After more than a week without a game, the line is flat until the next.

**In what you have trained** compares by the same limits, but only a clear difference gets a word: a smaller one is "no clear change", never "looks better" or "looks lower". For an opening: how often you did not leave its lines first, before and after you learned one of them, with at least 10 games each. These are the games of all your accounts and speeds. For exercises: how many you got right the first time you met them, among your first 20 and your latest 20 at your level, once you have met 40.

**Focus on now** has up to three openings or motifs that you choose, there or with **Add to focus** where you train them. The app never chooses for you, but it recommends up to two more, or three when you have chosen nothing, each with its reason. What your games and your training say about something is shown after you have chosen it too. It takes one of each kind before a second of any, in this order:

1. An opening whose lines you often leave first, the one you play most: with at least 5 games, where you left in at least a third. It takes at least 20 games in all, with the account and speed shown. Only games since you began count if there are 20 of them, otherwise all.
2. A motif, or your own games, from what comes back in your [turning points](#turning-points).
3. The motif you get right on the first try least often, if you have tried at least 20 at your level and got fewer than 70% of the latest 20. If neither this nor your turning points give one, it can also be a motif at 70% or more.
4. The opening of the next line in the starter course, or after that, among the openings for your level.

The limits, such as 70% and 20, are our own choices and do not come from research. **Not for me** stops the app from recommending something, until you choose **Recommend again** under **Choose something yourself**.

**Your week** is for a weekly plan, if you want one: the days you want to train, with a time for each if you like. It then shows how many sessions you have had this week, such as "2 of 3 sessions this week". A session is a day with any training in the app, also when it is not a planned day. The app sends no reminders, and never says that you missed a day. Planning when to act has helped people reach their goals, according to [a summary of 94 studies](https://cancercontrol.cancer.gov/brp/research/constructs/implementation-intentions). It is not about chess, and the advice to start with two or three days is our own choice.

The rest of the page shows your openings and how you lose, the days you trained and played, and how your training was split over the last 30 days. The app never says that training was the cause of a change.

### Your progress

Your progress is stored only on your computer. That includes the day you began and, for each line you complete, the day, whether you learned or practiced it, your wrong moves and how long it took. [Today](#today) is made from this. **Settings > Reset progress** removes it, and you begin again that day. What you have in focus, what you have turned down, and your weekly plan are also stored only on your computer. **Reset progress** keeps them.

Dates, times, numbers and the first day of the week follow the region of your computer. The app reads it when it starts, and neither stores nor sends it. You can choose another under **Settings > Region**, which is stored only on your computer.

### Basics

**Basics** is a page with short advice for beginners: what to ask before every move, what the pieces are worth, and rules of thumb for each part of the game, with links to where the app trains them and to the sources.

### Opening tree

**Openings > Opening tree** shows all openings for White or Black as one tree of moves, to look around in. You see which replies are common at each level, and which opening each choice leads to.

### Your games

**Openings > Your games** shows which openings you play and meet, and where training helps most. The page of an opening shows the positions where you most often leave its lines, and lets you practice those you have learned. It needs an account on Lichess or Chess.com, added as above. Under **Which games** you choose the accounts, the speeds (bullet, blitz, rapid, classical on Lichess only, and daily) and the period. The page of an opening and [Turning points](#turning-points) use the same choice.

The app asks the two sites for your rated games:

- by itself, when it opens or you go to **Today**, at most once a day for each account with **Look for new games when the app opens** ticked, there or under **Settings > Level > Which level am I?**. The first account you add is ticked, and later ones are not. If you had accounts before the app could do this, it asks you first
- when you choose **Check now**, for the accounts you chose under **Which games**, or on **Today** for the account shown there, with 10 minutes between
- when you choose **Fetch older games**, here or on **Today**, with 1 minute between
- when you [go through games](#turning-points)

It sends the same as when it finds your level, and which games it asks for. The first time, it fetches the last 12 months, the newest first, and stops after about 1000 games for each account. **Fetch older games** takes the 12 months before that, in the same way. Chess.com only gives whole months, so there it stops after the month that passes 1000. 1000 games from Lichess take two to three minutes. After that, it only asks for what may be new.

For each rated game of usual chess, at every speed, the app stores on your computer:

- when it ended, its speed, your side, the result and how it ended
- your rating and your opponent's
- the name of the opening, and all the moves
- the address of the game. It leads to a page on the site that names your opponent

It also stores when it last asked, how far back the games go, which months it has from Chess.com, and which account and speed you chose to see on **Today**. Your opponent's name, clocks, and what the site's engine says are not stored. Removing the account removes all of this, except that speed. **Reset progress** does not.

Use Chess Trainer between your games, never for help during one.

### More exercises

The app comes with 20 exercises for each motif and level. On the page of each motif under **Exercises**, you can fetch more, up to 1000 at a time. Each file is about 40 kB and comes from a release for exercises, such as [Exercises 1](https://github.com/Avec112/chess-trainer/releases/tag/exercises-1), on GitHub, which sees your IP address. Nothing is fetched unless you press the button. Then there is a wait of 10 minutes before the next, and a longer one if it failed. What you have fetched is kept on your computer, also when you reset your progress.

### Playing on

You can play on from many positions: when a line, a snapshot or an exercise is complete, at a [turning point](#turning-points), and with **Play on from here** on the page of an opening and in the [opening tree](#opening-tree). Nothing you play is stored, or changes your result. If Stockfish is on your computer, a bar beside the board tells who is ahead, and you choose the help you want:

- **Opponent**: **I move** lets you move for both sides. **Show** points out what your opponent would play, and moves nothing. **Show and play** also plays it.
- **Strength**: **My level** considers up to three moves that suit your level. **Best moves** is Stockfish at full strength.
- **Show the best move for me** points out Stockfish's move when it is your turn.

When your pawn reaches the last rank, you choose what it becomes. This is so on every board, also in exercises, where a knight may be the only mate.

**Back** takes back a move, or goes to your last turn when your opponent moves by itself. The app remembers your choices, with one set for turning points and one for all else. Without Stockfish, you move for both sides.

At **My level**, your opponent can play like people do. Choose **Meet an opponent that plays like people**, or **Download Maia-3** under **Settings**, and your computer fetches the model [Maia-3](https://maiachess.com/), about 21 MB, from [its makers' page](https://huggingface.co/UofTCSSLab/Maia3-5M) on Hugging Face, which sees your IP address. It is not part of the app. The app throws away a file that is not the one it knows, and there is a wait between downloads as for Stockfish. Maia-3 has learned from games on Lichess, and your opponent then plays each move as often as people at your level would, with their mistakes: it gives pieces away and misses mates. We [measured](docs/research/2027-01-01-measured-opponent.md) that its mistakes are about as many and as large as those of real players at each level. It needs Stockfish too.

Maia-3 plays as people with a given rating on Lichess do:

| [Your level](#finding-your-level) | Maia-3 plays as |
|---|---|
| **Beginner** | 1050 |
| **Improving** | 1300 |
| **Experienced** | 2050 |

For each level, we tried ratings 150 apart and chose the one whose mistakes were [closest in size](docs/research/2027-01-01-measured-opponent.md) to those of real players at that level. It need not be in the middle of the level: for **Experienced** it is 2050, because at 1750 Maia-3 made more and larger mistakes than the players did.

Without Maia-3, your opponent seldom makes a mistake. Stockfish only thinks briefly, and the app picks at random, good moves far more often than bad ones, among its moves that are at most 1.5 pawns worse than the best for **Beginner**, 1 for **Improving** and half a pawn for **Experienced**. The limits are our own choices. Stockfish is fetched as described under [Turning points](#turning-points).

### Turning points

**Exercises > Turning points** goes through your own games and shows the positions where one move changed a lot: a move that cost you, or a chance you missed. It names what was there when the rules of chess can tell: mate, a fork, pin, skewer or discovered attack, or material that could be taken. What comes back in several games is listed first, with something to train for it. Where one move is clearly best, the position becomes an exercise under **Turning points from your games**, which returns after 1, 3 and 7 days if you miss it.

On the board of a turning point you can try moves for both sides, see what your first move was, and follow the engine's line move by move, while a bar beside the board shows how the engine judges the position for White against Black, with its score in pawns. Moves off the two lines that are stored are judged by Stockfish then and there, if it is on your computer, and nothing of what you try is stored. An exercise from your own games has the bar from the start, and the same board once you have found the move. Tick **Show the engine's move** before that and the move is pointed out, and the exercise counts as missed.

It needs an account on Lichess or Chess.com, added as above, and the chess engine [Stockfish](https://stockfishchess.org/). Stockfish is not part of the app. When you choose **Download Stockfish**, your computer fetches Stockfish 19, about 80 MB, from [the Stockfish project](https://github.com/official-stockfish/Stockfish) on GitHub, which sees your IP address. The app knows the size and checksum of the file in advance, and throws away a file that does not match. Nothing is fetched unless you press the button. Then there is a wait of 10 minutes before the next, and a longer one if it failed. The app runs Stockfish as a program of its own, only to go through your games, to judge the moves you try in their turning points, and to [play against you](#playing-on), and you can remove it under **Settings > Chess engine**. On Linux, Stockfish 19 needs glibc 2.35 or newer.

It uses the games you choose under **Which games**, the same as in [Your games](#your-games). Only those are gone through and shown, also in the exercises from your games.

When you choose **Go through 20 games**, or **Go through 20 more games** once some are done, the app takes 20 games for each account: the newest that fit your choice and are not gone through. First it looks for new games, as **Check now** does, unless it did so in the last 10 minutes. Then it takes the games it has. Only if they are too few, and your choice reaches further back than they do, it asks the site for older ones: Lichess for the games of your choice, and Chess.com for whole months, the newest first and at most 24 for each account at a time, until it has 20 games.

Stockfish judges the games on your computer, one at a time, with the number of cores you choose under **Settings > Chess engine**, at most half of them. The older months from Chess.com are kept, with the same as for [your games](#your-games). The older games from Lichess are thrown away once Stockfish has judged them. This is also stored on your computer, until you remove the account (the speeds and the period you chose stay):

- your choice of games, and the month each account began
- for each game gone through: the account, when the game ended and its speed
- for each turning point: the position, the moves, the day of the game, and how Stockfish judged it
- your tries at the exercises, which **Reset progress** removes. The turning points are kept

Stockfish can be wrong, and small differences are left out.

Chess Trainer is not affiliated with Lichess, Chess.com or Stockfish.

## Development

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22.18 or later, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.

```sh
npm install
npm run tauri dev     # run the app
cargo test            # test the training rules, opening content, move counting, picking exercises and when to look for updates
npm run check         # type-check the UI
npm test              # test the formats of dates, times and numbers, and the weeks
```

`npm run tauri dev` keeps its own progress, in `progress-dev.sqlite` next to the `progress.sqlite` of the installed app.

- `crates/trainer`: all training rules, tested through the public interface of `Trainer`
- `content`: the openings, the starter course, how often moves are played, and the exercises, as readable text files built into the app
- `crates/count-moves`: the tool that [counts how often moves are played](#counting-moves), not part of the app
- `crates/make-packs`: the tool that [makes packs of exercises](#making-packs-of-exercises), not part of the app
- `crates/maia`: runs Maia-3, which tells what people would play
- `crates/measure-opponent`: the tool that [measures the opponent](#measuring-the-opponent), not part of the app
- `src`: the Svelte UI
- `src-tauri`: the desktop shell connecting the two, which also updates the app

To build a package on your own computer, run `npm run tauri build`. The AppImage also needs `patchelf`.

### Counting moves

`content/frequencies.toml` holds how often opponents play each reply in our lines, at three levels. It also has the positions where our lines for one side have more than one move for the player, for the opening tree. Count again after adding lines. Until then, the app shows the new replies last and without a number.

You need `zstd` and the start of a month from the [Lichess database](https://database.lichess.org/), outside this repository. The first 1.5 GB is enough:

```sh
curl -r 0-1499999999 -o ~/lichess.pgn.zst https://database.lichess.org/standard/lichess_db_standard_rated_2026-11.pgn.zst
zstd -dc ~/lichess.pgn.zst | cargo run --release -p count-moves -- "Lichess rated games, November 2026 (CC0)" > ~/frequencies.toml &&
  mv ~/frequencies.toml content/
```

`zstd` complains that the file ends too early, which is fine. Do not write straight to `content/frequencies.toml`: that empties the file while the tool, which includes it, is being built.

The tool also lists the common replies that each opening has no line for.

### Making packs of exercises

`content/exercises` holds the first 20 exercises for each motif and level. The rest go in packs of up to 1000. Both come from the puzzles in the [Lichess database](https://database.lichess.org/#puzzles), about 310 MB. You need `zstd`, [Stockfish](https://stockfishchess.org/download/), and a folder outside this repository for the packs:

```sh
curl -o ~/puzzles.csv.zst https://database.lichess.org/lichess_db_puzzle.csv.zst
zstd -dc ~/puzzles.csv.zst | cargo run --release -p make-packs -- content/exercises ~/packs stockfish
```

It takes about 1.5 hours on a computer with 24 threads, and uses half of them. Almost all of it is Stockfish, which checks that the solutions of the four motifs for tactics (fork, pin, skewer and discovered attack) are the only good moves. Each row has the Lichess id, a position and the moves from there: the opponent's last move, then the solution. Some defences have only the solution, since the last move is not known. The same database and version of Stockfish give the same packs. The present ones use Stockfish 19. A newer one gives others, so never use it to replace packs that are published.

### Picking tasks for Attack and defend

`content/exercises/exchanges.csv` holds the 99 tasks for counting on that page, and `trades.csv` the 54 where one piece is traded for another. They come from the same database: a Lichess id, a position and the square to take on. The app works out the answers itself. To pick them again, which takes under a minute for each:

```sh
for tasks in exchanges trades; do
  zstd -dc ~/puzzles.csv.zst | cargo run --release -p make-packs --bin pick-exchanges -- $tasks > ~/$tasks.csv &&
    mv ~/$tasks.csv content/exercises/
done
```

`zstd` may complain that the output was closed, since the tool stops when it has enough.

### Measuring the opponent

When the player plays on, the opponent should err about as much as players at the same level. This compares them in the same positions, from the same start of a month as for [counting moves](#counting-moves):

```sh
zstd -dc ~/lichess.pgn.zst | cargo run --release -p measure-opponent -- judge stockfish > ~/measured.tsv
cargo run --release -p measure-opponent -- report tune ~/measured.tsv
```

The first takes one position from each of 3000 games at each level, and lets Stockfish value every legal move. It takes about 15 minutes on a computer with 24 threads, and uses half of them. The second takes seconds, so run it again after changing how the opponent chooses. `tune` reports 2000 games at each level. The other 1000 are kept to `check` the result, so do not look at them while tuning. Files with the moves of another program, such as Maia-3, can be added last: a row for each position, with the level, the FEN and the chance of each legal move (`e2e4:0.25`), separated by tabs. Write the chances with at least six decimals: in each row they must add up to 1, within 0.0002.

The app knows the packs from `content/exercises/packs.csv`, with the motif, level, number, exercises, size, checksum and release of each. A row without a release is in `exercises-1`, which has the mates.

The tool makes the packs for every motif, but packs that are published must never change. So new motifs get a release of their own, with only their files, and their rows are added after the others. For tactics:

```sh
cd ~/packs && release=exercises-2 && mkdir -p $release
for f in {fork,pin,skewer,discovered-attack}-*.csv; do
  gz=$release/$f.gz; gzip -n9 < $f > $gz
  echo "$(echo ${f%.csv} | sed -E 's/(.*)-([a-z]+)-([0-9]+)$/\1,\2,\3/'),$(wc -l < $f),$(stat -c %s $gz),$(sha256sum $gz | cut -d' ' -f1),$release"
done | sort -t, -k1,1 -k2,2 -k3,3n >> <this repository>/content/exercises/packs.csv
```

Before you commit, check with `git diff content/exercises` that no row and no exercise that was there has changed. A newer database changes them, and may use a puzzle twice. Then check that the app accepts every pack:

```sh
PACKS=~/packs cargo test --release -p trainer --test packs -- --ignored
```

Publish the files before the app that lists them. The release must never be the latest one, since installed apps look for updates there. Never change or remove a file in it:

```sh
gh release create exercises-2 ~/packs/exercises-2/*.gz --prerelease --latest=false --title "Exercises 2" --notes "Packs of exercises that the app fetches. Made from the Lichess puzzle database (CC0)."
```

### Opening names

`content/opening-names.tsv` names the openings in games from Chess.com the way Lichess does. To update it, run this in a copy of [lichess-org/chess-openings](https://github.com/lichess-org/chess-openings):

```sh
cat [a-e].tsv | awk -F'\t' '$1 != "eco" { split($2, name, ":"); gsub(/[0-9]+\. /, "", $3); print name[1] "\t" $3 }' > opening-names.tsv
```

### The signing key

Installed apps only accept updates signed with one private key. It is free, and has nothing to do with the paid certificates of Windows and macOS. Create it once, before the first release:

1. Run `npm run tauri signer generate -- -w ~/.tauri/chess-trainer.key` and choose a password.
2. Copy the content of `~/.tauri/chess-trainer.key.pub` to `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`, and commit it.
3. Store the private key and its password as secrets for GitHub Actions:

   ```sh
   gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.tauri/chess-trainer.key
   gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
   ```

4. Back up the private key and the password somewhere safe, outside this computer and GitHub.

**If the key or its password is lost, installed apps can no longer be updated automatically.** Every player must then download a new version by hand. Never commit or share the private key: whoever has it can sign updates that the apps accept.

### Releasing

You need the signing key above.

1. Write what is new at the top of `CHANGELOG.md`. The app, the update dialog and the release show it.
2. Set the new version in `Cargo.toml` under `[workspace.package]`, run `cargo check` to update `Cargo.lock`, and commit all three files.
3. Tag the commit with the same version and push the tag, such as `git tag v0.1.0 && git push origin v0.1.0`.
4. The [Packages workflow](.github/workflows/packages.yml) builds and signs every package and attaches them to a draft release, with a `latest.json` that tells installed apps about it.
5. Try the packages, then publish the draft on GitHub as the latest release. Installed apps offer it as an update from then on, but not if it is marked as a pre-release. The release is hidden until then, but anyone signed in to GitHub can download the same packages from the workflow run for 7 days.

To build the packages without a release, run the workflow by hand from the Actions tab. Without the signing key, those packages cannot be used as updates. Packages built before the public key is in `tauri.conf.json` never look for updates either.

Terms are defined in [GLOSSARY.md](GLOSSARY.md), and decisions in [docs/adr](docs/adr).

## Licence

The code is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE.md). You may use, change and share it, but not commercially.

The libraries built into the app have their own licenses, listed in [public/third-party-licenses.txt](public/third-party-licenses.txt) and under **About** in the app. After changing a dependency, run `node .github/scripts/third-party-licenses.mjs`.

See the [origin and licence of the sound effects](public/sounds/LICENSE.md).

Opening names and ECO codes come from [lichess-org/chess-openings](https://github.com/lichess-org/chess-openings) (CC0).

How often moves are played is counted in rated games from the [Lichess database](https://database.lichess.org/) (CC0). The exercises come from its puzzles (CC0).

[Stockfish](https://github.com/official-stockfish/Stockfish) is licensed under the GPL-3.0. It is not built into the app, and the app does not include or pass on a copy: the player's computer fetches it from the Stockfish project on request, and the app runs it as a program of its own.

[Maia-3](https://github.com/CSSLab/maia3) is made by the Computational Social Science Lab at the University of Toronto. Its code is licensed under the AGPL-3.0 and is not used in the app. The model page does not state a licence for the model. The app does not include or pass on a copy: the player's computer fetches it from its makers' page on request.
