/**
 * "3. Bc4" for White's third move and "3... Bc5" for Black's reply.
 * `step` counts single moves from the start, so White's first move is 1.
 */
export function numbered(san: string, step: number) {
  return `${Math.ceil(step / 2)}${step % 2 === 1 ? "." : "..."} ${san}`;
}
