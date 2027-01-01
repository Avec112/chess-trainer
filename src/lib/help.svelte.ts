/** The help the player wants when they play on. Shared, so that it is the same on every board. */
import * as trainer from "./trainer";

type OnFail = (error: unknown) => void;

export const help = $state<{ chosen: trainer.PlayOnHelp }>({
  // As the Trainer has it at first, until it has answered.
  chosen: {
    complete: { opponent: "play", strength: "level", showsOwn: false },
    turningPoints: { opponent: "show", strength: "best", showsOwn: false },
  },
});

export async function loadHelp(onfail: OnFail) {
  try {
    help.chosen = await trainer.playOnHelp();
  } catch (error) {
    onfail(error);
  }
}

export async function changeHelp(place: keyof trainer.PlayOnHelp, change: Partial<trainer.Help>, onfail: OnFail) {
  // At once, so that the next change starts from this one.
  help.chosen = { ...help.chosen, [place]: { ...help.chosen[place], ...change } };
  try {
    await trainer.setPlayOnHelp(help.chosen);
  } catch (error) {
    onfail(error);
  }
}
