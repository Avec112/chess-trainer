/** Where the moves of the Opening Tree stand. */
import type { Level, MoveNode } from "./trainer";

export const NODE_WIDTH = 98;
export const NODE_HEIGHT = 44;
/** From one move to the next beside it, and to the one below it. */
const SLOT = NODE_WIDTH + 8;
export const ROW = NODE_HEIGHT + 32;
/** Two moves and the folded ones. */
const FEWEST_SLOTS = 3;

/** A move, or the ones that are folded together at the end of a row. */
export interface Placed {
  key: string;
  /** The index in the tree. `null` for folded moves. */
  node: number | null;
  /** How many are folded. */
  more: number;
  /** The index of the move before. `null` for the starting position. */
  parent: number | null;
  /** The middle, in pixels. */
  x: number;
  parentX: number;
  /** How many moves from the start, which is also the row. */
  step: number;
}

/** The indexes from the starting position to a move. */
export function pathTo(tree: MoveNode[], node: number): number[] {
  const { parent } = tree[node];
  return parent === null ? [node] : [...pathTo(tree, parent), node];
}

/** The moves after a node, the most common first. Those without a number come last. */
export const ranked = (tree: MoveNode[], node: number, level: Level) =>
  [...tree[node].children].sort((a, b) => (tree[b].shares[level] ?? -1) - (tree[a].shares[level] ?? -1));

/** The same moves from left to right: the most common in the middle, and the rarer ones further out on both sides. */
export function besideEachOther(tree: MoveNode[], node: number, level: Level) {
  const moves = ranked(tree, node, level);
  return [...moves.filter((_, index) => index % 2 === 0).reverse(), ...moves.filter((_, index) => index % 2 === 1)];
}

/**
 * The way to the current move with the moves beside it, and two moves ahead.
 * `room` is the width to fill. A row only gets wider if the player unfolds it.
 */
export function layOut(tree: MoveNode[], current: number, level: Level, unfolded: ReadonlySet<number>, room: number) {
  const slots = Math.max(FEWEST_SLOTS, Math.floor(room / SLOT));
  const placed: Placed[] = [{ key: "0", node: 0, more: 0, parent: null, x: room / 2, parentX: room / 2, step: 0 }];
  const middles = new Map([[0, room / 2]]);
  let width = room;

  /** Places the moves after a node. `chosen` is never folded. */
  function place(parent: number, step: number, chosen?: number) {
    const moves = ranked(tree, parent, level);
    let shown = moves;
    if (moves.length > slots && !unfolded.has(parent)) {
      shown = moves.slice(0, slots - 1);
      if (chosen !== undefined && !shown.includes(chosen)) shown[shown.length - 1] = chosen;
    }
    const more = moves.length - shown.length;
    const row = besideEachOther(tree, parent, level).filter((move) => shown.includes(move));
    const count = row.length + (more > 0 ? 1 : 0);
    const rowWidth = Math.max(room, count * SLOT);
    width = Math.max(width, rowWidth);
    const parentX = middles.get(parent)!;
    // The most common stands right under the move it follows, if there is room on both sides.
    const wanted = parentX - row.indexOf(moves[0]) * SLOT;
    const first = Math.min(Math.max(wanted, SLOT / 2), rowWidth - (count - 0.5) * SLOT);
    row.forEach((node, index) => {
      const x = first + index * SLOT;
      middles.set(node, x);
      placed.push({ key: `${node}`, node, more: 0, parent, x, parentX, step });
    });
    if (more > 0) {
      placed.push({ key: `more ${parent}`, node: null, more, parent, x: first + row.length * SLOT, parentX, step });
    }
    return row;
  }

  const path = pathTo(tree, current);
  path.slice(1).forEach((node, index) => place(path[index], index + 1, node));
  if (tree[current].children.length > 0) {
    const next = place(current, path.length);
    if (next.length === 1) {
      if (tree[next[0]].children.length > 0) place(next[0], path.length + 1);
    } else {
      // There is no room for all replies to each of them, but for the only one.
      for (const parent of next) {
        const [node, ...others] = tree[parent].children;
        if (node === undefined || others.length > 0) continue;
        const x = middles.get(parent)!;
        placed.push({ key: `${node}`, node, more: 0, parent, x, parentX: x, step: path.length + 1 });
      }
    }
  }
  return { placed, width, x: middles.get(current)!, rows: Math.max(...placed.map(({ step }) => step)) + 1 };
}
