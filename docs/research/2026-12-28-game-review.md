# Game review: facts checked against primary sources

Researched 2026-12-28 for the feature that analyses the player's own games with Stockfish and turns mistakes into exercises (see `docs/superpowers/specs/2026-12-28-turning-points-design.md` and `docs/adr/0005-stockfish-as-a-program-the-player-downloads.md`).

Status marks:

- **VERIFIED**: I read the primary source (source code, the release itself, the official docs, the paper or its abstract at the publisher, PubMed, arXiv or the DOI registry).
- **SECONDARY**: only a secondary source was read.
- **NOT VERIFIED**: not read; what was tried is stated. Anything written from memory is marked as such.

Nothing here is legal advice.

---

## A. Stockfish release

### A1. Latest official release — VERIFIED

Source: `gh api repos/official-stockfish/Stockfish/releases/latest` on 2026-12-28. <https://github.com/official-stockfish/Stockfish/releases/tag/sf_19>

- Tag `sf_19`, name "Stockfish 19", published `2026-09-05T08:33:17Z`, not a prerelease. Tag commit `edb0d9db6731067ec50ce619ff372b463bc4dd5d`.
- 8 assets. The API returns a `digest` field (`sha256:…`) for every asset.
- Download URL of each asset: `https://github.com/official-stockfish/Stockfish/releases/download/sf_19/<name>`.

| Asset name | Size (bytes) | sha256 (API `digest`) |
|---|---:|---|
| `stockfish-android-arm64-universal.tar.gz` | 80233187 | `ebb24051aa4a222b4daaf049b882ecf1163d370c128fe02316602643f4d5e426` |
| `stockfish-android-armv7-neon.tar.gz` | 80008700 | `47c34963f1cdf4a6af34c1b5294f7a4e2679b3eb52698c324855af2c6486024b` |
| `stockfish-linux-arm64-universal.tar.gz` | 80181250 | `fe26cfd1d9db4c8af3d21e24d9ff34cacb31c1f940085a7583da11796f2bac01` |
| `stockfish-linux-riscv64-universal.tar.gz` | 80241608 | `d4b4d118c003bc669a939d9fb208e3ef6b367730fd79a70dbc278b18475df3d1` |
| `stockfish-linux-x86-64-universal.tar.gz` | 81388977 | `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f` |
| `stockfish-macos-universal.tar.gz` | 82323876 | `a1f0e3bcc5a6927a11fe6fc8e54a779754645f3c2bae2cf13420fd1957adaa77` |
| `stockfish-windows-arm64-universal.zip` | 80190536 | `8372ad3f0d7276deb2c70f801f541ec7db463219fc6d9c7592864e542aa4f401` |
| `stockfish-windows-x86-64-universal.zip` | 81431614 | `3c8bf1f9ea66a09350a40df4f632288285ac206d99f33ab5842c408fc30b48a7` |

Checksums elsewhere: none found. The release notes and <https://stockfishchess.org/download/> list no checksums or signatures, and the release workflows at the tag (`.github/workflows/official_release.yml`, `upload_binaries.yml`) have no checksum or attestation step. The API `digest` is the only official hash. How GitHub computes that field was not checked in GitHub's docs; I confirmed it for one asset by hashing the download (A3).

The newest entry in the releases list is a development prerelease (`stockfish-dev-20261227-bdd7e18e`); `releases/latest` skips prereleases. The download page links use `releases/latest/download/<name>`, which will move to Stockfish 20 one day, so pin the `sf_19` URLs.

### A2. Which asset for which platform — VERIFIED (inner paths for non-Linux: see A3)

Stockfish 19 no longer ships one file per CPU feature. Release notes: "We have transitioned to universal binaries for our releases, simplifying the download process. These universal binaries automatically detect the features of your CPU and run the optimal code, eliminating the need to manually choose between AVX2, AVX-512, etc." The download page offers exactly these files and says nothing more about choosing.

| Platform | Asset |
|---|---|
| Linux x86-64 | `stockfish-linux-x86-64-universal.tar.gz` |
| Windows x86-64 | `stockfish-windows-x86-64-universal.zip` |
| macOS Apple Silicon and macOS Intel | `stockfish-macos-universal.tar.gz` (one file for both) |
| Linux ARM64 | `stockfish-linux-arm64-universal.tar.gz` |
| Windows ARM64 | `stockfish-windows-arm64-universal.zip` |

How "universal" works, from the source in the release (`src/universal/entry_x86.cpp`, `src/Makefile`):

- The x86-64 binary contains eight builds and picks one at start: `x86-64`, `x86-64-sse41-popcnt`, `x86-64-avx2`, `x86-64-bmi2`, `x86-64-avxvnni`, `x86-64-avx512`, `x86-64-vnni512`, `x86-64-avx512icl`.
- The fallback is the baseline: `if (!f.sse41 || !f.popcnt) return entry_x86_64(argc, argv);`. `make help` describes that baseline as "x86 64-bit generic (with sse2 support)". So the universal file is the one that is safe on any 64-bit x86 CPU, and it also runs the fast code on modern ones.
- BMI2 is skipped on AMD CPUs where it is slow (`has_slow_bmi2()`: Excavator, Zen, Zen+, Zen 2), which then get the AVX2 build.
- `make help` on the variants, for the record: `x86-64-avx2` "x86 64-bit with avx2 support", `x86-64-bmi2` "x86 64-bit with bmi2 support", `x86-64-avxvnni` "vnni 256bit support", `x86-64-avx512` "avx512 support", `x86-64-vnni512` "vnni 512bit support", `x86-64-avx512icl` "minimum avx512 support of Intel Ice Lake or AMD Zen 4", `x86-64-sse41-popcnt` "sse41 and popcnt support". For builds from source the Makefile calls `ARCH=x86-64-avx2` "A portable compile for most x86-64 systems" and `ARCH=x86-64` "A portable compile for x86-64 systems".
- ARM64 universal contains `armv8` and `armv8-dotprod`.
- macOS: built with `make macos-lipo`, "macOS x86-64 + Apple silicon universal binary" (`.github/workflows/universal_compilation.yml`). The Intel half is itself the x86-64 universal build.

