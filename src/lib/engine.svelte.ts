/**
 * The Engine: whether the player has it, the fetch of it, and its run through their games.
 * Also Maia-3, which is fetched in the same way.
 * Shared, so that Settings and the page with Turning Points cannot start two fetches,
 * and both go on when the player leaves the page.
 */
import { games, keyOf } from "./games.svelte";
import { whenFree } from "./inTurn";
import * as trainer from "./trainer";

type OnFail = (error: unknown) => void;

export const engine = $state<{
  /** `null` until the app has answered. */
  state: trainer.EngineState | null;
  /** How far the fetch has come. `null` when there is none. */
  percent: number | null;
  /** What went wrong in the last fetch. */
  failure: trainer.EngineFailure | null;
}>({ state: null, percent: null, failure: null });

export const maia = $state<{
  state: trainer.MaiaState | null;
  percent: number | null;
  failure: trainer.EngineFailure | null;
}>({ state: null, percent: null, failure: null });

export const run = $state<{
  progress: trainer.GoingThrough | "starting" | null;
  /** How the last run went. */
  result: trainer.GoneThrough | null;
  wasCancelled: boolean;
  /** Whether the player has been on the page with Turning Points since it ended. Until then the menu tells how it went. */
  isSeen: boolean;
}>({ progress: null, result: null, wasCancelled: false, isSeen: true });

/** A run looks for new games first. */
export const isRunFetching = () => run.progress === "starting" || run.progress?.games === 0;

export async function refreshEngine(onfail: OnFail) {
  try {
    engine.state = await trainer.engine();
  } catch (error) {
    onfail(error);
  }
}

export async function fetchEngine(onfail: OnFail) {
  if (engine.percent !== null) return;
  engine.percent = 0;
  engine.failure = null;
  try {
    engine.failure = await trainer.fetchEngine((percent) => {
      engine.percent = percent;
    });
  } catch (error) {
    onfail(error);
  }
  engine.percent = null;
  await refreshEngine(onfail);
}

export async function refreshMaia(onfail: OnFail) {
  try {
    maia.state = await trainer.maia();
  } catch (error) {
    onfail(error);
  }
}

export async function fetchMaia(onfail: OnFail) {
  if (maia.percent !== null) return;
  maia.percent = 0;
  maia.failure = null;
  try {
    maia.failure = await trainer.fetchMaia((percent) => {
      maia.percent = percent;
    });
  } catch (error) {
    onfail(error);
  }
  maia.percent = null;
  await refreshMaia(onfail);
}

export async function removeMaia(onfail: OnFail) {
  try {
    await trainer.removeMaia();
  } catch (error) {
    onfail(error);
  }
  await refreshMaia(onfail);
}

export async function removeEngine(onfail: OnFail) {
  // The run needs the program.
  if (run.progress) return;
  try {
    await trainer.removeEngine();
  } catch (error) {
    onfail(error);
  }
  await refreshEngine(onfail);
}

export async function setEngineCores(cores: number, onfail: OnFail) {
  try {
    await trainer.setEngineCores(cores);
  } catch (error) {
    onfail(error);
  }
  await refreshEngine(onfail);
}

/** Whether the Engine is on the computer. */
export const hasEngine = () => engine.state?.installed === true;

export async function goThroughGames(onfail: OnFail) {
  if (run.progress) return;
  run.progress = "starting";
  run.result = null;
  run.wasCancelled = false;
  let isOver = false;
  try {
    // It may still judge a position on a board the player has just left, and a run cannot start then.
    await whenFree();
    if (run.wasCancelled) {
      run.progress = null;
      return;
    }
    const result = await trainer.goThroughGames((current) => {
      // A message that comes after the answer must not make the run look as if it still goes.
      if (!isOver) run.progress = current;
    });
    // First, so that the page with Turning Points can say that it is seen.
    run.isSeen = false;
    run.result = result;
    // It looked for new games too, so what Your Games says of an earlier fetch may be over.
    for (const { account, failure } of result.lookups) {
      if (failure) games.failures[keyOf(account)] = failure;
      else delete games.failures[keyOf(account)];
    }
  } catch (error) {
    onfail(error);
  }
  isOver = true;
  run.progress = null;
  // The program may be gone. Then the player is offered to download it again.
  await refreshEngine(onfail);
}

export async function cancelGoingThrough(onfail: OnFail) {
  run.wasCancelled = true;
  try {
    await trainer.cancelGoingThrough();
  } catch (error) {
    onfail(error);
  }
}
