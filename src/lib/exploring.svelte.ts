/**
 * The moves a player tries from a position, for both Sides in turn, and what the Trainer says about them: a Turning Point,
 * or where a Line, a Snapshot or an Exercise is complete. Nothing of it is stored. One for each position that is shown.
 */
import type { Action, Ending } from "./EndingBar.svelte";
import { hasEngine } from "./engine.svelte";
import { help } from "./help.svelte";
import { inTurn } from "./inTurn";
import { backToOwnTurn, nextStep, numbered, stepOf } from "./notation";
import { afterLastMove, stepSound, type Sound } from "./sound";
import { text } from "./text";
import * as trainer from "./trainer";

/** The lines that are stored are answered at once. Only the Engine takes this long. */
const JUDGING_AFTER_MS = 200;
/** How long the player sees what the opponent considers. */
const CONSIDERING_MS = 1500;

export type View = keyof typeof text.turningPointViews;
export const VIEWS = Object.keys(text.turningPointViews) as View[];

/** Where the player starts to try moves. */
export interface Start {
  position: trainer.Position;
  /** The player's. */
  side: trainer.Side;
  /** The step of the first move tried, counted from the start of the game. */
  firstStep: number;
  ask: (moves: string[], judges: boolean) => Promise<trainer.Explored | null>;
  /** What suggests the moves of an opponent at the player's Level. It judges nothing, so that it can be replaced by itself. */
  askOpponent: (moves: string[]) => Promise<trainer.OpponentMoves | null>;
  /** Whether the positions are judged. Without that there is no help either. */
  isJudged: () => boolean;
  /** Where the choice of help is remembered. */
  place: keyof trainer.PlayOnHelp;
  help: () => trainer.Help;
  /** The moves that a button plays from the position of a Turning Point. */
  views?: Record<View, string[]>;
  /** Whether the opponent waits at first, since the player chose this very position, or should see that a Line ends there. */
  opponentWaits?: boolean;
}

/** `side` is the one the player has when they play on. In an Exercise it may be that of their opponent in the game. */
export const fromTurningPoint = (point: trainer.TurningPointView, side = point.side): Start => ({
  position: point.position,
  side,
  firstStep: stepOf(point.moveNumber, point.side),
  ask: (moves, judges) => trainer.exploreTurningPoint(point.id, moves, judges),
  askOpponent: (moves) => trainer.opponentMoves(point.playOnFrom, moves),
  // The lines that are stored are judged also without the Engine.
  isJudged: () => true,
  place: "turningPoints",
  help: () => help.chosen.turningPoints,
  views: { position: [], played: [point.playedUci], better: [point.bestUci] },
});

const WITHOUT_HELP: trainer.Help = { opponent: "player", strength: "best", showsOwn: false };

const withEngine = {
  isJudged: hasEngine,
  place: "complete" as const,
  help: () => (hasEngine() ? help.chosen.complete : WITHOUT_HELP),
};

/** From the end of a Snapshot or an Exercise, which is also given in FEN. */
export const fromEnd = (position: trainer.Position, side: trainer.Side, fen: string): Start => ({
  position,
  side,
  firstStep: nextStep(fen),
  ask: (moves, judges) => trainer.playOn(fen, moves, judges),
  askOpponent: (moves) => trainer.opponentMoves(fen, moves),
  ...withEngine,
});

/** From the end of a Line. The opponent waits, so that the player sees that it is the end. */
export const fromLine = (...end: Parameters<typeof fromEnd>): Start => ({ ...fromEnd(...end), opponentWaits: true });

const START_OF_GAME = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/** From a position in an Opening. `path` is the positions on the way to it, from the start of the game. */
export function fromOpening(path: trainer.Position[], side: trainer.Side): Start {
  const before = path.flatMap(({ lastMove }) => (lastMove ? [lastMove.from + lastMove.to] : []));
  return {
    position: path[path.length - 1],
    side,
    firstStep: before.length + 1,
    ask: async (moves, judges) => {
      const explored = await trainer.playOn(START_OF_GAME, [...before, ...moves], judges);
      return explored && { ...explored, steps: explored.steps.slice(before.length) };
    },
    askOpponent: (moves) => trainer.opponentMoves(START_OF_GAME, [...before, ...moves]),
    opponentWaits: true,
    ...withEngine,
  };
}

/** For when the player leaves the boards: the Engine runs on between moves, and takes much memory. */
export const quitEngine = (onfail: (error: unknown) => void) => inTurn(trainer.quitEngine).catch(onfail);

/** The board with a piece moved. Castling, en passant and promotion come with the Trainer's answer. */
const moved = ({ pieces }: trainer.Position, { from, to }: trainer.SquareMove): trainer.Position => ({
  pieces: pieces
    .filter(({ square }) => square !== to)
    .map((piece) => (piece.square === from ? { ...piece, square: to } : piece)),
  lastMove: { san: "", from, to, explanation: "" },
});

