import assert from "node:assert/strict";
import { test } from "node:test";
import { dayAt, timeOf, weekStart } from "./days.ts";

const weekOf = (day, firstWeekday) => dayAt(weekStart(timeOf(day), firstWeekday));

test("a week begins on the first weekday of the region", () => {
  // A Friday.
  assert.equal(weekOf("2026-01-30", 1), "2026-01-26");
  assert.equal(weekOf("2026-01-30", 7), "2026-01-25");
  assert.equal(weekOf("2026-01-30", 6), "2026-01-24");
});

test("the first day of a week is its own start", () => {
  assert.equal(weekOf("2026-01-26", 1), "2026-01-26");
  assert.equal(weekOf("2026-01-25", 7), "2026-01-25");
  assert.equal(weekOf("2026-01-24", 6), "2026-01-24");
});

test("a week goes on across a new year", () => {
  assert.equal(weekOf("2027-01-01", 1), "2026-12-28");
});
