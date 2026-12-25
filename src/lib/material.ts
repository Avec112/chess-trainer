import type { Piece, Position, Side } from "./trainer";

/** The kinds that can be taken, with how many each side starts with and what they are worth. */
const KINDS = [
  { kind: "Q", start: 1, value: 9 },
  { kind: "R", start: 2, value: 5 },
  { kind: "B", start: 2, value: 3 },
  { kind: "N", start: 2, value: 3 },
  { kind: "P", start: 8, value: 1 },
] as const;

/** What a side has taken, the most valuable first, and how many points it is ahead by. 0 or less if it is not. */
export function material({ pieces }: Position, side: Side): { taken: Piece[]; lead: number } {
  const [own, other] = side === "white" ? (["w", "b"] as const) : (["b", "w"] as const);
  const count = (piece: Piece) => pieces.filter((it) => it.piece === piece).length;
  // shortcut: a promoted pawn counts as taken. No Line promotes, so handle it when one does.
  const taken = KINDS.flatMap(({ kind, start }) =>
    Array<Piece>(Math.max(start - count(`${other}${kind}`), 0)).fill(`${other}${kind}`),
  );
  const lead = KINDS.reduce(
    (sum, { kind, value }) => sum + value * (count(`${own}${kind}`) - count(`${other}${kind}`)),
    0,
  );
  return { taken, lead };
}
