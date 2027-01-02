import type { Piece, Position, Side } from "./trainer";

/** The kinds that can be taken, with how many each side starts with and what they are worth. */
const KINDS = [
  { kind: "Q", start: 1, value: 9 },
  { kind: "R", start: 2, value: 5 },
  { kind: "B", start: 2, value: 3 },
  { kind: "N", start: 2, value: 3 },
  { kind: "P", start: 8, value: 1 },
] as const;

/** What a piece is worth. `null` for a king. */
export const valueOf = (piece: Piece) => KINDS.find(({ kind }) => kind === piece[1])?.value ?? null;

/** What a side has taken, the most valuable first, and how many points it is ahead by. 0 or less if it is not. */
export function material({ pieces }: Position, side: Side): { taken: Piece[]; lead: number } {
  const [own, other] = side === "white" ? (["w", "b"] as const) : (["b", "w"] as const);
  const count = (piece: Piece) => pieces.filter((it) => it.piece === piece).length;
  // A piece more than at the start was a pawn, which is then not taken.
  // shortcut: a pawn that became what its side had lost is not known from the position. Keep the moves if it must be.
  const promoted = KINDS.reduce(
    (sum, { kind, start }) => sum + Math.max(count(`${other}${kind}`) - start, 0),
    0,
  );
  const taken = KINDS.flatMap(({ kind, start }) => {
    const gone = start - count(`${other}${kind}`) - (kind === "P" ? promoted : 0);
    return Array<Piece>(Math.max(gone, 0)).fill(`${other}${kind}`);
  });
  const lead = KINDS.reduce(
    (sum, { kind, value }) => sum + value * (count(`${own}${kind}`) - count(`${other}${kind}`)),
    0,
  );
  return { taken, lead };
}
