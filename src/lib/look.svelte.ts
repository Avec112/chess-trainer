/** How the board and the pieces look. */
import type { Look } from "./trainer";

/** The folders in public/pieces, with the name of each set. */
export const PIECE_SETS = {
  fjord: "Fjord",
  "fjord-dark": "Fjord Dark",
  arv: "Arv",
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

export type PieceSet = keyof typeof PIECE_SETS;
export type BoardColors = keyof typeof BOARDS;

/** What every board shows. The defaults stay until the player chooses something else. */
export const look = $state<{ pieces: PieceSet; board: BoardColors }>({ pieces: "fjord", board: "green" });

/** Leaves out names this version does not know, such as the empty ones before the player has chosen. */
export function useLook({ pieces, board }: Look) {
  if (Object.hasOwn(PIECE_SETS, pieces)) look.pieces = pieces as PieceSet;
  if (Object.hasOwn(BOARDS, board)) look.board = board as BoardColors;
}
