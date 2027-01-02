import assert from "node:assert/strict";
import { after, beforeEach, mock, test } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

// The module has runes, so Svelte must compile it. Only what the Trainer answers is made up.
const vite = await createServer({
  configFile: false,
  plugins: [svelte({ configFile: false })],
  server: { middlewareMode: true, hmr: false, ws: false, watch: null },
  appType: "custom",
  logLevel: "error",
});
after(() => vite.close());
const { Exploring, fromEnd, fromLine, fromOpening, gameOver } = await vite.ssrLoadModule("/src/lib/exploring.svelte.ts");
const { engine } = await vite.ssrLoadModule("/src/lib/engine.svelte.ts");
const { help } = await vite.ssrLoadModule("/src/lib/help.svelte.ts");

const START = { pieces: [], lastMove: null };
const AFTER_E4 = { pieces: [], lastMove: { san: "e4", from: "e2", to: "e4", explanation: "" } };
const MOVES = ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6"];
const asMove = (uci) => ({ san: uci, from: uci.slice(0, 2), to: uci.slice(2, 4), explanation: "" });

/** Everybody plays the next of `MOVES`. */
const answers = {
  play_on: ({ moves, judges }) => {
    const next = { move: asMove(MOVES[moves.length]), uci: MOVES[moves.length] };
    return {
      steps: moves.map((uci) => ({ move: asMove(uci), uci, position: { pieces: [], lastMove: asMove(uci) } })),
      turn: moves.length % 2 ? "black" : "white",
      legalMoves: [next.move],
      ended: false,
      white: judges ? 50 : null,
      score: null,
      next: judges ? next : null,
      verdict: null,
      judging: judges ? "engine" : "not-asked",
    };
  },
  opponent_moves: ({ moves }) => ({
    considered: { moves: [{ move: asMove(MOVES[moves.length]), uci: MOVES[moves.length] }], plays: 0 },
    judging: "engine",
    rating: 1300,
  }),
};
globalThis.window = { __TAURI_INTERNALS__: { invoke: async (command, args) => answers[command](args) } };
mock.timers.enable({ apis: ["setTimeout"] });

const setHelp = (change) => {
  help.chosen = { ...help.chosen, complete: { ...help.chosen.complete, ...change } };
};
/** Until the Trainer has answered, and the opponent has had the time to move and has moved. */
async function settle() {
  for (const ms of [0, 5000, 5000]) {
    mock.timers.tick(ms);
    await new Promise(setImmediate);
  }
}
const board = (start) =>
  new Exploring(
    start,
    (error) => {
      throw error;
    },
    () => {},
  );
/** As when the board is first shown. */
async function shown(start) {
  const exploring = board(start);
  exploring.goOn();
  await settle();
  return exploring;
}

beforeEach(() => {
  engine.state = { installed: true };
  setHelp({ opponent: "play", strength: "level", showsOwn: false });
});

for (const strength of ["level", "best"]) {
  test(`the opponent waits at the position chosen in an opening, with ${strength}`, async () => {
    setHelp({ strength });
    const exploring = await shown(fromOpening([START, AFTER_E4], "white"));
    assert.deepEqual(exploring.tried, []);
    assert.equal(exploring.isWaitedFor, true);
    assert.equal(exploring.canMove, true);
    assert.deepEqual(
      exploring.arrows.map(({ move }) => move.to),
      ["e5"],
    );

    exploring.playEngineMove();
    await settle();
    assert.deepEqual(exploring.tried, ["e7e5"]);
  });

  test(`the opponent answers the player's own move from an opening, with ${strength}`, async () => {
    setHelp({ strength });
    for (const [path, side, all] of [
      [[START], "white", ["e2e4", "e7e5"]],
      [[START, AFTER_E4], "black", ["e7e5", "g1f3"]],
    ]) {
      const exploring = await shown(fromOpening(path, side));
      assert.deepEqual(exploring.tried, []);
      exploring.play(asMove(all[0]));
      await settle();
      assert.deepEqual(exploring.tried, all);
    }
  });
}

