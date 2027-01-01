# Maia-3 as a file the player downloads, run by our own code

At the player's Level, the opponent should err as people do. Maia-3 does, and Stockfish made weaker does not (`docs/research/2027-01-01-measured-opponent.md`). When the player asks for it, their computer fetches the model Maia3-5M from its makers' page on Hugging Face, 21 MB, and the app checks it against a checksum it knows in advance. The app neither contains the model nor passes on a copy. Our own code in `crates/maia` reads the file and runs it.

## Considered

- **The makers' program.** It needs Python, which we cannot ask players to install, and it is AGPL-3.0.
- **The model converted to ONNX, with ONNX Runtime.** We would have to pass on a converted copy, and the app would grow by a large library.
- **Waiting until the licence is clear.** The owner chose on 2027-01-01 to go on now, since the app is not commercial, and to change it later if needed.

## Consequences

**The licence of the model is not known.** The code of Maia-3 is AGPL-3.0, and neither the repository nor the model page says what applies to the weights. Others have asked without an answer. It must be settled before the app is sold, and looked at again if the makers answer. Our code was written from the paper and from how the makers' published code works, without copying it. This is our reading, not legal advice.

To take Maia-3 out again, remove `crates/maia`, `src-tauri/src/maia.rs` and the offers in the UI. The opponent then goes back to Stockfish's moves, as for players without Maia-3.

The places of the numbers in the file are written into the code, so the app is tied to that one file. Everything works without it.
