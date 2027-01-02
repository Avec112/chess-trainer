/** The Trainer's interface as seen from the UI. The rules live in the Rust crate `trainer`. */
import { Channel, invoke } from "@tauri-apps/api/core";

export type Side = "white" | "black";
/** Color and kind, such as `wK` or `bN`. */
export type Piece = `${"w" | "b"}${"K" | "Q" | "R" | "B" | "N" | "P"}`;
export type RegisterGroup = "white" | "black-vs-e4" | "black-vs-d4" | "black-vs-other";

/** The strength of the opponents the player expects. */
export type Level = "beginner" | "improving" | "experienced";

/** How much the player wants to learn. */
export type Amount = "follow-level" | "a-little" | "more" | "everything";

/** The id of the Opening the player learns against 1. e4 in the course. */
export type AgainstE4 = "scandinavian-defense" | "caro-kann-defense";

/** How hard an Opening is to learn, in the words of the one who assessed it. */
export type LearningCurve = "easy" | "easy-to-medium" | "moderate" | "moderate-to-high" | "high" | "easy-to-start";

export type Site = "lichess" | "chess-com";

/** A name the player uses on a site. */
export interface Account {
  site: Site;
  username: string;
}

/** How long the players have to think, as the site names the kind of game. */
export type Speed = "bullet" | "blitz" | "rapid" | "classical" | "daily";

/** Which games the player has chosen for Turning Points. */
export interface Selection {
  /** The ticked ones. */
  accounts: Account[];
  speeds: Speed[];
  /** A month is written `2024-03`. `null` is no limit. */
  fromMonth: string | null;
  toMonth: string | null;
}

/** Why an Account has no rating to show, or its games were not fetched. */
export type LookupFailure = "unknownAccount" | "noRating" | "tooManyRequests" | "noConnection" | "site";

/** What a site says about one Account. Has either a rating or a failure. */
export interface Lookup {
  account: Account;
  rating: { speed: "blitz" | "rapid"; value: number; level: Level; isUncertain: boolean } | null;
  failure: LookupFailure | null;
}

export interface LevelSearch {
  lookups: Lookup[];
  /** `null` when no Account has a rating. */
  suggestion: { level: Level; isUncertain: boolean } | null;
}

/** How far the search for games has come. */
export interface GameProgress {
  account: Account;
  games: number;
  /** About how many it stops after. `null` for a check, which takes all that are new. */
  mostGames: number | null;
}

/** How it went for one Account. */
export interface GameLookup {
  account: Account;
  failure: LookupFailure | null;
}

/** An Account in the question about looking for new games. */
export interface AskedAccount {
  account: Account;
  /** Before the player answers. */
  isTicked: boolean;
}

/** What is kept of the games of an Account. */
export interface KeptAccount {
  account: Account;
  /** In the unbroken period up to the last check, at every Speed. */
  games: number;
  /** The first day of that period, `2026-01-30`. `null` until fetched. */
  keptFrom: string | null;
  /** `null` until fetched, and if the clock has been set back since. */
  checkedDaysAgo: number | null;
  isKeptUpToDate: boolean;
  /** Whether the site may have games from before `keptFrom`. */
  canFetchOlder: boolean;
  /** Whole minutes until `checkGames` asks for its games again, 0 if it does now. */
  checkOpensIn: number;
  /** The same for `fetchOlderGames`. */
  olderOpensIn: number;
}

/** The report on the games of the Selection, and what is kept. */
export interface YourGames {
  /** Every Account, ticked in the Selection or not. */
  accounts: KeptAccount[];
  selection: Selection;
  /** The first month with games of the ticked Accounts. `null` until it is known. */
  firstMonth: string | null;
  thisMonth: string;
  report: GameReport;
}

/** What the player's games tell them. The lists have the most frequent first. */
export interface GameReport {
  games: number;
  /** Whether there are enough games to give advice. */
  hasAdvice: boolean;
  advice: OpeningAdvice[];
  /** Openings the player has started to learn, but that never occur. */
  lessImportant: { id: string; name: string }[];
  openings: OpeningInGames[];
}

/** Something that is worth training. */
export type OpeningAdvice =
  /** An Opening in the app whose Lines the player often leaves. `lineToLearn` is `null` if there is something to practise. */
  | {
      kind: "taught";
      id: string;
      name: string;
      games: number;
      left: number;
      moveNumber: number;
      lineToLearn: string | null;
    }
  /** An opening the app lacks for that Side. `ofGames` are all games with it. */
  | { kind: "missing"; name: string; side: Side; games: number; ofGames: number; taughtFor: Side | null };

export interface Results {
  won: number;
  drawn: number;
  lost: number;
}

export interface OpeningInGames {
  /** `null` if the app lacks the opening for this Side. */
  id: string | null;
  name: string;
  side: Side;
  group: RegisterGroup;
  /** The other Side, if the app has the opening for that one only. */
  taughtFor: Side | null;
  games: number;
  /** Games where the player left the Lines first. */
  leftByPlayer: number;
  leftByOpponent: number;
  results: Results;
  /** `null` when there are too few games to tell. */
  scorePercent: number | null;
}

/** How a game ended, whoever won. `left`: one of the players left. `other`: also every draw. */
export type Ending = "checkmate" | "resignation" | "time" | "left" | "other";

/** Whether a difference is more than chance. */
export type Change = "better" | "looksBetter" | "noClearChange" | "looksLower" | "lower";

