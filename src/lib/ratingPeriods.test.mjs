import assert from "node:assert/strict";
import { test } from "node:test";
import { changeIn, clockTime, drawn, marks, periodsOf, withChanges } from "./ratingPeriods.ts";

const games = [
  ["2025-08-01T13:55", 549],
  ["2026-12-23T21:00", 607],
  ["2026-12-23T21:21", 645],
  ["2026-12-31T05:23", 608],
  ["2026-12-31T11:39", 641],
  ["2026-12-31T11:51", 673],
  ["2026-12-31T12:30", 704],
  ["2026-12-31T13:09", 675],
].map(([at, rating]) => ({ time: clockTime(at), rating }));
const now = clockTime("2026-12-31T14:13");
const midnight = clockTime("2026-12-31T00:00");

const at = (time) => new Date(time).toISOString().slice(0, 16);
const written = (points) => points.map(({ time, rating }) => [at(time), rating]);

test("each period has its change, and those beyond the first game are left out", () => {
  assert.deepEqual(
    periodsOf(games, now).map(({ period, change }) => [period, change]),
    [
      ["today", 30],
      ["week", 30],
      ["month", 126],
      ["threeMonths", 126],
      ["sixMonths", 126],
      ["thisYear", 126],
      ["year", 126],
      ["max", 126],
    ],
  );
});

test("a month before the last day of a month is in the month before", () => {
  const from = Object.fromEntries(periodsOf(games, now).map((it) => [it.period, at(it.from)]));
  assert.deepEqual(from, {
    today: "2026-12-31T00:00",
    week: "2026-12-24T14:13",
    month: "2026-11-30T14:13",
    threeMonths: "2026-09-30T14:13",
    sixMonths: "2026-06-30T14:13",
    thisYear: "2026-01-01T00:00",
    year: "2025-12-31T14:13",
    max: "2025-08-01T13:55",
  });
});

test("every game is a point when there is room, and the rating stands still through a break", () => {
  const { points, line } = drawn(games, midnight, now, 1000);
  assert.deepEqual(points, games.slice(3));
  assert.deepEqual(written(line), [
    ["2026-12-31T00:00", 645],
    ["2026-12-31T05:23", 645],
    ["2026-12-31T05:23", 608],
    ["2026-12-31T11:39", 641],
    ["2026-12-31T11:51", 673],
    ["2026-12-31T12:30", 704],
    ["2026-12-31T13:09", 675],
    ["2026-12-31T14:13", 675],
  ]);
});

test("without room, the last game in each part is left", () => {
  const { points } = drawn(games, midnight, now, 2);
  assert.deepEqual(points.map(({ rating }) => rating), [608, 675]);
});

test("a period without games is a flat line", () => {
  const [from, to] = [clockTime("2026-12-25T00:00"), clockTime("2026-12-26T00:00")];
  const { points, line } = drawn(games, from, to, 100);
  assert.deepEqual(points, []);
  assert.deepEqual(written(line), [
    ["2026-12-25T00:00", 645],
    ["2026-12-26T00:00", 645],
  ]);
  assert.equal(changeIn(games, from, to), 0);
});

test("each game has its change from the game before, also when not all are drawn", () => {
  const changed = withChanges(games);
  assert.deepEqual(
    changed.map(({ change }) => change),
    [null, 58, 38, -37, 33, 32, 31, -29],
  );
  assert.deepEqual(
    drawn(changed, midnight, now, 2).points.map(({ change }) => change),
    [-37, -29],
  );
});

test("one game is enough", () => {
  const one = games.slice(-1);
  assert.deepEqual(
    periodsOf(one, now).map(({ period, change }) => [period, change]),
    [
      ["today", 0],
      ["thisYear", 0],
      ["max", 0],
    ],
  );
  assert.deepEqual(drawn(one, one[0].time, one[0].time, 100).points, one);
});

test("ten thousand games give no more points than there is room for", () => {
  const many = Array.from({ length: 10000 }, (_, hour) => ({ time: hour * 3600_000, rating: 1000 + (hour % 50) }));
  const last = many[many.length - 1];
  const { points } = drawn(many, 0, last.time, 300);
  assert.ok(points.length <= 300);
  assert.equal(points[points.length - 1], last);
});

test("the marks are round and few", () => {
  const marked = (from, to, most) => marks(from, to, most).map(({ time, unit }) => [at(time), unit]);
  assert.deepEqual(marked(midnight, now, 6), [
    ["2026-12-31T00:00", "hour"],
    ["2026-12-31T03:00", "hour"],
    ["2026-12-31T06:00", "hour"],
    ["2026-12-31T09:00", "hour"],
    ["2026-12-31T12:00", "hour"],
  ]);
  assert.deepEqual(
    marked(clockTime("2026-11-30T14:13"), now, 6),
    ["01", "08", "15", "22", "29"].map((day) => [`2026-12-${day}T00:00`, "day"]),
  );
  assert.deepEqual(
    marked(clockTime("2016-03-01T00:00"), now, 6),
    [2018, 2020, 2022, 2024, 2026].map((year) => [`${year}-01-01T00:00`, "year"]),
  );
  assert.deepEqual(marks(now, now, 6), []);
  // Over more days than one, midnight tells which day it is.
  assert.deepEqual(marked(clockTime("2026-12-30T00:00"), now, 6), [
    ["2026-12-30T00:00", "day"],
    ["2026-12-30T12:00", "hour"],
    ["2026-12-31T00:00", "day"],
    ["2026-12-31T12:00", "hour"],
  ]);
});
