import type { Position, Side } from "./trainer";

/**
 * Plays the app's sounds. Uses Web Audio, because WebKitGTK cannot play an
 * `<audio>` element from Tauri's own protocol.
 */
const FILES = {
  moveSelf: "/sounds/move-self.wav",
  moveOpponent: "/sounds/move-opponent.wav",
  moveCheck: "/sounds/move-check.wav",
  castle: "/sounds/castle.wav",
  promote: "/sounds/promote.wav",
  gameStart: "/sounds/game-start.wav",
  gameEnd: "/sounds/game-end.wav",
  capture: "/sounds/capture.wav",
  wrongMove: "/sounds/wrong-move.wav",
};

export type Sound = keyof typeof FILES;

/** Play one cue even when a promotion or check also captures a piece. */
export function moveSound({ lastMove }: Position, mover: "self" | "opponent"): Sound {
  const san = lastMove?.san ?? "";
  if (san.includes("=")) return "promote";
  if (san.endsWith("+") || san.endsWith("#")) return "moveCheck";
  if (san.startsWith("O-O")) return "castle";
  if (san.includes("x")) return "capture";
  return mover === "self" ? "moveSelf" : "moveOpponent";
}

/**
 * The cue for a position the player steps to, on a board seen from `side`: the move that led to it,
 * so that going through moves sounds like playing them, back as well as forward.
 */
export function stepSound(position: Position, side: Side): Sound {
  const mover = position.pieces.find(({ square }) => square === position.lastMove?.to)?.piece[0];
  return moveSound(position, mover === side[0] ? "self" : "opponent");
}

/** Leave room for the last move and cancel if the player has already left. */
export function afterLastMove(onsound: (sound: Sound) => void) {
  const timer = setTimeout(() => onsound("gameEnd"), 450);
  return () => clearTimeout(timer);
}

let context: AudioContext | undefined;
const loaded = new Map<Sound, Promise<AudioBuffer>>();

async function load(context: AudioContext, sound: Sound) {
  const response = await fetch(FILES[sound]);
  return context.decodeAudioData(await response.arrayBuffer());
}

/** Never fails: training goes on without sound if the computer cannot play it. */
export async function playSound(sound: Sound) {
  try {
    context ??= new AudioContext();
    // The web view may suspend audio until the player has clicked something.
    if (context.state === "suspended") await context.resume();
    let buffer = loaded.get(sound);
    if (!buffer) {
      buffer = load(context, sound);
      loaded.set(sound, buffer);
    }
    const source = context.createBufferSource();
    source.buffer = await buffer;
    source.connect(context.destination);
    source.start();
  } catch (error) {
    // Try to load it again next time.
    loaded.delete(sound);
    console.error(error);
  }
}