/** Whether the player has become better since they began to train. A day is written `2026-01-30`. */
export interface Dashboard {
  /** The day the player began to train. */
  beganOn: string;
  today: string;
  /** Every Account, as in Your Games. */
  accounts: KeptAccount[];
  /** `null` without an Account. */
  shown: ShownGames | null;
  /** What is chosen to focus on first, in that order, and then what was trained most in the last 30 days. */
  trained: Trained[];
  /** Those with training, the oldest first. */
  trainedDays: TrainedDay[];
  /** `null` if no games are kept. */
  played: Played | null;
  /** `null` if nothing was timed in the last 30 days. */
  split: Split | null;
  focus: Focus;
  /** From Monday to Sunday. Empty without a plan. */
  plannedDays: PlannedDay[];
}

/** A day of the week the player plans to train. */
export interface PlannedDay {
  /** 1 is Monday, and 7 is Sunday, in every region. */
  weekday: number;
  /** `18:30`, where the player is. `null` if they chose no time. */
  time: string | null;
}

export const MOST_CHOSEN = 3;

/** What the player can choose to focus on. */
export type FocusItem = { kind: "opening"; id: string } | { kind: "motif"; motif: Motif };

/** In the order chosen or turned down. */
export interface FocusChoices {
  chosen: TrainedIn[];
  turnedDown: TrainedIn[];
}

/** The Focus as Today shows it. */
export interface Focus {
  chosen: InFocus[];
  /** At most two, or three when nothing is chosen. The first matters most. */
  recommended: Recommended[];
  /** Until the shown Account and Speed have enough games to steer this. Also without an Account. */
  gamesNeeded: GamesNeeded | null;
}

export interface GamesNeeded {
  have: number;
  need: number;
}

export interface InFocus {
  what: TrainedIn;
  /** Lines learned of those the Amount suggests, or Exercises solved of all at the Level. */
  done: number;
  of: number;
  next: TrainNext;
  /** What the games or the training say about it now, as when it is recommended. */
  reason: Reason | null;
}

export interface Recommended {
  what: TrainedIn;
  next: TrainNext;
  reason: Reason;
}

/** What the button of something in Focus does. */
export type TrainNext =
  | { kind: "learn"; lineId: string }
  | { kind: "practice" }
  | { kind: "exercises"; isStarted: boolean }
  /** Nothing to ask before then. */
  | { kind: "returns"; inDays: number }
  | { kind: "noExercises" };

export type Reason =
  /** The player often leaves the Lines of the Opening first. `sinceBegan`: only games since then are counted. */
  | { kind: "leftTheLines"; left: number; games: number; sinceBegan: boolean }
  /** It returns in Turning Points. If not `missed`, the player allowed it. */
  | { kind: "comesBack"; gain: Gain; missed: boolean; games: number; ofGames: number }
  /** Of the latest Exercises with the Motif. */
  | { kind: "rightFirstTime"; right: number; of: number }
  | { kind: "course" }
  /** After the course. */
  | { kind: "nextOpening" };

/** What was completed on a day, each time it was. */
export interface TrainedDay {
  day: string;
  lines: number;
  snapshots: number;
  exercises: number;
}

/** The days with games of any Account at any Speed. */
export interface Played {
  /** The oldest first. */
  days: PlayedDay[];
  /**
   * Days outside of `from` to `to` may have games that are not fetched, and so
   * may those two days.
   */
  from: string;
  to: string;
}

export interface PlayedDay {
  day: string;
  games: number;
}

/** How the time of the last 30 days was split, in milliseconds. */
export interface Split {
  /** Lines and Snapshots. */
  openings: number;
  /** Those of every Motif but Turning points from your games. */
  exercises: number;
  yourGames: number;
}

/** How something the player trains goes now, and how it went before, in the games of all Accounts and Speeds. */
export interface Trained {
  what: TrainedIn;
  standing: TrainedStanding;
}

export type TrainedIn =
  | { kind: "opening"; id: string; name: string; side: Side }
  /** Never `your-games` in `Dashboard.trained`. */
  | { kind: "motif"; motif: Motif };

export type TrainedStanding =
  /** Games since the Opening was learned, or different Exercises. */
  | { kind: "waiting"; have: number; need: number }
  /** An Opening with too few games from before. */
  | { kind: "onlyNow"; now: Share }
  /** `change` is never one of the "Looks" words. */
  | { kind: "compared"; before: Share; now: Share; change: Change };

/** For an Opening, the games where the player did not leave the Lines first. For a Motif, the Exercises right on the first try. */
export interface Share {
  right: number;
  of: number;
}

/** The games of one Account at one Speed, since ratings cannot be added together. */
export interface ShownGames {
  account: Account;
  /** `null` if no games are kept. */
  speed: Speed | null;
  /** Those with kept games. */
  speeds: Speed[];
  /** `null` if no games are kept. */
  answer: Progressed | null;
  /** `null` if no game has a rating. */
  rating: RatingChange | null;
  /** After each game with a rating, the oldest first. */
  ratings: RatingPoint[];
  /** Since `beganOn`. `null` with fewer than 20 games. */
  since: GameCharts | null;
  all: GameCharts;
}

export interface GameCharts {
  /** Those that can be read, as in Your Games. */
  games: number;
  /** The five most played, the most frequent first. */
  openings: OpeningInGames[];
  /** All the rest, also games without a name for the opening. `null` if there are none. */
  other: Results | null;
  /** The most frequent first, without those that never happened. */
  losses: Loss[];
}

