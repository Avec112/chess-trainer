import assert from "node:assert/strict";
import { test } from "node:test";
import { inTurn, whenFree } from "./inTurn.ts";

const later = (ms = 5) => new Promise((resolve) => setTimeout(resolve, ms));

test("one question at a time, also after one that fails", async () => {
  const log = [];
  const ask = (name, fails = false) =>
    inTurn(async () => {
      log.push(`${name} asked`);
      await later();
      log.push(`${name} answered`);
      if (fails) throw new Error(name);
    });
  const first = ask("a", true);
  const second = ask("b");
  await assert.rejects(first);
  await second;
  assert.deepEqual(log, ["a asked", "a answered", "b asked", "b answered"]);
});

test("it is free when all have their answer, also those that came while waiting", async () => {
  let isInUse = false;
  const ask = () =>
    inTurn(async () => {
      isInUse = true;
      await later();
      isInUse = false;
    });
  ask();
  const free = whenFree().then(() => isInUse);
  ask();
  await later(2);
  ask();
  assert.equal(await free, false);
});
