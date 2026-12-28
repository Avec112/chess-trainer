<script lang="ts">
  import { tick, untrack } from "svelte";
  import Board from "./Board.svelte";
  import ChanceBar from "./ChanceBar.svelte";
  import { cancelGoingThrough, engine, goThroughGames, refreshEngine, run } from "./engine.svelte";
  import EngineCores from "./EngineCores.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { takeLostFocus } from "./focus";
  import GameSelection from "./GameSelection.svelte";
  import { numbered, stepOf } from "./notation";
  import PageLink from "./PageLink.svelte";
  import { keepVisible } from "./scroll";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    /** The name of the page the player came from. */
    backLabel: string;
    onback: () => void;
    onstart: (request: ExerciseRequest) => void;
    /** Called when the player wants to add an Account. */
    onaccounts: () => void;
    onfail: (error: unknown) => void;
  }

  type View = keyof typeof text.turningPointViews;
  const VIEWS = Object.keys(text.turningPointViews) as View[];
  /** The lines that are stored are answered at once. Only the Engine takes this long. */
  const JUDGING_AFTER_MS = 200;

  let { backLabel, onback, onstart, onaccounts, onfail }: Props = $props();

  let screen = $state.raw<trainer.TurningPointsScreen | null>(null);
  let accounts = $state.raw<trainer.Account[]>([]);
  /** What there is to train with each Motif. */
  let motifs = $state.raw<trainer.MotifSummary[]>([]);
  /** Whether the player has opened the choice of cores. */
  let showsCores = $state(false);
  /** Whether the player asked for those where nothing can be named. */
  let showsUnnamed = $state(false);
  let selectedId = $state<number | null>(null);
  /** The moves tried from the position of the Turning Point, for both Sides in turn, as the Trainer takes them. */
  let tried = $state.raw<string[]>([]);
  /** What the Trainer says about them. About the moves before, while it answers. */
  let explored = $state.raw<trainer.Explored | null>(null);
  /** What it has said about each line tried here, so that taking a move back does not ask the Engine again. */
  const answers = new Map<string, trainer.Explored>();
  /** The board with the move just made, until the Trainer answers with the position. */
  let ahead = $state.raw<trainer.Position | null>(null);
  let isWaiting = $state(false);
  /** Whether the answer takes so long that the Engine must be at it. */
  let isJudging = $state(false);
  /** Whether the Trainer is asked about a line. One at a time: a second line that needs the Engine would find it busy. */
  let isAsking = false;
  /** What the first move tried is. It stays while the line goes on from that move. */
  let verdict = $state<trainer.Verdict | null>(null);
  /** Whether the Engine's move is pointed out also when the player is to move. */
  let showsEngineMove = $state(false);
  let goButton = $state<HTMLButtonElement>();
  /** Where the page offers to download the Engine. */
  let offer = $state<HTMLElement>();
  let shown = $state<HTMLElement>();
  let list = $state<HTMLElement>();

  const isGoing = $derived(run.progress !== null);
  const going = $derived(run.progress === "starting" ? null : run.progress);
  /** What must be ticked before there are games to go through. */
  const unticked = $derived(
    (["accounts", "speeds"] as const).filter((group) => screen?.selection[group].length === 0),
  );
  const points = $derived(
    screen?.turningPoints.filter(({ gain }) => gain !== null || showsUnnamed || screen?.showsUnnamed) ?? [],
  );
  const unnamedHidden = $derived((screen?.turningPoints.length ?? 0) - points.length);
  /** The newest one until the player chooses. */
  const selected = $derived(points.find(({ id }) => id === selectedId) ?? points.at(0));
  /** The same when the list is read again. */
  const shownId = $derived(selected?.id);
  const steps = $derived(explored?.steps ?? []);
  const position = $derived(ahead ?? steps.at(-1)?.position ?? selected?.position);
  /** The step of the first move tried, counted from the start of the game. */
  const firstStep = $derived(selected ? stepOf(selected.moveNumber, selected.side) : 0);
  const isOwnTurn = $derived(explored?.turn === selected?.side);
  /** The Engine's move in the position on the board. Not known while the Trainer answers. */
  const next = $derived(isWaiting ? null : (explored?.next ?? null));
  /** The opponent's move shows what a move allows. The player's own is shown when they ask, so they can think first. */
  const shownNext = $derived(next && (!isOwnTurn || showsEngineMove) ? next : null);
  /** Why the position on the board is not judged, if the Engine was needed and could not. */
  const unjudged = $derived(
    !isWaiting && explored && !explored.ended && (explored.judging === "no-engine" || explored.judging === "busy")
      ? explored.judging
      : null,
  );
  /** What follows the moves tried: how the game ended, or the Engine's move. */
  const follows = $derived.by(() => {
    if (isWaiting || !explored) return "";
    // Only mate is written with the move.
    if (explored.ended) return text.lineEnded(steps.at(-1)?.move.san.endsWith("#") ?? false);
    return shownNext ? text.engineExpects(numbered(shownNext.move.san, firstStep + steps.length), isOwnTurn) : "";
  });
  const failures = $derived(run.result?.lookups.filter(({ failure }) => failure) ?? []);
  const outcome = $derived.by(() => {
    if (!run.result) return "";
    const { games, engineFailed, limits } = run.result;
    const isNothingNew =
      games === 0 && !engineFailed && failures.length === 0 && limits.length === 0 && !run.wasCancelled;
    return [games > 0 && text.wentThrough(games), isNothingNew && text.noNewGames, engineFailed && text.engineStopped]
      .filter(Boolean)
      .join(" ");
  });

  function load() {
    Promise.all([trainer.turningPoints(), trainer.exercisesScreen(), trainer.accounts()]).then(
      ([current, exercises, added]) => {
        screen = current;
        motifs = exercises.motifs;
        accounts = added;
      },
      onfail,
    );
  }

  // Again when a run ends, also one that was started before the player left and returned.
  $effect(() => {
    void isGoing;
    load();
  });
  refreshEngine((error) => onfail(error));

  // Another Turning Point starts with its position, and the player thinks before the Engine's move is shown.
  $effect(() => {
    if (shownId === undefined) return;
    untrack(() => {
      answers.clear();
      explored = null;
      showsEngineMove = false;
      explore([]);
    });
  });

  const summaryOf = (motif: trainer.Motif) => motifs.find((summary) => summary.motif === motif);

  /** Whether the Motif has something to ask today. */
  function canTrain(motif: trainer.Motif) {
    const summary = summaryOf(motif);
    return summary !== undefined && summary.total > 0 && summary.returnsInDays === null;
  }

  async function choose(selection: trainer.Selection) {
    if (!screen) return;
    // At once, so that the next change starts from this one.
    screen = { ...screen, selection };
    // What the last run said was about the games chosen then.
    run.result = null;
    try {
      await trainer.setSelection(selection);
    } catch (error) {
      onfail(error);
    }
    load();
  }

  function train(motif: trainer.Motif) {
    // The player's own games have no examples.
    onstart({ motif, showsExamples: motif !== "your-games" && !summaryOf(motif)?.isStarted, canTrain: true });
  }

  function progressLabel({ account, game, games, secondsLeft }: trainer.GoingThrough) {
    if (games === 0) return text.fetchingGames(account);
    const label = text.gameNumber(game, games, accounts.length > 1 ? account : null);
    return secondsLeft === null ? label : `${label} · ${text.timeLeft(secondsLeft)}`;
  }

  // The menu need not tell how a run went when the player is here, or comes here.
  $effect(() => {
    void run.result;
    run.isSeen = true;
  });

  async function cancel() {
    await cancelGoingThrough(onfail);
    // The button that had the focus is about to disappear.
    await tick();
    goButton?.focus();
  }

  /** The moves that a button plays from the position of the Turning Point. */
  const movesOf = (view: View, { playedUci, bestUci }: trainer.TurningPointView) =>
    view === "position" ? [] : [view === "played" ? playedUci : bestUci];

  /** The board with a piece moved. Castling, en passant and promotion come with the Trainer's answer. */
  const moved = ({ pieces }: trainer.Position, { from, to }: trainer.SquareMove): trainer.Position => ({
    pieces: pieces
      .filter(({ square }) => square !== to)
      .map((piece) => (piece.square === from ? { ...piece, square: to } : piece)),
    lastMove: { san: "", from, to, explanation: "" },
  });

  /** `null`: the Trainer knows no such line, so the board stays as it was. */
  function show(answer: trainer.Explored | null) {
    explored = answer;
    // As the Trainer writes the moves, which is how it writes the two that are stored.
    tried = (answer?.steps ?? []).map(({ uci }) => uci);
    ahead = null;
    isWaiting = false;
    isJudging = false;
    if (answer && tried.length <= 1) verdict = answer.verdict;
  }

  /** Goes to a line, and asks the Trainer about it. `position` is what the board shows until it answers. */
  async function explore(moves: string[], position: trainer.Position | null = null) {
    // What is said about one first move is not said about another.
    if (moves[0] !== tried[0]) verdict = null;
    tried = moves;
    isJudging = false;
    const known = answers.get(moves.join());
    if (known) return show(known);
    ahead = position;
    isWaiting = true;
    setTimeout(() => {
      if (tried === moves && isWaiting) isJudging = true;
    }, JUDGING_AFTER_MS);
    // The one that is asking goes on with the line the player has come to.
    if (isAsking) return;
    isAsking = true;
    try {
      while (isWaiting && selected) {
        const { id } = selected;
        const asked = tried;
        const answer = await trainer.exploreTurningPoint(id, asked);
        // Where the Engine could not judge, it may the next time.
        if (answer && id === shownId && (answer.judging === "stored" || answer.judging === "engine")) {
          answers.set(answer.steps.map(({ uci }) => uci).join(), answer);
        }
        // Not if the player has gone on to another line or Turning Point in the meantime.
        if (tried === asked) show(answer ?? explored);
      }
    } catch (error) {
      onfail(error);
    } finally {
      isAsking = false;
    }
  }

  function play({ from, to }: trainer.SquareMove) {
    if (!position || !explored?.legalMoves.some((legal) => legal.from === from && legal.to === to)) return;
    // The Trainer makes a pawn that reaches the last rank a queen.
    explore([...tried, from + to], moved(position, { from, to }));
  }

  /** Says whether there was one to play. */
  function playEngineMove() {
    if (!next || !position) return false;
    explore([...tried, next.uci], moved(position, next.move));
    return true;
  }

  /** Says whether there was a move to take back. */
  function takeBack() {
    if (tried.length === 0) return false;
    explore(tried.slice(0, -1));
    return true;
  }

  async function select(id: number) {
    selectedId = id;
    // The board may be below the window when its row is not.
    await tick();
    shown?.scrollIntoView({ block: "nearest" });
  }

  async function showUnnamed() {
    showsUnnamed = true;
    // The button that had the focus is gone. The first one it brought takes over.
    await tick();
    list?.querySelectorAll("button")[points.findIndex(({ gain }) => gain === null)]?.focus();
  }

  function onkeydown(event: KeyboardEvent) {
    // The arrow keys move the handles of the period.
    if (event.target instanceof HTMLInputElement && event.target.type === "range") return;
    if (!selected || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      const other = points[points.indexOf(selected) + (event.key === "ArrowUp" ? -1 : 1)];
      // At the ends of the list, the key scrolls the page as usual.
      if (!other) return;
      select(other.id);
    } else if (event.key === "ArrowLeft") {
      if (!takeBack()) return;
    } else if (event.key === "ArrowRight") {
      if (!playEngineMove()) return;
    } else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<section class="page scrolls">
  <button class="link" onclick={onback}><span aria-hidden="true">‹</span> {backLabel}</button>
  <h1 tabindex="-1" {@attach takeLostFocus}>{text.turningPoints}</h1>
  <p>{text.turningPointsHint}</p>
  {#if screen && engine.state}
    {#if accounts.length > 0}
      <GameSelection
        {accounts}
        selection={screen.selection}
        firstMonth={screen.firstMonth}
        thisMonth={screen.thisMonth}
        disabled={isGoing}
        onchange={choose}
      />
    {/if}
    {#if !engine.state.available}
      <p>{text.engineUnavailable}</p>
    {:else if accounts.length === 0}
      <p>{text.turningPointsAccountNeeded}</p>
      <button class="primary" onclick={onaccounts}>{text.addAnAccount}</button>
    {:else if !engine.state.installed}
      <p>{text.engineNeeded}</p>
      <div bind:this={offer}><EngineDownload {onfail} /></div>
    {:else}
      <p>{text.goThroughHint}</p>
      <p>
        {text.engineCoresUsed(engine.state.cores, engine.state.threads)}
        {#if engine.state.steps.length > 1}
          <button
            class="link"
            aria-expanded={showsCores}
            aria-controls="cores-choice"
            onclick={() => (showsCores = !showsCores)}
          >
            {text.change}
          </button>
        {/if}
      </p>
      <div id="cores-choice">
        {#if showsCores}<EngineCores {onfail} />{/if}
      </div>
      <div class="controls">
        <!-- Not disabled, so it keeps the focus. It takes it over from the button that downloaded the Engine. -->
        <button
          aria-disabled={isGoing || unticked.length > 0}
          aria-describedby="unticked"
          bind:this={goButton}
          {@attach takeLostFocus}
          onclick={() => unticked.length === 0 && goThroughGames(onfail)}
        >
          {isGoing ? text.goingThrough : text.goThroughGames(screen.games === 0)}
        </button>
        {#if isGoing}<button onclick={cancel}>{text.cancel}</button>{/if}
        <span id="unticked" class="unticked" role="status">
          {unticked.map((group) => text.nothingTicked[group]).join(" ")}
        </span>
      </div>
      {#if going}
        <div class="working">
          {#if going.games > 0}
            <progress
              aria-label={text.goingThroughGamesOf(going.account)}
              max={going.games}
              value={going.game - 1 + (going.steps > 0 ? going.step / going.steps : 0)}
            ></progress>
          {/if}
          <span aria-hidden="true">{progressLabel(going)}</span>
        </div>
      {/if}
      <!-- While it goes on, only a new Account is announced, not every game. -->
      <div class={{ outcome: true, "visually-hidden": isGoing }} role="status">
        {#if going}
          {going.games === 0 ? text.fetchingGames(going.account) : text.goingThroughGamesOf(going.account)}
        {:else if run.result}
          {outcome}
          <ul>
            {#each failures as { account, failure } (`${account.site} ${account.username}`)}
              <li>{text.accountFailed(account, failure!)}</li>
            {/each}
            {#each run.result.limits as { account, month } (`${account.site} ${account.username}`)}
              <li>{text.reachedLimit(account, month)}</li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}
    {#if screen.games > 0 && screen.firstDay && screen.lastDay}
      <p class="gone-through">{text.gamesGoneThrough(screen.games, screen.firstDay, screen.lastDay)}</p>

      <h2>{text.whatComesBack}</h2>
      <ul class="advice">
        {#each screen.advice as advice (advice.train)}
          <li>
            <div>
              <p class="found">{text.adviceFound(advice)}</p>
              <p>{text.adviceTip(advice)}</p>
            </div>
            {#if canTrain(advice.train)}
              <button onclick={() => train(advice.train)}>{text.trainMotif(text.motifNames[advice.train])}</button>
            {/if}
          </li>
        {:else}
          <li>{text.nothingComesBack}</li>
        {/each}
      </ul>
    {/if}

    {#if screen.exercises.total > 0}
      <div class="own">
        <div>
          <h2>{text.motifNames["your-games"]}</h2>
          <p>{text.ownExercises(screen.exercises)}</p>
        </div>
        {#if screen.exercises.returnsInDays === null}
          <button
            class="primary"
            aria-label={text.trainMotif(text.motifNames["your-games"])}
            onclick={() => train("your-games")}
          >
            {text.trainExercises}
          </button>
        {/if}
      </div>
    {/if}

    {#if selected && position}
      <h2>{text.turningPointCount(points.length)}</h2>
      <div class="points">
        <div class="shown" bind:this={shown}>
          <div class="judged">
            <!-- Pieces do not slide from one Turning Point to the next, and neither does the bar. -->
            {#key selected.id}
              <ChanceBar white={explored?.white ?? null} score={explored?.score ?? null} side={selected.side} />
              <div>
                <Board
                  {position}
                  side={selected.side}
                  turn={explored?.turn}
                  arrow={shownNext ? { move: shownNext.move, by: isOwnTurn ? "player" : "opponent" } : undefined}
                  legalMoves={explored?.legalMoves}
                  onmove={isWaiting ? undefined : play}
                />
              </div>
            {/key}
          </div>
          <div class="views" role="group" aria-label={text.boardShows}>
            {#each VIEWS as name (name)}
              <button
                aria-pressed={tried.join() === movesOf(name, selected).join()}
                onclick={() => explore(movesOf(name, selected))}
              >
                {text.turningPointViews[name]}
              </button>
            {/each}
          </div>
          <div class="steps">
            <!-- Not disabled, so they keep the focus when there is nothing more to step to. -->
            <button aria-disabled={tried.length === 0} onclick={takeBack}>{text.back}</button>
            <button aria-disabled={isJudging || !explored?.next} onclick={playEngineMove}>{text.engineMove}</button>
            <label><input type="checkbox" bind:checked={showsEngineMove} />{text.showEngineMove}</label>
          </div>
          <div class="says">
            <p aria-live="polite">
              {tried.length === 0 ? text.whatWouldYouPlay(selected.side) : verdict ? text.verdicts[verdict] : ""}
            </p>
            <p class="line">
              <span aria-live="polite">
                <span class="moves">{text.movesTried(steps.map(({ move }) => move.san), firstStep)}</span>
                {follows}
              </span>
              <span role="status">
                {isJudging ? text.engineJudging : unjudged ? text.notJudged[unjudged] : ""}
              </span>
              {#if unjudged === "no-engine" && offer}
                <button class="link" onclick={() => offer?.querySelector("button")?.focus()}>
                  {text.toEngineOffer}
                </button>
              {/if}
            </p>
          </div>
        </div>
        <div>
          <p class="keys">{text.turningPointKeys}</p>
          <ol bind:this={list}>
            {#each points as point (point.id)}
              <li>
                <button
                  aria-current={point === selected}
                  onclick={() => select(point.id)}
                  {@attach keepVisible(point.id === selectedId)}
                >
                  <span class="when">{text.turningPointTitle(point)}</span>
                  <strong>{point.missed ? text.missedChance : text.costYou}</strong>
                  <span>{text.turningPoint(point)}</span>
                  <!-- The same word twice says nothing. -->
                  {#if point.before !== point.after}
                    <span class="outlook">{text.outlook(point.before, point.after)}</span>
                  {/if}
                </button>
              </li>
            {/each}
          </ol>
        </div>
      </div>
    {/if}
    {#if unnamedHidden > 0}
      <p class="unnamed">
        {text.unnamedHidden(unnamedHidden, points.length > 0)}
        <button onclick={showUnnamed}>{text.showUnnamed}</button>
      </p>
    {/if}
  {/if}

  <footer>
    <p>{text.fairPlay}</p>
    <p>{text.turningPointsPrivacy} {text.notAffiliatedWithEngine}</p>
    <p>{text.engineNote}</p>
    <PageLink address={text.stockfishPage} />
  </footer>
</section>

<style>
  section {
    /* Keeps hidden labels inside, so they do not make the page taller than the window. */
    position: relative;
    max-width: none;
  }

  section > :not(.points) {
    max-width: 40em;
  }

  h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  ul,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .outcome:not(.visually-hidden) {
    margin-top: 12px;
  }

  .unticked {
    align-self: center;
    color: var(--muted);
  }

  .gone-through {
    margin-top: 12px;
  }

  .advice li,
  .own {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 10px 0;
    border-bottom: 1px solid var(--surface);
  }

  .advice p,
  .own p {
    margin: 0;
  }

  .advice {
    color: var(--muted);
  }

  .advice .found {
    color: var(--text);
  }

  .advice button,
  .own button {
    flex-shrink: 0;
  }

  .own {
    margin-top: 22px;
  }

  .own h2 {
    margin: 0;
  }

  .points {
    display: grid;
    /* The board is as large as the window allows with the bar beside it, and the buttons and three lines of text under it, see App.svelte. */
    grid-template-columns: minmax(0, calc(100vh - 48px - 56px - 106px)) minmax(280px, 1fr);
    gap: 28px;
    margin-top: 8px;
  }

  .judged {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 8px;
  }

  /* Stays in view while the player scrolls through the list. */
  .shown {
    position: sticky;
    top: 0;
    align-self: start;
  }

  .views,
  .steps {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
    margin-top: 6px;
  }

  /* Each as wide as its text, which the three above have no room for in a small window. */
  .steps {
    grid-template-columns: auto auto 1fr;
  }

  .views button,
  .steps button {
    padding: 6px 4px;
    font-size: 14px;
  }

  .steps button {
    padding-inline: 12px;
  }

  .views button[aria-pressed="true"] {
    box-shadow: inset 0 -3px var(--accent);
  }

  label {
    display: flex;
    justify-self: end;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    line-height: 1.15;
    cursor: pointer;
  }

  input {
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--accent);
  }

  /* As high with one line as with three, so the board stays in place. */
  .says {
    min-height: 57px;
    margin-top: 6px;
    font-size: 13px;
    line-height: 18px;
  }

  .says p {
    margin: 0;
  }

  .says p:first-child {
    font-size: 14px;
    line-height: 21px;
    color: var(--text);
  }

  .moves {
    margin-right: 4px;
    color: var(--text);
  }

  .keys {
    margin-bottom: 8px;
    font-size: 14px;
  }

  ol button {
    display: grid;
    gap: 2px;
    width: 100%;
    margin-bottom: 6px;
    padding: 8px 12px;
    font-size: 14px;
    line-height: 1.4;
    text-align: left;
  }

  ol button[aria-current="true"] {
    box-shadow: inset 3px 0 var(--accent);
  }

  .when,
  .outlook {
    color: var(--muted);
  }

  .unnamed {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
    margin-top: 12px;
  }

  .unnamed button {
    padding: 6px 12px;
    font-size: 14px;
  }

  footer {
    margin-top: 32px;
    font-size: 14px;
  }

  /* The page cuts off what is outside it. */
  section :focus-visible {
    outline-offset: -2px;
  }
</style>