export interface Loss {
  ending: Ending;
  games: number;
}

/** `nothingBefore`: too few games from before the player began, so waiting does not help. */
export type Progressed =
  | { kind: "nothingBefore"; games: number; of: number }
  | { kind: "tooEarly"; games: number; of: number }
  | { kind: "compared"; change: Change; before: number; since: number };

export interface RatingChange {
  /** The last before `beganOn`, or the first since if there is none. */
  before: number;
  now: number;
  /** Since `beganOn`, also those without a rating. */
  games: number;
}

export interface RatingPoint {
  /** When the game ended, where the player is: `2026-12-31T12:30`. */
  at: string;
  rating: number;
}

/** A position where the player's games leave the Lines. */
export interface LeftPosition {
  /** Identifies the position. */
  position: string;
  moveNumber: number;
  /** The most frequent first. */
  played: { san: string; games: number }[];
  lineMove: string;
  /** The id of a Line through the position. */
  line: string;
  /** The index of the position in that Line. */
  step: number;
  learned: boolean;
}

export interface FromGames {
  /** When the Accounts of the Selection were checked, the one that waited longest. `null` if none was. */
  lookedUpDaysAgo: number | null;
  positions: LeftPosition[];
}

/** Why a call to the Trainer failed. */
export type Failure = "newerProgress" | "progress" | "other";

interface OpeningInfo {
  id: string;
  name: string;
  eco: string;
  group: RegisterGroup;
}

export interface OpeningSummary extends OpeningInfo {
  /** The Opening's place in the starter course, counted from 1. Openings may share a place. */
  courseNumber: number | null;
  lines: number;
  /** How many Lines the app suggests at the player's Level and Amount. */
  suggestedLines: number;
  /** How many of the suggested Lines are learned. */
  learnedSuggested: number;
  learnedLines: number;
  dueLines: number;
  /** Whether the page folds the Opening away, since it is for a higher Level. */
  isFolded: boolean;
  /** The lowest Level it suits. `null` for an answer to particular moves, or if the sources say nothing about it. */
  suits: Level | null;
  /** The moves it answers. `null` for an Opening to choose first. */
  answers: string | null;
}

/** An Opening that matches a search. */
export interface SearchResult {
  /** The id of the Opening. */
  opening: string;
  /** The index of the Line that matches. `null` if the Opening itself does. */
  line: number | null;
}

/** What the player can do today. */
export interface StartScreen {
  dueLines: number;
  /** The missed Exercises that have returned. */
  dueExercises: number;
  learnedLines: number;
  /** The days until a Line is Due again, when none are Due today. */
  nextDueInDays: number | null;
  /** `null` when everything the app suggests at the present Amount is learned. */
  lineToLearn: LineToLearn | null;
  /** Whether Lines are Learned in several Openings, so that Snapshots from them can be mixed. */
  mixedSnapshots: boolean;
}

