/** Geometry for drawing positions. */
import type { Position, SquareMove } from "./trainer";

interface Point {
  x: number;
  y: number;
}

/**
 * The pieces that stand on a new square in `after`. Empty if the positions are
 * more than one move apart, where sliding every piece would only confuse.
 */
export function movedPieces(before: Position, after: Position): SquareMove[] {
  const key = ({ piece, square }: Position["pieces"][number]) => piece + square;
  const stayed = new Set(before.pieces.map(key));
  const arrived = after.pieces.filter((piece) => !stayed.has(key(piece)));
  const remaining = new Set(after.pieces.map(key));
  const left = before.pieces.filter((piece) => !remaining.has(key(piece)));
  // Castling moves two pieces. No other single move does.
  if (arrived.length > 2) return [];
  return arrived.flatMap(({ piece, square }) => {
    const origin = left.find((candidate) => candidate.piece === piece);
    return origin ? [{ from: origin.square, to: square }] : [];
  });
}

/** An arrow between the centers of two squares, on a board of 8 by 8 units. */
export function arrowPath(from: Point, to: Point): string {
  const length = Math.hypot(to.x - from.x, to.y - from.y);
  const along = { x: (to.x - from.x) / length, y: (to.y - from.y) / length };
  const HEAD = 0.42;
  const TAIL_GAP = 0.3;
  /** A point `distance` along the arrow and `side` to the left of it. */
  const at = (distance: number, side: number) => {
    const x = from.x + 0.5 + along.x * distance - along.y * side;
    const y = from.y + 0.5 + along.y * distance + along.x * side;
    return `${x.toFixed(3)} ${y.toFixed(3)}`;
  };
  const neck = length - HEAD;
  const outline = [
    at(TAIL_GAP, 0.1),
    at(neck, 0.1),
    at(neck, 0.27),
    at(length, 0),
    at(neck, -0.27),
    at(neck, -0.1),
    at(TAIL_GAP, -0.1),
  ];
  return `M${outline.join("L")}Z`;
}
