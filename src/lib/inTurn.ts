/** The last question to the Engine. One at a time: a second one would find it busy. */
let asking: Promise<unknown> = Promise.resolve();

export function inTurn<T>(ask: () => Promise<T>): Promise<T> {
  const answer = asking.then(ask, ask);
  asking = answer.catch(() => {});
  return answer;
}

/** When every question has its answer, also those asked in the meantime. */
export async function whenFree() {
  let last;
  while (last !== asking) await (last = asking);
}
