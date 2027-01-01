import assert from "node:assert/strict";
import { test } from "node:test";
import { backToOwnTurn, nextStep } from "./notation.ts";

test("the next step is counted from the position", () => {
  assert.equal(nextStep("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"), 1);
  assert.equal(nextStep("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"), 2);
  assert.equal(nextStep("4k3/8/8/8/8/8/8/4K2R w K - 0 37"), 73);
});

test("going back leads to the player's last turn", () => {
  // White moves first, as the player.
  assert.deepEqual([0, 1, 2, 3, 4].map((tried) => backToOwnTurn(tried, 1, "white")), [0, 0, 0, 2, 2]);
  // Black, the opponent, moves first.
  assert.deepEqual([0, 1, 2, 3, 4].map((tried) => backToOwnTurn(tried, 2, "white")), [0, 0, 1, 1, 3]);
  assert.deepEqual([1, 2, 3].map((tried) => backToOwnTurn(tried, 20, "black")), [0, 0, 2]);
});
