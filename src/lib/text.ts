import type { Piece, Side } from "./trainer";

const PIECE_KINDS: Record<string, string> = {
  K: "king",
  Q: "queen",
  R: "rook",
  B: "bishop",
  N: "knight",
  P: "pawn",
};

/** Every text the player sees, except opening content. Translate the app here. */
export const text = {
  start: "Starting position",
  startHint: "Step forward to see the first move.",
  back: "Back",
  forward: "Forward",
  loadFailed: "The opening could not be loaded.",
  board: (side: Side) => `Chess board seen from ${side === "white" ? "White" : "Black"}'s side`,
  piece: (piece: Piece, square: string) => {
    const color = piece[0] === "w" ? "White" : "Black";
    return `${color} ${PIECE_KINDS[piece[1]]} on ${square}`;
  },
};
