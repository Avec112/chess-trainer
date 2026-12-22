/** The Trainer's interface as seen from the UI. The rules live in the Rust crate `trainer`. */
import { invoke } from "@tauri-apps/api/core";

export type Side = "white" | "black";
/** Color and kind, such as `wK` or `bN`. */
export type Piece = `${"w" | "b"}${"K" | "Q" | "R" | "B" | "N" | "P"}`;
export type RegisterGroup = "white" | "black-vs-e4" | "black-vs-d4";

/** Why a call to the Trainer failed. */
export type Failure = "newerProgress" | "progress" | "other";

interface OpeningInfo {
  id: string;
  name: string;
  eco: string;
  group: RegisterGroup;
}

export interface OpeningSummary extends OpeningInfo {
  lines: number;
  learnedLines: number;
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

export interface Opening extends OpeningInfo {
  side: Side;
  /** Every move in the Opening once. The first node is the starting position. */
  tree: TreeNode[];
  lines: Line[];
}

export interface SquareMove {
  from: string;
  to: string;
}

export interface LearnView {
  /** The index of `position` in the Line. The starting position is 0. */
  step: number;
  position: Position;
  turn: "player" | "opponent" | "complete";
  /** The move the arrow points out. `null` when the Line is complete. */
  nextMove: PlayedMove | null;
  /** Empty unless it is the player's turn. */
  legalMoves: SquareMove[];
  /** When the Line is complete: the Line to learn next, unless all are learned. */
  nextLine: string | null;
}

export interface MoveResult {
  outcome: { kind: "correct" } | { kind: "takenBack"; attempted: Position } | { kind: "illegal" };
  session: LearnView;
}

export const openings = () => invoke<OpeningSummary[]>("openings");
export const opening = (id: string) => invoke<Opening | null>("opening", { id });
export const learnedLines = () => invoke<string[]>("learned_lines");
export const startLearning = (lineId: string) => invoke<LearnView>("start_learning", { lineId });
export const playMove = ({ from, to }: SquareMove) => invoke<MoveResult>("play_move", { from, to });
export const playOpponentMove = () => invoke<LearnView>("play_opponent_move");
