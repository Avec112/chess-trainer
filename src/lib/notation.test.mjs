import assert from "node:assert/strict";
import { test } from "node:test";
import { nextStep } from "./notation.ts";

test("the next step is counted from the position", () => {
  assert.equal(nextStep("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"), 1);
  assert.equal(nextStep("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"), 2);
  assert.equal(nextStep("4k3/8/8/8/8/8/8/4K2R w K - 0 37"), 73);
});