test("it is told who chose the opponent's moves, and not when nobody could", async (t) => {
  const { opponent_moves } = answers;
  t.after(() => (answers.opponent_moves = opponent_moves));
  const exploring = await shown(fromOpening([START, AFTER_E4], "white"));
  assert.deepEqual(exploring.source, { rating: 1300 });
  answers.opponent_moves = (asked) => ({ ...opponent_moves(asked), rating: null });
  exploring.goOn();
  await settle();
  assert.deepEqual(exploring.source, { rating: null });
  answers.opponent_moves = () => ({ considered: null, judging: "busy", rating: null });
  assert.equal((await shown(fromOpening([START, AFTER_E4], "white"))).source, null);
});

test("the button plays the opponent's move only when the opponent does not move by itself", async () => {
  const exploring = await shown(fromOpening([START, AFTER_E4], "white"));
  assert.equal(exploring.playsForOpponent, true);
  exploring.playEngineMove();
  await settle();
  assert.equal(exploring.playsForOpponent, false);
});

test("White to move waits too where the player has Black", async () => {
  const exploring = await shown(fromOpening([START], "black"));
  assert.deepEqual(exploring.tried, []);
  assert.equal(exploring.isWaitedFor, true);
});

test("the opponent goes on waiting when the Engine is found after the board is shown", async () => {
  engine.state = null;
  const exploring = await shown(fromOpening([START, AFTER_E4], "white"));
  engine.state = { installed: true };
  exploring.goOn();
  await settle();
  assert.deepEqual(exploring.tried, []);
  assert.equal(exploring.isWaitedFor, true);
});

test("only its strength does not make an opponent that waits move", async () => {
  const exploring = await shown(fromOpening([START, AFTER_E4], "white"));
  setHelp({ strength: "best" });
  exploring.goOn();
  await settle();
  assert.deepEqual(exploring.tried, []);

  setHelp({ opponent: "show" });
  exploring.goOn();
  await settle();
  setHelp({ opponent: "play" });
  exploring.goOn();
  await settle();
  assert.deepEqual(exploring.tried, ["e7e5"]);
});

test("the opponent waits all the way back, and moves when the player starts again", async () => {
  const exploring = await shown(fromOpening([START, AFTER_E4], "white"));
  exploring.playEngineMove();
  await settle();
  exploring.takeBack();
  await settle();
  assert.deepEqual(exploring.tried, []);
  assert.equal(exploring.isWaitedFor, true);
  exploring.startAgain();
  await settle();
  assert.deepEqual(exploring.tried, ["e7e5"]);
});

test("the opponent moves at once where a Snapshot or an Exercise is complete", async () => {
  // The position is not read here. White has moved.
  const start = { ...fromEnd(AFTER_E4, "black", "8/8/8/8/8/8/8/8 w - - 0 1") };
  assert.deepEqual((await shown(start)).tried, ["e2e4"]);

  // An Exercise from the player's own game has the board before it is solved, and then the opponent waits.
  const exploring = board(start);
  exploring.explore([], null, false, true);
  await settle();
  assert.deepEqual(exploring.tried, []);
  exploring.goOn();
  await settle();
  assert.deepEqual(exploring.tried, ["e2e4"]);
});

/** For the rest of the test, the Engine is busy, and so is an opponent that is not Maia-3. */
function whileBusy(t, hasMaia) {
  const { play_on, opponent_moves } = answers;
  t.after(() => Object.assign(answers, { play_on, opponent_moves }));
  answers.play_on = (asked) => {
    const answer = play_on(asked);
    return asked.judges ? { ...answer, white: null, next: null, judging: "busy" } : answer;
  };
  if (!hasMaia) answers.opponent_moves = () => ({ considered: null, judging: "busy" });
}