/** A Line the app suggests to learn. */
export interface LineToLearn {
  /** The id of the Opening. */
  opening: string;
  /** Lines in different Openings may have the same name. */
  openingName: string;
  /** The id of the Line. */
  line: string;
  name: string;
  /** Whether the player has learned the first part of the Line already. */
  isRest: boolean;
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

/** What a named author at Take Take Take says about an Opening. */
export interface Assessment {
  author: string;
  learningCurve: LearningCurve;
  /** The lowest and the highest rating the Opening suits. */
  ratings: [number, number];
  /** The address of the assessment. */
  page: string;
}

export interface Recommendation {
  /** The name of the source. */
  source: string;
  /** The address of the recommendation. */
  page: string;
}

export interface Opening extends OpeningInfo {
  /** What the Opening is about. */
  description: string;
  assessment: Assessment | null;
  /** The sources that recommend the Opening for beginners. */
  recommendations: Recommendation[];
  /** The name those sources use, when it says something else than ours. */
  recommendedAs: string | null;
  /** The address of an article for players who want to read more. */
  article: string;
  side: Side;
  /** Where in the path of the first Line the Opening's typical position is. */
  shows: number;
  /** Every move in the Opening once. The first node is the starting position. */
  tree: TreeNode[];
  lines: Line[];
}

/** A move in the tree of all Openings for a Side. The first node is the starting position. */
export interface MoveNode {
  /** Explained as in the first Opening with the move. */
  position: Position;
  /** The index of the node before. `null` for the starting position. */
  parent: number | null;
  /** Indexes of the moves that can follow. */
  children: number[];
  /** The ids of the Openings that go through it. */
  openings: string[];
  /** How often, from 0 to 1, the move is played. Without the Levels where it is not known. */
  shares: Partial<Record<Level, number>>;
}

/** How to show the moves of an Opening to a player at one Level. */
export interface Guide {
  /** Every opponent reply in the tree. Replies to the same position are in display order. */
  replies: Reply[];
  /** All Lines, in the order the tree shows them. */
  lines: LineGuide[];
  /** The ids of all Lines, in the order to learn them. */
  learningOrder: string[];
  /** How many of them the app suggests. Those come first in the order. */
  suggestedLines: number;
}

/** What the player has done with a Line. */
export interface LineGuide {
  id: string;
  learned: boolean;
  due: boolean;
  /** Whether the player has learned the first part, and the Line has become longer. */
  hasRest: boolean;
}

export interface Reply {
  /** The index in the tree. */
  node: number;
  /** Whether to tell a beginner that no other reply is played more often. */
  mostCommon: boolean;
  /** How many of 100 opponents play it. `null` for a beginner, and when too few games are counted. */
  percent: number | null;
}

export interface SquareMove {
  from: string;
  to: string;
}

/** What a pawn can become, as the Trainer writes it. */
export type Promotion = "q" | "n" | "r" | "b";

/** A move the player makes. `promotion` is there when a pawn reaches the last rank. */
export interface OwnMove extends SquareMove {
  promotion?: Promotion;
}

/** Where the piece goes and what it becomes, such as `e8n`. */
export const destination = ({ to, promotion }: OwnMove) => to + (promotion ?? "");

export type Mode = "learn" | "practice" | "snapshot";

/** How far the player is in a session with Snapshots or Exercises. */
export interface Progress {
  /** Counted from 1. `null` when the task has returned after a Wrong Move. */
  number: number | null;
  /** How many different tasks the session has. */
  total: number;
  /** How many follow after this one, including those that return. */
  left: number;
  rightFirstTry: number;
  /** Whether the player should not be told which Opening or Motif this is yet. */
  originIsSecret: boolean;
}

export interface SessionView {
  mode: Mode;
  /** The id of the Opening. */
  opening: string;
  /**
   * The id of the Line. `null` while it is a secret, in Practice of an Opening
   * or of all Due Lines, until the Line is complete. Always `null` for a Snapshot.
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
  /** The position in FEN, for the player who goes on from it. `null` until the Line is complete, and if the game is over. */
  playOnFrom: string | null;
  /** When the Line is complete in Learn: what to learn next in the Opening, if anything is left. */
  nextLine: LineToLearn | null;
  /** Only in a session with Snapshots. */
  snapshot: Progress | null;
  /** Wrong Moves so far in this round of the Line. Always 0 in Learn. */
  wrongMoves: number;
  /** When the Line is complete: the days until it is Due. 0 or less if it is Due already. */
  returnsInDays: number | null;
  /**
   * In a session with all Due Lines: how many are left after this one,
   * including Lines that return because of a Wrong Move.
   */
  dueLinesLeft: number | null;
  /** How many of those return because of a Wrong Move. */
  dueLinesToRepeat: number;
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

/** The Motifs where the player wins a piece. */
export const TACTICS = ["fork", "pin", "skewer", "discovered-attack"] as const;
export type Tactic = (typeof TACTICS)[number];
/** What an Exercise trains. `your-games` are the player's own Turning Points, with no Packs and no examples. */
export type Motif = "mate-in-one" | "mate-in-two" | "defend-against-mate" | Tactic | "your-games";

export const isTactic = (motif: Motif): motif is Tactic => (TACTICS as readonly Motif[]).includes(motif);

export interface ExercisesScreen {
  motifs: MotifSummary[];
  /** Whether several Motifs are started, so that they can be mixed, and one of them has something to ask today. */
  mixedExercises: boolean;
  /** How long the player has to wait before fetching a Pack. `null` when they may. */
  fetchOpensInMinutes: number | null;
}

export interface MotifSummary {
  motif: Motif;
  total: number;
  /** How many of them came in Packs. */
  fetched: number;
  /** `null` when all are fetched. */
  nextPack: NextPack | null;
  /** How many are done: right on the first try, or each time they returned after a miss. */
  solved: number;
  /** How many were missed and have returned. */
  due: number;
  /** The days until an Exercise returns, when there is nothing to ask today. */
  returnsInDays: number | null;
  /** Whether the player has tried an Exercise with the Motif. If not, the examples come first. */
  isStarted: boolean;
}

/** The Pack of Exercises the player can fetch next. */
export interface NextPack {
  exercises: number;
  /** The size of the file. */
  bytes: number;
  /** Whether few Exercises are left to solve. */
  isRecommended: boolean;
}

/** Why a Pack was not fetched. `site`: the answer was not the right file. */
export type PackFailure = "noConnection" | "site";

/** How a piece hangs together with the others, by the way the pieces move. */
export interface Relation {
  piece: Piece;
  square: string;
  /** The squares of the enemy pieces it attacks, and of its own that it defends. */
  attacks: string[];
  defends: string[];
  attackedBy: number;
  /** Always 0 for a king. */
  defendedBy: number;
}

/** What happens to the player. */
export type Outcome = "win" | "even" | "lose";

/** A piece that can be taken, where the player tells what it leads to. All that is won or lost is the player's. */
export interface ExchangeTask {
  id: string;
  /** The player's. */
  side: Side;
  /** Whether the player takes. Otherwise the piece is theirs, and the opponent does. */
  attacks: boolean;
  fen: string;
  position: Position;
  /** The square of the piece. */
  square: string;
  /** The squares of the pieces that attack it, and of those that defend it. */
  attackers: string[];
  defenders: string[];
  outcome: Outcome;
  /** What happens when all of them take, the cheapest first. */
  exchange: Exchange;
}

/** The captures with what the player wins by each, below 0 when the opponent takes, and the sum. */
export interface Exchange {
  steps: { position: Position; gain: number }[];
  total: number;
}

/** A solved Exercise that shows the player how a Motif works. */
export interface Example {
  name: string;
  side: Side;
  /**
   * The opponent's threat, if the Motif is about one, and then one for each move of the solution,
   * the opponent's replies included.
   */
  steps: ExampleStep[];
}

export interface ExampleStep {
  position: Position;
  /** Whose move it is. A threat is a mate by the opponent that the player has to stop. */
  kind: "player" | "opponent" | "threat";
  /** The move to point out, with an explanation. */
  nextMove: PlayedMove;
}

export interface ExerciseView {
  /** `null` while it is secret, in a session that mixes Motifs. */
  motif: Motif | null;
  side: Side;
  position: Position;
  turn: SessionView["turn"];
  /** The move the arrow points out. `null` until the player has made enough Wrong Moves, or asks for it. */
  nextMove: PlayedMove | null;
  /** The square of the piece to move, as a hint. */
  highlight: string | null;
  /** Empty unless it is the player's turn. */
  legalMoves: SquareMove[];
  /** The position in FEN, for the player who goes on from it. `null` until the Exercise is complete, and if the game is over. */
  playOnFrom: string | null;
  /** In the whole Exercise. */
  wrongMoves: number;
  /** How many moves the player has left to find. */
  movesLeft: number;
  progress: Progress;
  /** What happened in the player's own game, if the Exercise is made from one. `null` while the Motif is secret. */
  inGame: PlayedInGame | null;
}

/** What happened in the player's own game, where an Exercise is made from it. */
export interface PlayedInGame {
  /** Whether the player finds a better move than the one they played, or the opponent's answer to it. */
  kind: "better" | "answer";
  /** The Side the player had in the game. */
  side: Side;
  /** The move the player played. */
  san: string;
  moveNumber: number;
  /** The day the game ended, such as `2026-12-27`. */
  day: string;
  /** The Turning Point it is made from, as `exploreTurningPoint` takes it. */
  turningPoint: number;
  /** The moves from the position of the Turning Point to where the Exercise starts, written as `e2e4`. */
  before: string[];
}

export interface ExerciseResult {
  outcome: MoveResult["outcome"];
  /** The position after the opponent's mate, if a Wrong Move did not stop it. */
  allowedMate: Position | null;
  exercise: ExerciseView;
}

/** What there was to gain at a Turning Point. `piece`: a piece or a pawn that could be taken. */
export type Gain = "mate-in-one" | "mate-in-two" | Tactic | "piece";

/** How a chance of winning is put into words. */
export type Outlook = "winning" | "better" | "even" | "worse" | "losing";

/** A move in one of the player's own games that left them a much lower chance of winning than the best move. */
export interface TurningPointView {
  id: number;
  /** The day the game ended, such as `2026-12-27`. */
  day: string;
  /** The Side the player had. */
  side: Side;
  moveNumber: number;
  /** Whether it is a chance the player missed. If not, the move cost something. */
  missed: boolean;
  /** `null` when the rules of chess cannot tell what was there. */
  gain: Gain | null;
  /** Before the player's move, with the opponent's last move. */
  position: Position;
  /** The same in FEN, as `playOn` takes it. */
  playOnFrom: string;
  /** The move the player played. */
  played: PlayedMove;
  /** The same move as `exploreTurningPoint` takes it. */
  playedUci: string;
  /** The opponent's best answer to it. `null` if the move ended the game. */
  answer: PlayedMove | null;
  /** The move the Engine prefers. */
  best: PlayedMove;
  bestUci: string;
  /** The player's chance with the best move. */
  before: Outlook;
  /** The same after the move they played. */
  after: Outlook;
}

/** What the first move tried at a Turning Point is. `costs`: another move that leaves a much lower chance than the best one. `holds`: one that does not. */
export type Verdict = "played" | "best" | "costs" | "holds";

/**
 * The Engine's score of a position, as White sees it. `pawns`: in hundredths of a pawn, above 0 when White is ahead.
 * `mate`: the moves until mate, above 0 when White mates.
 */
export type Score = { pawns: number } | { mate: number };

/** Who is ahead by a score, as far as its one decimal tells. `null` when it is level. */
export function leaderOf(score: Score): Side | null {
  const lead = "mate" in score ? score.mate : Math.sign(score.pawns) * Math.round(Math.abs(score.pawns) / 10);
  if (lead === 0) return null;
  return lead > 0 ? "white" : "black";
}

/** A move, and the same as `exploreTurningPoint` takes it. */
export interface ExploredMove {
  move: PlayedMove;
  uci: string;
}

/** The help the player wants when they play on. */
export interface Help {
  /** `player`: they move for both Sides. `show`: the opponent's moves are pointed out. `play`: one of them is played too. */
  opponent: "player" | "show" | "play";
  /** `level`: as suits the player's Level. */
  strength: "level" | "best";
  /** Whether the best move is pointed out when the player is to move. */
  showsOwn: boolean;
}

/** `complete`: after a Line, a Snapshot or an Exercise, and in an Opening. `turningPoints`: also for the Exercises made from them. */
export type PlayOnHelp = Record<"complete" | "turningPoints", Help>;

/** The opponent's move when the player plays on. */
export interface OpponentMoves {
  /** One to three moves, and the index of the one it plays. `null` unless `judging` is `engine`. */
  considered: { moves: ExploredMove[]; plays: number } | null;
  /** Why there are none, as in `Explored`. */
  judging: "engine" | "no-engine" | "busy";
  /** That of the players Maia-3 played like. `null` if it was not Maia-3 that chose. */
  rating: number | null;
}

/** Where the player has come by trying moves, from a Turning Point or with `playOn`. Nothing of it is stored. */
export interface Explored {
  /** One for each move tried, for both Sides in turn, with the position after it. */
  steps: { move: PlayedMove; uci: string; position: Position }[];
  /** Who is to move after them. */
  turn: Side;
  /** Empty when the game is over. */
  legalMoves: SquareMove[];
  /** By mate, stalemate or a draw by the rules. */
  ended: boolean;
  /** White's chance of winning, from 0 to 100. `null` when the position is not judged. */
  white: number | null;
  /** `null` also when the game is over, and at a Turning Point that was stored before scores were. */
  score: Score | null;
  /** The Engine's move. `null` when the position is not judged, or the game is over. */
  next: ExploredMove | null;
  /** About the first move, while it is the only one. `null` also when it could not be judged. */
  verdict: Verdict | null;
  /** Where the judgement comes from, or why there is none: the Engine is not on the computer, it is in use, or nobody asked. */
  judging: "stored" | "engine" | "no-engine" | "busy" | "not-asked";
}

/** Something that returns in the player's games, and what to train for it. */
export interface Advice {
  gain: Gain;
  /** Whether the player missed it. If not, they allowed it. */
  missed: boolean;
  /** The games it was in. */
  games: number;
  /** The games it was looked for in. */
  ofGames: number;
  train: Motif;
}

export interface TurningPointsScreen {
  /** All else here is about the games it chooses. */
  selection: Selection;
  /** The earliest month a ticked Account has a game in, as far as it is known. */
  firstMonth: string | null;
  /** The month it is where the player is. */
  thisMonth: string;
  /** The games that are gone through, of those chosen. */
  games: number;
  /** The day the first of them ended, such as `2026-12-03`. `null` with no games. */
  firstDay: string | null;
  lastDay: string | null;
  /** At most three, the most frequent first. */
  advice: Advice[];
  /** Those of the newest game first. */
  turningPoints: TurningPointView[];
  /** Whether those with no `gain` are shown at once. If not, the player asks for them. */
  showsUnnamed: boolean;
  /** The Exercises made from the Turning Points. */
  exercises: MotifSummary;
}

export interface EngineState {
  /** Whether there is an Engine for this kind of computer. */
  available: boolean;
  installed: boolean;
  /** The size of the file to fetch. */
  megabytes: number;
  /** How long the player has to wait before fetching it. `null` when they may. */
  opensInMinutes: number | null;
  /** How many threads the computer has. The texts call them cores. */
  threads: number;
  /** How many of them a run uses now. One of `steps`. */
  cores: number;
  /** What the player can choose between, the fewest first. Never empty. */
  steps: number[];
}

/** Maia-3, which plays as people with a rating do. It runs on every kind of computer. */
export type MaiaState = Pick<EngineState, "installed" | "megabytes" | "opensInMinutes">;

/** Why the Engine or Maia-3 was not fetched. `file`: it was not the right file, or could not be stored. `waiting`: the wait is not over, or the Engine is in use. */
export type EngineFailure = "no-connection" | "site" | "file" | "waiting";

/** How far the run through the games has come. */
export interface GoingThrough {
  account: Account;
  /** Counted from 1. */
  game: number;
  /** 0 while the games of the Account are being fetched. */
  games: number;
  /** How far the Engine has come within the game: `step` of `steps`. Both are 0 until it has begun on it. */
  step: number;
  steps: number;
  /** For the games of this Account. `null` until one of them is done. */
  secondsLeft: number | null;
}

/** How the run through the games went. What was done is stored. */
export interface GoneThrough {
  /** One for each Account. */
  lookups: GameLookup[];
  /** Whether the Engine did not start, or gave up. */
  engineFailed: boolean;
  /** How many games were gone through. */
  games: number;
  /** How many Turning Points it found that the page shows at the player's Level. */
  turningPoints: number;
  /** The Accounts where Chess.com has more months in the period to fetch the next time, with the oldest month fetched. */
  limits: { account: Account; month: string }[];
}

/** The names of the piece set, the board, the themes for dark and for light, and the mode. Empty until the player chooses. */
export interface Look {
  pieces: string;
  board: string;
  darkTheme: string;
  lightTheme: string;
  mode: string;
}

export const openings = () => invoke<OpeningSummary[]>("openings");
/** Finds Openings by name, ECO code, the name of a Line or the first moves. */
export const search = (query: string) => invoke<SearchResult[]>("search", { query });
export const opening = (id: string) => invoke<Opening | null>("opening", { id });
/** Follows the player's Level, Amount and progress. */
export const openingTree = (side: Side) => invoke<MoveNode[]>("opening_tree", { side });
export const guide = (openingId: string) => invoke<Guide>("guide", { openingId });
/** Opens a page the Opening links to in the browser. */
export const openPage = (openingId: string, address: string) =>
  invoke<void>("open_page", { openingId, address });
/** Opens a page that one of our texts links to in the browser. */
export const openTextPage = (address: string) => invoke<void>("open_text_page", { address });
export const soundOn = () => invoke<boolean>("sound_on");
export const setSoundOn = (on: boolean) => invoke<void>("set_sound_on", { on });
export const look = () => invoke<Look>("look");
export const setLook = (look: Look) => invoke<void>("set_look", { look });
/** Whether the app may look for newer versions of itself. */
export const updateChecksOn = () => invoke<boolean>("update_checks_on");
export const setUpdateChecksOn = (on: boolean) => invoke<void>("set_update_checks_on", { on });
/** The version whose news the player read last. Empty if they have read none. */
export const newsRead = () => invoke<string>("news_read");
export const setNewsRead = (version: string) => invoke<void>("set_news_read", { version });
export const level = () => invoke<Level>("level");
export const setLevel = (level: Level) => invoke<void>("set_level", { level });
export const amount = () => invoke<Amount>("amount");
export const setAmount = (amount: Amount) => invoke<void>("set_amount", { amount });
export const againstE4 = () => invoke<AgainstE4>("against_e4");
export const setAgainstE4 = (opening: AgainstE4) => invoke<void>("set_against_e4", { opening });
export const accounts = () => invoke<Account[]>("accounts");
/** Returns whether the sites allow such a username. If not, nothing is added. */
export const addAccount = ({ site, username }: Account) => invoke<boolean>("add_account", { site, username });
export const removeAccount = ({ site, username }: Account) => invoke<void>("remove_account", { site, username });
/** Whether the app looks for new games of an Account by itself. */
export const setKeptUpToDate = (account: Account, on: boolean) => invoke<void>("set_kept_up_to_date", { account, on });
/** The question to those who upgrade: which Accounts to look for new games of. `null` when it is answered. */
export const checkQuestion = () => invoke<AskedAccount[] | null>("check_question");
export const answerCheckQuestion = (ticked: Account[]) => invoke<void>("answer_check_question", { ticked });
/** Asks the sites for the ratings of all Accounts. */
export const findLevel = () => invoke<LevelSearch>("find_level");
/** What the kept games of the Selection say. Asks no site. */
export const yourGames = () => invoke<YourGames>("your_games");
/**
 * Looks for new games: `byItself` of the Accounts that are kept up to date and not tried today, otherwise of those in the Selection.
 * Those not reached before it is cancelled are left out. One that is checked too soon again is not asked for, which is no failure.
 */
export const checkGames = (byItself: boolean, onProgress: (progress: GameProgress) => void) =>
  invoke<GameLookup[]>("check_games", { byItself, onProgress: new Channel(onProgress) });
/** Fetches the games of an Account from before those that are kept. */
export const fetchOlderGames = (account: Account, onProgress: (progress: GameProgress) => void) =>
  invoke<GameLookup[]>("fetch_older_games", { account, onProgress: new Channel(onProgress) });
/** Looks for new games of one Account, ticked or not. One that is checked too soon again is not asked for. */
export const checkAccount = (account: Account, onProgress: (progress: GameProgress) => void) =>
  invoke<GameLookup[]>("check_account", { account, onProgress: new Channel(onProgress) });
/** Stops `checkGames`, `checkAccount` or `fetchOlderGames`. What is complete is kept. */
export const cancelFetching = () => invoke<void>("cancel_fetching");
export const dashboard = () => invoke<Dashboard>("dashboard");
/** Remembers what the player chose to see. Without a Speed, the one with the most games. */
export const setShown = (account: Account, speed: Speed | null) => invoke<void>("set_shown", { account, speed });
export const focus = () => invoke<FocusChoices>("focus");
/** `false`, and nothing is changed, when three others are chosen. */
export const chooseFocus = (item: FocusItem) => invoke<boolean>("choose_focus", { item });
/** Also takes it out of what is chosen. */
export const turnDown = (item: FocusItem) => invoke<void>("turn_down", { item });
/** Neither chosen nor turned down. */
export const forgetFocus = (item: FocusItem) => invoke<void>("forget_focus", { item });
/** Replaces the whole plan. No days is no plan. */
export const setPlannedDays = (days: PlannedDay[]) => invoke<void>("set_planned_days", { days });
/** Removes all training progress and ends any session. Settings are kept. */
export const resetProgress = () => invoke<void>("reset_progress");
export const startLearning = (lineId: string) => invoke<SessionView>("start_learning", { lineId });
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
/** Asks for single moves from the Learned Lines in an Opening, or from all of them mixed. `null` if there are none. */
export const startSnapshots = (openingId: string | null) =>
  invoke<SessionView | null>("start_snapshots", { openingId });
/** Where the kept games of the Selection leave the Lines of an Opening. Asks no site. */
export const fromGames = (openingId: string) => invoke<FromGames>("from_games", { openingId });
/** Asks for the Learned positions that `fromGames` shows. `null` if there are none. */
export const startSnapshotsFromGames = (openingId: string) =>
  invoke<SessionView | null>("start_snapshots_from_games", { openingId });
/** Goes on to the next Snapshot. `null` after the last one. */
export const nextSnapshot = () => invoke<SessionView | null>("next_snapshot");
/** `millis` is the time since the player saw the position. */
export const playSnapshotMove = (move: OwnMove, millis: number) =>
  invoke<MoveResult>("play_snapshot_move", { from: move.from, to: destination(move), millis });
/** What there is to train besides the Openings, at the player's Level. */
export const exercisesScreen = () => invoke<ExercisesScreen>("exercises_screen");
export const examples = (motif: Motif) => invoke<Example[]>("examples", { motif });
/** One for each piece, as it is or as it would be after a move. */
export const relations = (pieces: Position["pieces"], after: SquareMove | null) =>
  invoke<Relation[] | null>("relations", { pieces, after });
/** Ten tasks where one piece takes and one takes back. The player attacks in the first half, and then defends. */
export const tradeTasks = () => invoke<ExchangeTask[]>("trade_tasks");
/** The captures when the pieces on these squares take in this order. `null` if they cannot. */
export const exchangeInOrder = ({ fen, square, attacks }: ExchangeTask, order: string[]) =>
  invoke<Exchange | null>("exchange_in_order", { fen, square, order, attacks });
/** Ten tasks for counting. The player attacks in the first half, and then defends. */
export const exchangeTasks = () => invoke<ExchangeTask[]>("exchange_tasks");
/** Fetches and stores the next Pack. Returns what went wrong, if anything did. */
export const fetchPack = (motif: Motif) => invoke<PackFailure | null>("fetch_pack", { motif });
/** Mixes the Motifs the player has started if `motif` is `null`. `null` if there is nothing to ask today. */
export const startExercises = (motif: Motif | null) => invoke<ExerciseView | null>("start_exercises", { motif });
/** Only the missed ones that have returned, from all Motifs. `null` if there are none. */
export const startDueExercises = () => invoke<ExerciseView | null>("start_due_exercises");
/** Goes on to the next Exercise. `null` after the last one. */
export const nextExercise = () => invoke<ExerciseView | null>("next_exercise");
/** `millis` is how long the player has thought about the whole Exercise. */
export const playExerciseMove = (move: OwnMove, millis: number) =>
  invoke<ExerciseResult>("play_exercise_move", { from: move.from, to: destination(move), millis });
export const playExerciseReply = () => invoke<ExerciseView>("play_exercise_reply");
/** Points out the move to find at once. It counts as a Wrong Move, so the Exercise returns. */
export const showExerciseMove = (millis: number) => invoke<ExerciseView>("show_exercise_move", { millis });
/** The region of the operating system, such as `NO` or `150`. `null` if it has none. */
export const systemRegion = () => invoke<string | null>("system_region");
/** The region the player chose instead. Empty if they follow the computer. */
export const chosenRegion = () => invoke<string>("chosen_region");
export const setChosenRegion = (region: string) => invoke<void>("set_chosen_region", { region });
export const engine = () => invoke<EngineState>("engine");
/** Fetches the Engine to the player's computer, and tells how many percent are done. Returns what went wrong, if anything did. */
export const fetchEngine = (onProgress: (percent: number) => void) =>
  invoke<EngineFailure | null>("fetch_engine", { onProgress: new Channel(onProgress) });
export const removeEngine = () => invoke<void>("remove_engine");
export const maia = () => invoke<MaiaState>("maia");
/** As `fetchEngine`. */
export const fetchMaia = (onProgress: (percent: number) => void) =>
  invoke<EngineFailure | null>("fetch_maia", { onProgress: new Channel(onProgress) });
export const removeMaia = () => invoke<void>("remove_maia");
/** How many cores a run may use. Counts from the next game of a run that goes on. */
export const setEngineCores = (cores: number) => invoke<void>("set_engine_cores", { cores });
/** The Turning Points found so far. Asks no site and no Engine. */
export const turningPoints = () => invoke<TurningPointsScreen>("turning_points");
/** `false`, and nothing is stored, if the period makes no sense. */
export const setSelection = (selection: Selection) => invoke<boolean>("set_selection", { selection });
/** Looks for new games, and lets the Engine judge the newest of the Selection that are not gone through. The kept ones are gone through also when a site failed. Ends early if it is cancelled. */
export const goThroughGames = (onProgress: (progress: GoingThrough) => void) =>
  invoke<GoneThrough>("go_through_games", { onProgress: new Channel(onProgress) });
export const cancelGoingThrough = () => invoke<void>("cancel_going_through");
/**
 * Plays `moves` from the position of a Turning Point, written as `e2e4`, and as `e7e8n` for a pawn that becomes a knight.
 * Off the lines that are stored, the Engine judges the position, which takes a moment. `null` if a move is not legal.
 * Without `judges` the answer comes at once, and is not judged unless its `judging` is `stored`.
 */
export const exploreTurningPoint = (id: number, moves: string[], judges: boolean) =>
  invoke<Explored | null>("explore_turning_point", { id, moves, judges });
/** The Engine that judges the moves tried runs on until this is called. The next move that needs it starts it again. */
export const quitEngine = () => invoke<void>("quit_engine");
export const playMove = (move: OwnMove) =>
  invoke<MoveResult>("play_move", { from: move.from, to: destination(move) });
export const playOpponentMove = () => invoke<SessionView>("play_opponent_move");
/** Plays `moves` from a position in FEN. They and `judges` are as for `exploreTurningPoint`. Nothing is stored. `null` if it or a move is not legal. */
export const playOn = (start: string, moves: string[], judges: boolean) =>
  invoke<Explored | null>("play_on", { start, moves, judges });
/** The help the player wants when they play on. */
export const playOnHelp = () => invoke<PlayOnHelp>("play_on_help");
export const setPlayOnHelp = (help: PlayOnHelp) => invoke<void>("set_play_on_help", { help });
/** What the opponent considers after `moves` from a position in FEN. `null` if the game is over, or it or a move is not legal. */
export const opponentMoves = (start: string, moves: string[]) =>
  invoke<OpponentMoves | null>("opponent_moves", { start, moves });
