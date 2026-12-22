# cozy-chess for chess rules, not shakmaty

The Trainer needs legal moves and standard notation. We use `cozy-chess` (MIT). The better-known `shakmaty` is GPL-3.0, and shipping it would force the whole app under the GPL, which conflicts with our noncommercial licence.

## Consequences

`cozy-chess` writes castling as the king capturing its own rook, so the Trainer translates castling moves before they reach the UI.
