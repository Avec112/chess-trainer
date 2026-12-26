import type { Position } from "./trainer";

/**
 * Plays the app's sounds. Uses Web Audio, because WebKitGTK cannot play an
 * `<audio>` element from Tauri's own protocol.
 */
const FILES = {
  move: "/sounds/move.wav",
  capture: "/sounds/capture.wav",
  wrongMove: "/sounds/wrong-move.wav",
};

export type Sound = keyof typeof FILES;

/** The sound of the last move. Standard notation marks a capture with an x. */
export const moveSound = ({ lastMove }: Position): Sound => (lastMove?.san.includes("x") ? "capture" : "move");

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