test("Maia-3 goes on playing while the Engine is busy", async (t) => {
  whileBusy(t, true);
  const exploring = await shown(fromOpening([START], "white"));
  exploring.play(asMove("e2e4"));
  await settle();
  assert.deepEqual(exploring.tried, ["e2e4", "e7e5"]);
  assert.equal(exploring.unjudged, "busy");
  assert.equal(exploring.opponentMissing, null);
});

for (const strength of ["level", "best"]) {
  test(`without Maia-3 the player moves for both while the Engine is busy, with ${strength}`, async (t) => {
    whileBusy(t, false);
    setHelp({ strength });
    const exploring = await shown(fromOpening([START], "white"));
    for (const uci of ["e2e4", "e7e5"]) {
      exploring.play(asMove(uci));
      await settle();
      assert.equal(exploring.canMove, true);
      assert.equal(exploring.unjudged, "busy");
    }
    assert.deepEqual(exploring.tried, ["e2e4", "e7e5"]);
  });
}

for (const command of ["opponent_moves", "play_on"]) {
  for (const way of ["takeBack", "leave"]) {
    test(`a late answer from ${command} does not change the board after ${way}`, async (t) => {
      const exploring = await shown(fromOpening([START], "white"));
      const answer = answers[command];
      t.after(() => (answers[command] = answer));
      let reply;
      answers[command] = (asked) =>
        command === "opponent_moves" || asked.judges
          ? new Promise((resolve) => (reply ??= () => resolve(answer(asked))))
          : answer(asked);
      exploring.play(asMove("e2e4"));
      await settle();
      assert.ok(reply);
      exploring[way]();
      await settle();
      const { tried } = exploring;
      answers[command] = answer;
      reply();
      await settle();
      assert.deepEqual(exploring.tried, tried);
      if (way === "takeBack") assert.deepEqual(tried, []);
    });
  }
}

test("the opponent waits where a Line is complete, until the player goes on", async () => {
  const exploring = await shown(fromLine(AFTER_E4, "black", "8/8/8/8/8/8/8/8 w - - 0 1"));
  assert.deepEqual(exploring.tried, []);
  assert.equal(exploring.isWaitedFor, true);
  exploring.startAgain();
  await settle();
  assert.deepEqual(exploring.tried, ["e2e4"]);
});

for (const [side, san, ending] of [
  ["black", "Qh4#", "won"],
  ["white", "Qh4#", "lost"],
  ["white", "Qh4", "drawn"],
]) {
  test(`it is told and heard that a game is ${ending}`, async (t) => {
    const { play_on } = answers;
    t.after(() => (answers.play_on = play_on));
    setHelp({ opponent: "player" });
    const sounds = [];
    const exploring = new Exploring(fromOpening([START], side), assert.ifError, (sound) => sounds.push(sound));
    exploring.goOn();
    await settle();
    assert.equal(gameOver(exploring), null);

    answers.play_on = (asked) => {
      const answer = play_on(asked);
      const steps = answer.steps.map((step) => ({ ...step, position: { pieces: [], lastMove: { ...step.move, san } } }));
      steps.at(-1).move = { ...steps.at(-1).move, san };
      // Black has mated, or there is a draw.
      return { ...answer, steps, turn: "white", ended: true, legalMoves: [], judging: "stored" };
    };
    exploring.play(asMove("e2e4"));
    await settle();
    const { title, isGood, actions } = gameOver(exploring, { label: "Next", act() {} });
    assert.equal(title, { won: "Checkmate – you won", lost: "Checkmate – you lost", drawn: "Draw" }[ending]);
    assert.equal(isGood, ending === "won");
    assert.deepEqual(actions.map(({ label }) => label), ["Back", "Next", "Start again"]);
    assert.equal(sounds.at(-1), "gameEnd");

    answers.play_on = play_on;
    actions.at(-1).act();
    await settle();
    assert.equal(gameOver(exploring), null);
  });
}
