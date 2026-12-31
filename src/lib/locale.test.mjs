import assert from "node:assert/strict";
import { test } from "node:test";
import { formatsFor } from "./locale.ts";

const written = (region) => {
  const formats = formatsFor(region);
  return {
    day: formats.day("2026-01-30"),
    dayAndYear: formats.dayAndYear("2026-01-30"),
    monthAndYear: formats.monthAndYear("2026-01"),
    time: formats.time("18:30"),
    number: formats.number(12345.6, 1),
    firstWeekday: formats.firstWeekday,
  };
};

const british = {
  day: "30 January",
  dayAndYear: "30 January 2026",
  monthAndYear: "January 2026",
  time: "18:30",
  number: "12,345.6",
  firstWeekday: 1,
};

test("each region has its own formats, with the months in English", () => {
  assert.deepEqual(written("NO"), { ...british, number: "12\u00a0345,6" });
  assert.deepEqual(written("US"), {
    ...british,
    day: "January 30",
    dayAndYear: "January 30, 2026",
    time: "6:30 PM",
    firstWeekday: 7,
  });
  assert.deepEqual(written("DE"), { ...british, number: "12.345,6" });
  assert.deepEqual(written("SA"), { ...british, time: "6:30 pm", firstWeekday: 7 });
});

test("without a region, or with one that cannot be read, the formats are British", () => {
  assert.deepEqual(written(null), british);
  assert.deepEqual(written("not a region"), british);
  assert.deepEqual(written(""), british);
});

test("a region that does not exist gives formats too", () => {
  assert.doesNotThrow(() => written("ZZ"));
});

test("the hours after midnight are written as the clock has them", () => {
  assert.equal(formatsFor("NO").time("00:30"), "00:30");
  assert.equal(formatsFor("NO").time("08:30"), "08:30");
  assert.equal(formatsFor("US").time("00:30"), "12:30 AM");
});

test("a number has no decimals unless they are asked for", () => {
  assert.equal(formatsFor("US").number(12345.6), "12,346");
  assert.equal(formatsFor("US").number(3, 1), "3.0");
});
