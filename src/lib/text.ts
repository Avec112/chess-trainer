import type { Failure, Piece, RegisterGroup, Side } from "./trainer";

const PIECE_KINDS: Record<string, string> = {
  K: "king",
  Q: "queen",
  R: "rook",
  B: "bishop",
  N: "knight",
  P: "pawn",
};

const opponentOf = (side: Side) => (side === "white" ? "Black" : "White");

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
  failures: {
    newerProgress:
      "Your progress was saved by a newer version of Chess Trainer. Download the latest version to continue.",
    progress:
      "Your progress could not be read or saved. Check that the disk is not full, then restart the app.",
    other: "Something went wrong. Restart the app to try again.",
  } satisfies Record<Failure, string>,
  learned: "Learned",
  learnedCount: (learned: number, lines: number) => `${learned} of ${lines} learned`,
  learn: "Learn this line",
  learnAgain: "Learn this line again",
  learnNext: (line: string) => `Learn ${line}`,
  practice: "Practice this line",
  practiceOpening: "Practice this opening",
  practiceOpeningHint: "React to the opponent. You will see which line it was at the end.",
  learnFirst: "You have not learned any lines in this opening yet. Start with this one.",
  practiceAgain: "Practice again",
  leaveSession: "Back to the opening",
  yourMove: (move: string) => `Your move: ${move}`,
  opponentPlays: (side: Side, move: string) => `${opponentOf(side)} plays ${move}`,
  opponentPlayed: (side: Side, move: string) => `${opponentOf(side)} played ${move}`,
  followArrow: "That move is not in this line. Follow the arrow.",
  fromMemory: "Your move",
  fromMemoryHint: "Play the next move of the line from memory.",
  youPlayed: (move: string) => `You played ${move}`,
  wrongMove: "Not the move here. Try again.",
  otherOpening: (names: string[]) =>
    `Good move, but that's ${names.map((name) => `the ${name}`).join(" or ")}. Try again.`,
  hintPiece: "Hint: move the highlighted piece.",
  hintArrow: "Hint: follow the arrow.",
  flawless: "Flawless!",
  flawlessHint: "You played the whole line without a wrong move.",
  lineComplete: "Line complete",
  wrongMoveCount: (count: number) =>
    count === 1 ? "You made 1 wrong move." : `You made ${count} wrong moves.`,
  lineLearned: "Line learned",
  lineLearnedHint: "You have played this line to the end. It is now one of your learned lines.",
  board: (side: Side) => `Chess board seen from ${side === "white" ? "White" : "Black"}'s side`,
  piece: (piece: Piece, square: string) => {
    const color = piece[0] === "w" ? "White" : "Black";
    return `${color} ${PIECE_KINDS[piece[1]]} on ${square}`;
  },
};
