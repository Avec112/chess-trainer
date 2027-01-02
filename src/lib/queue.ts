/** The order in which the pieces take when a player puts them in a queue. */

/** The two sides in turn, the attackers first. What is left of one of them comes last. */
export function inTurns<T>(attackers: T[], defenders: T[]): T[] {
  const turns = Array.from({ length: Math.max(attackers.length, defenders.length) }, (_, index) => index);
  return turns.flatMap((index) => [...attackers.slice(index, index + 1), ...defenders.slice(index, index + 1)]);
}

/** As the player has them, but with a cheaper piece before one that is worth more. */
export const cheapestFirst = <T>(pieces: T[], worth: (piece: T) => number) =>
  pieces.toSorted((a, b) => worth(a) - worth(b));
