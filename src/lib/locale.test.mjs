import assert from "node:assert/strict";
import { test } from "node:test";
import { formatsFor, regions } from "./locale.ts";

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

test("the marks on a scale are short", () => {
  const short = (region) => {
    const { shortDay, shortDayAndYear, shortMonth } = formatsFor(region);
    return [shortDay("2026-01-30"), shortDayAndYear("2026-01-30"), shortMonth("2026-01")];
  };
  assert.deepEqual(short("NO"), ["30 Jan", "30 Jan 2026", "Jan 2026"]);
  assert.deepEqual(short("US"), ["Jan 30", "Jan 30, 2026", "Jan 2026"]);
});

test("every month has three letters when it is short", () => {
  for (const region of ["NO", "US"])
    for (let month = 1; month <= 12; month++) {
      const written = formatsFor(region).shortMonth(`2026-${String(month).padStart(2, "0")}`);
      assert.match(written, /^[A-Z][a-z]{2} 2026$/);
    }
});

test("a number has no decimals unless they are asked for", () => {
  const { number } = formatsFor("US");
  assert.equal(number(12345.6), "12,346");
  assert.equal(number(3, 1), "3.0");
  assert.equal(number(3), "3");
});

test("the regions to choose from are the countries, each of them once", () => {
  const all = regions();
  const codes = all.map(({ code }) => code);
  const names = all.map(({ name }) => name);
  for (const country of [
    { code: "NO", name: "Norway" },
    { code: "US", name: "United States" },
    { code: "EG", name: "Egypt" },
  ]) {
    assert.deepEqual(all.find(({ code }) => code === country.code), country);
  }
  assert.equal(new Set(names).size, names.length);
  assert.deepEqual(names, names.toSorted(new Intl.Collator("en").compare));
  const leftOut = "AN BU CS DD DY FX HV NH RH SU TP UK VD YD YU ZR EU EZ QO UN XA XB ZZ".split(" ");
  assert.deepEqual(leftOut.filter((code) => codes.includes(code)), []);
  for (const code of codes) assert.doesNotThrow(() => written(code), code);
});