/** What is told above the board when the game is over there. `next` is what follows, where the page has something. */
export function gameOver({ explored, isWaiting, start, takeBack, startAgain }: Exploring, next?: Action): Ending | null {
  if (isWaiting || !explored?.ended) return null;
  const isMate = explored.steps.at(-1)?.move.san.endsWith("#");
  const isWon = isMate === true && explored.turn !== start.side;
  return {
    title: text.gameOver[isWon ? "won" : isMate ? "lost" : "drawn"],
    isGood: isWon,
    actions: [{ label: text.back, act: takeBack }, ...(next ? [next] : []), { label: text.startAgain, act: startAgain }],
  };
}

export class Exploring {
  readonly start: Start;
  readonly #onfail: (error: unknown) => void;
  readonly #onsound: (sound: Sound) => void;
  /** The moves tried, as the Trainer takes them. */
  tried = $state.raw<string[]>([]);
  /** What the Trainer says about them. About the moves before, while it answers. The bar stays as it was while the Engine judges. */
  explored = $state.raw<trainer.Explored | null>(null);
  /** The board with the move just made, until the Trainer answers with the position. */
  #ahead = $state.raw<trainer.Position | null>(null);
  /** Whether the Trainer has yet to say where the moves lead. It does at once. */
  isWaiting = $state(false);
  /** Whether the Engine has yet to judge the position. The player can go on meanwhile. */
  #isUnjudged = $state(false);
  /** Whether the answer takes so long that the Engine must be at it. */
  isJudging = $state(false);
  /** What the first move tried is. It stays while the line goes on from that move. */
  verdict = $state<trainer.Verdict | null>(null);
  /** The moves an opponent at the player's Level considers, and the index of the one it plays. */
  #considered = $state.raw<{ moves: trainer.ExploredMove[]; plays: number } | null>(null);
  /** Who chose the opponent's last moves at the player's Level: Maia-3 as players with this rating, or Stockfish if it is `null`. */
  source = $state.raw<{ rating: number | null } | null>(null);
  /** Whether the opponent is about to move. Then the player cannot move for it. */
  #isThinking = $state(false);
  /** Whether the opponent does not move by itself: the player has gone all the way back, or a button has led to the position. */
  opponentWaits = $state(false);
  /** Why the opponent does not move, if it should have. Then the player moves for both Sides. */
  opponentMissing = $state<"no-engine" | "busy" | null>(null);
  /** What the player wanted of the opponent the last time `goOn` was called: `null` without the Engine, and `undefined` before the first. */
  #wanted: trainer.Help["opponent"] | null | undefined;
  /** The number of the last line gone to, so that a late answer about another is not used. */
  #asked = 0;
  /** What the Trainer has said about each line tried here, so that taking a move back does not ask the Engine again. */
  readonly #answers = new Map<string, trainer.Explored>();
  /** Whether this one is asking the Engine. It goes on with the line the player has come to. */
  #isAsking = false;
  /** Whether the player has left this board. Then the Engine is not asked about it again. */
  #isLeft = false;
  /** Stops the sound of the end of the game, if it has yet to come. */
  #stopEnd = () => {};

