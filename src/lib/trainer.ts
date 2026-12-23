/** The Trainer's interface as seen from the UI. The rules live in the Rust crate `trainer`. */
import { Channel, invoke } from "@tauri-apps/api/core";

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
  dueLines: number;
}

/** What the player can do today. */
export interface StartScreen {
  dueLines: number;
  learnedLines: number;
  /** The days until a Line is Due again, when none are Due today. */
  nextDueInDays: number | null;
  /** `opening` and `line` are ids. `null` when every Line is learned. */
  lineToLearn: { opening: string; line: string; name: string } | null;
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
  /** The address of an article for players who want to read more. */
  article: string;
  side: Side;
  /** Every move in the Opening once. The first node is the starting position. */
  tree: TreeNode[];
  lines: Line[];
}

export interface SquareMove {
  from: string;
  to: string;
}

export type Mode = "learn" | "practice";

export interface SessionView {
  mode: Mode;
  /** The id of the Opening. */
  opening: string;
  /**
   * The id of the Line. `null` while it is a secret, in Practice of an Opening
   * or of all Due Lines, until the Line is complete.
   */
  line: string | null;
  /** The index of `position` in the Line. The starting position is 0. */
  step: number;
  position: Position;
  turn: "player" | "opponent" | "complete";
  /**
   * The move the arrow points out. `null` when the Line is complete, and in
   * Practice until the player has made enough Wrong Moves in the position.
   */
  nextMove: PlayedMove | null;
  /** The square of the piece to move, as a hint in Practice. */
  highlight: string | null;
  /** Empty unless it is the player's turn. */
  legalMoves: SquareMove[];
  /** When the Line is complete in Learn: the Line to learn next, unless all are learned. */
  nextLine: string | null;
  /** Wrong Moves so far in this round of the Line. Always 0 in Learn. */
  wrongMoves: number;
  /** When the Line is complete: the days until it is Due. 0 or less if it is Due already. */
  returnsInDays: number | null;
  /**
   * In a session with all Due Lines: how many are left after this one,
   * including Lines that return because of a Wrong Move.
   */
  dueLinesLeft: number | null;
  /** Whether the completed Line returns later in the same session, because of a Wrong Move. */
  returnsThisSession: boolean;
}

export interface MoveResult {
  outcome:
    | { kind: "correct" }
    | { kind: "takenBack"; attempted: Position }
    /** `otherOpenings` names the other Openings where the move is correct here. */
    | { kind: "wrongMove"; attempted: Position; otherOpenings: string[] }
    | { kind: "illegal" };
  session: SessionView;
}

export const openings = () => invoke<OpeningSummary[]>("openings");
export const opening = (id: string) => invoke<Opening | null>("opening", { id });
/** Opens the Opening's article in the browser. */
export const openArticle = (openingId: string) => invoke<void>("open_article", { openingId });
export const learnedLines = () => invoke<string[]>("learned_lines");
export const soundOn = () => invoke<boolean>("sound_on");
export const setSoundOn = (on: boolean) => invoke<void>("set_sound_on", { on });
/** Whether the app may look for newer versions of itself. */
export const updateChecksOn = () => invoke<boolean>("update_checks_on");
export const setUpdateChecksOn = (on: boolean) => invoke<void>("set_update_checks_on", { on });
/**
 * Looks for a newer version if it is time to, and returns its number.
 * `null` if there is none, it is not time, or GitHub could not be reached.
 */
export const checkForUpdate = () => invoke<string | null>("check_for_update");
/** Installs the version found last and restarts the app. Only returns if that fails. */
export const installUpdate = (onProgress: (percent: number) => void) =>
  invoke<void>("install_update", { onProgress: new Channel(onProgress) });
/** Opens the page with all packages in the browser. */
export const openDownloadPage = () => invoke<void>("open_download_page");
/** Removes all training progress and ends any session. Settings are kept. */
export const resetProgress = () => invoke<void>("reset_progress");
export const startLearning = (lineId: string) => invoke<SessionView>("start_learning", { lineId });
export const dueLines = () => invoke<string[]>("due_lines");
export const startScreen = () => invoke<StartScreen>("start_screen");
/** Starts in Learn instead if the Line is not Learned. */
export const startPractice = (lineId: string) => invoke<SessionView>("start_practice", { lineId });
/** Practises a random Learned Line. Starts in Learn instead if the Opening has none. */
export const startOpeningPractice = (openingId: string) =>
  invoke<SessionView>("start_opening_practice", { openingId });
/** Practises all Due Lines. `null` if nothing is Due. */
export const startDuePractice = () => invoke<SessionView | null>("start_due_practice");
/** Goes on to the next Due Line. `null` after the last one. */
export const nextDueLine = () => invoke<SessionView | null>("next_due_line");
export const playMove = ({ from, to }: SquareMove) => invoke<MoveResult>("play_move", { from, to });
export const playOpponentMove = () => invoke<SessionView>("play_opponent_move");
