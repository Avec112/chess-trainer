import { inUse } from "./formats.svelte";
import { numbered, numberedLine, stepOf } from "./notation";
import type { Period, Unit } from "./ratingPeriods";
import { leaderOf } from "./trainer";
import type { Account, Advice, AgainstE4, Amount, Change, Ending, EngineFailure, Failure, Gain, GamesNeeded, Help, LearningCurve, Level, LineToLearn, LookupFailure, Loss, Motif, MotifSummary, Outlook, Outcome as ExchangeOutcome, PackFailure, Piece, PlannedDay, PlayedInGame, Progressed, RatingChange, Reason, RegisterGroup, Relation, Results, Score, Share, Side, Site, Speed, Tactic, TrainedDay, TrainedIn, TurningPointView, Verdict } from "./trainer";

const PIECE_KINDS: Record<string, string> = {
  K: "king",
  Q: "queen",
  R: "rook",
  B: "bishop",
  N: "knight",
  P: "pawn",
};

const opponentOf = (side: Side) => (side === "white" ? "Black" : "White");

/** "1,200" for 1200, as the region writes it. Not for ratings, years and move numbers. */
const grouped = (count: number) => inUse.formats.number(count);

function inDays(days: number) {
  if (days <= 0) return "today";
  return days === 1 ? "tomorrow" : `in ${grouped(days)} days`;
}

function daysAgo(days: number) {
  if (days <= 0) return "today";
  return days === 1 ? "yesterday" : `${grouped(days)} days ago`;
}

/** "1 line" or "3 lines". */
const counted = (count: number, name: string) => `${grouped(count)} ${name}${count === 1 ? "" : "s"}`;

const countOfGames = (games: number) => counted(games, "game");

const percentOf = ({ right, of }: Share) => `${Math.round((100 * right) / of)}%`;

/** "2 h 10 min" */
function duration(millis: number) {
  if (millis > 0 && millis < 60_000) return "less than 1 min";
  const minutes = Math.round(millis / 60_000);
  const hours = Math.floor(minutes / 60);
  return [hours > 0 && `${hours} h`, (minutes % 60 > 0 || hours === 0) && `${minutes % 60} min`].filter(Boolean).join(" ");
}

const inMinutes = (minutes: number) => (minutes === 1 ? "1 minute" : `${minutes} minutes`);

const wait = (minutes: number) => (minutes < 60 ? `${minutes} min` : `${Math.ceil(minutes / 60)} h`);

/** "27 December" for `2026-12-27`, and "27 December 2025" for a day in another year than this one. */
const dayName = (day: string) =>
  day.startsWith(`${new Date().getFullYear()}-`) ? inUse.formats.day(day) : inUse.formats.dayAndYear(day);

/** In the order of their numbers, from 1 for Monday. */
const WEEKDAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/** "March 2024" for `2024-03`. */
const monthName = (month: string) => inUse.formats.monthAndYear(month);

/** "Thu" */
const shortWeekday = (day: string) => WEEKDAYS[(new Date(day).getUTCDay() + 6) % 7].slice(0, 3);

/** "Thu 31 Dec 2026, 12:30" for `2026-12-31T12:30`. */
const clockName = (at: string) =>
  `${shortWeekday(at.slice(0, 10))} ${inUse.formats.shortDayAndYear(at.slice(0, 10))}, ${inUse.formats.time(at.slice(11))}`;

/** "+30", or "−12" with a real minus. */
const signed = (change: number) => (change > 0 ? `+${change}` : change < 0 ? `−${-change}` : "0");

const PERIODS: Record<Period, { short: string; name: string }> = {
  today: { short: "Today", name: "Today" },
  week: { short: "1w", name: "1 week" },
  month: { short: "1m", name: "1 month" },
  threeMonths: { short: "3m", name: "3 months" },
  sixMonths: { short: "6m", name: "6 months" },
  thisYear: { short: "This year", name: "This year" },
  year: { short: "1y", name: "1 year" },
  threeYears: { short: "3y", name: "3 years" },
  fiveYears: { short: "5y", name: "5 years" },
  max: { short: "Max", name: "All games" },
};

const sideName = (side: Side) => (side === "white" ? "White" : "Black");

/** How many of the moves tried are shown. More would take a line of their own under the smallest board. */
const MOVES_SHOWN = 6;

/** "a fork" or "a mate in two", with the name of the Motif. */
const named = (gain: Exclude<Gain, "piece">): string => `a ${text.motifNames[gain].toLowerCase()}`;