  readonly steps = $derived(this.explored?.steps ?? []);
  /** The Engine's move in the position on the board. Not known while the Trainer answers or the Engine judges. */
  readonly next = $derived(this.isWaiting ? null : (this.explored?.next ?? null));
  /** What the opponent would play, if the player wants to see it and it is to move. */
  readonly #replies = $derived.by(() => {
    const { opponent, strength } = this.start.help();
    if (opponent === "player" || this.isOwnTurn) return [];
    return strength === "level" ? (this.#considered?.moves ?? []) : this.next ? [this.next] : [];
  });
  /** The best move for the player, if they want to see it and are to move. */
  readonly #ownMove = $derived.by(() => (this.isOwnTurn && this.start.help().showsOwn ? this.next : null));
  readonly arrows = $derived(
    this.#ownMove
      ? [{ move: this.#ownMove.move, by: "player" as const }]
      : this.#replies.map(({ move }) => ({ move, by: "opponent" as const })),
  );
  /** What a button plays: the opponent's own choice where it is at the player's Level, and otherwise the best move. */
  readonly engineMove = $derived.by(() => {
    const { opponent, strength } = this.start.help();
    if (this.isOwnTurn || opponent === "player" || strength === "best") return this.next;
    return this.#considered && this.#considered.moves[this.#considered.plays];
  });
  /** Whether the opponent would have moved, had it not waited. */
  readonly isWaitedFor = $derived.by(
    () => this.opponentWaits && this.#isOpponentsTurn && this.start.help().opponent === "play",
  );
  /** Whether the button plays a move for the opponent, which does not move by itself. */
  readonly playsForOpponent = $derived.by(
    () => this.isWaitedFor || (this.#isOpponentsTurn && this.start.help().opponent === "show"),
  );
  readonly canMove = $derived(!this.isWaiting && !this.#isThinking);
  /** Why the position on the board is not judged, if the Engine was needed and could not. */
  readonly unjudged = $derived(
    !this.isWaiting &&
      !this.#isUnjudged &&
      this.explored &&
      !this.explored.ended &&
      (this.explored.judging === "no-engine" || this.explored.judging === "busy")
      ? this.explored.judging
      : null,
  );
  /** What follows the moves tried: how the game ended, or the Engine's move. */
  readonly follows = $derived.by(() => {
    if (this.isWaiting || !this.explored) return "";
    // Only mate is written with the move.
    if (this.explored.ended) return text.lineEnded(this.steps.at(-1)?.move.san.endsWith("#") ?? false);
    const name = (san: string) => numbered(san, this.start.firstStep + this.steps.length);
    if (this.#ownMove) return text.engineExpects(name(this.#ownMove.move.san), true);
    if (this.#replies.length === 0) return "";
    return this.start.help().strength === "level"
      ? text.opponentConsiders(this.#replies.map(({ move }) => move.san))
      : text.engineExpects(name(this.#replies[0].move.san), false);
  });

  constructor(start: Start, onfail: (error: unknown) => void, onsound: (sound: Sound) => void) {
    this.start = start;
    this.#onfail = onfail;
    this.#onsound = onsound;
  }

  get position() {
    return this.#ahead ?? this.steps.at(-1)?.position ?? this.start.position;
  }

  get isOwnTurn() {
    return this.explored?.turn === this.start.side;
  }

  get #isOpponentsTurn() {
    return this.explored !== null && !this.explored.ended && !this.isOwnTurn;
  }

  get #willMove() {
    return this.#isOpponentsTurn && !this.opponentWaits && this.start.help().opponent === "play";
  }

  /** The moves that a button plays from the position of a Turning Point. */
  movesOf(view: View) {
    return this.start.views?.[view] ?? [];
  }

  /** `null`: the Trainer knows no such line, so the board stays as it was. */
  #show(answer: trainer.Explored | null, isHeard = false) {
    const line = (explored: trainer.Explored | null) => explored?.steps.map(({ uci }) => uci).join() ?? "";
    // Not when the board stays as it was.
    if (isHeard && answer && line(answer) !== line(this.explored)) {
      this.#onsound(stepSound(answer.steps.at(-1)?.position ?? this.start.position, this.start.side));
      if (answer.ended) this.#stopEnd = afterLastMove(this.#onsound);
    }
    this.explored = answer;
    // As the Trainer writes the moves, which is how it writes the two that are stored.
    this.tried = (answer?.steps ?? []).map(({ uci }) => uci);
    this.#ahead = null;
    this.isWaiting = false;
    this.#isUnjudged = false;
    this.isJudging = false;
    if (answer && this.tried.length <= 1) this.verdict = answer.verdict;
  }

  /**
   * Goes to a line, and asks the Trainer about it. `position` is what the board shows until it answers.
   * It is heard as the move it comes to, unless `isHeard` says that the board is not this one yet.
   * The opponent then moves if it is its turn, unless it waits.
   */
  async explore(moves: string[], position: trainer.Position | null = null, isHeard = true, opponentWaits = false) {
    const asked = ++this.#asked;
    this.#stopEnd();
    this.#considered = null;
    this.#isThinking = false;
    this.opponentWaits = opponentWaits;
    this.opponentMissing = null;
    // What is said about one first move is not said about another.
    if (moves[0] !== this.tried[0]) this.verdict = null;
    this.tried = moves;
    this.#isUnjudged = false;
    this.isJudging = false;
    try {
      const known = this.#answers.get(moves.join());
      if (known) {
        this.#show(known, isHeard);
        return await this.#letOpponentMove(asked);
      }
      this.#ahead = position;
      this.isWaiting = true;
      const answer = await this.start.ask(moves, false);
      // Not if the player has gone on to another line in the meantime.
      if (asked !== this.#asked || this.#isLeft) return;
      if (answer?.judging === "stored") this.#remember(answer);
      if (!answer || answer.judging === "stored" || !this.start.isJudged()) {
        this.#show(answer ?? this.explored, isHeard);
        return await this.#letOpponentMove(asked);
      }
      const { white = null, score = null } = this.explored ?? {};
      this.#show({ ...answer, white, score }, isHeard);
      this.#isThinking = this.#willMove;
      // At the player's Level, the opponent first: it is quick, and the bar can wait. The best move comes with the judgement.
      const isQuick = this.start.help().strength === "level";
      await Promise.all([isQuick && this.#letOpponentMove(asked), this.#judge()]);
    } catch (error) {
      this.#onfail(error);
    }
  }

  /** Finds what the opponent would play, if the player wants to see it, and then plays it, if they want that too. `asked` is the number of the line on the board. */
  async #letOpponentMove(asked: number) {
    const { opponent, strength } = this.start.help();
    if (opponent === "player" || !this.#isOpponentsTurn) return;
    const line = this.tried;
    const isGone = () => asked !== this.#asked || this.#isLeft;
    this.#isThinking = this.#willMove;
    if (strength === "level") {
      const answer = await inTurn(async () => (isGone() ? null : this.start.askOpponent(line)));
      if (isGone()) return;
      // Without the Engine, a Turning Point still has the lines that are stored.
      this.#considered = answer?.considered ?? (this.next && { moves: [this.next], plays: 0 });
      this.source = this.#considered && { rating: answer?.rating ?? null };
      if (!this.#considered) this.opponentMissing = answer?.judging === "no-engine" ? "no-engine" : "busy";
    }
    // Where there is no best move, it is said that the position is not judged.
    if (!this.engineMove) this.#isThinking = false;
    if (!this.#isThinking) return;
    await new Promise((resolve) => setTimeout(resolve, CONSIDERING_MS));
    if (!isGone()) this.playEngineMove();
  }

  leave() {
    this.#isLeft = true;
    this.#stopEnd();
  }

  /** Asks the Engine about the line on the board, and about the one the player has come to when it answers. */
  async #judge() {
    this.#isUnjudged = true;
    const line = this.tried;
    setTimeout(() => {
      if (this.tried === line && this.#isUnjudged) this.isJudging = true;
    }, JUDGING_AFTER_MS);
    if (this.#isAsking) return;
    this.#isAsking = true;
    try {
      while (this.#isUnjudged && !this.#isLeft) {
        const asked = this.tried;
        const answer = await inTurn(async () => (this.#isLeft ? null : this.start.ask(asked, true)));
        if (this.#isLeft) return;
        // Where the Engine could not judge, it may the next time.
        if (answer?.judging === "engine") this.#remember(answer);
        // The same line may have been gone to again, as when the player changes a switch.
        if (!this.isWaiting && this.tried.join() === asked.join()) {
          this.#show(answer ?? this.explored);
          if (this.start.help().strength === "best") this.#letOpponentMove(this.#asked);
        }
        // What the first move is, is still told if the player went on from it before the Engine was done.
        else if (answer && asked.length === 1 && this.tried[0] === asked[0]) this.verdict = answer.verdict;
      }
    } finally {
      this.#isAsking = false;
    }
  }

  #remember(answer: trainer.Explored) {
    this.#answers.set(answer.steps.map(({ uci }) => uci).join(), answer);
  }

  play = (move: trainer.OwnMove) => {
    const { from, to } = move;
    if (!this.explored?.legalMoves.some((legal) => legal.from === from && legal.to === to)) return;
    this.explore([...this.tried, from + trainer.destination(move)], moved(this.position, { from, to }));
  };

  /** Says whether there was one to play. */
  playEngineMove = () => {
    const { engineMove } = this;
    if (!engineMove) return false;
    this.explore([...this.tried, engineMove.uci], moved(this.position, engineMove.move));
    return true;
  };

  /** Goes to what a button shows, without going on from it. */
  show = (view: View) => this.explore(this.movesOf(view), null, true, true);

  /** When the opponent moves by itself, back to the player's last turn. Says whether there was a move to take back. */
  takeBack = () => {
    const { help, firstStep, side } = this.start;
    const { length } = this.tried;
    if (length === 0) return false;
    const left = help().opponent === "play" ? backToOwnTurn(length, firstStep, side) : length - 1;
    // All the way back, the same move by the opponent would come again at once.
    this.explore(this.tried.slice(0, left), null, true, left === 0);
    return true;
  };

  startAgain = () => this.explore([]);

  /** Shows the line on the board again, as when it is new, the Engine is found, or the player has changed what the opponent does. */
  goOn = () => {
    const before = this.#wanted;
    this.#wanted = this.start.isJudged() ? this.start.help().opponent : null;
    // An opponent that waits goes on waiting until the player changes what it does, and not only its strength.
    const isSame = before === null || before === this.#wanted;
    const waits = before === undefined ? this.start.opponentWaits : isSame && this.opponentWaits;
    return this.explore(this.tried, this.#ahead, false, waits);
  };
}
