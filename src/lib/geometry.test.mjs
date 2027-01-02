import assert from "node:assert/strict";
import { test } from "node:test";
import { matedKing } from "./geometry.ts";

const position = (san) => ({
  pieces: [
    { square: "e1", piece: "wK" },
    { square: "h4", piece: "bQ" },
    { square: "e8", piece: "bK" },
  ],
  lastMove: { san, from: "d8", to: "h4", explanation: "" },
});

test("only the king that is mated is found", () => {
  assert.equal(matedKing(position("Qh4#")), "e1");
  assert.equal(matedKing(position("Qh4+")), undefined);
  assert.equal(matedKing({ ...position("Qh4#"), lastMove: null }), undefined);
});
