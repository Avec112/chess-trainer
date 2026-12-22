/** The Trainer's interface as seen from the UI. The rules live in the Rust crate `trainer`. */
import { invoke } from "@tauri-apps/api/core";

export type Side = "white" | "black";
/** Color and kind, such as `wK` or `bN`. */
export type Piece = `${"w" | "b"}${"K" | "Q" | "R" | "B" | "N" | "P"}`;
export type RegisterGroup = "white" | "black-vs-e4" | "black-vs-d4";

export interface OpeningSummary {
  id: string;
  name: string;
  eco: string;
  group: RegisterGroup;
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

export interface TreeNode {
  position: Position;
  /** Indexes in the tree of the moves that can follow. */
  children: number[];
}

export interface Line {
  id: string;
  name: string;
  /** Indexes in the tree, from the starting position to the end of the Line. */
  path: number[];
}

export interface Opening extends OpeningSummary {
  side: Side;
  /** Every move in the Opening once. The first node is the starting position. */
  tree: TreeNode[];
  lines: Line[];
}

export const openings = () => invoke<OpeningSummary[]>("openings");
export const opening = (id: string) => invoke<Opening | null>("opening", { id });
