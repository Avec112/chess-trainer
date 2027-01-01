/**
 * The moves a player tries from a position, for both Sides in turn, and what the Trainer says about them: a Turning Point,
 * or where a Line, a Snapshot or an Exercise is complete. Nothing of it is stored. One for each position that is shown.
 */
import { playsOpponent } from "./engine.svelte";
import { backToOwnTurn, nextStep, numbered, stepOf } from "./notation";
import { stepSound, type Sound } from "./sound";
import { text } from "./text";
import * as trainer from "./trainer";

/** The lines that are stored are answered at once. Only the Engine takes this long. */
const JUDGING_AFTER_MS = 200;
/** How long the player sees what the opponent considers. */
const CONSIDERING_MS = 1500;

export type View = keyof typeof text.turningPointViews;
export const VIEWS = Object.keys(text.turningPointViews) as View[];

/** What suggests the opponent's moves. It judges nothing, so that it can be replaced by itself. */
export interface Opponent {
  /** Whether it plays. If not, the player moves for both Sides. */
  isOn: () => boolean;
  ask: (moves: string[]) => Promise<trainer.OpponentMoves | null>;
}

/** Where the player starts to try moves. */
export interface Start {
  position: trainer.Position;
  /** The player's. */
  side: trainer.Side;
  /** The step of the first move tried, counted from the start of the game. */
  firstStep: number;
  ask: (moves: string[], judges: boolean) => Promise<trainer.Explored | null>;
  /** The moves that a button plays from the position of a Turning Point. */
  views?: Record<View, string[]>;
  opponent?: Opponent;
}

export const fromTurningPoint = (point: trainer.TurningPointView): Start => ({
  position: point.position,
  side: point.side,
  firstStep: stepOf(point.moveNumber, point.side),
  ask: (moves, judges) => trainer.exploreTurningPoint(point.id, moves, judges),
  views: { position: [], played: [point.playedUci], better: [point.bestUci] },
});

/** From the end of a Line, a Snapshot or an Exercise, which is also given in FEN. Judged only when there is an opponent. */
export const fromEnd = (position: trainer.Position, side: trainer.Side, fen: string): Start => ({
  position,
  side,
  firstStep: nextStep(fen),
  ask: (moves, judges) => trainer.playOn(fen, moves, judges),
  opponent: { isOn: playsOpponent, ask: (moves) => trainer.opponentMoves(fen, moves) },
});

/** The last question to the Engine. One at a time: a second one would find it busy. */
let asking: Promise<unknown> = Promise.resolve();

function inTurn<T>(ask: () => Promise<T>): Promise<T> {
  const answer = asking.then(ask, ask);
  asking = answer.catch(() => {});
  return answer;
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
  /** Whether the Engine's move is pointed out also when the player is to move. The player thinks first. */
  showsEngineMove = $state(false);
  /** The moves the opponent considers, until it plays one of them. */
  considered = $state.raw<trainer.ExploredMove[]>([]);
  /** Whether the opponent is about to move. Then the player cannot move for it. */
  #isThinking = $state(false);
  /** Whether the player has gone back to the start, where the opponent does not move again by itself. */
  opponentWaits = $state(false);
  /** Why the opponent does not move, if it should have. Then the player moves for both Sides. */
  opponentMissing = $state<"no-engine" | "busy" | null>(null);
  /** The number of the last line gone to, so that a late answer about another is not used. */
  #asked = 0;
  /** What the Trainer has said about each line tried here, so that taking a move back does not ask the Engine again. */
  readonly #answers = new Map<string, trainer.Explored>();
  /** Whether this one is asking the Engine. It goes on with the line the player has come to. */
  #isAsking = false;
  /** Whether the player has left this board. Then the Engine is not asked about it again. */
  #isLeft = false;

  readonly steps = $derived(this.explored?.steps ?? []);
  /** The Engine's move in the position on the board. Not known while the Trainer answers or the Engine judges. */
  readonly next = $derived(this.isWaiting ? null : (this.explored?.next ?? null));
  /** The opponent's move shows what a move allows. The player's own is shown when they ask. None of them against an opponent. */
  readonly shownNext = $derived.by(() =>
    this.next && !this.start.opponent && (!this.isOwnTurn || this.showsEngineMove) ? this.next : null,
  );
  readonly arrows = $derived(
    this.shownNext
      ? [{ move: this.shownNext.move, by: this.isOwnTurn ? ("player" as const) : ("opponent" as const) }]
      : this.considered.map(({ move }) => ({ move, by: "opponent" as const })),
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
    const { shownNext } = this;
    return shownNext
      ? text.engineExpects(numbered(shownNext.move.san, this.start.firstStep + this.steps.length), this.isOwnTurn)
      : "";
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
    this.considered = [];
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
      if (!answer || answer.judging === "stored" || (answer.judging === "not-asked" && !this.start.opponent?.isOn())) {
        return this.#show(answer ?? this.explored, isHeard);
      }
      const { white = null, score = null } = this.explored ?? {};
      this.#show({ ...answer, white, score }, isHeard);
      // The opponent first: it is quick, and the bar can wait.
      await Promise.all([this.#letOpponentMove(asked), this.#judge()]);
    } catch (error) {
      this.#onfail(error);
    }
  }

  /** Shows what the opponent considers, and then plays its move, if it is its turn. `asked` is the number of the line on the board. */
  async #letOpponentMove(asked: number) {
    const { opponent } = this.start;
    if (!opponent?.isOn() || this.opponentWaits || !this.explored || this.isOwnTurn || this.explored.ended) return;
    const line = this.tried;
    const isGone = () => asked !== this.#asked || this.#isLeft;
    this.#isThinking = true;
    const answer = await inTurn(async () => (isGone() ? null : opponent.ask(line)));
    if (isGone()) return;
    if (!answer?.considered) {
      this.#isThinking = false;
      this.opponentMissing = answer?.judging === "no-engine" ? "no-engine" : "busy";
      return;
    }
    const { moves, plays } = answer.considered;
    this.considered = moves;
    await new Promise((resolve) => setTimeout(resolve, CONSIDERING_MS));
    if (isGone()) return;
    this.explore([...line, moves[plays].uci], moved(this.position, moves[plays].move));
  }

  leave() {
    this.#isLeft = true;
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
        if (this.tried === asked) this.#show(answer ?? this.explored);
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

  play = ({ from, to }: trainer.SquareMove) => {
    if (!this.explored?.legalMoves.some((legal) => legal.from === from && legal.to === to)) return;
    // The Trainer makes a pawn that reaches the last rank a queen.
    this.explore([...this.tried, from + to], moved(this.position, { from, to }));
  };

  /** Says whether there was one to play. */
  playEngineMove = () => {
    if (!this.next) return false;
    this.explore([...this.tried, this.next.uci], moved(this.position, this.next.move));
    return true;
  };

  /** Against an opponent, back to the player's last turn. Says whether there was a move to take back. */
  takeBack = () => {
    const { opponent, firstStep, side } = this.start;
    const { length } = this.tried;
    if (length === 0) return false;
    const left = opponent?.isOn() ? backToOwnTurn(length, firstStep, side) : length - 1;
    // All the way back, the same move by the opponent would come again at once.
    this.explore(this.tried.slice(0, left), null, true, left === 0);
    return true;
  };

  startAgain = () => this.explore([]);

  /** Shows the line on the board again, as when it is new, or the opponent is turned on or off. */
  goOn = () => this.explore(this.tried, null, false);
}
