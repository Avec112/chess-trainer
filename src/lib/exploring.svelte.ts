/**
 * The moves a player tries from the position of a Turning Point, for both Sides in turn, and what the Trainer says about them.
 * Nothing of it is stored. One for each Turning Point that is shown.
 */
import { numbered, stepOf } from "./notation";
import { stepSound, type Sound } from "./sound";
import { text } from "./text";
import * as trainer from "./trainer";

/** The lines that are stored are answered at once. Only the Engine takes this long. */
const JUDGING_AFTER_MS = 200;

export type View = keyof typeof text.turningPointViews;
export const VIEWS = Object.keys(text.turningPointViews) as View[];

/** The last question to the Trainer. One at a time: a second line that needs the Engine would find it busy. */
let asking: Promise<unknown> = Promise.resolve();

function inTurn<T>(ask: () => Promise<T>): Promise<T> {
  const answer = asking.then(ask, ask);
  asking = answer.catch(() => {});
  return answer;
}

/** The board with a piece moved. Castling, en passant and promotion come with the Trainer's answer. */
const moved = ({ pieces }: trainer.Position, { from, to }: trainer.SquareMove): trainer.Position => ({
  pieces: pieces
    .filter(({ square }) => square !== to)
    .map((piece) => (piece.square === from ? { ...piece, square: to } : piece)),
  lastMove: { san: "", from, to, explanation: "" },
});

export class Exploring {
  readonly point: trainer.TurningPointView;
  readonly #onfail: (error: unknown) => void;
  readonly #onsound: (sound: Sound) => void;
  /** Whether the line asked for is heard when the Trainer answers, which knows what its last move is. */
  #isHeard = false;
  /** The moves tried, as the Trainer takes them. */
  tried = $state.raw<string[]>([]);
  /** What the Trainer says about them. About the moves before, while it answers. */
  explored = $state.raw<trainer.Explored | null>(null);
  /** The board with the move just made, until the Trainer answers with the position. */
  #ahead = $state.raw<trainer.Position | null>(null);
  isWaiting = $state(false);
  /** Whether the answer takes so long that the Engine must be at it. */
  isJudging = $state(false);
  /** What the first move tried is. It stays while the line goes on from that move. */
  verdict = $state<trainer.Verdict | null>(null);
  /** Whether the Engine's move is pointed out also when the player is to move. The player thinks first. */
  showsEngineMove = $state(false);
  /** What the Trainer has said about each line tried here, so that taking a move back does not ask the Engine again. */
  readonly #answers = new Map<string, trainer.Explored>();
  /** Whether this one is asking the Trainer. It goes on with the line the player has come to. */
  #isAsking = false;

  readonly steps = $derived(this.explored?.steps ?? []);
  /** The Engine's move in the position on the board. Not known while the Trainer answers. */
  readonly next = $derived(this.isWaiting ? null : (this.explored?.next ?? null));
  /** The opponent's move shows what a move allows. The player's own is shown when they ask. */
  readonly shownNext = $derived(this.next && (!this.isOwnTurn || this.showsEngineMove) ? this.next : null);
  /** Why the position on the board is not judged, if the Engine was needed and could not. */
  readonly unjudged = $derived(
    !this.isWaiting &&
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
      ? text.engineExpects(numbered(shownNext.move.san, this.firstStep + this.steps.length), this.isOwnTurn)
      : "";
  });

  constructor(point: trainer.TurningPointView, onfail: (error: unknown) => void, onsound: (sound: Sound) => void) {
    this.point = point;
    this.#onfail = onfail;
    this.#onsound = onsound;
  }

  get position() {
    return this.#ahead ?? this.steps.at(-1)?.position ?? this.point.position;
  }

  /** The step of the first move tried, counted from the start of the game. */
  get firstStep() {
    return stepOf(this.point.moveNumber, this.point.side);
  }

  get isOwnTurn() {
    return this.explored?.turn === this.point.side;
  }

  /** The moves that a button plays from the position of the Turning Point. */
  movesOf(view: View) {
    return view === "position" ? [] : [view === "played" ? this.point.playedUci : this.point.bestUci];
  }

  /** `null`: the Trainer knows no such line, so the board stays as it was. */
  #show(answer: trainer.Explored | null) {
    const line = (explored: trainer.Explored | null) => explored?.steps.map(({ uci }) => uci).join() ?? "";
    // Not when the board stays as it was.
    if (this.#isHeard && answer && line(answer) !== line(this.explored)) {
      this.#onsound(stepSound(answer.steps.at(-1)?.position ?? this.point.position, this.point.side));
    }
    this.#isHeard = false;
    this.explored = answer;
    // As the Trainer writes the moves, which is how it writes the two that are stored.
    this.tried = (answer?.steps ?? []).map(({ uci }) => uci);
    this.#ahead = null;
    this.isWaiting = false;
    this.isJudging = false;
    if (answer && this.tried.length <= 1) this.verdict = answer.verdict;
  }

  /**
   * Goes to a line, and asks the Trainer about it. `position` is what the board shows until it answers.
   * It is heard as the move it comes to, unless `isHeard` says that the board is not this one yet.
   */
  async explore(moves: string[], position: trainer.Position | null = null, isHeard = true) {
    // What is said about one first move is not said about another.
    if (moves[0] !== this.tried[0]) this.verdict = null;
    this.#isHeard = isHeard;
    this.tried = moves;
    this.isJudging = false;
    const known = this.#answers.get(moves.join());
    if (known) return this.#show(known);
    this.#ahead = position;
    this.isWaiting = true;
    setTimeout(() => {
      if (this.tried === moves && this.isWaiting) this.isJudging = true;
    }, JUDGING_AFTER_MS);
    if (this.#isAsking) return;
    this.#isAsking = true;
    try {
      while (this.isWaiting) {
        const asked = this.tried;
        const answer = await inTurn(() => trainer.exploreTurningPoint(this.point.id, asked));
        // Where the Engine could not judge, it may the next time.
        if (answer && (answer.judging === "stored" || answer.judging === "engine")) {
          this.#answers.set(answer.steps.map(({ uci }) => uci).join(), answer);
        }
        // Not if the player has gone on to another line in the meantime.
        if (this.tried === asked) this.#show(answer ?? this.explored);
      }
    } catch (error) {
      this.#onfail(error);
    } finally {
      this.#isAsking = false;
    }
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

  /** Says whether there was a move to take back. */
  takeBack = () => {
    if (this.tried.length === 0) return false;
    this.explore(this.tried.slice(0, -1));
    return true;
  };
}
