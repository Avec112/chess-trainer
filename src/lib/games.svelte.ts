/**
 * The fetch of the player's games. Shared, since it may start by itself, and goes on when the
 * player leaves the page, so that nobody starts another meanwhile.
 */
import * as trainer from "./trainer";

type OnFail = (error: unknown) => void;
type OnProgress = (progress: trainer.GameProgress) => void;

export const games = $state<{
  progress: trainer.GameProgress | "starting" | null;
  /** What went wrong the last time the games of an Account were asked for, by `keyOf`. */
  failures: Record<string, trainer.LookupFailure>;
}>({ progress: null, failures: {} });

export const keyOf = ({ site, username }: trainer.Account) => `${site} ${username}`;

async function run(request: (onprogress: OnProgress) => Promise<trainer.GameLookup[]>, onfail: OnFail) {
  if (games.progress) return;
  games.progress = "starting";
  let isOver = false;
  try {
    const lookups = await request((current) => {
      // A message that comes after the answer must not make the fetch look as if it still goes.
      if (isOver) return;
      games.progress = current;
      delete games.failures[keyOf(current.account)];
    });
    for (const { account, failure } of lookups) if (failure) games.failures[keyOf(account)] = failure;
  } catch (error) {
    onfail(error);
  }
  isOver = true;
  games.progress = null;
}

/** Looks for new games of the Accounts in the Selection. */
export const check = (onfail: OnFail) => run((onprogress) => trainer.checkGames(false, onprogress), onfail);

/** The same for the Accounts that are kept up to date, once a day. Never bothers the player. */
export const checkByItself = () => run((onprogress) => trainer.checkGames(true, onprogress), console.error);

export const fetchOlder = (account: trainer.Account, onfail: OnFail) =>
  run((onprogress) => trainer.fetchOlderGames(account, onprogress), onfail);

/** Looks for new games of one Account, ticked or not. */
export const checkOne = (account: trainer.Account, onfail: OnFail) =>
  run((onprogress) => trainer.checkAccount(account, onprogress), onfail);

export async function cancel(onfail: OnFail) {
  try {
    await trainer.cancelFetching();
  } catch (error) {
    onfail(error);
  }
}
