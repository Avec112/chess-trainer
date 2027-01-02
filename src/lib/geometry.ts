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

/** The square of the king that the last move mated. */
export function matedKing({ pieces, lastMove }: Position): string | undefined {
  if (!lastMove?.san.endsWith("#")) return undefined;
  const winner = pieces.find(({ square }) => square === lastMove.to)?.piece[0];
  return pieces.find(({ piece }) => piece === (winner === "w" ? "bK" : "wK"))?.square;
}

const HEAD = 0.42;
const HEAD_HALF_WIDTH = 0.27;
const SHAFT_HALF_WIDTH = 0.1;
const TAIL_GAP = 0.3;

const outline = (points: Point[]) =>
  `M${points.map(({ x, y }) => `${x.toFixed(3)} ${y.toFixed(3)}`).join("L")}Z`;

/** An arrow between the centers of two squares, on a board of 8 by 8 units. */
export function arrowPath(from: Point, to: Point): string {
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  // Only a knight moves two squares one way and one the other.
  if (Math.abs(dx * dy) === 2) return knightArrowPath(from, to);
  const length = Math.hypot(dx, dy);
  const along = { x: dx / length, y: dy / length };
  /** A point `distance` along the arrow and `side` to the left of it. */
  const at = (distance: number, side: number) => ({
    x: from.x + 0.5 + along.x * distance - along.y * side,
    y: from.y + 0.5 + along.y * distance + along.x * side,
  });
  const neck = length - HEAD;
  return outline([
    at(TAIL_GAP, SHAFT_HALF_WIDTH),
    at(neck, SHAFT_HALF_WIDTH),
    at(neck, HEAD_HALF_WIDTH),
    at(length, 0),
    at(neck, -HEAD_HALF_WIDTH),
    at(neck, -SHAFT_HALF_WIDTH),
    at(TAIL_GAP, -SHAFT_HALF_WIDTH),
  ]);
}

/** An arrow with a right angle: two squares first, then one to the side. */
function knightArrowPath(from: Point, to: Point): string {
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  const isWide = Math.abs(dx) === 2;
  /** A point `long` squares along the first leg and `short` along the second. */
  const at = (long: number, short: number) => ({
    x: from.x + 0.5 + Math.sign(dx) * (isWide ? long : short),
    y: from.y + 0.5 + Math.sign(dy) * (isWide ? short : long),
  });
  const neck = 1 - HEAD;
  return outline([
    at(TAIL_GAP, -SHAFT_HALF_WIDTH),
    at(2 + SHAFT_HALF_WIDTH, -SHAFT_HALF_WIDTH),
    at(2 + SHAFT_HALF_WIDTH, neck),
    at(2 + HEAD_HALF_WIDTH, neck),
    at(2, 1),
    at(2 - HEAD_HALF_WIDTH, neck),
    at(2 - SHAFT_HALF_WIDTH, neck),
    at(2 - SHAFT_HALF_WIDTH, SHAFT_HALF_WIDTH),
    at(TAIL_GAP, SHAFT_HALF_WIDTH),
  ]);
}