/** Every text the player sees, except opening content. Translate the app here. */
export const text = {
  menu: "Menu",
  openings: "Openings",
  allOpenings: "All openings",
  search: "Search openings",
  searchHint: "Name, ECO code or moves",
  searchCount: (openings: number) => `${counted(openings, "opening")} found`,
  nothingFound: "No openings found",
  startScreen: "Today",
  dueCount: (lines: number, exercises: number) => {
    const counts = [];
    if (lines > 0) counts.push(counted(lines, "line"));
    if (exercises > 0) counts.push(counted(exercises, "exercise"));
    return `${counts.join(" and ")} ${lines + exercises === 1 ? "is" : "are"} due today`;
  },
  dueHint: (lines: number, exercises: number) => {
    const fromMemory = `Practice ${exercises > 0 ? "the lines" : "them"} from memory. `;
    return `${lines > 0 ? fromMemory : ""}What you get wrong comes back later in the session.`;
  },
  practiceDue: "Practice due lines",
  nothingDue: "Nothing is due today",
  nextDue: (days: number) => `Your next line is due ${inDays(days)}.`,
  nothingDueHint: "Learn a new line, or choose an opening to practice freely.",
  allLearnedHint:
    "You have learned every line the app suggests for you. Choose an opening to practice freely, or see how much to learn under Settings.",
  suggestedFrom: (opening: string) => `From ${opening}`,
  checkQuestion: "Look for new games when the app opens?",
  checkQuestionText:
    "Until now, the app asked Lichess and Chess.com only when you pressed a button. It can now look for new games by itself, at most once a day, for the accounts you tick. You can change it under Settings.",
  save: "Save",
  welcome: "Welcome to Chess Trainer",
  welcomeHint: "Start with your first line. After that, the app brings it back when it is time to repeat it.",
  groups: {
    white: "White",
    "black-vs-e4": "Black vs 1. e4",
    "black-vs-d4": "Black vs 1. d4",
    "black-vs-other": "Black vs other moves",
  } satisfies Record<RegisterGroup, string>,
  /** Why the group is there. */
  groupHints: {
    white: "You choose how the game starts. One opening is enough to begin with.",
    "black-vs-e4": "White starts with the king's pawn. You only need one of these.",
    "black-vs-d4": "White starts with the queen's pawn. You only need one of these.",
    "black-vs-other": "White starts with something else. Each of these answers one first move.",
  } satisfies Record<RegisterGroup, string>,
  course: "Starter course",
  courseHint:
    "One opening for each situation. Start here: the app teaches them in turns. The cards count the lines it suggests for you.",
  courseMoreHint: "Each opening has more, if you want them.",
  /** What a step in the course is for. */
  situations: {
    white: "As White",
    "black-vs-e4": "Against 1. e4",
    "black-vs-d4": "Against 1. d4",
    "black-vs-other": "Against other moves",
  } satisfies Record<RegisterGroup, string>,
  courseStep: (number: number, situation: string) => `${number}. ${situation}`,
  answers: (moves: string) => `Answers ${moves}`,
  moreForLevel: "More openings for your level",
  orderHint: "In each group, the most played at your level come first.",
  selectionHint:
    "The level on each card is our choice, based on what published sources recommend for beginners and how hard they say the opening is to learn.",
  foldedOpenings: (count: number) =>
    `${count} more ${count === 1 ? "opening" : "openings"}, for later or if you are curious`,
  moves: "Moves",
  mostCommon: "Most common",
  frequency: (percent: number) => (percent === 0 ? "<1%" : `${percent}%`),
  start: "Starting position",
  startHint: "Choose a move below, or step forward.",
  keysHint: "Arrow keys: left and right to step, up and down to change line.",
  openingTree: "Opening tree",
  side: "Side",
  sides: { white: "White", black: "Black" } satisfies Record<Side, string>,
  /** Whose turn it is, beside a row in the tree. */
  you: "You",
  treeStart: "Start",
  treeStartHint: "Choose a move in the tree or on the board.",
  treeKeysHint: "Arrow keys: up and down to step, left and right to change move. You can also move the pieces.",
  moreMoves: (count: number) => `+${count} more`,
  openingCount: (openings: number) => counted(openings, "opening"),
  /** Without the last word that says what it is, since there is little room under a move. */
  shortOpeningName: (name: string) => name.replace(/ \(.*\)$/, "").replace(/ (Opening|Defense|Game|Variation)$/, ""),
  howOften: (side: Side) => `How often ${sideName(side)} plays it, by rating on Lichess`,
  /** The ratings of the games counted at each Level. */
  countedRatings: {
    beginner: "600–1099",
    improving: "1100–1499",
    experienced: "1500–1999",
  } satisfies Record<Level, string>,
  chanceUnknown: "Too few games here to say how often it happens.",
  /** `part` is from 0 to 1. */
  chance: (part: number) =>
    part >= 0.1
      ? `You get here in about ${Math.round(100 * part)} of 100 games, if you play these moves.`
      : part >= 0.001
        ? `You get here in about 1 of ${grouped(Math.round(1 / part))} games, if you play these moves.`
        : "Hardly any games get here.",
  leadsTo: (openings: string[]) => `Leads to ${openings.join(", ")}.`,
  goToOpening: (opening: string) => `Go to ${opening}`,
  back: "Back",
  forward: "Forward",
  failures: {
    newerProgress:
      "Your progress was saved by a newer version of Chess Trainer. Download the latest version to continue.",
    progress:
      "Your progress could not be read or saved. Check that the disk is not full, then restart the app.",
    other: "Something went wrong. Restart the app to try again.",
  } satisfies Record<Failure, string>,
  moreAbout: "More about this opening",
  learningCurve: "Learning curve",
  learningCurves: {
    easy: "easy",
    "easy-to-medium": "easy to medium",
    moderate: "moderate",
    "moderate-to-high": "moderate to high",
    high: "high",
    "easy-to-start": "easy to start, hard to master",
  } satisfies Record<LearningCurve, string>,
  suitedFor: ([lowest, highest]: [number, number]) => `Suited for ratings ${lowest} to ${highest}`,
  assessedBy: (author: string) => `Assessed by ${author} at Take Take Take`,
  recommendedBy: (name: string | null) =>
    name ? `Recommended for beginners as the ${name} by` : "Recommended for beginners by",
  readMore: "Read about this opening on Wikipedia",
  browserFailed: (address: string) => `Your browser could not be opened. The address is ${address}`,
  learned: "Learned",
  due: "Due",
  dueShort: (lines: number) => `${grouped(lines)} due`,
  /** `more` are Lines learned beyond those the app suggests. */
  learnedCount: (learned: number, suggested: number, more: number) =>
    `${grouped(learned)} of ${grouped(suggested)} learned${more > 0 ? `, ${grouped(more)} more` : ""}`,
  lineCount: (lines: number, suggested: number) =>
    `${grouped(lines)} lines.${suggested < lines ? ` The app suggests ${grouped(suggested)} of them for you.` : ""}`,
  learn: "Learn this line",
  learnAgain: "Learn this line again",
  learnRest: "Learn the rest of this line",
  learnNext: ({ name, isRest }: LineToLearn) => (isRest ? `Learn the rest of ${name}` : `Learn ${name}`),
  practice: "Practice this line",
  practiceOpening: "Practice this opening",
  practiceOpeningHint: "React to the opponent. You will see which line it was at the end.",
  learnFirst: "You have not learned any lines in this opening yet. Start with this one.",
  practiceAgain: "Practice again",
  nextLineShort: "Next line",
  nextLine: (name: string) => `Next line: ${name}`,
  linesInOpening: "Lines in the order to learn them",
  backToOpening: "Back to the opening",
  backToStart: "Back to today",
  backToYourGames: "Back to your games",
  yourMove: (move: string) => `Your move: ${move}`,
  opponentPlays: (side: Side, move: string) => `${opponentOf(side)} plays ${move}`,
  opponentPlayed: (side: Side, move: string) => `${opponentOf(side)} played ${move}`,
  followArrow: "That move is not in this line. Follow the arrow.",
  whyMove: (move: string) => `Why ${move}?`,
  fromMemory: "Your move",
  fromMemoryHint: "Play the next move of the line from memory.",
  wrongMove: "Not the move here. Try again.",
  otherOpening: (names: string[]) =>
    `Good move, but that's ${names.map((name) => `the ${name}`).join(" or ")}. Try again.`,
  hintPiece: "Hint: move the highlighted piece.",
  hintArrow: "Hint: follow the arrow.",
  snapshots: "Snapshots",
  mixedSnapshots: "Mixed snapshots",
  snapshotNumber: (number: number | null, total: number) =>
    number === null ? "Once more" : `Snapshot ${grouped(number)} of ${grouped(total)}`,
  snapshotQuestion: "What do you play here?",
  snapshotHint: "Play the move from one of the lines you have learned.",
  moveIsRight: (move: string) => `${move} is right`,
  positionReturns: "This position comes back later in the session.",
  next: "Next",
  rightOnFirstTry: (right: number, total: number) => `${grouped(right)} of ${grouped(total)} right on the first try`,
  exercises: "Exercises",
  mate: "Mate",
  tactics: "Tactics",
  attackAndDefend: "Attack and defend",
  /** "White knight on e5. Attacked by 2, defended by 1." */
  relation: ({ piece, square, attackedBy, defendedBy }: Relation) => {
    const name = text.piece(piece, square);
    if (piece[1] === "K") return `${name}. Attacked by ${attackedBy}.`;
    if (attackedBy > 0 && defendedBy === 0) return `${name}. Attacked by ${attackedBy}, and nothing defends it.`;
    return `${name}. Attacked by ${attackedBy}, defended by ${defendedBy}.`;
  },
  trades: "1. Trades",
  tradesHint: "One piece for one. Is what you get worth more than what you give?",
  tradesNotes: [
    "The number on each piece is what it is worth. The king has no number, since losing it loses the game.",
    "When you have answered, point at a piece to see what it attacks and defends, or drag it to see how it would be there.",
    "The small swords and shields tell how many attack and defend each piece. A pinned piece counts, and one behind another does not.",
  ],
  sacrifice:
    "Usually a bad trade. But it can be a sacrifice: giving up material to reach something bigger, such as mate or a strong attack.",
  theirSacrifice: "Good for you. But ask why they gave it up: it can be a sacrifice, to reach something bigger.",
  countAttackers: "2. Count",
  countHint: "Many pieces on one square. Which side has more of them?",
  youAttack: "You attack",
  youDefend: "You defend",
  takesFirst: (attacks: boolean) => (attacks ? "You take first" : "They take first"),
  canTake: (attacks: boolean) => (attacks ? "Your turn. You can take it." : "Their turn. They can take it."),
  tradeQuestion: (attacks: boolean) =>
    attacks ? "You take, they take back. What is the trade for you?" : "They take, you take back. What is the trade for you?",
  tradeKinds: {
    win: "Good",
    even: "Even",
    lose: "Bad",
  } satisfies Record<ExchangeOutcome, string>,
  /** "You give a knight (3) and get a rook (5)." */
  tradeFor: (given: Piece, givenValue: number, got: Piece, gotValue: number) =>
    `You give a ${text.pieceKind(given)} (${givenValue}) and get a ${text.pieceKind(got)} (${gotValue}).`,
  countRule: (attacks: boolean) =>
    attacks
      ? "More attackers than defenders: you win something. As many: an even trade. Fewer: you lose something."
      : "More attackers than defenders: you lose something. As many: an even trade. Fewer: they lose something, so your piece is safe.",
  countLimits:
    "This holds in the positions here. In your games, look at what the pieces are worth too, as in the trades.",
  exchangeOutcomes: {
    win: "You win material",
    even: "Even trade",
    lose: "You lose material",
  } satisfies Record<ExchangeOutcome, string>,
  exchangeNumber: (number: number, total: number) => `${grouped(number)} of ${grouped(total)}`,
  shownOnBoard: "Show on the board",
  symbols: { values: "Values", swords: "Swords", shields: "Shields" },
  whoTakes: "Who takes, and in which order?",
  clickPieces: (attacks: boolean) =>
    `${attacks ? "Click your pieces that can take it, and then theirs that can take back." : "Click their pieces that can take it, and then yours that can take back."} The one you click first takes first.`,
  attackers: "Attackers",
  defenders: "Defenders",
  takingOrder: "The order",
  cheapestFirst: "The cheapest piece goes first. This is the right order.",
  outcomeQuestion: "They take in this order. What happens?",
  queue: "The order they take in",
  /** What a place in the queue does when it is clicked. */
  goBackTo: (piece: string) => `Go back to ${piece}`,
  showCapture: (piece: string) => `Show when the ${piece} takes`,
  tooLate: "Never gets to take",
  missedPieces: (pieces: string[]) => `You missed: ${pieces.join(", ")}.`,
  wrongPieces: (pieces: string[]) => `Cannot take there: ${pieces.join(", ")}.`,
  check: "Check",
  answerRight: "Right",
  answerWrong: (answer: string) => `Not right. You said: ${answer}`,
  result: "What happens",
  signedGain: (gain: number) => signed(gain),
  capture: (san: string, gain: number) => `${san} ${signed(gain)}`,
  exchangeTotal: (total: number) => `= ${signed(total)} for you`,
  /** "2 against 3: fewer attackers than defenders." */
  counted: (attackers: number, defenders: number) => {
    const more = attackers > defenders ? "more attackers than defenders" : "fewer attackers than defenders";
    return `${attackers} against ${defenders}: ${attackers === defenders ? "as many of each" : more}.`;
  },
  onlyThisSquare: "This is only about taking on this square. Another move may be better.",
  playAgain: "See it again",
  goToCount: "Go on to Count",
  roundDone: "Ten done",
  rightOf: (right: number, total: number) => `${grouped(right)} of ${grouped(total)} right`,
  tenMore: "Ten more",
  motifNames: {
    "mate-in-one": "Mate in one",
    "mate-in-two": "Mate in two",
    "defend-against-mate": "Defend against mate",
    fork: "Fork",
    pin: "Pin",
    skewer: "Skewer",
    "discovered-attack": "Discovered attack",
    "your-games": "Turning points from your games",
  } satisfies Record<Motif, string>,
  motifHintsShort: {
    "mate-in-one": "Checkmate in one move",
    "mate-in-two": "You move, they reply, you mate",
    "defend-against-mate": "Stop the opponent's mate",
    fork: "Attack two pieces at once",
    pin: "Win a piece that shields its king",
    skewer: "Win the piece behind another",
    "discovered-attack": "Move away and open an attack",
    "your-games": "Positions where one move changed a lot",
  } satisfies Record<Motif, string>,
  motifHints: {
    "mate-in-one": "You move, and it is checkmate.",
    "mate-in-two": "You move, the opponent answers, and you mate.",
    "defend-against-mate": "The opponent threatens mate, and you stop it.",
    fork: "You attack two pieces at once, and take one.",
    pin: "You attack a piece that shields its king, and win it.",
    skewer: "You attack a piece, and take the one behind it.",
    "discovered-attack": "You move a piece away, and the one behind it attacks.",
    "your-games": "Turning points finds positions in your own games where one move changed a lot, and makes exercises of them.",
  } satisfies Record<Motif, string>,
  /** Shown before the examples: the idea, why it works, and how to find it. */
  tacticIntros: {
    fork: {
      idea: "One of your pieces attacks two of the opponent's at the same time.",
      why: "The opponent has only one move, so they can rarely save both. You take the one that is left.",
      find: "pieces that nothing guards, and a square where one move attacks two of them. It is even stronger with check.",
    },
    pin: {
      idea: "You attack a piece that stands between your piece and its own king.",
      why: "It must not leave the line, since the king would be in check. It may still take the piece that pins it, so make sure that yours is guarded.",
      find: "a piece in line with its king, along a file, rank or diagonal. Only a bishop, rook or queen can pin.",
    },
    skewer: {
      idea: "You attack a valuable piece that has another one behind it.",
      why: "The one in front has to move away. Then you take the one behind.",
      find: "two pieces in line, along a file, rank or diagonal, such as a king and a rook. Only a bishop, rook or queen can skewer.",
    },
    "discovered-attack": {
      idea: "You move a piece out of the way, so that the one behind it attacks.",
      why: "The piece that moves can make a threat of its own. The opponent has only one move against both.",
      find: "a bishop, rook or queen with your own piece in the way. Then move that piece to where it does the most, such as giving check.",
    },
  } satisfies Record<Tactic, { idea: string; why: string; find: string }>,
  lookFor: "Look for",
  seeExamples: "See examples",
  howItWorks: "How it works",
  /** Shown when an Exercise is solved. */
  tacticRules: {
    fork: "A fork: one piece attacks two at once, and then takes one of them.",
    pin: "A pin: you attack a piece that cannot get away, because its king is behind it.",
    skewer: "A skewer: you attack a valuable piece, it moves away, and you take the one behind it.",
    "discovered-attack": "A discovered attack: a piece moves out of the way, and the one behind it gets something to attack.",
  } satisfies Record<Tactic, string>,
  solvedCount: (solved: number, total: number) => `${grouped(solved)} of ${grouped(total)} solved`,
  exercisesFetched: (fetched: number) => (fetched > 0 ? `${grouped(fetched)} are fetched.` : ""),
  fetchPack: (exercises: number, bytes: number) => `Fetch ${grouped(exercises)} more, about ${grouped(Math.round(bytes / 1000))} kB`,
  fetchingPack: "Fetching…",
  fetchOpens: (exercises: number, minutes: number) => `Fetch ${grouped(exercises)} more in ${wait(minutes)}`,
  packFailures: {
    noConnection: "GitHub could not be reached, so nothing was fetched. Try again when the wait is over.",
    site: "GitHub did not have the right file, so nothing was fetched. Try again when the wait is over.",
  } satisfies Record<PackFailure, string>,
  packsPrivacy:
    "From GitHub, which sees your IP address, and only when you press the button. They are kept on your computer. There is a short wait between each fetch.",
  exercisesReturn: (days: number) => `Nothing to train now. The next one returns ${inDays(days)}.`,
  mixedExercises: "Mixed exercises",
  mixedHint: "From what you have started. You find out the motif afterwards.",
  allExercises: "All exercises",
  moreExercises: "More exercises",
  fetchRecommended: "Recommended, since you have few left.",
  allFetched: "You have fetched them all.",
  /** On a card with nothing to train until then. */
  moreIn: (days: number) => `More ${inDays(days)}`,
  repeatExercises: "Repeat exercises",
  trainExercises: "Train",
  trainMotif: (motif: string) => `Train ${motif.toLowerCase()}`,
  examples: "Examples",
  exampleNumber: (number: number, total: number) => `Example ${number} of ${total}`,
  nextMove: "Next move",
  nextExample: "Next example",
  startExercises: "Start training",
  exerciseNumber: (number: number | null, total: number) =>
    number === null ? "Once more" : `Exercise ${grouped(number)} of ${grouped(total)}`,
  exerciseQuestions: {
    "mate-in-one": (side) => `Find mate in one for ${side === "white" ? "White" : "Black"}`,
    "mate-in-two": (side, movesLeft) =>
      movesLeft > 1 ? `Find mate in two for ${side === "white" ? "White" : "Black"}` : "Now find the mate",
    "defend-against-mate": (side) => `${opponentOf(side)} threatens mate. Find the only move that stops it.`,
    fork: (side, movesLeft) => (movesLeft > 1 ? `Find the fork for ${side === "white" ? "White" : "Black"}` : "Now win a piece"),
    pin: (side, movesLeft) =>
      movesLeft > 1 ? `Find the pin for ${side === "white" ? "White" : "Black"}` : "Now win the piece you pinned",
    skewer: (side, movesLeft) =>
      movesLeft > 1 ? `Find the skewer for ${side === "white" ? "White" : "Black"}` : "Now take the piece behind",
    "discovered-attack": (side, movesLeft) =>
      movesLeft > 1 ? `Find the discovered attack for ${side === "white" ? "White" : "Black"}` : "Now win a piece",
    "your-games": (side): string => text.mixedQuestion(side),
  } satisfies Record<Motif, (side: Side, movesLeft: number) => string>,
  mixedQuestion: (side: Side) => `Find the best move for ${side === "white" ? "White" : "Black"}`,
  exerciseHint: "The opponent's last move is marked.",
  notBestMove: "That is not the best move. Try again.",
  notMate: "That is not mate. Try again.",
  opponentThreatens: (side: Side, move: string) => `${opponentOf(side)} threatens ${move}`,
  opponentMates: (side: Side, move: string) => `${opponentOf(side)} mates with ${move}. Try again.`,
  notTheDefence: "That is not the right defence. Try again.",
  notMateInTwo: "That does not lead to mate in two. Try again.",
  /** Shown when an Exercise from one of the player's own games is solved. */
  playedInGame: ({ kind, side, san, moveNumber, day }: PlayedInGame) => {
    const move = numbered(san, stepOf(moveNumber, side));
    return kind === "better"
      ? `You played ${move} here in a game on ${dayName(day)}.`
      : `This is how ${move} from your game on ${dayName(day)} could be answered.`;
  },
  /** How far the player has come with the Exercises from their own games. */
  ownExercises: ({ solved, total, due, returnsInDays }: MotifSummary): string => {
    const more = due > 0 ? text.dueShort(due) : returnsInDays !== null && text.moreIn(returnsInDays);
    return [text.solvedCount(solved, total), more].filter(Boolean).join(" · ");
  },
  backToExercises: "Back to exercises",
  backToMotif: (motif: string) => `Back to ${motif.toLowerCase()}`,
  flawless: "Flawless!",
  flawlessHint: "You played every move from memory without a wrong one.",
  lineComplete: "Line complete",
  wrongMoveCount: (count: number) =>
    count === 1 ? "You made 1 wrong move." : `You made ${count} wrong moves.`,
  returns: (days: number) => `It returns ${inDays(days)}.`,
  returnsThisSession: (days: number) => `It comes back later in this session, and again ${inDays(days)}.`,
  /** Apart, so the first number goes down for each line, also after a wrong move. */
  nextDueLine: (left: number, toRepeat: number) => {
    const counts = [left > toRepeat && `${grouped(left - toRepeat)} left`, toRepeat > 0 && `${grouped(toRepeat)} to repeat`];
    return `Next line (${counts.filter(Boolean).join(", ")})`;
  },
  allDueDone: "That was the last line due today. Well done!",
  lineLearned: "Line learned",
  lineLearnedHint: "You have played it to the end. It is one of your learned lines.",
  yourGames: "Your games",
  yourGamesHint: () =>
    `See which openings you play and meet, from the games you choose here. The first time, the app fetches the last 12 months, up to ${grouped(1000)} games for each account. That can take a few minutes.`,
  fromGames: (positions: number) => `From your games: ${counted(positions, "position")}`,
  gamesChecked: (days: number) => `checked ${daysAgo(days)}`,
  atMove: (move: number, before?: string) => (before ? `Move ${move}, after ${before}:` : `Move ${move}:`),
  playedInstead: (played: { san: string; games: number }[]) =>
    `you played ${new Intl.ListFormat("en").format(played.map(({ san, games }) => `${san} (${grouped(games)})`))}`,
  linePlays: (move: string) => `the line plays ${move}`,
  notLearnedYet: "not learned yet",
  practicePositions: "Practice these positions",
  accountNeeded: "Your games show which openings you play and meet, and where training helps most. Add your accounts on Lichess and Chess.com to see it.",
  addAnAccount: "Add an account",
  checkNow: "Check now",
  checkingGames: "Looking…",
  checkOpens: (minutes: number) => `You can check again in ${inMinutes(minutes)}.`,
  fetchOlderGames: "Fetch older games",
  fetchOlderGamesOf: ({ site, username }: Account): string => `Fetch older games of ${username} on ${text.sites[site]}`,
  olderOpens: (minutes: number) => `You can fetch older games in ${inMinutes(minutes)}.`,
  fetchingGames: ({ site, username }: Account): string => `Fetching the games of ${username} on ${text.sites[site]}`,
  fetchedGames: ({ site, username }: Account, games: number): string =>
    `${username} on ${text.sites[site]}: ${countOfGames(games)}`,
  notFetched: "Games not fetched yet",
  keptGames: (games: number, from: string, checkedDaysAgo: number | null) => {
    const checked = checkedDaysAgo === null ? "" : `, checked ${daysAgo(checkedDaysAgo)}`;
    return `${countOfGames(games)} since ${dayName(from)}${checked}`;
  },
  dashboardAccountNeeded: "Add your account on Lichess or Chess.com to see whether you do better in your games.",
  account: "Account",
  speed: "Speed",
  accountChecked: (days: number) => `Checked ${daysAgo(days)}`,
  sinceYouBegan: (day: string, answer: Progressed | null): string => {
    const began = `Since you began on ${dayName(day)}`;
    if (!answer) return began;
    return `${began}: ${answer.kind === "compared" ? text.changes[answer.change] : "too early to say"}`;
  },
  changes: {
    better: "better",
    looksBetter: "looks better, but not certain yet",
    noClearChange: "no clear change",
    looksLower: "looks lower, but not certain yet",
    lower: "lower",
  } satisfies Record<Change, string>,
  inYourGames: "In your games",
  gamesSinceYouBegan: (games: number, of: number) => `${grouped(games)} of ${grouped(of)} games since you began`,
  nothingBefore: (games: number, of: number) =>
    `There ${games === 1 ? "is" : "are"} ${countOfGames(games)} from before you began, and it takes ${grouped(of)}. So there is nothing to compare with.`,
  olderMayHelp: "Older games may help.",
  ratingChange: ({ before, now, games }: RatingChange) =>
    games === 0 ? `Rating ${now}` : `Rating ${before} → ${now}, ${countOfGames(games)}`,
  rating: "Rating",
  /** `change` is `null` without a game before. */
  ratingAt: (at: string, rating: number, change: number | null) =>
    `${clockName(at)}: ${rating}${change === null ? "" : `, ${signed(change)}`}`,
  shortWeekday,
  shortDate: (day: string) => inUse.formats.shortDayAndYear(day),
  timeName: (time: string) => inUse.formats.time(time),
  time: "Time",
  noRatingsInPeriod: "No games in this period",
  ratingPeriod: "Period of the chart",
  shortPeriod: (period: Period) => PERIODS[period].short,
  periodChange: (period: Period, change: number) => `${PERIODS[period].name}: ${signed(change)}`,
  firstDay: "First day",
  lastDay: "Last day",
  chooseOwnPeriod: "Choose a period of your own",
  ownPeriod: (from: string, to: string, change: number) =>
    `${from === to ? dayName(from) : text.daysFromTo(from, to)}: ${signed(change)}`,
  signed,
  clockName,
  /** Below a chart, for `2026-12-31T12:30`. */
  markName: (at: string, unit: Unit) =>
    ({
      hour: () => inUse.formats.time(at.slice(11)),
      day: () => inUse.formats.shortDay(at.slice(0, 10)),
      month: () => inUse.formats.shortMonth(at.slice(0, 7)),
      year: () => at.slice(0, 4),
    })[unit](),
  youBegan: "You began",
  asTable: "The numbers as a table",
  day: "Day",
  dayName,
  /** A count alone, such as in a table. */
  count: grouped,
  howDoWeKnow: "How do we know?",
  howWeKnow:
    'The word does not come from the rating, which goes up and down by itself. It compares your results against the ratings of your opponents, in up to 100 games before you began and up to 100 since. "Better" means that chance alone rarely gives so large a difference, about 1 time in 20. If you look every day, you will meet it by chance more often. A real gain often takes more than 60 games to show. It does not tell what made the difference.',
  inWhatYouTrained: "In what you have trained",
  trainedIn: (what: TrainedIn): string =>
    what.kind === "opening"
      ? `Stayed in the lines: ${text.focusName(what)}`
      : `Right first time: ${text.motifNames[what.motif]}`,
  beforeAndNow: (before: Share, now: Share) => `${percentOf(before)} before, ${percentOf(now)} now`,
  onlyNow: (now: Share) => `${percentOf(now)} now`,
  untilAnswer: (have: number, need: number, kind: TrainedIn["kind"]) =>
    `${grouped(have)} of ${grouped(need)} ${kind === "opening" ? "games" : "exercises"}`,
  before: "Before",
  now: "Now",
  showAll: "Show all",
  showFewer: "Show fewer",
  trainedHint:
    "Openings count games from all your accounts and speeds. A change is named only when chance alone rarely gives it.",
  sinceYouBeganShort: "Since you began",
  allGames: "All games",
  ofAllGames: (heading: string) => `${heading}, all games`,
  yourOpenings: "Your openings",
  otherOpenings: "Other openings",
  resultNames: { won: "Won", drawn: "Drawn", lost: "Lost" } satisfies Record<keyof Results, string>,
  scoreHint: "A draw is half a win in the score, shown from 20 games.",
  howYouLose: "How you lose",
  endings: {
    checkmate: "Checkmated",
    resignation: "Resigned",
    time: "Out of time",
    left: "Left the game",
    other: "Other",
  } satisfies Record<Ending, string>,
  fewLosses: (losses: Loss[]): string => {
    const lost = losses.reduce((sum, { games }) => sum + games, 0);
    if (lost === 0) return "You lost no games.";
    const endings = losses.map(({ ending, games }) => `${games} ${text.endings[ending].toLowerCase()}`);
    return `You lost ${countOfGames(lost)}: ${endings.join(", ")}.`;
  },
  earlierWeeks: "Earlier weeks",
  laterWeeks: "Later weeks",
  daysFromTo: (from: string, to: string) => `${dayName(from)} to ${dayName(to)}`,
  lines: "Lines",
  daysTrained: "Days you trained",
  trainedOnDays: (days: number) => `Trained on ${counted(days, "day")}`,
  trainedOnDay: (day: string, trained: TrainedDay | undefined) => {
    if (!trained) return `${dayName(day)}: no training`;
    const { lines, snapshots, exercises } = trained;
    const counts = [
      lines > 0 && counted(lines, "line"),
      snapshots > 0 && counted(snapshots, "snapshot"),
      exercises > 0 && counted(exercises, "exercise"),
    ];
    return `${dayName(day)}: ${counts.filter(Boolean).join(", ")}`;
  },
  trained: "Trained",
  notTrained: "No training",
  daysPlayed: "Days you played",
  playedOnDays: (days: number) => `Played on ${counted(days, "day")}, counting all your accounts and speeds`,
  /** `null` when the games are not fetched. */
  playedOnDay: (day: string, games: number | null) => {
    if (games === null) return `${dayName(day)}: games not fetched`;
    return `${dayName(day)}: ${games === 0 ? "no games" : countOfGames(games)}`;
  },
  played: "Played",
  notPlayed: "No games",
  gamesNotFetched: "Games not fetched",
  howSplit: "How your training was split, last 30 days",
  splitPart: (name: string, millis: number, total: number): string =>
    `${name} ${duration(millis)}, ${millis === 0 ? "0%" : text.frequency(Math.round((100 * millis) / total))}`,
  focusOnNow: "Focus on now",
  chosenByYou: "Chosen by you",
  recommended: "Recommended",
  focusName: (what: TrainedIn): string =>
    what.kind === "opening" ? `${what.name}, as ${sideName(what.side)}` : text.motifNames[what.motif],
  focusDone: (kind: TrainedIn["kind"], done: number, of: number) =>
    `${grouped(done)} of ${grouped(of)} ${kind === "opening" ? "lines learned" : "exercises done"}`,
  /** For screen readers, since the same button is there for each. */
  focusButton: (button: string, what: TrainedIn): string => `${button}: ${text.focusName(what)}`,
  continueLearning: "Continue",
  removeFromFocus: "Remove",
  addToFocus: "Add",
  addThisToFocus: "Add to focus",
  inFocus: "In focus",
  noRoomInFocus: "You have three in focus. Remove one on Today first.",
  notForMe: "Not for me",
  undo: "Undo",
  chooseYourself: "Choose something yourself",
  focusFull: "You have three. Remove one first.",
  noExercises: "No exercises yet",
  findTurningPoints: "Find turning points in your games first",
  focusReason: (what: TrainedIn, reason: Reason): string => {
    switch (reason.kind) {
      case "leftTheLines": {
        const { left, games, sinceBegan } = reason;
        return `You left the lines first in ${grouped(left)} of ${sinceBegan ? `${countOfGames(games)} since you began` : `your ${countOfGames(games)} with it`}.`;
      }
      case "comesBack":
        // The name of the player's own Turning Points says it already.
        return what.kind === "motif" && what.motif === "your-games"
          ? text.adviceFound(reason)
          : `${text.adviceFound(reason)} In the games chosen for Turning Points.`;
      case "rightFirstTime":
        return `Right first time in ${grouped(reason.right)} of the latest ${grouped(reason.of)}.`;
      case "course":
        return "Next in the starter course.";
      case "nextOpening":
        return "Next among the openings for your level.";
    }
  },
  focusGamesNeeded: ({ have, need }: GamesNeeded) =>
    `With ${countOfGames(need)} here, your games will steer this. You have ${grouped(have)}.`,
  willNotBeRecommended: (what: TrainedIn): string =>
    `${what.kind === "opening" ? what.name : text.motifNames[what.motif]} will not be recommended.`,
  notRecommended: "Not recommended to you",
  yourWeek: "Your week",
  noPlan: "Choose which days you want to train.",
  makePlan: "Make a weekly plan",
  changePlan: "Change the plan",
  sessionsThisWeek: (sessions: number, planned: number) =>
    sessions > planned
      ? `${counted(sessions, "session")} this week, ${grouped(planned)} planned`
      : `${grouped(sessions)} of ${counted(planned, "session")} this week`,
  /** In the order given. */
  planned: (days: PlannedDay[]) => {
    const written = days.map(
      ({ weekday, time }) => `${WEEKDAYS[weekday - 1]}${time === null ? "" : ` at ${inUse.formats.time(time)}`}`,
    );
    // British, so that there is no comma before "and".
    return `Planned: ${new Intl.ListFormat("en-GB").format(written)}`;
  },
  whatIsASession: "A day with any training is a session, also when it is not a planned day.",
  yourWeeklyPlan: "Your weekly plan",
  planHint: "Start small, with two or three days. Choose a time too if you like. The app does not remind you.",
  weekday: (weekday: number) => WEEKDAYS[weekday - 1],
  noTime: "No time",
  /** For screen readers, since the same list is there for each day. */
  timeOn: (weekday: number) => `Time on ${WEEKDAYS[weekday - 1]}`,
  noDaysNoPlan: "With no days, there is no plan.",
  recommendAgain: "Recommend again",
  whatToTrain: "What to train",
  oftenLeft: (left: number, games: number, move: number) =>
    `You left the lines first in ${grouped(left)} of ${countOfGames(games)}, most often at move ${move}.`,
  oftenMet: (games: number, ofGames: number, side: Side) =>
    `In ${grouped(games)} of your ${countOfGames(ofGames)} as ${side === "white" ? "White" : "Black"}.`,
  notInApp: (taughtFor: Side | null) =>
    taughtFor ? `In the app for ${taughtFor === "white" ? "White" : "Black"}` : "Not in the app yet",
  practiceShort: "Practice",
  practiceNamed: (opening: string) => `Practice ${opening}`,
  learnShort: "Learn",
  learnOpening: (opening: string) => `Learn ${opening}`,
  nothingToFocusOn: "Nothing stands out. Keep training the lines that are due.",
  lessImportant: "Less important now",
  neverPlayed: (opening: string) => `${opening}: not in any of these games.`,
  tooFewGames: "There are too few games to give advice. It takes 20.",
  allOpeningsInGames: "All openings in your games",
  leavingHint: "Leaving the lines is a choice, and other moves may be just as good. A draw is half a win in the score, shown from 20 games.",
  opening: "Opening",
  games: "Games",
  leftByYou: "You left first",
  results: "Won–drawn–lost",
  resultCounts: ({ won, drawn, lost }: Results) => [won, drawn, lost].map(grouped).join("–"),
  score: "Score",
  fairPlay: "Fair play: use Chess Trainer between your games, never for help during one.",
  gamesPrivacy:
    "The games come from Lichess and Chess.com. The app asks for them by itself only for the accounts you have ticked on Today or under Settings, at most once a day. Otherwise it asks when you choose Check now or Fetch older games, here or on Today, or go through games. For each rated game it keeps when it ended, the speed, your side, the result, how it ended, both ratings, the opening, the moves and the address of the game. The address leads to a page that names your opponent. The name itself and the clocks are not stored. All of it is on your computer until you remove the account. The account you chose to see on Today is stored there too, as is the speed, which stays after you remove the account. Chess Trainer is not affiliated with Lichess or Chess.com.",
  turningPoints: "Turning points",
  turningPointsHint:
    "Positions from your own games where one move changed a lot, found by the chess engine Stockfish on your computer.",
  backToTurningPoints: "Back to turning points",
  turningPointsAccountNeeded:
    "Turning points are found in your rated games on Lichess and Chess.com. Add an account to begin.",
  engine: "Chess engine",
  engineNeeded:
    "Stockfish is a program that judges chess positions. It is not part of Chess Trainer: your computer fetches it, and keeps it until you remove it under Settings.",
  engineHint:
    "Stockfish finds the turning points in your games, and can play against you wherever you can play on. All else works without it. It is never used during a game on Lichess or Chess.com.",
  engineUnavailable: "Stockfish is not available for this kind of computer, so turning points cannot be found here.",
  engineInstalled: "Stockfish is on your computer.",
  engineNotInstalled: "Stockfish is not on your computer.",
  engineBusy: "It is going through your games, and cannot be removed until that is done.",
  engineCoresQuestion: (threads: number) => `How hard may Stockfish work? Your computer has ${threads} cores.`,
  engineCores: (cores: number) => (cores === 1 ? "1 core" : `${cores} cores`),
  /** Against the fastest step of the computer. Only the first row says "takes". */
  engineCoresTime: (cores: number, fastest: number): string => {
    const times = fastest / cores;
    if (times === 1) return "fastest";
    return `${cores === 1 ? "takes " : ""}about ${times === 2 ? "twice" : `${times} times`} as long`;
  },
  engineCoresHeat: "Fewer cores make less heat. Whether the fan stays quiet depends on your computer.",
  engineCoresNextGame: "A change counts from the next game.",
  engineOneCore: (threads: number) => `Stockfish uses 1 core. Your computer has ${threads}.`,
  engineCoresUsed: (cores: number, threads: number) => `Uses ${cores} of your ${threads} cores.`,
  change: "Change",
  removeEngine: "Remove Stockfish…",
  removeEngineQuestion: "Remove Stockfish?",
  removeEngineWarning: (megabytes: number) =>
    `Turning points cannot go through more games, and Stockfish cannot play against you, until you download it again, about ${megabytes} MB. The turning points you have are kept.`,
  removeEngineConfirm: "Remove Stockfish",
  /** What the player can download. */
  downloads: {
    stockfish: {
      download: (megabytes: number) => `Download Stockfish, about ${megabytes} MB`,
      downloading: "Downloading Stockfish",
      unpacking: "Unpacking Stockfish",
      privacy: "From the Stockfish project on GitHub, which sees your IP address, and only when you press the button.",
      failures: {
        "no-connection": "GitHub could not be reached, so Stockfish was not downloaded.",
        site: "GitHub did not have the file, so Stockfish was not downloaded.",
        file: "The file was not the one the app expected, or it could not be unpacked, so it was thrown away.",
        waiting: "There is a wait between downloads.",
      } satisfies Record<EngineFailure, string>,
    },
    maia: {
      download: (megabytes: number) => `Download Maia-3, about ${megabytes} MB`,
      downloading: "Downloading Maia-3",
      unpacking: "Checking Maia-3",
      privacy: "From its makers' page on Hugging Face, which sees your IP address, and only when you press the button.",
      failures: {
        "no-connection": "Hugging Face could not be reached, so Maia-3 was not downloaded.",
        site: "Hugging Face did not have the file, so Maia-3 was not downloaded.",
        file: "The file was not the one the app expected, or it could not be stored, so it was thrown away.",
        waiting: "There is a wait between downloads.",
      } satisfies Record<EngineFailure, string>,
    },
  },
  maia: "An opponent that plays like people",
  maiaHint:
    "Maia-3 has learned from games on Lichess how people play. At My level, it then chooses your opponent's moves, and makes mistakes as often as players at your level. It needs Stockfish too, which judges the moves.",
  maiaInstalled: "Maia-3 is on your computer.",
  maiaNotInstalled: "Maia-3 is not on your computer, so Stockfish chooses the moves at My level, and seldom makes a mistake.",
  removeMaia: "Remove Maia-3…",
  removeMaiaQuestion: "Remove Maia-3?",
  removeMaiaWarning: (megabytes: number) =>
    `Stockfish chooses your opponent's moves at My level, and seldom makes a mistake, until you download Maia-3 again, about ${megabytes} MB.`,
  removeMaiaConfirm: "Remove Maia-3",
  /** Said before something is removed, when there is a wait. */
  cannotDownloadYet: (minutes: number) => `You cannot download it again for another ${wait(minutes)}.`,
  playLikePeople: "Meet an opponent that plays like people",
  engineOpens: (minutes: number) => `You can try again in ${wait(minutes)}.`,
  whichGames: "Which games",
  accountName: ({ site, username }: Account): string => `${username} on ${text.sites[site]}`,
  selectionAccounts: "Accounts",
  selectionSpeed: "Speed",
  selectionPeriod: "Period",
  speeds: {
    bullet: "Bullet",
    blitz: "Blitz",
    rapid: "Rapid",
    classical: "Classical (Lichess only)",
    daily: "Daily",
  } satisfies Record<Speed, string>,
  periodFrom: "From",
  periodTo: "To",
  monthName,
  period: (from: string | null, to: string | null): string => {
    if (from) return `${monthName(from)} to ${to ? monthName(to) : "now"}`;
    return to ? `Up to ${monthName(to)}` : "All your games";
  },
  periodAfterFirstRun: "You can choose a period when the app has fetched games, and knows how far back they go.",
  goThroughGames: (isFirst: boolean) => (isFirst ? "Go through 20 games" : "Go through 20 more games"),
  nothingTicked: { accounts: "Tick at least one account.", speeds: "Tick at least one speed." },
  goingThrough: "Going through…",
  goThroughHint:
    "Takes the 20 newest games of each account that fit your choice and are not gone through. Stockfish looks at every move, so it takes some minutes. You can train lines and exercises meanwhile, and the menu tells when it is done. Until then, Stockfish neither judges the moves you try nor plays against you. What is done is kept if you cancel.",
  goingThroughGamesOf: ({ site, username }: Account): string =>
    `Going through the games of ${username} on ${text.sites[site]}`,
  /** With the Account when the player has several. */
  gameNumber: (game: number, games: number, account: Account | null): string =>
    account
      ? `${account.username} on ${text.sites[account.site]}: game ${grouped(game)} of ${grouped(games)}`
      : `Game ${grouped(game)} of ${grouped(games)}`,
  timeLeft: (seconds: number) =>
    seconds < 90 ? "about a minute left" : `about ${Math.round(seconds / 60)} minutes left`,
  /** In the menu, under Exercises. */
  menuGoingThrough: (game: number, games: number) =>
    games > 0 ? `going through games, ${grouped(game)} of ${grouped(games)}` : "going through games",
  menuNewTurningPoints: (count: number) => counted(count, "new turning point"),
  menuGamesGoneThrough: "games gone through",
  wentThrough: (games: number) => `Went through ${countOfGames(games)}.`,
  noNewGames: "All games that fit your choice are gone through.",
  reachedLimit: ({ site, username }: Account, month: string): string =>
    `Looked back to ${monthName(month)} for ${username} on ${text.sites[site]}. Press again to go further back.`,
  engineStopped: "Stockfish did not start, or stopped answering, so the rest was left. What was done is kept.",
  accountFailed: ({ site, username }: Account, failure: LookupFailure): string =>
    `${username} on ${text.sites[site]}: ${text.lookupFailures[failure]}`,
  gamesGoneThrough: (games: number, firstDay: string, lastDay: string) =>
    `${countOfGames(games)} gone through, ${firstDay === lastDay ? dayName(firstDay) : `${dayName(firstDay)} to ${dayName(lastDay)}`}`,
  whatComesBack: "What comes back",
  adviceFound: ({ gain, missed, games, ofGames }: Omit<Advice, "train">) => {
    const where = `in ${grouped(games)} of ${countOfGames(ofGames)}`;
    if (gain === "piece") {
      return missed ? `You missed material you could take ${where}.` : `You left material that could be taken ${where}.`;
    }
    return `You ${missed ? "missed" : "allowed"} ${named(gain)} ${where}.`;
  },
  adviceTip: ({ gain, missed }: Advice): string => {
    if (gain === "piece") {
      return missed ? "Before you move, look at what you can take." : "Before you move, look at what your opponent can take.";
    }
    if (gain === "mate-in-one" || gain === "mate-in-two") {
      return missed
        ? "Before you move, look at every check you can give."
        : "Before you move, look at every check your opponent can give.";
    }
    return missed
      ? `${text.lookFor} ${text.tacticIntros[gain].find}`
      : "Before you move, look at what your opponent can attack.";
  },
  nothingComesBack: "Nothing comes back in several games yet.",
  turningPointCount: (count: number) => counted(count, "turning point"),
  turningPointTitle: ({ day, side, moveNumber }: TurningPointView) =>
    `${dayName(day)}, as ${sideName(side)}, move ${moveNumber}`,
  costYou: "A move that cost you",
  missedChance: "A chance you missed",
  /** What happened, with what was there when the rules of chess can tell. */
  turningPoint: ({ side, moveNumber, missed, gain, played, answer, best }: TurningPointView) => {
    const step = stepOf(moveNumber, side);
    const youPlayed = `You played ${numbered(played.san, step)}.`;
    const better = numbered(best.san, step);
    if (!gain || (!missed && !answer)) return `${youPlayed} The engine prefers ${better}, and we cannot say why in words.`;
    const what = gain === "mate-in-one" ? "mate" : gain === "mate-in-two" ? "mate in two" : gain !== "piece" && named(gain);
    if (missed) return `${youPlayed} ${better} ${what ? `was ${what}` : "won material"}.`;
    return `${youPlayed} Then ${numbered(answer!.san, step + 1)} ${what ? `is ${what}` : "wins material"}. ${better} was better.`;
  },
  outlooks: {
    winning: "winning",
    better: "better",
    even: "about even",
    worse: "worse",
    losing: "losing",
  } satisfies Record<Outlook, string>,
  outlook: (before: Outlook, after: Outlook): string =>
    `Before: ${text.outlooks[before]}. After: ${text.outlooks[after]}.`,
  /** The quick ways to a position on the board of a Turning Point. */
  turningPointViews: {
    position: "The position",
    played: "What you played",
    better: "The better move",
  },
  boardShows: "The board shows",
  /** When a Line, a Snapshot or an Exercise is complete. */
  canPlayOn: "You can play on from here.",
  /** The button that leads to it in an Opening, and the heading there. */
  playOnFromHere: "Play on from here",
  /** Short, for the row above the board. */
  playOn: "Play on",
  backToTree: "Back to the opening tree",
  /** The switches where the player plays on. */
  opponent: "Opponent",
  opponentHelp: { player: "I move", show: "Show", play: "Show and play" } satisfies Record<Help["opponent"], string>,
  strength: "Strength",
  strengths: { level: "My level", best: "Best moves" } satisfies Record<Help["strength"], string>,
  showOwnMove: "Show the best move for me",
  opponentConsiders: (sans: string[]) => `Your opponent considers ${new Intl.ListFormat("en-GB").format(sans)}.`,
  /** When the player has gone all the way back, or to a position a button shows, and the opponent is to move. */
  opponentWaits: "Move for your opponent, or press Opponent's move.",
  opponentMissing: {
    "no-engine": "Stockfish is not on your computer, so move for both sides.",
    busy: "Stockfish is busy, so move for both sides for now.",
  },
  playStockfish: "Play against Stockfish",
  startAgain: "Start again",
  whatWouldYouPlay: (side: Side) => `Your move as ${sideName(side)}. What would you play?`,
  engineMove: "The engine's move",
  /** On the same button, where it is the opponent that waits. */
  opponentMove: "Opponent's move",
  turn: (isOwn: boolean) => (isOwn ? "Your turn." : "Your opponent's turn."),
  /** Who chooses the opponent's moves. */
  opponentSource: (rating: number | null) => (rating === null ? "Stockfish" : `Maia-3 · ${rating}`),
  maiaName: "Maia-3",
  opponentIsBest: "Stockfish at full strength",
  judgedBy: "Stockfish",
  showEngineMove: "Show the engine's move",
  /** What the first move the player tries at a Turning Point is. */
  verdicts: {
    played: "That is the move you played in the game.",
    best: "That is the move the engine prefers.",
    costs: "That also costs you.",
    holds: "The engine sees no turning point in that move.",
  } satisfies Record<Verdict, string>,
  /** The moves tried on the board, the last ones if they are many. `step` is that of the first. */
  movesTried: (sans: string[], step: number) => {
    const left = Math.max(0, sans.length - MOVES_SHOWN);
    return `${left > 0 ? "… " : ""}${numberedLine(sans.slice(left), step + left)}`;
  },
  /** `own`: whether the move is the player's. */
  engineExpects: (move: string, own: boolean) => `The engine ${own ? "prefers" : "expects"} ${move}.`,
  /** Above the board when a game is over. */
  gameOver: { won: "Checkmate – you won", lost: "Checkmate – you lost", drawn: "Draw" },
  lineEnded: (mate: boolean) => (mate ? "Mate." : "A draw."),
  engineJudging: "The engine is judging…",
  notJudged: {
    "no-engine": "Stockfish is not on your computer, so this move is not judged.",
    busy: "Stockfish is busy, so this move is not judged. Try again in a while.",
  },
  busyButPlays: "Stockfish is busy, so the moves are not judged for now. Your opponent still plays.",
  /** Leads to the offer to download the Engine, at the top of the page. */
  toEngineOffer: "See how to get it",
  /** The number in the bar beside the board: how far ahead the leader is, in pawns or in moves until mate. */
  lead: (score: Score) =>
    "mate" in score ? `M${Math.abs(score.mate)}` : inUse.formats.number(Math.round(Math.abs(score.pawns) / 10) / 10, 1),
  /** What the bar says, in words. */
  leadInWords: (score: Score): string => {
    const leader = leaderOf(score);
    if (!leader) return "Level";
    return "mate" in score
      ? `Mate in ${Math.abs(score.mate)} for ${sideName(leader)}`
      : `${sideName(leader)} is ${text.lead(score)} pawns ahead`;
  },
  /** What the bar says where it has no score. `null`: the position is not judged. */
  judgement: (outlook: Outlook | null): string =>
    outlook ? `The engine's judgement, for you: ${text.outlooks[outlook]}` : "The engine has not judged this position",
  turningPointKeys: "Arrow keys: up and down to change position, right for the engine's move, left to go back.",
  /** `more`: whether others are shown above it. */
  unnamedHidden: (count: number, more: boolean) =>
    `${grouped(count)}${more ? " more" : ""} where the engine prefers another move, for reasons we cannot name.`,
  showUnnamed: "Show them",
  turningPointsPrivacy:
    "The games are those the app keeps for Your games, where you can read what it stores of each. When you go through games, it first looks for new ones on Lichess and Chess.com, unless it just did, and asks for older ones if your choice needs them. The older ones are kept if they come from Chess.com, and thrown away afterwards if they come from Lichess. The app also stores which games are gone through, and the positions of the turning points with the moves, the day of the game and how Stockfish judged them. All of it is on your computer until you remove the account.",
  engineNote:
    "The engine is Stockfish, free software under the GPL. It runs as a program of its own, which your computer fetches from the Stockfish project. It can be wrong, and small differences are left out.",
  stockfishPage: "https://stockfishchess.org/",
  notAffiliatedWithEngine: "Chess Trainer is not affiliated with Lichess, Chess.com or Stockfish.",
  settings: "Settings",
  sound: "Play sounds for moves and training sessions",
  theme: "Theme",
  themeHint: "The colors of the app. The board and the pieces are chosen below.",
  themeWhen: { dark: "When dark", light: "When light" },
  mode: "Light or dark",
  modes: { system: "Follow system", dark: "Dark", light: "Light" },
  followsSystem: (mode: "dark" | "light") => `Your system is set to ${mode} now.`,
  boardColors: "Board",
  pieceSet: "Pieces",
  level: "Level",
  levelHint:
    "Shows how opponents at this level usually reply, and teaches and practices the most common replies first. Also decides which openings are shown first, and how well your opponent plays when you play on.",
  findLevel: "Which level am I?",
  ratingHint: "Or find it from a rating you know. Lichess is a free chess site. New to chess? Choose Beginner.",
  accountsHint: "Add your accounts on Lichess and Chess.com, and the app finds your level from your ratings.",
  site: "Site",
  sites: { lichess: "Lichess", "chess-com": "Chess.com" } satisfies Record<Site, string>,
  username: "Username",
  addAccount: "Add",
  removeAccount: "Remove",
  removeAccountOf: (username: string, site: string) => `Remove ${username} on ${site}`,
  keepUpToDate: "Look for new games when the app opens",
  isKeptUpToDate: "The app looks for new games of this account when it opens, at most once a day. You can turn it off here.",
  impossibleUsername: "Usernames have 2 to 30 letters, digits, hyphens and underscores.",
  findMyLevel: "Find my level",
  findingLevel: "Looking…",
  levelWaitsForGames: "The app is fetching games, so this may take a few minutes.",
  levelNames: {
    beginner: "Beginner",
    improving: "Improving",
    experienced: "Experienced",
  } satisfies Record<Level, string>,
  /** On Lichess. The same limits as `Level` in the Trainer. */
  levelRatings: {
    beginner: "Below 1100",
    improving: "1100 to 1499",
    experienced: "1500 and up",
  } satisfies Record<Level, string>,
  /** With Chess.com too, for those who only know their rating there. */
  levelLimits: (level: Level): string => {
    const [blitz, rapid] = text.ratingTable.rows[level];
    return `${text.levelNames[level]}. Lichess: ${text.levelRatings[level].toLowerCase()}. Chess.com, approximately: blitz ${blitz.toLowerCase()}, rapid ${rapid.toLowerCase()}.`;
  },
  levelsHelp: "What do the levels mean?",
  levelsIntro:
    "Your level is how strong the opponents you meet are. It decides which openings are shown first, how many lines the app suggests, which replies count as common, and which exercises you get. Nothing is locked, and you can change it at any time.",
  /** With a hyphen in Maia-3 that does not break the line. */
  levelsColumns: ["Level", "Lichess", "Chess.com blitz", "Chess.com rapid", "Maia\u20113 plays as", "Lines per opening", "An opening has this level when"],
  /** The same as `maia_rating` in the Trainer. */
  levelMaiaRatings: { beginner: "1050", improving: "1300", experienced: "2050" } satisfies Record<Level, string>,
  levelLines: { beginner: "5", improving: "10", experienced: "All" } satisfies Record<Level, string>,
  /** The rule is `suits` in the Trainer. */
  levelOpenings: {
    beginner: "At least two of our sources recommend it for beginners, and none says it is harder than moderate to learn.",
    improving: "At least one of our sources recommends it for beginners, but it is harder than moderate to learn. Or it is not harder, but fewer than two recommend it.",
    experienced: "It is harder than moderate to learn, and none of our sources recommends it for beginners.",
  } satisfies Record<Level, string>,
  levelsNote:
    "New to chess? Choose Beginner. The rule for openings is our own. The sources are on the page of each opening. An opening they say nothing about has no level, and is shown with those for later. You can choose another number of lines under Settings.",
  levelsRatingsNote:
    "Lichess and Chess.com count ratings in different ways. At these levels, the same player usually has a lower number on Chess.com: 1100 on Lichess is about 500 in blitz and 800 in rapid there. The limits are set on Lichess, and those for Chess.com are approximate.",
  levelsMaiaNote:
    "Maia-3 is an opponent you can download, which plays as people with a given rating on Lichess do. For each level, we tried ratings 150 apart and chose the one whose mistakes were closest in size to those of real players at that level. It need not be in the middle of the level: for Experienced it is 2050, because at 1750 Maia-3 made more and larger mistakes than the players did.",
  levelsMaiaLink: {
    label: "How we measured it",
    url: "https://github.com/Avec112/chess-trainer/blob/main/docs/research/2027-01-01-measured-opponent.md",
  },
  foundRating: (speed: "blitz" | "rapid", rating: number, level: string, isUncertain: boolean) =>
    `${speed === "blitz" ? "Blitz" : "Rapid"} ${rating}: ${level}${isUncertain ? " (uncertain)" : ""}`,
  lookupFailures: {
    unknownAccount: "No such account",
    noRating: "No blitz or rapid rating found",
    tooManyRequests: "Too many requests. Try again later.",
    noConnection: "Could not connect. Try again later.",
    site: "The site gave no usable answer. Try again later.",
  } satisfies Record<LookupFailure, string>,
  suggestedLevel: (level: string, isUncertain: boolean) =>
    isUncertain ? `${level} may suit you, but your ratings are uncertain.` : `${level} suits you.`,
  noLevelFound: "No level found. See why next to each account.",
  sameLevel: "You already use this level.",
  useLevel: "Use this level",
  accountsPrivacy:
    "The app sends the usernames to the sites when you choose Find my level, Check now or Fetch older games, also on Today, or go through games. By itself, it does so only for the accounts you tick here or on Today, at most once a day. Removing an account also removes its games and turning points. The app is not affiliated with Lichess or Chess.com.",
  /**
   * Rounded from the tables by ChessGoals, updated in July 2026, for a Lichess blitz rating of 1090 and 1490.
   * They have no numbers for lower FIDE ratings.
   */
  ratingTable: {
    columns: ["Level", "Lichess", "Chess.com blitz", "Chess.com rapid", "FIDE"],
    /** What comes after the rating on Lichess. */
    rows: {
      beginner: ["Below 500", "Below 800", "–"],
      improving: ["500 to 1099", "800 to 1349", "–"],
      experienced: ["1100 and up", "1350 and up", "1650 and up"],
    } satisfies Record<Level, string[]>,
  },
  ratingTableHint: "The numbers are approximate. There are none for lower FIDE ratings.",
  ratingLink: { label: "Compare more ratings at ChessGoals", url: "https://chessgoals.com/rating-comparison/" },
  amount: "How much to learn",
  amountHint:
    "Decides how many lines the app suggests for each opening or numbered step in the course. Nothing you have learned is lost.",
  amounts: {
    "follow-level": "Follow my level",
    "a-little": "A little (up to 5 lines)",
    more: "More (up to 10 lines)",
    everything: "Everything (all lines)",
  } satisfies Record<Amount, string>,
  againstE4: "Your opening against 1. e4",
  againstE4Help: "Which one should I choose?",
  useInCourse: (opening: string) => `Use the ${opening} in the course`,
  againstE4Why:
    "1. e4 is the most common first move, and you only need one good reply to it. Both of these are recommended for beginners, and about equally hard to learn, so pick the one you like. You can change it at any time, and nothing you have learned is lost.",
  againstE4Differences: {
    "scandinavian-defense":
      "You play d5 and attack White's pawn at once. Your queen comes out early, so White can chase it, but your setup is much the same in most games.",
    "caro-kann-defense":
      "You play c6 first and d5 next. Your center is solid and your queen can stay at home, but your plan depends more on what White does.",
  } satisfies Record<AgainstE4, string>,
  againstE4Advice: "Not sure? Keep the Scandinavian. Its first five lines prepare you for a little more of what White plays.",
  againstE4Openings: {
    "scandinavian-defense": "Scandinavian Defense",
    "caro-kann-defense": "Caro-Kann Defense",
  } satisfies Record<AgainstE4, string>,
  updates: "Updates",
  updateChecksHint: () =>
    `The app asks GitHub when it starts and every day at ${inUse.formats.time("20:00")}. You decide whether to update.`,
  currentVersion: (version: string) => `You have version ${version}.`,
  updateChecks: "Look for new versions",
  region: "Region",
  regionHint: "Decides how dates, times and numbers are written, and which day a week begins on.",
  regionOfComputer: (name: string | undefined) => `As on this computer${name ? ` (${name})` : ""}`,
  regionGives: () => {
    const { day, time, number, firstWeekday } = inUse.formats;
    return `${day("2026-01-30")}, ${time("18:30")} and ${number(12345.6, 1)}. The week begins on ${WEEKDAYS[firstWeekday - 1]}.`;
  },
  updateFound: (version: string) => `Chess Trainer ${version} is available`,
  updateHint: "The app restarts when the update is done. Your progress and settings are kept.",
  updateNow: "Update now",
  updateLater: "Later",
  updating: (version: string) => `Updating to ${version}`,
  updateDownloading: "Downloading…",
  updateInstalling: "Installing…",
  updateFailed: "The update could not be installed",
  updateFailedHint: "You can keep using the version you have, or download the new one yourself.",
  openDownloadPage: "Open the download page",
  downloadPageFailed:
    "Your browser could not be opened. The address is https://github.com/Avec112/chess-trainer/releases/latest",
  close: "Close",
  progress: "Progress",
  resetHint: "Start over with no learned lines or solved exercises. Your settings, your weekly plan and what you have in focus are kept.",
  reset: "Reset progress…",
  resetQuestion: "Reset all progress?",
  resetWarning: "All learned lines, their schedule, your snapshots and your tries at the exercises will be removed. This cannot be undone.",
  resetConfirm: "Reset progress",
  resetDone: "Your progress has been reset.",
  cancel: "Cancel",
  about: "About",
  basics: "Basics",
  readBasics: "New to chess? Read the basics.",
  basicsGolden: "Protect your king. Don't leave pieces hanging. Punish your opponent's mistakes.",
  basicsHint:
    "These are rules of thumb, not laws. All of them have exceptions. Read them between your games, not during one.",
  beforeEveryMove: "Before every move",
  beforeEveryMoveList: [
    "What is my opponent threatening?",
    "Can any of my pieces be taken for free?",
    "Do I have any checks, captures or threats?",
    "What can my opponent do after the move I want to play?",
    "Is there a better move?",
  ],
  pieceValues: "What the pieces are worth",
  pieceValueList: [
    { piece: "wP", value: 1 },
    { piece: "wN", value: 3 },
    { piece: "wB", value: 3 },
    { piece: "wR", value: 5 },
    { piece: "wQ", value: 9 },
  ] satisfies { piece: Piece; value: number }[],
  kingValue: "The king has no number, since losing it loses the game.",
  /** With the page where each part can be trained. */
  basicsParts: [
    {
      name: "Opening",
      page: "openings",
      points: [
        "Fight for the center: e4, d4, e5 and d5.",
        "Bring out your knights and bishops early.",
        "Castle early, to get your king safe.",
        "Don't move the same piece twice without a good reason.",
        "Don't bring your queen out too early.",
        "Connect your rooks: clear the squares between them.",
      ],
    },
    {
      name: "Middlegame",
      page: "tactics",
      points: [
        "Look for forks, pins, skewers and discovered attacks.",
        "No tactic to play? Improve the piece that does the least.",
        "Put your rooks on open files, where there are no pawns.",
        "Trade pieces when you are ahead in material.",
        "Don't attack before you have enough pieces with you.",
        "Before you take back, see if there is something even better.",
      ],
    },
    {
      name: "Endgame",
      page: "mate",
      points: [
        "Bring your king out. With few pieces left, it is strong.",
        "Make a passed pawn, one that no enemy pawn can stop, and push it.",
        "Put your rook behind a passed pawn.",
        "Learn the basic checkmates.",
        "When you are winning, watch out for stalemate.",
      ],
    },
    {
      name: "Good habits",
      page: "turningPoints",
      points: [
        "Expect your opponent to see your threat.",
        "Take your time when the position is difficult.",
        "Look at your mistakes after each game.",
      ],
    },
  ] as const,
  sources: "Sources",
  basicsSources: [
    { label: "Chess Fundamentals, by José Raúl Capablanca", url: "https://www.gutenberg.org/ebooks/33870" },
    { label: "The Principles of the Opening, on Chess.com", url: "https://www.chess.com/article/view/the-principles-of-the-opening" },
    { label: "Chess Endgames: 10 Principles for Beginners, on Chess.com", url: "https://www.chess.com/article/view/chess-endgames" },
    { label: "Chess Piece Value, on Chess.com", url: "https://www.chess.com/terms/chess-piece-value" },
  ],
  aboutTitle: "About Chess Trainer",
  versionAndLicense: "Version and license",
  madeBy: "Made by Avec112. Copyright 2026 Avec112.",
  homePage: "https://github.com/Avec112/chess-trainer",
  license: {
    terms: "Free for noncommercial use under the PolyForm Noncommercial License 1.0.0.",
    url: "https://polyformproject.org/licenses/noncommercial/1.0.0",
  },
  whatIsNew: "What is new",
  newIn: (version: string) => `New in ${version}`,
  credits: "Credits",
  thirdPartyLicenses: "Third-party licenses",
  licensesFailed: "The licenses could not be shown.",
  creditList: [
    {
      what: "Opening names and ECO codes",
      credit: "The chess-openings collection by Lichess, in the public domain (CC0)",
      url: "https://github.com/lichess-org/chess-openings",
    },
    {
      what: "How often moves are played",
      credit: "Rated games from Lichess, in the public domain (CC0)",
      url: "https://database.lichess.org/",
    },
    {
      what: "Exercises",
      credit: "Puzzles from Lichess, in the public domain (CC0)",
      url: "https://database.lichess.org/#puzzles",
    },
    {
      what: "Chess engine",
      credit:
        "Stockfish, free software under the GPL-3.0. It is not part of the app: your computer fetches it from the Stockfish project when you ask for it.",
      url: "https://stockfishchess.org/",
      source: "https://github.com/official-stockfish/Stockfish",
    },
    {
      what: "Opponent that plays like people",
      credit:
        "Maia-3 by the Computational Social Science Lab at the University of Toronto. It is not part of the app: your computer fetches it from its makers' page when you ask for it.",
      url: "https://maiachess.com/",
      source: "https://huggingface.co/UofTCSSLab/Maia3-5M",
    },
  ],
  board: (side: Side) => `Chess board seen from ${side === "white" ? "White" : "Black"}'s side`,
  takenBy: (side: Side) => `Taken by ${side === "white" ? "White" : "Black"}`,
  promotion: "What does the pawn become?",
  pieceKind: (piece: Piece) => PIECE_KINDS[piece[1]],
  piece: (piece: Piece, square: string) => {
    const color = piece[0] === "w" ? "White" : "Black";
    return `${color} ${PIECE_KINDS[piece[1]]} on ${square}`;
  },
};
