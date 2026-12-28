<script lang="ts">
  import { tick } from "svelte";
  import Board from "./Board.svelte";
  import { cancelGoingThrough, engine, goThroughGames, refreshEngine, run } from "./engine.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { takeLostFocus } from "./focus";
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

  let { backLabel, onback, onstart, onaccounts, onfail }: Props = $props();

  let screen = $state.raw<trainer.TurningPointsScreen | null>(null);
  let accounts = $state.raw<trainer.Account[]>([]);
  /** What there is to train with each Motif. */
  let motifs = $state.raw<trainer.MotifSummary[]>([]);
  /** Whether the player asked for those where nothing can be named. */
  let showsUnnamed = $state(false);
  let selectedId = $state<number | null>(null);
  let view = $state<View>("position");
  let goButton = $state<HTMLButtonElement>();
  let shown = $state<HTMLElement>();
  let list = $state<HTMLElement>();

  const isGoing = $derived(run.progress !== null);
  const going = $derived(run.progress === "starting" ? null : run.progress);
  const points = $derived(
    screen?.turningPoints.filter(({ gain }) => gain !== null || showsUnnamed || screen?.showsUnnamed) ?? [],
  );
  const unnamedHidden = $derived((screen?.turningPoints.length ?? 0) - points.length);
  /** The newest one until the player chooses. */
  const selected = $derived(points.find(({ id }) => id === selectedId) ?? points.at(0));
  const board = $derived.by(() => {
    if (!selected) return null;
    const { side, position, positionAfter, answer, best } = selected;
    if (view === "position") return { side, position };
    return view === "played"
      ? { side, position: positionAfter, arrow: answer ? { move: answer, by: "opponent" as const } : undefined }
      : { side, position, arrow: { move: best, by: "player" as const } };
  });
  const failures = $derived(run.result?.lookups.filter(({ failure }) => failure) ?? []);
  const outcome = $derived.by(() => {
    if (!run.result) return "";
    const { games, engineFailed } = run.result;
    const isNothingNew = games === 0 && !engineFailed && failures.length === 0 && !run.wasCancelled;
    return [games > 0 && text.wentThrough(games), isNothingNew && text.noNewGames, engineFailed && text.engineStopped]
      .filter(Boolean)
      .join(" ");
  });

  // Again when a run ends, also one that was started before the player left and returned.
  $effect(() => {
    void isGoing;
    Promise.all([trainer.turningPoints(), trainer.exercisesScreen(), trainer.accounts()]).then(
      ([current, exercises, added]) => {
        screen = current;
        motifs = exercises.motifs;
        accounts = added;
      },
      onfail,
    );
  });
  refreshEngine((error) => onfail(error));

  const summaryOf = (motif: trainer.Motif) => motifs.find((summary) => summary.motif === motif);

  /** Whether the Motif has something to ask today. */
  function canTrain(motif: trainer.Motif) {
    const summary = summaryOf(motif);
    return summary !== undefined && summary.total > 0 && summary.returnsInDays === null;
  }

  function train(motif: trainer.Motif) {
    // The player's own games have no examples.
    onstart({ motif, showsExamples: motif !== "your-games" && !summaryOf(motif)?.isStarted, canTrain: true });
  }

  function progressLabel({ account, game, games }: trainer.GoingThrough) {
    if (games === 0) return text.fetchingGames(account);
    return text.gameNumber(game, games, accounts.length > 1 ? account : null);
  }

  async function cancel() {
    await cancelGoingThrough(onfail);
    // The button that had the focus is about to disappear.
    await tick();
    goButton?.focus();
  }

  async function select(id: number) {
    selectedId = id;
    // A moment to think before the moves are shown.
    view = "position";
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
    if (!selected || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    const change = event.key === "ArrowUp" || event.key === "ArrowLeft" ? -1 : 1;
    if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      const next = points[points.indexOf(selected) + change];
      // At the ends of the list, the key scrolls the page as usual.
      if (!next) return;
      select(next.id);
    } else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      const next = VIEWS[VIEWS.indexOf(view) + change];
      if (!next) return;
      view = next;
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
    {#if !engine.state.available}
      <p>{text.engineUnavailable}</p>
    {:else if accounts.length === 0}
      <p>{text.turningPointsAccountNeeded}</p>
      <button class="primary" onclick={onaccounts}>{text.addAnAccount}</button>
    {:else if !engine.state.installed}
      <p>{text.engineNeeded}</p>
      <div><EngineDownload {onfail} /></div>
    {:else}
      <p>{text.goThroughHint}</p>
      <div class="controls">
        <!-- Not disabled, so it keeps the focus. It takes it over from the button that downloaded the Engine. -->
        <button aria-disabled={isGoing} bind:this={goButton} {@attach takeLostFocus} onclick={() => goThroughGames(onfail)}>
          {isGoing ? text.goingThrough : text.goThroughGames}
        </button>
        {#if isGoing}<button onclick={cancel}>{text.cancel}</button>{/if}
      </div>
      {#if going}
        <div class="working">
          {#if going.games > 0}
            <progress aria-label={text.goingThroughGamesOf(going.account)} max={going.games} value={going.game - 1}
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
              <button onclick={() => train(advice.train)}>
                {advice.train === "your-games" ? text.trainThesePositions : text.trainMotif(text.motifNames[advice.train])}
              </button>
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

    {#if selected && board}
      <h2>{text.turningPointCount(points.length)}</h2>
      <div class="points">
        <div class="shown" bind:this={shown}>
          <!-- Pieces do not slide from one Turning Point to the next. -->
          {#key selected.id}<Board {...board} />{/key}
          <div class="views" role="group" aria-label={text.boardShows}>
            {#each VIEWS as name (name)}
              <button aria-pressed={view === name} onclick={() => (view = name)}>
                {text.turningPointViews[name].name}
              </button>
            {/each}
          </div>
          <p class="says" aria-live="polite">{text.turningPointViews[view].says(selected)}</p>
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
    /* The board is as large as the window allows with the buttons and two lines of text under it, see App.svelte. */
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

  .views {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
    margin-top: 8px;
  }

  .views button {
    padding: 6px 4px;
    font-size: 14px;
  }

  .views button[aria-pressed="true"] {
    box-shadow: inset 0 -3px var(--accent);
  }

  .says {
    min-height: 3em;
    margin: 8px 0 0;
    font-size: 14px;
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
