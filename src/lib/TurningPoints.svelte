<script lang="ts">
  import { onDestroy, tick, untrack } from "svelte";
  import AddToFocus from "./AddToFocus.svelte";
  import { cancelGoingThrough, engine, goThroughGames, refreshEngine, run } from "./engine.svelte";
  import EngineCores from "./EngineCores.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import ExploreBoard from "./ExploreBoard.svelte";
  import { Exploring, fromTurningPoint, quitEngine } from "./exploring.svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { takeLostFocus } from "./focus";
  import { games } from "./games.svelte";
  import GameSelection from "./GameSelection.svelte";
  import PageLink from "./PageLink.svelte";
  import PlayOn from "./PlayOn.svelte";
  import PlayOnSwitches from "./PlayOnSwitches.svelte";
  import type { Sound } from "./sound";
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
    focusChoices: trainer.FocusChoices;
    onfocuschange: (change: () => Promise<unknown>) => void;
    onfail: (error: unknown) => void;
    onsound: (sound: Sound) => void;
  }

  let { backLabel, onback, onstart, onaccounts, focusChoices, onfocuschange, onfail, onsound }: Props = $props();

  let screen = $state.raw<trainer.TurningPointsScreen | null>(null);
  let accounts = $state.raw<trainer.Account[]>([]);
  /** What there is to train with each Motif. */
  let motifs = $state.raw<trainer.MotifSummary[]>([]);
  /** Whether the player has opened the choice of cores. */
  let showsCores = $state(false);
  /** Whether the player asked for those where nothing can be named. */
  let showsUnnamed = $state(false);
  let selectedId = $state<number | null>(null);
  /** The board of the Turning Point that is shown, with the moves the player tries on it. */
  let exploring = $state.raw<Exploring | null>(null);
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

  /** The question asked last, so that a slow answer cannot replace a newer one, or a newer choice. */
  let asked = 0;

  function load() {
    const question = ++asked;
    Promise.all([trainer.turningPoints(), trainer.exercisesScreen(), trainer.accounts()]).then(
      ([current, exercises, added]) => {
        if (question !== asked) return;
        screen = current;
        motifs = exercises.motifs;
        accounts = added;
      },
      onfail,
    );
  }

  const isFetching = $derived(games.progress !== null);

  // Again when a run or a fetch ends, also one that was started before the player left and returned.
  $effect(() => {
    void isGoing;
    void isFetching;
    load();
  });
  refreshEngine((error) => onfail(error));

  // Another Turning Point starts with its position, and the player thinks before the Engine's move is shown.
  $effect(() => {
    if (shownId === undefined) return void (exploring = null);
    const board = untrack(() => new Exploring(fromTurningPoint(selected!), onfail, onsound));
    exploring = board;
    return () => board.leave();
  });
  onDestroy(() => quitEngine(onfail));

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
    asked++;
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
      if (!exploring?.takeBack()) return;
    } else if (event.key === "ArrowRight") {
      if (!exploring?.playEngineMove()) return;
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
    <div class="columns">
      <div class="box">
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
        {/if}
      </div>

      {#if screen.games > 0 || screen.exercises.total > 0}
        <div class="box">
          {#if screen.games > 0}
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
              <div class="controls">
                {#if screen.exercises.returnsInDays === null}
                  <button
                    class="primary"
                    aria-label={text.trainMotif(text.motifNames["your-games"])}
                    onclick={() => train("your-games")}
                  >
                    {text.trainExercises}
                  </button>
                {/if}
                <AddToFocus what={{ kind: "motif", motif: "your-games" }} choices={focusChoices} onchange={onfocuschange} />
              </div>
            </div>
          {/if}
        </div>
      {/if}
    </div>

    {#if selected && exploring}
      <h2>{text.turningPointCount(points.length)}</h2>
      <div class="points">
        <div class="shown" bind:this={shown}>
          <!-- Pieces do not slide from one Turning Point to the next, and neither does the bar. -->
          {#key exploring}
            <ExploreBoard {exploring} side={exploring.start.side} />
          {/key}
          <PlayOn
            {exploring}
            hasSwitches={false}
            onengineoffer={offer ? () => offer?.querySelector("button")?.focus() : undefined}
            {onfail}
          />
        </div>
        <div>
          <div class="help">
            <PlayOnSwitches place="turningPoints" source={exploring.source} {onfail} />
          </div>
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
    flex-wrap: wrap;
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

  /* Stays in view while the player scrolls through the list. */
  .shown {
    position: sticky;
    top: 0;
    align-self: start;
  }

  /* Beside the board, which stays in view too. */
  .help {
    position: sticky;
    top: 0;
    z-index: 1;
    padding-bottom: 10px;
    background: var(--background);
  }

  /* Not under the switches when the player steps to it. */
  ol button {
    scroll-margin-top: 110px;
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
    max-width: 60em;
    margin-top: 32px;
    font-size: 14px;
  }

  /* The page cuts off what is outside it. */
  section :focus-visible {
    outline-offset: -2px;
  }
</style>