The previous release `sf_18` (2026-01-31) still had 27 files, one per CPU feature (`stockfish-ubuntu-x86-64-avx2.tar`, `…-bmi2`, `…-sse41-popcnt`, plain `…-x86-64` and so on). Guides written for those names do not apply to `sf_19`.

### A3. The Linux archive, inspected — VERIFIED

Downloaded `stockfish-linux-x86-64-universal.tar.gz` to a scratch directory outside the repo. The binary was not run.

- Size 81388977 bytes. `sha256sum`: `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f`. **Matches the API digest.**
- Format: gzip-compressed tar. 111 entries under one top folder `stockfish/`.
- Executable: **`stockfish/stockfish-linux-x86-64-universal`**, mode `rwxr-xr-x`, 103153472 bytes, sha256 `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`.
- `file`: "ELF 64-bit LSB pie executable, x86-64 … dynamically linked, interpreter /lib64/ld-linux-x86-64.so.2 … stripped". Needs only `libm.so.6` and `libc.so.6`; the highest symbol version it asks for is `GLIBC_2.35`. So it needs glibc 2.35 or newer (the build machine is `ubuntu-22.04`). On an older Linux it will not start.
- Other content: `stockfish/Copying.txt` (GPL-3.0 text), `stockfish/README.md`, `stockfish/AUTHORS`, `stockfish/CITATION.cff`, `stockfish/CONTRIBUTING.md`, `stockfish/Top CPU Contributors.txt`, `stockfish/src/` (the full source, 83 entries, with `Makefile`), `stockfish/scripts/` (7 entries), `stockfish/wiki/` (13 entries, a copy of the project wiki). No `.nnue` file.

Other platforms were not downloaded. Their layout follows from the packaging workflow at the tag (`upload_binaries.yml`: `cp stockfish-$NAME-$BINARY$EXT ../stockfish/`, then `tar -cavf …` or `zip -r … stockfish`) and `.github/ci/universal_matrix.json`:

| Asset | Executable inside (derived, not inspected) |
|---|---|
| `stockfish-windows-x86-64-universal.zip` | `stockfish/stockfish-windows-x86-64-universal.exe` |
| `stockfish-windows-arm64-universal.zip` | `stockfish/stockfish-windows-arm64-universal.exe` |
| `stockfish-macos-universal.tar.gz` | `stockfish/stockfish-macos-universal` |
| `stockfish-linux-arm64-universal.tar.gz` | `stockfish/stockfish-linux-arm64-universal` |

Not checked: whether the Windows and macOS programs are code-signed or notarised, and how Gatekeeper or SmartScreen treat a file the app downloads.

### A4. Is the network inside the binary? — VERIFIED

Yes. `README.md` in the release: "a file with the .nnue extension, storing the neural network for the NNUE evaluation. Binary distributions will have this file embedded." The archive has no `.nnue` file, the default net is `nn-1a298aa575a0.nnue` (`src/evaluate.h`), and the release notes say the second, small network "has been retired". The wiki (Advanced topics) adds: "Normally, this file is already embedded in the binary or it can be downloaded."

One trap on macOS, from `src/universal/nnue_embed.cpp`: "In a macOS universal binary the network is embedded only in the arm64 slice, and the x86-64 slice mmaps it from the arm64 slice." Keep the macOS file whole; do not split it per CPU.

### A5. Licence

**What Stockfish says — VERIFIED** (`README.md` in the release, "Terms of use"):

> Stockfish is free and distributed under the GNU General Public License version 3 (GPL v3). Essentially, this means you are free to do almost exactly what you want with the program, including distributing it among your friends, making it available for download from your website, selling it (either by itself or as part of some bigger software package), or using it as the starting point for a software project of your own.
>
> The only real limitation is that whenever you distribute Stockfish in some way, you MUST always include the license and the full source code (or a pointer to where the source code can be found) to generate the exact binary you are distributing. If you make any changes to the source code, these changes must also be made available under GPL v3.

The download page says only: "Stockfish is licensed under the GPL license." The official archive itself carries the licence text and the full source (A3).

