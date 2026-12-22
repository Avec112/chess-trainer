import type { Piece, RegisterGroup, Side } from "./trainer";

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
  register: "Openings",
  groups: {
    white: "White",
    "black-vs-e4": "Black vs 1. e4",
    "black-vs-d4": "Black vs 1. d4",
  } satisfies Record<RegisterGroup, string>,
  emptyGroup: "No openings yet",
  moves: "Moves",
  start: "Starting position",
  startHint: "Choose a move, or use the arrow keys: left and right to step, up and down to change line.",
  back: "Back",
  forward: "Forward",
  loadFailed: "The opening could not be loaded.",
  board: (side: Side) => `Chess board seen from ${side === "white" ? "White" : "Black"}'s side`,
  piece: (piece: Piece, square: string) => {
    const color = piece[0] === "w" ? "White" : "Black";
    return `${color} ${PIECE_KINDS[piece[1]]} on ${square}`;
  },
};
