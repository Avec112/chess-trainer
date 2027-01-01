import type { Side } from "./trainer";

/**
 * "3. Bc4" for White's third move and "3... Bc5" for Black's reply.
 * `step` counts single moves from the start, so White's first move is 1.
 */
export function numbered(san: string, step: number) {
  return `${Math.ceil(step / 2)}${step % 2 === 1 ? "." : "..."} ${san}`;
}

/** The step of the move with a number that a Side plays. */
export const stepOf = (moveNumber: number, side: Side) => 2 * moveNumber - (side === "white" ? 1 : 0);

/** The step of the next move in a position in FEN. */
export function nextStep(fen: string) {
  const fields = fen.split(" ");
  return stepOf(Number(fields[5]), fields[1] === "w" ? "white" : "black");
}

/** How many of the moves tried are left when the player goes back to the last time they were to move. `firstStep` is that of the first. */
export function backToOwnTurn(tried: number, firstStep: number, side: Side) {
  const isOwn = (moves: number) => ((firstStep + moves) % 2 === 1) === (side === "white");
  const left = tried - 1;
  return Math.max(0, isOwn(left) ? left : left - 1);
}

/** "3... Bc5 4. c3 Nf6" for moves that follow each other. `step` is that of the first. */
export function numberedLine(sans: string[], step: number) {
  return sans.map((san, index) => (index === 0 || (step + index) % 2 === 1 ? numbered(san, step + index) : san)).join(" ");
}
