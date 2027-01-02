import assert from "node:assert/strict";
import { test } from "node:test";
import { material, valueOf } from "./material.ts";

const position = (pieces) => ({ pieces: pieces.split(" ").map((piece, index) => ({ piece, square: `${index}` })), lastMove: null });
const START = "wK wQ wR wR wB wB wN wN wP wP wP wP wP wP wP wP";

test("a pawn that became another piece is not taken", () => {
  assert.deepEqual(material(position(START), "black"), { taken: [], lead: -39 });
  const knight = START.replace("wP", "wN");
  assert.deepEqual(material(position(knight), "black").taken, []);
  assert.deepEqual(material(position(knight.replace(" wP", "")), "black").taken, ["wP"]);
});

test("a king has no value", () => {
  assert.deepEqual(["wP", "bN", "wR", "bQ", "wK"].map(valueOf), [1, 3, 5, 9, null]);
});
