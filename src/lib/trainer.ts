/** The Trainer's interface as seen from the UI. The rules live in the Rust crate `trainer`. */
import { invoke } from "@tauri-apps/api/core";

export type Side = "white" | "black";
/** Color and kind, such as `wK` or `bN`. */
export type Piece = `${"w" | "b"}${"K" | "Q" | "R" | "B" | "N" | "P"}`;
export type RegisterGroup = "white" | "black-vs-e4" | "black-vs-d4";

export interface OpeningSummary {
  name: string;
  eco: string;
  side: Side;
  group: RegisterGroup;
  lines: { id: string; name: string }[];
}

export interface PlayedMove {
  san: string;
  from: string;
  to: string;
  explanation: string;
}

export interface Position {
  pieces: { piece: Piece; square: string }[];
  lastMove: PlayedMove | null;
}

export interface LineView {
  id: string;
  name: string;
  opening: string;
  side: Side;
  positions: Position[];
}

export const openings = () => invoke<OpeningSummary[]>("openings");
export const line = (id: string) => invoke<LineView | null>("line", { id });