**(a) A separate program talking over pipes — VERIFIED** (GPL-3.0 text as shipped in `Copying.txt`; FSF FAQ <https://www.gnu.org/licenses/gpl-faq.en.html>):

- GPL-3.0 section 5, last paragraph: "A compilation of a covered work with other separate and independent works, which are not by their nature extensions of the covered work, and which are not combined with it such as to form a larger program, in or on a volume of a storage or distribution medium, is called an "aggregate" … Inclusion of a covered work in an aggregate does not cause this License to apply to the other parts of the aggregate."
- FAQ `#MereAggregation`: "Where's the line between two separate programs, and one program with two parts? This is a legal question, which ultimately judges will decide. We believe that a proper criterion depends both on the mechanism of communication (exec, pipes, rpc, function calls within a shared address space, etc.) and the semantics of the communication (what kinds of information are interchanged)." And: "By contrast, pipes, sockets and command-line arguments are communication mechanisms normally used between two separate programs. So when they are used for communication, the modules normally are separate programs. But if the semantics of the communication are intimate enough, exchanging complex internal data structures, that too could be a basis to consider the two parts as combined into a larger program."
- FAQ `#GPLPlugins`: "A main program that uses simple fork and exec to invoke plug-ins and does not establish intimate communication between them results in the plug-ins being a separate program."
- FAQ `#GPLInProprietarySystem`: "in many cases you can distribute the GPL-covered software alongside your proprietary system. To do this validly, you must make sure that the free and nonfree programs communicate at arms length, that they are not combined in a way that would make them effectively a single program." It also asks that users be told clearly that the GPL program is a separate, free program.
- FAQ `#GPLCompatInstaller`: "The installer and the files it installs are separate works. As a result, the terms of the GPL do not apply to the installation software."

The sources do not say whether UCI text is "intimate" communication. UCI is a published, engine-neutral text protocol (positions, moves, scores), which fits the "normally separate programs" description, but that is our reading, not a statement in the sources.

**(b) Who distributes when the player's computer downloads from upstream — the sources are silent on this exact case.**

- GPL-3.0 section 0 — VERIFIED: "To "convey" a work means any kind of propagation that enables other parties to make or receive copies. Mere interaction with a user through a computer network, with no transfer of a copy, is not conveying." "To "propagate" a work means to do anything with it that, without permission, would make you directly or secondarily liable for infringement under applicable copyright law, except executing it on a computer or modifying a private copy."
- GPL-3.0 section 2 — VERIFIED: "You may make, run and propagate covered works that you do not convey, without conditions so long as your license otherwise remains in force." This covers the player, who makes and runs a copy.
- GPL-3.0 section 6(d) — VERIFIED: whoever conveys object code "by offering access from a designated place" must "offer equivalent access to the Corresponding Source in the same way through the same place"; the source "may be on a different server (operated by you or a third party) … provided you maintain clear directions next to the object code saying where to find the Corresponding Source." FAQ `#UnchangedJustBinary`: "if you distribute binaries, you must distribute the complete corresponding source code too."
- I searched the FAQ for "installer", "download" and "fetch" and read the entries on conveying (`#ConveyVsDistribute`, `#SourceAndBinaryOnDifferentSites`, `#ClickThrough`). **No entry addresses a program that makes the user's computer fetch a GPL binary from the upstream project's own server.** Whether that counts as the app's author conveying is not answered by the licence text or the FAQ. It stays an assumption, as ADR 0005 already says.

### A6. UCI

Sources: the UCI specification (Stefan Meyer-Kahlen), read at <https://backscattering.de/chess/uci/> (the copy the Stockfish README links to), and Stockfish's own page "UCI Protocol and Stockfish Commands" as shipped in the release (`stockfish/wiki/UCI-Protocol-and-Stockfish-Commands.md`; online at <https://github.com/official-stockfish/Stockfish/wiki/UCI-&-Commands>), plus `src/uci.cpp`, `src/engine.cpp`, `src/search.cpp` at `sf_19`. All VERIFIED unless marked.

**Score.** UCI spec:

> score
> cp x — the score from the engine's point of view in centipawns.
> mate y — mate in y moves, not plies. If the engine is getting mated use negative values for y.
> lowerbound — the score is just a lower bound.
> upperbound — the score is just an upper bound.

"The engine's point of view" is the side to move in the position searched. Stockfish's wiki does not spell this out; the source does (`src/evaluate.cpp`: "from the point of view of the side to move"), and the wiki's example agrees: after White's Qh6, with Black to move, Stockfish prints `score mate -2`. So flip the sign for every other ply to get one player's view.

Mate count in the source: `auto m = (mate.plies > 0 ? (mate.plies + 1) : mate.plies) / 2;` then `"mate " + m`. Moves, not plies; negative when the side to move is being mated.

Since Stockfish 16 a tablebase win is printed as `cp` near 20000 (`TB_CP = 20000`, minus plies); only relevant if tablebases are set.

No legal moves (read in `src/search.cpp`, not run): Stockfish prints one `info depth 0 score …` line (mate score if in check, `cp 0` if stalemate) and `bestmove (none)`.

**The `info` line.** Order in `src/uci.cpp`: `info depth D seldepth S multipv N score <cp X | mate Y> [lowerbound|upperbound] [wdl W D L] nodes … nps … hashfull … tbhits … time … pv m1 m2 …`. Wiki example: `info depth 5 seldepth 4 multipv 1 score cp 30 nodes 933 nps 233250 hashfull 0 tbhits 0 time 4 pv e2e4 g8f6`. A line can carry a bound: `score cp 54 upperbound`. Use the last line without a bound per `multipv` number.

Centipawns are normalised. Stockfish FAQ: "The new normalized evaluation is now linked to the probability of winning, with a 1.0 pawn advantage being a 0.5 (that is 50%) win probability" (measured for Stockfish against itself at 60+0.6 s). `UCI_ShowWDL` adds `wdl`, which "model expected game outcomes … for engine self-play", not for humans.

**MultiPV.** UCI spec: "multipv num — this for the multi pv mode. for the best move/pv add multipv 1 in the string when you send the pv. in k-best mode always send all k variants in k strings together." Stockfish: "Output the N best lines (principal variations, PVs) when searching. Leave at 1 for the best performance." Default 1, min 1. Maximum: the source says `Option(1, 1, MAX_MOVES)` with `MAX_MOVES = 256`, and the wiki's `uci` output shows `max 256`; the wiki's option list says `max 500`, which is out of date.

**go.**

| | UCI spec | Stockfish wiki |
|---|---|---|
| `go depth x` | "search x plies only." | "Stop the search when depth x has been reached." |
| `go nodes x` | "search x nodes only," | "Stop the search when approximately x number of nodes have been reached." |
| `go movetime x` | "search exactly x mseconds" | "Stop the search when approximately x ms have passed." |

Stockfish: "Mixing and matching different ways of limiting the search time (depth, nodes, movetime, wtime + winc + btime + binc) will result in the search ending when it hits any one of those limits." And: "If no parameter is sent, then `go depth 245` will be executed."

**setoption.** `setoption name <id> [value <x>]`; "this will only be sent when the engine is waiting."

- `Threads`: `type spin default 1 min 1 max 1024`. Source: `Option(1, 1, MaxThreads, …)` with `MaxThreads = std::max(1024, 4 * int(get_hardware_concurrency()))`. "The number of CPU threads used for searching a position."
- `Hash`: `type spin default 16 min 1 max 33554432`, in MB. Source: `MaxHashMB = Is64Bit ? 33554432 : 2048`. "It is recommended to set Hash after setting Threads." FAQ: "For shallow analysis (e.g. depth 24 or 1 million nodes), a hash of 64 or 128 should be enough."
- `MultiPV`: see above. FAQ: "A value higher than 1 weakens the quality of the best move computed, as resources are used to compute other moves."

**ucinewgame / isready.** Spec: "As the engine's reaction to ucinewgame can take some time the GUI should always send isready after ucinewgame to wait for the engine to finish its operation." Stockfish adds: "This clears the hash and any information which was collected during the previous search." `isready`: "This command is also required once, before the engine is asked to do any searching, to wait for the engine to finish initializing. This command will always be answered with `readyok`."

**position.** Stockfish: "Using `moves` is the recommended way to set up game positions because the move history allows the engine to correctly handle threefold repetition detection."

**New in Stockfish 19** (release notes): "The engine will now output an `info string CRITICAL ERROR` followed by the exact command and the reason it failed, and then immediately terminate the process." An illegal position, move or command now ends the engine, so the app must validate before sending and cope with the process dying.

**Is `go nodes N` reproducible with Threads=1? — NOT VERIFIED as a documented promise.** No official page says so; I searched the shipped wiki and the source for "deterministic" and "reproducible". What the sources do show: (1) the `bench` command, default `threads 1`, gives a node count used as "a "signature" or "fingerprint" of the exact search algorithm version", which only works if single-threaded search is deterministic; (2) the stop test in `src/search.cpp` compares node counts only, and is run every `min(512, nodes/1024)` checks, which is why the count is "approximately" N (the wiki's `go nodes 1000` example ends at 1003). The result also depends on what is in the hash table, so the same answer can only be expected with the same binary, the same options, and `ucinewgame` before the search. Treat it as an assumption and cover it with a test.

---

## B. From engine score to "how bad was this move"

Lichess sources are the `master` branches on 2026-12-28: `lichess-org/scalachess` at `952c5271103a0fdc26f3e320c3278aa5fea375d2`, `lichess-org/lila` at `149f49fda2f546831b8a3ce312ee735d6217f6eb`, `ornicar/lichess-puzzler` at `8e24b6d5e2b9618e41581a327926e4ac67c610a2`.

### B1. Win probability from centipawns — VERIFIED in source; the accuracy page NOT VERIFIED

`scalachess`, `core/src/main/scala/eval.scala` (<https://github.com/lichess-org/scalachess/blob/952c5271103a0fdc26f3e320c3278aa5fea375d2/core/src/main/scala/eval.scala>):

```scala
// How likely one is to win a position, based on subjective Stockfish centipawns
…
  def fromMate(mate: Eval.Mate) = fromCentiPawns(Eval.Cp.CEILING.invertIf(!mate.positive))

  // [0, 100]
  def fromCentiPawns(cp: Eval.Cp) = WinPercent:
    50 + 50 * winningChances(cp.ceiled)
…
  // [-1, +1]
  def winningChances(cp: Eval.Cp) = {
    val MULTIPLIER = -0.00368208 // https://github.com/lichess-org/lila/pull/11148
    2 / (1 + Math.exp(MULTIPLIER * cp.value)) - 1
  }.atLeast(-1).atMost(+1)
```

with `val CEILING = Cp(1000)`. In one line:

- winning chances `wc(cp) = 2 / (1 + exp(-0.00368208 * cp)) - 1`, in [-1, +1]
- win percent `W(cp) = 50 + 50 * wc(clamp(cp, -1000, +1000))`, which equals `100 / (1 + exp(-0.00368208 * cp))`, in [0, 100]

Reference values (computed from the formula): 0 cp → 50.0; 50 → 54.6; 100 → 59.1; 200 → 67.6; 300 → 75.1; 500 → 86.3; 1000 → 97.5.

The same constant is in the web client (`ui/lib/src/ceval/winningChances.ts`) and in lichess-puzzler (`generator/util.py`).

**Mate scores are handled in three different ways** — VERIFIED:

- Server (`WinPercent.fromMate`): mate counts as ±1000 cp, so 97.5 or 2.5, not 100 or 0.
- Web client (`winningChances.ts`): `const cp = (21 - Math.min(10, Math.abs(mate))) * 100;` then the formula without clamp: mate in 1 = 2000 cp (99.9), mate in 10 or more = 1100 cp (98.3).
- lichess-puzzler (`util.py`): `return 1 if mate > 0 else -1`, that is 100 or 0.

Where the constant comes from — VERIFIED (<https://github.com/lichess-org/lila/pull/11148>, merged 2022-07-09): "trained with `scipy.optimize.curve_fit` on 75k positions appeared in 2300+ ELO rated rapid games … `-0.00368208` is used instead of original `-0.004`." The author adds: "This value will be closer and closer to -0.002 as the ELO decreases and closer to -0.0038 when elo increases." That last sentence is a contributor's note without published data; if true, the formula overstates what a given centipawn loss costs a weaker player.

<https://lichess.org/page/accuracy> — NOT VERIFIED: the site answered HTTP 403 to automated requests. The accuracy formula was read in source instead (`lila`, `modules/analyse/src/main/AccuracyPercent.scala`): `103.1668100711649 * Math.exp(-0.04354415386753951 * winDiff) + -3.166924740191411`, plus 1 ("uncertainty bonus (due to imperfect analysis)"), clamped to 0–100, where `winDiff` is the drop in win percent. Game accuracy is "a mean of volatility-weighted mean and harmonic mean".

### B2. Inaccuracy, Mistake, Blunder — VERIFIED

`lila`, `modules/tree/src/main/Advice.scala` (<https://github.com/lichess-org/lila/blob/149f49fda2f546831b8a3ce312ee735d6217f6eb/modules/tree/src/main/Advice.scala>):

```scala
  private val winningChanceJudgements = List(
    .3 -> Advice.Judgement.Blunder,
    .2 -> Advice.Judgement.Mistake,
    .1 -> Advice.Judgement.Inaccuracy
  )

  def apply(prev: Info, info: Info): Option[CpAdvice] =
    for
      cp <- prev.cp
      infoCp <- info.cp
      prevWinningChances = WinPercent.winningChances(cp)
      currentWinningChances = WinPercent.winningChances(infoCp)
      delta = (currentWinningChances - prevWinningChances).pipe(d => info.color.fold(-d, d))
      judgement <- winningChanceJudgements.find((d, _) => d <= delta)._2F
    yield CpAdvice(judgement, info, prev)
```

- **Scale:** winning chances in [-1, +1], not win percent. Since `W = 50 + 50 * wc`, the thresholds in win-percentage points are half of the numbers times 100:

  | Judgement | Loss in winning chances | Loss in win-percentage points |
  |---|---:|---:|
  | Inaccuracy | ≥ 0.1 | ≥ 5 |
  | Mistake | ≥ 0.2 | ≥ 10 |
  | Blunder | ≥ 0.3 | ≥ 15 |

  The comparison is inclusive (`d <= delta`), and here the centipawns are not clamped to ±1000.
- **What is compared:** the evaluation of the position before the move (`prev`) with the evaluation after the move (`info`), both from the game analysis, seen from the player who moved (`Info.color = prevPly.turn`; "ply AFTER the move was played"). It is not a separate search of "the best move" against "the played move".
- **Only centipawns:** this rule applies only when both evaluations are centipawn scores. Otherwise the mate rules apply (`CpAdvice(prev, info).orElse(MateAdvice(prev, info))`).

Mate rules, same file, scores from the mover's point of view:

```scala
      case (Score.Cp(_), Score.Mate(n)) if n.negative => MateCreated
      case (Score.Cp(_), Score.mated) => MateCreated
      case (Score.Mate(p), Score.Cp(_)) if p.positive => MateLost
      case (Score.Mate(p), Score.Mate(n)) if p.positive && n.negative => MateLost
      case (Score.Mate(p), Score.mated) if p.positive => MateLost
…
        case MateCreated if prevPovCpOrZero < -999 => Some(Advice.Judgement.Inaccuracy)
        case MateCreated if prevPovCpOrZero < -700 => Some(Advice.Judgement.Mistake)
        case MateCreated => Some(Advice.Judgement.Blunder)
        case MateLost if povCpOrZero > 999 => Some(Advice.Judgement.Inaccuracy)
        case MateLost if povCpOrZero > 700 => Some(Advice.Judgement.Mistake)
        case MateLost => Some(Advice.Judgement.Blunder)
        case MateDelayed => None
```

- **Mate created** ("Checkmate is now unavoidable"): the mover had a centipawn score and is now being mated. Blunder, unless the mover was already below −700 cp (Mistake) or below −999 cp (Inaccuracy).
- **Mate lost** ("Lost forced checkmate sequence"): the mover had a forced mate and now has not. Blunder, unless the mover is still above +700 cp (Mistake) or above +999 cp (Inaccuracy).
- **Mate delayed** ("Not the best checkmate sequence"): defined, gives no judgement, and no case in the current code produces it. A slower mate is not flagged.

**Lichess's own "Learn from your mistakes"** — VERIFIED (`lila`, `ui/analyse/src/nodeFinder.ts`, `ui/analyse/src/retrospect/retroCtrl.ts`, `ui/lib/src/ceval/winningChances.ts`). This is the closest existing feature to ours:

- A move becomes an exercise when `Math.abs(winningChances.povDiff('white', prev.eval, curr.eval)) > 0.1 || (prev.eval.mate && !curr.eval.mate && Math.abs(prev.eval.mate) <= 3)`. `povDiff` is the difference in winning chances divided by 2, so `0.1` is **10 win-percentage points** (the Mistake line), or a missed mate in 3 or fewer.
- The player's answer is accepted when it is the analysis move, a checkmate, a move found in the masters opening database, or when the local engine's evaluation of it gives `diff > -0.04` (within 4 win-percentage points of the evaluation before the move). The local evaluation counts as ready at `bestmove`, `nodes >= 1_000_000` or more than 3000 ms.
- A fault in the opening is skipped when the played move is in the masters database with more than one game.

**How hard Lichess searches** — VERIFIED (`lila`, `modules/fishnet/src/main/Work.scala`): nodes per move by origin: `officialBroadcast` 5_000_000, `manualRequest` 1_000_000 ("games & studies"), `autoHunter` 300_000, `autoTutor` 100_000.

### B3. lichess-puzzler: one clearly best move — VERIFIED

`generator/generator.py` and `generator/util.py` (<https://github.com/ornicar/lichess-puzzler/blob/8e24b6d5e2b9618e41581a327926e4ac67c610a2/generator/generator.py>), generator `version = 50`, licence AGPL-3.0.

Engine limits:

```python
pair_limit = chess.engine.Limit(depth = 50, time = 30, nodes = 25_000_000)
mate_defense_limit = chess.engine.Limit(depth = 15, time = 10, nodes = 8_000_000)

mate_soon = Mate(15)
```

Best and second-best come from one search with `multipv = 2` (`engine.analyse(node.board(), multipv = 2, limit = limit)`), scores from the solver's point of view.

The uniqueness rule:

```python
    # is pair.best the only continuation?
    def is_valid_attack(self, pair: NextMovePair) -> bool:
        return (
            pair.second is None or
            (isinstance(pair, TbPair) and pair.only_winning_move) or
            self.is_valid_mate_in_one(pair) or
            win_chances(pair.best.score) > win_chances(pair.second.score) + 0.7
        )
```

`win_chances` is on [-1, +1] with the same constant, and mate is ±1. So the best move must beat the second-best by more than **0.7 winning chances = 35 win-percentage points**, or be the only legal move, or the only tablebase win. A mate in one is accepted when the second-best move has winning chances of at most 0.6 (`non_mate_win_threshold = 0.6`); when there are several mates in one, the best move that does not mate must be at most 0.6.

Which game positions become puzzles (`analyze_position`), using the evaluations already stored in the game:

- skipped when the side to move was already winning: `if prev_score > Cp(300) and score < mate_soon`
- skipped when already ahead in material: `if is_up_in_material(board, winner)`
- mate puzzle when `score > mate_soon` (mate in 15 or fewer)
- advantage puzzle when `score >= Cp(200) and win_chances(score) > win_chances(prev_score) + 0.6` (a swing of more than 30 win-percentage points to at least +2.00), and not `score < Cp(400) and material_diff(board, winner) > -1` ("Not clearly winning and not from being down in material, aborting")

Where a puzzle ends:

- Advantage (`cook_advantage`): the line goes on with the best move while the solver's move is still the only good one. It stops at the first solver move that is not unique (`if not pair: return []`). The whole puzzle is dropped on repetition or when `pair.best.score < Cp(200)` ("Not winning enough, aborting"). Then the tail is trimmed so that the line ends on a solver move that had a real alternative: `while len(solution) % 2 == 0 or not solution[-1].second: solution = solution[:-1]`. One-move solutions are dropped ("Discard one-mover"), and three-ply solutions too for lower-tier games.
- Mate (`cook_mate`): every solver move must pass the uniqueness rule and still be a mate within 15 (`if pair.best.score < mate_soon: return None`); the defender's reply is the engine's move under `mate_defense_limit`; the line ends at checkmate (`board.is_game_over()`).

The web client reports a puzzle as faulty with a stricter pair of rules (`winningChances.ts`): `povChances(color, secondBestEval) >= 0.3524` (second-best is itself worth +200 cp or more) or `povDiff(pov, bestEval, secondBestEval) < 0.14` (the two are within 14 win-percentage points).

### B4. Chess.com's description — SECONDARY context

Read: the official help article <https://support.chess.com/en/articles/8572705-how-are-moves-classified-what-is-a-blunder-or-brilliant-and-more> (through a page reader, so wording may be slightly off). It is the company's own description; the model and its data are not published.

- "Expected Points uses data science to determine a player's winning chances based on their rating and the engine evaluation"; "1.00 is always winning, 0.00 is always losing, and 0.50 is even."
- Expected points lost per move: Best 0.00; Excellent 0.00–0.02; Good 0.02–0.05; Inaccuracy 0.05–0.10; Mistake 0.10–0.20; Blunder 0.20–1.00.
- The article says the model depends on the player's rating, and that Great and Brilliant are judged more generously for newer players. No numbers are given for how.

On a 0–1 scale these are 5 / 10 / 20 points, against Lichess's 5 / 10 / 15.

---

## C. Research basis

### C1. Learning from errors with corrective feedback — VERIFIED (abstracts)

- **Metcalfe, J. (2017).** Learning from Errors. *Annual Review of Psychology, 68*, 465–489. doi:10.1146/annurev-psych-010416-044022 (PubMed 27648988). A review. Abstract: "Experimental investigations indicate that errorful learning followed by corrective feedback is beneficial to learning." … "Errors committed with high confidence are corrected more readily than low-confidence errors. Corrective feedback, including analysis of the reasoning leading up to the mistake, is crucial." Limits: mostly laboratory studies of learning facts and concepts, "at least for neurologically typical students"; nothing in the abstract concerns chess or motor or game skills.
- **Butterfield, B., & Metcalfe, J. (2001).** Errors committed with high confidence are hypercorrected. *Journal of Experimental Psychology: Learning, Memory, and Cognition, 27*(6), 1491–1494. doi:10.1037/0278-7393.27.6.1491 (PubMed 11713883). Abstract: "In contrast to the authors' expectations, highly confident errors were the most likely to be corrected in a subsequent retest." Limits: one recall-and-retest paradigm with feedback of the correct answer; the abstract does not name the material (general-information questions, from memory, not verified).

### C2. Retrieval practice and spacing — VERIFIED (abstract)

- **Dunlosky, J., Rawson, K. A., Marsh, E. J., Nathan, M. J., & Willingham, D. T. (2013).** Improving Students' Learning With Effective Learning Techniques. *Psychological Science in the Public Interest, 14*(1), 4–58. doi:10.1177/1529100612453266 (PubMed 26173288). Ratings, from the abstract:
  - **Practice testing: high.** **Distributed practice: high.** "Practice testing and distributed practice received high utility assessments because they benefit learners of different ages and abilities and have been shown to boost students' performance across many criterion tasks and even in educational contexts."
  - **Interleaved practice: moderate.** **Self-explanation: moderate.** (Elaborative interrogation too.) "…they fell short of a high utility assessment because the evidence for their efficacy is limited"; "the benefits of interleaving have just begun to be systematically explored".
  - Low: summarization, highlighting, the keyword mnemonic, imagery use for text learning, rereading.
  - Limits: about students learning school material; chess is not covered.

### C3. Chess-specific

- **Charness, N., Tuffiash, M., Krampe, R., Reingold, E., & Vasyukova, E. (2005).** The role of deliberate practice in chess expertise. *Applied Cognitive Psychology, 19*(2), 151–165. doi:10.1002/acp.1106. — VERIFIED (abstract in the DOI registry). "Multivariate regression analyses revealed that among the activities measured, serious study alone was the strongest predictor of chess skill in both samples, and that a combination of various chess‐related activities accounted for about 40% of the variance in chess skill ratings." Limits: players' own estimates of past hours, correlational; "serious study alone" is not broken down into own-game analysis.
- **Howard, R. W. (2012).** Longitudinal Effects of Different Types of Practice on the Development of Chess Expertise. *Applied Cognitive Psychology, 26*(3), 359–369. doi:10.1002/acp.1834. — VERIFIED (abstract). **Contrary evidence:** with 533 international players, "Log number of games played was the strongest predictor of latest performance rating"; over 7 years "More study hours had negligible impact. Coaching had some effect over time, and the number of games had a strong effect".
- **Gobet, F., & Campitelli, G. (2007).** The role of domain-specific practice, handedness, and starting age in chess. *Developmental Psychology, 43*(1), 159–172. doi:10.1037/0012-1649.43.1.159. — VERIFIED (abstract). Practice matters, with large variability: "The slower player needed 8 times as much practice to reach master level than the faster player"; "practice is a necessary but not sufficient condition".
- **de Bruin, A. B. H., Smits, N., Rikers, R. M. J. P., & Schmidt, H. G. (2008).** Deliberate practice predicts performance over time in adolescent chess players and drop-outs. *British Journal of Psychology, 99*(4), 473–497. doi:10.1348/000712608X295631. — VERIFIED (abstract). "deliberate practice (i.e. serious chess study alone and serious chess play) strongly contributed to chess performance."
- **Southwick, D. A., Harwell, K. W., Wright, G., Olsen, J. A., & Ogles, B. M. (2026).** Not All Practice Is Created Equal: Longitudinal Evidence From Over 40,000 Chess Players. *Psychological Science, 37*(7), 514–523. doi:10.1177/09567976261452568 (PubMed 42335356). — VERIFIED (abstract only). Chess.com players, N = 44,213, time-stamped activity and ratings: "despite more than 90% of player time being spent on games, deliberate practice was substantially more efficient for learning. Although not all deliberate practice-aligned activities were equally effective, the category as a whole was associated with a 3.61× advantage in learning efficiency relative to gameplay". Limits: observational. **Which activities were counted, and what game review alone did, is NOT VERIFIED:** the publisher's page returned 403 and the PubMed Central copy has no full text yet. A blog claims game review had the highest per-hour figure; I could not check that against the paper.
- **Anderson, A., Kleinberg, J., & Mullainathan, S. (2016 / 2017).** Assessing Human Error Against a Benchmark of Perfection. KDD 2016, doi:10.1145/2939672.2939803; *ACM Transactions on Knowledge Discovery from Data, 11*(4), article 45, doi:10.1145/3046947; arXiv:1606.04956. — VERIFIED (full text, arXiv version).
  - Method: positions with at most 6 pieces, judged by tablebases; a blunder is a move that "worsens the minimax value" (win to draw or loss, draw to loss). 24.6 million such decisions from FICS (amateurs, 3-minute games) and 880,000 from grandmaster games.
  - Skill: "The blunder rate declines smoothly with rating for both the GM and FICS data, with a flattening of the curve at higher ratings."
  - Difficulty: measured by "blunder potential", the share of legal moves that are blunders. "each additional 0.2 increment in blunder potential contributes more, averaging over all instances, to the aggregate empirical blunder rate than an additional 600 rating points". Abstract: "features describing the inherent difficulty of an instance are significantly more powerful than features based on skill or time."
  - Time: the blunder rate "increases sharply as t approaches 0", yet it is "notable how flat the value … becomes once t exceeds roughly 10 seconds" left on the clock. And "the empirical blunder rate is higher in aggregate for players who spend more time playing a move."
  - Also: "there exist skill-anomalous positions in which weaker players commit fewer errors than stronger players."
  - Limits: endgames with six pieces or fewer only, mostly 3-minute games; it measures whether a move changes the game-theoretic result, not how large an engine-score drop is.
- **McIlroy-Young, R., Sen, S., Kleinberg, J., & Anderson, A. (2020).** Aligning Superhuman AI with Human Behavior: Chess as a Model System. KDD 2020, doi:10.1145/3394486.3403219; arXiv:2006.01855. — VERIFIED (full text, arXiv version).
  - Blunder definition: Stockfish depth 15 scores turned into win probability with an empirical table from Lichess games; "We then label a move as a blunder if it worsens a player's win probability by 10 percentage points or more." The same size as Lichess's Mistake line.
  - Predicting blunders: a residual network reached "up to 71.7% accuracy" on a balanced test set (9M blunders, 9M non-blunders); for positions faced by many players, predicting whether more than 10% blundered reached 76.9%.
  - Skill: Stockfish "match[es] human moves between 33–41% of the time", and "depth 15 matches 1900-rated players 5 percentage points more than it matches 1100-rated players."
  - Limits: Lichess games at quick time controls; the paper is about predicting moves and mistakes, not about training.
- **Chase, W. G., & Simon, H. A. (1973).** Perception in chess. *Cognitive Psychology, 4*(1), 55–81. doi:10.1016/0010-0285(73)90004-2. — Exists: VERIFIED (DOI registry). Content: SECONDARY, via the abstract of Gobet & Simon (1998), which describes "the finding of Chase and Simon (1973a) that the differences in ability of chess players at different skill levels to copy and to recall positions are attributable to the experts' storage of thousands of chunks (patterned clusters of pieces) in long-term memory." The publisher's page returned 403.
- **Gobet, F., & Simon, H. A. (1996).** Templates in chess memory: a mechanism for recalling several boards. *Cognitive Psychology, 31*(1), 1–40. doi:10.1006/cogp.1996.0011. — VERIFIED (abstract). Strong players recall more than chunking alone predicts; proposes that players "use long-term memory retrieval structures … or templates in addition to chunks".
- **Gobet, F., & Simon, H. A. (1998).** Expert chess memory: revisiting the chunking hypothesis. *Memory, 6*(3), 225–255. doi:10.1080/741942359. — VERIFIED (abstract). Replicates Chase and Simon: "chunks have psychological reality".
- **Gaessler, F., & Piezunka, H. (2023).** Training with AI: Evidence from chess computers. *Strategic Management Journal, 44*(11), 2724–2750. doi:10.1002/smj.3512. — VERIFIED (abstract). Using the staggered spread of chess computers: "they did indeed help chess players improve by serving as a substitute for scarce human training partners", but "were not a perfect substitute". About computers as sparring partners, not about reviewing one's errors.
- **Regan, K., & Haworth, G. (2011).** Intrinsic Chess Ratings. *Proceedings of the AAAI Conference on Artificial Intelligence, 25*(1), 834–839. doi:10.1609/aaai.v25i1.7951. — VERIFIED (abstract in the DOI registry). Fits move-quality parameters, judged by engines, to tournament games: "This establishes a correspondence between Elo rating and the parameters." No blunder sizes per rating in the abstract.
- Exist (DOI registry), content NOT VERIFIED because the publisher pages returned 403 and no abstract is in the open indexes: **de Bruin, Rikers & Schmidt (2007)**, The effect of self-explanation and prediction on the development of principled understanding of chess in novices, *Contemporary Educational Psychology, 32*(2), 188–205, doi:10.1016/j.cedpsych.2006.01.001; **Hambrick et al. (2014)**, Deliberate practice: Is that all it takes to become an expert?, *Intelligence, 45*, 34–45, doi:10.1016/j.intell.2013.04.001.

**Does analysing your own games, or training on your own mistakes, improve chess skill? I found no peer-reviewed study that isolates it.** What exists:

- Survey and longitudinal work on broad categories ("serious study alone", "deliberate practice"), with mixed results (Charness 2005 and de Bruin 2008 for; Howard 2012 against).
- Southwick et al. (2026): deliberate-practice activities on Chess.com go with faster rating gains than playing; observational, and the part about game review is not verified.
- Searches run: PubMed (`chess` with "game review", "post-game analysis", "own games"; with "deliberate practice"; with puzzles and tactics training), the DOI registry, and web search. Other hits were a high-school student journal (Ashman, Park & El Dibani, 2024, *Journal of Student Research*, doi:10.47611/jsrhs.v13i3.7508) and a 2026 preprint (Lesche & Hagemann, doi:10.31234/osf.io/cdk59_v1); neither was read and neither is strong evidence.
- No randomised or controlled trial of error-based chess training turned up.

### C4. How big are errors at low ratings? — not well supported

Supported in direction only:

- Blunders become rarer with rating (Anderson et al., tablebase endgames; VERIFIED).
- Stronger players match the engine's move more often, by a modest margin: 5 percentage points between 1100 and 1900 at depth 15 (McIlroy-Young et al.; VERIFIED).
- Move quality tracks Elo (Regan & Haworth; VERIFIED, abstract).
- The same centipawn edge is worth less at lower ratings (the note in lila PR 11148; a contributor's statement, no data shown). Chess.com says its model depends on rating (SECONDARY, no numbers).

Not found: any primary source giving average centipawn loss, win-percent loss or blunder counts per rating band that we could pin a threshold on. Lichess publishes no such table that I could reach; web search returned only blog posts and forum threads (one reports about 25% of moves losing 100 cp or more at 800–899 and 7% at 2800–2899 in 3+0 blitz, source of games unstated; NOT VERIFIED and not peer-reviewed).

So "show beginners only large blunders, stronger players smaller mistakes too" is **not backed by a source**. The direction is plausible; the cut-off values would be ours.

---

## D. What this supports / does not support

**Backed by the sources**

- The win-percent formula `100 / (1 + exp(-0.00368208 * cp))` with cp clamped to ±1000 is what Lichess runs (source code).
- Lichess draws its lines at 5, 10 and 15 win-percentage points for Inaccuracy, Mistake and Blunder (source code). Ten points is also the blunder definition in a peer-reviewed paper (McIlroy-Young et al., 2020) and the trigger for Lichess's own "Learn from your mistakes".
- "One clearly best move" can be tested with MultiPV 2 and a margin; lichess-puzzler uses more than 35 win-percentage points (source code).
- Making an error and then getting corrective feedback helps learning, in laboratory studies of other material (Metcalfe, 2017).
- Testing yourself and spreading practice over time are the two best-supported study techniques; mixing topics and explaining to yourself are promising but less proven (Dunlosky et al., 2013).
- How hard the position is predicts a blunder better than rating or clock time, in six-piece endgames (Anderson et al.). Lower-rated players blunder more often.
- One Stockfish 19 file per platform is enough: the network is embedded and the binary picks the CPU code itself (README, source, release notes).
- The download can be pinned by SHA-256: the API gives a digest per asset, and it matched the file.
- The official archive carries the licence and the full source.
- The FSF describes pipes and command-line arguments as mechanisms "normally used between two separate programs".

**Assumptions we must present as such, and validate**

- That reviewing your own games or drilling your own mistakes makes you a better chess player. No study isolates this.
- That laboratory findings on errors, testing and spacing carry over to chess moves.
- That the hypercorrection effect applies to chess blunders. It was shown for confident wrong answers to questions.
- Any threshold that depends on the player's rating. No source gives the numbers.
- That Lichess's 5 / 10 / 15 lines are the right ones for learning. They are a convention; no source tests them against improvement.
- That one formula fits all levels. The constant was fitted on games of players rated 2300 and above; for weaker players it probably overstates the cost of a centipawn loss.
- "Mate counts as 100 or 0." That is lichess-puzzler's convention. Lichess's server uses ±1000 cp (97.5 / 2.5) and separate mate rules, which we would need too, or missed and allowed mates are judged differently from Lichess.
- "Drop against the Engine's best move" as the measure. Lichess compares the evaluation before the move with the evaluation after it.
- That `go nodes N` with one thread gives the same result every time. Not documented; needs a test, with `ucinewgame` before each search.
- That letting the player's computer fetch Stockfish from the project's release page means the app's author does not convey it. The licence and the FSF FAQ do not address the case.
- The executable paths inside the Windows, macOS and ARM archives. Derived from the build workflow, not opened.
- That Windows and macOS will run the downloaded program without signing trouble. Not checked.
- That the Linux binary runs on the player's system. It needs glibc 2.35 or newer.

**Sources I could not read**

| Source | What happened |
|---|---|
| <https://lichess.org/page/accuracy> | HTTP 403 to automated requests; formulas read in source code instead |
| Southwick et al. (2026), full text | publisher 403; PubMed Central has no full text yet; abstract only |
| Chase & Simon (1973); de Bruin, Rikers & Schmidt (2007); Hambrick et al. (2014) | publisher 403; no abstract in open indexes |
| Charness et al. (2005), publisher page | 403; abstract read in the DOI registry |
| Stockfish archives other than Linux x86-64 | not downloaded, by instruction |
