/** How the app, the board and the pieces look. */
import { MediaQuery } from "svelte/reactivity";
import { text } from "./text";
import type { Look } from "./trainer";

/** The folders in public/pieces, with the name of each set. */
export const PIECE_SETS = {
  arv: "Arv",
  fjord: "Fjord",
  "fjord-dark": "Fjord Dark",
  saga: "Saga",
  lyng: "Lyng",
  siv: "Siv",
  bue: "Bue",
  lun: "Lun",
  dis: "Dis",
  eik: "Eik",
  spir: "Spir",
  varde: "Varde",
  blekk: "Blekk",
  tusj: "Tusj",
  grafitt: "Grafitt",
  riss: "Riss",
  fjaer: "Fjær",
  stift: "Stift",
  fasett: "Fasett",
  prisme: "Prisme",
  borg: "Borg",
  segl: "Segl",
  hird: "Hird",
  skald: "Skald",
  kvad: "Kvad",
  hoffet: "Hoffet",
  pip: "Pip",
  pus: "Pus",
  snop: "Snop",
};

/** The colors of the light and the dark squares. */
export const BOARDS = {
  green: { name: "Green", light: "#ebecd0", dark: "#6f9152" },
  brown: { name: "Brown", light: "#f0d9b5", dark: "#b58863" },
  walnut: { name: "Walnut", light: "#d9b98c", dark: "#80553a" },
  sand: { name: "Sand", light: "#f3ead7", dark: "#c9ad82" },
  blue: { name: "Blue", light: "#dee3e6", dark: "#8ca2ad" },
  teal: { name: "Teal", light: "#e3efec", dark: "#5b9a94" },
  purple: { name: "Purple", light: "#ece6f3", dark: "#8a72ad" },
  rose: { name: "Rose", light: "#f6e6e3", dark: "#c07f7f" },
  gray: { name: "Gray", light: "#dcdcdc", dark: "#8c8c8c" },
};

/** The colors of the app. Each has a dark and a light version in app.css. */
export const THEMES = {
  slate: "Slate",
  midnight: "Midnight",
  forest: "Forest",
  ember: "Ember",
  contrast: "Contrast",
};

export type PieceSet = keyof typeof PIECE_SETS;
export type BoardColors = keyof typeof BOARDS;
export type Theme = keyof typeof THEMES;
/** Whether the theme is dark or light, or follows the player's system. */
export type Mode = keyof typeof text.modes;

/** What the app and every board show. The defaults stay until the player chooses something else. */
export const look = $state<{
  pieces: PieceSet;
  board: BoardColors;
  darkTheme: Theme;
  lightTheme: Theme;
  mode: Mode;
}>({
  pieces: "arv",
  board: "green",
  darkTheme: "slate",
  lightTheme: "slate",
  mode: "dark",
});

/** Leaves out names this version does not know, such as the empty ones before the player has chosen. */
export function useLook({ pieces, board, darkTheme, lightTheme, mode }: Look) {
  if (Object.hasOwn(PIECE_SETS, pieces)) look.pieces = pieces as PieceSet;
  if (Object.hasOwn(BOARDS, board)) look.board = board as BoardColors;
  if (Object.hasOwn(THEMES, darkTheme)) look.darkTheme = darkTheme as Theme;
  if (Object.hasOwn(THEMES, lightTheme)) look.lightTheme = lightTheme as Theme;
  if (Object.hasOwn(text.modes, mode)) look.mode = mode as Mode;
}

const systemIsDark = new MediaQuery("(prefers-color-scheme: dark)");

/** Whether the app is dark or light now. */
export const shownMode = () => (look.mode === "system" ? (systemIsDark.current ? "dark" : "light") : look.mode);

/** The theme shown now, as app.css names it. Dark and light each have their own. */
export const shownTheme = () => `${look[`${shownMode()}Theme`]}-${shownMode()}`;
