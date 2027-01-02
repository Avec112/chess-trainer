import assert from "node:assert/strict";
import { test } from "node:test";
import { valueOf } from "./material.ts";
import { cheapestFirst, inTurns } from "./queue.ts";

test("the sides take in turn, and the rest come last", () => {
  assert.deepEqual(inTurns(["a", "b"], ["x", "y", "z"]), ["a", "x", "b", "y", "z"]);
  assert.deepEqual(inTurns(["a", "b", "c"], ["x"]), ["a", "x", "b", "c"]);
  assert.deepEqual(inTurns([], ["x"]), ["x"]);
});

test("the cheapest go first, and as cheap ones stay as the player has them", () => {
  const queued = (pieces) => pieces.split(" ").map((it) => ({ piece: it.slice(0, 2), square: it.slice(2) }));
  const squares = (pieces) => cheapestFirst(queued(pieces), ({ piece }) => valueOf(piece) ?? Infinity).map(({ square }) => square);
  assert.deepEqual(squares("wQd1 wNf3 wPd4 wBg3"), ["d4", "f3", "g3", "d1"]);
  assert.deepEqual(squares("wBg3 wNf3"), ["g3", "f3"]);
  assert.deepEqual(squares("wKe1 wQd1"), ["d1", "e1"]);
});
