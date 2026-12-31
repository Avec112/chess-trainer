<script lang="ts">
  import { tick } from "svelte";
  import Calendars from "./Calendars.svelte";
  import CheckControls from "./CheckControls.svelte";
  import { isRunFetching } from "./engine.svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import FetchOlder from "./FetchOlder.svelte";
  import FocusBox from "./FocusBox.svelte";
  import GameCharts from "./GameCharts.svelte";
  import { checkOne, games, keyOf } from "./games.svelte";
  import RatingChart from "./RatingChart.svelte";
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";
  import WeekBox from "./WeekBox.svelte";

  interface Props {
    /** A new one each time something may have changed. */
    screen: trainer.StartScreen;
    openings: trainer.OpeningSummary[];
    onstart: (request: SessionRequest) => void;
    onexercises: (request: ExerciseRequest) => void;
    onturningpoints: () => void;
    /** Called when the Focus has changed. Brings a new `screen`. */
    onfocuschange: () => void;
    /** Called when the player wants to add an Account. */
    onaccounts: () => void;
    /** Called when the player has chosen whether an Account is kept up to date. */
    onkept: () => void;
    onfail: (error: unknown) => void;
  }

  let {
    screen,
    openings,
    onstart,
    onexercises,
    onturningpoints,
    onfocuschange,
    onaccounts,
    onkept,
    onfail,
  }: Props = $props();

  let dashboard = $state.raw<trainer.Dashboard | null>(null);
  /** What the player chose to see, until the answer about it is there. */
  let choice = $state.raw<{ account: trainer.Account; speed: trainer.Speed | null } | null>(null);
  let controls = $state<CheckControls>();
  let focusBox = $state<FocusBox>();
  /** Not for someone who is all new. Once shown it stays, also when the last thing chosen is removed. */
  let showsFocus = $state(false);
  /** As the Focus, and also with a plan. */
  let showsWeek = $state(false);
  /** The question asked last, so that a slow answer cannot replace a newer one, or a newer choice. */
  let asked = 0;

  const isFetching = $derived(games.progress !== null);
  const isFetchingForRun = $derived(isRunFetching());
  const shown = $derived(dashboard?.shown ?? null);
  const answer = $derived(shown?.answer);
  const chosen = $derived(choice ?? shown);
  const kept = $derived(
    chosen && dashboard?.accounts.find(({ account }) => keyOf(account) === keyOf(chosen.account)),
  );
  /** What the page says is still about the Account before. */
  const isAnotherAccount = $derived(chosen !== null && shown !== null && keyOf(chosen.account) !== keyOf(shown.account));
  /** What was trained most, until the player asks for the rest. */
  const MOST_TRAINED = 3;
  let showsAllTrained = $state(false);
  const trained = $derived(dashboard?.trained ?? []);
  const splitParts = $derived.by(() => {
    if (!dashboard?.split) return [];
    const { openings, exercises, yourGames } = dashboard.split;
    return [
      { name: text.openings, millis: openings, color: "var(--accent)" },
      { name: text.exercises, millis: exercises, color: "var(--muted)" },
      {
        name: text.motifNames["your-games"],
        millis: yourGames,
        color: "color-mix(in srgb, var(--accent) 55%, var(--background))",
      },
    ];
  });
  const splitTotal = $derived(splitParts.reduce((sum, { millis }) => sum + millis, 0));
  const mayFetchOlder = $derived(!isAnotherAccount && kept?.canFetchOlder);
  const checkNote = $derived.by(() => {
    if (!kept) return "";
    const failure = games.failures[keyOf(kept.account)];
    if (failure) return text.lookupFailures[failure];
    return kept.checkedDaysAgo === null ? "" : text.accountChecked(kept.checkedDaysAgo);
  });

  async function load() {
    const question = ++asked;
    try {
      const current = await trainer.dashboard();
      if (question !== asked) return;
      const focused = document.activeElement;
      const moveFocus = focusBox?.holdFocus();
      dashboard = current;
      showsFocus ||=
        screen.learnedLines > 0 ||
        current.trainedDays.length > 0 ||
        current.played !== null ||
        current.focus.chosen.length > 0;
      showsWeek ||= showsFocus || current.plannedDays.length > 0;
      choice = null;
      await tick();
      if (focused?.isConnected) {
        // A row that moved to another place is still there, but has lost the keyboard focus.
        if (document.activeElement !== focused) (focused as HTMLElement).focus();
        return;
      }
      if (moveFocus) moveFocus();
      // Such as Fetch older games, when there are no more.
      else controls?.focus();
    } catch (error) {
      onfail(error);
    }
  }

  // Again when a fetch ends, whoever started it.
  $effect(() => {
    void screen;
    void isFetching;
    void isFetchingForRun;
    load();
  });

  async function choose(account: trainer.Account, speed: trainer.Speed | null) {
    // At once, so that the next choice starts from this one.
    choice = { account, speed };
    asked++;
    try {
      await trainer.setShown(account, speed);
    } catch (error) {
      onfail(error);
    }
    load();
  }

  async function keepUpToDate(account: trainer.Account, on: boolean) {
    // An answer on its way is from before this.
    asked++;
    try {
      await trainer.setKeptUpToDate(account, on);
      onkept();
    } catch (error) {
      onfail(error);
    }
    load();
  }

  async function savePlan(days: trainer.PlannedDay[]) {
    // An answer on its way is from before this.
    asked++;
    try {
      await trainer.setPlannedDays(days);
    } catch (error) {
      onfail(error);
    }
    load();
  }

  async function changeFocus(change: () => Promise<unknown>) {
    // An answer on its way is from before this.
    asked++;
    try {
      await change();
    } catch (error) {
      onfail(error);
    }
    // The new screen loads the page again.
    onfocuschange();
  }
</script>

{#if dashboard}
  <div class="box choices">
    {#if chosen && kept}
      {#if dashboard.accounts.length > 1}
        <label>
          {text.account}
          <select
            value={keyOf(chosen.account)}
            onchange={({ currentTarget }) => choose(dashboard!.accounts[currentTarget.selectedIndex].account, null)}
          >
            {#each dashboard.accounts as { account } (keyOf(account))}
              <option value={keyOf(account)}>{text.accountName(account)}</option>
            {/each}
          </select>
        </label>
      {/if}
      {#if shown && shown.speeds.length > 0}
        <label>
          {text.speed}
          <select
            value={chosen.speed ?? shown.speed}
            disabled={isAnotherAccount}
            onchange={({ currentTarget }) => choose(chosen.account, shown.speeds[currentTarget.selectedIndex])}
          >
            {#each shown.speeds as speed (speed)}<option value={speed}>{text.speeds[speed]}</option>{/each}
          </select>
        </label>
      {/if}
      <CheckControls
        canCheck={kept.checkOpensIn === 0}
        checkOpensIn={kept.checkOpensIn}
        note={checkNote}
        oncheck={() => checkOne(kept.account, onfail)}
        {onfail}
        bind:this={controls}
      />
      <div class="kept">
        <label>
          <input
            type="checkbox"
            bind:checked={() => kept.isKeptUpToDate, (on) => keepUpToDate(kept.account, on)}
          />
          {text.keepUpToDate}
        </label>
        <span class="muted">
          {kept.keptFrom === null ? text.notFetched : text.keptGames(kept.games, kept.keptFrom, null)}
        </span>
        <!-- Without games there is no answer below to offer it. -->
        {#if kept.games === 0 && mayFetchOlder}<FetchOlder {kept} {onfail} />{/if}
      </div>
    {:else}
      <p>{text.dashboardAccountNeeded}</p>
      <button onclick={onaccounts}>{text.addAnAccount}</button>
    {/if}
  </div>

  {#if answer || trained.length > 0}
    <h2>{text.sinceYouBegan(dashboard.beganOn, answer ?? null)}</h2>
    <div class="columns">
      {#if shown && answer}
        <div class="box">
          <h3>{text.inYourGames}</h3>
          {#if answer.kind === "tooEarly"}
            <p class="progress">
              <progress aria-hidden="true" max={answer.of} value={answer.games}></progress>
              {text.gamesSinceYouBegan(answer.games, answer.of)}
            </p>
          {:else if answer.kind === "nothingBefore"}
            <p>
              {text.nothingBefore(answer.games, answer.of)}
              {#if mayFetchOlder}{text.olderMayHelp}{/if}
            </p>
            {#if kept && mayFetchOlder}<div class="older"><FetchOlder {kept} {onfail} /></div>{/if}
          {/if}
          {#if shown.rating}
            <p class="rating">{text.ratingChange(shown.rating)}</p>
            {#key `${keyOf(shown.account)} ${shown.speed}`}
              <RatingChart ratings={shown.ratings} beganOn={dashboard.beganOn} />
            {/key}
          {/if}
          <details>
            <summary>{text.howDoWeKnow}</summary>
            <p>{text.howWeKnow}</p>
          </details>
        </div>
      {/if}
      {#if trained.length > 0}
        <div class="box">
          <h3>{text.inWhatYouTrained}</h3>
          {#if trained.some(({ standing }) => standing.kind === "compared")}
            <div class="legend" aria-hidden="true">
              <span><span class="dot"></span>{text.before}</span>
              <span><span class="dot now"></span>{text.now}</span>
            </div>
          {/if}
          <ul class="trained">
            {#each showsAllTrained ? trained : trained.slice(0, MOST_TRAINED) as { what, standing } (what.kind === "opening" ? what.id : what.motif)}
              <li>
                <span class="what">{text.trainedIn(what)}</span>
                {#if standing.kind === "waiting"}
                  <progress aria-hidden="true" max={standing.need} value={standing.have}></progress>
                  <span class="muted">{text.untilAnswer(standing.have, standing.need, what.kind)}</span>
                {:else}
                  <span class="line" aria-hidden="true">
                    {#if standing.kind === "compared"}
                      <span class="dot" style:left="{(100 * standing.before.right) / standing.before.of}%"></span>
                    {/if}
                    <span class="dot now" style:left="{(100 * standing.now.right) / standing.now.of}%"></span>
                  </span>
                  <span class="muted">
                    {#if standing.kind === "compared"}
                      {text.beforeAndNow(standing.before, standing.now)}: <strong>{text.changes[standing.change]}</strong>
                    {:else}
                      {text.onlyNow(standing.now)}
                    {/if}
                  </span>
                {/if}
              </li>
            {/each}
          </ul>
          {#if trained.length > MOST_TRAINED}
            <button class="more" aria-expanded={showsAllTrained} onclick={() => (showsAllTrained = !showsAllTrained)}>
              {showsAllTrained ? text.showFewer : text.showAll}
            </button>
          {/if}
          <p class="hint">{text.trainedHint}</p>
        </div>
      {/if}
    </div>
  {/if}
  {#if showsFocus}
    <FocusBox
      focus={dashboard.focus}
      {openings}
      onchange={changeFocus}
      {onstart}
      {onexercises}
      {onturningpoints}
      {onfail}
      bind:this={focusBox}
    />
  {/if}
  {#if shown && shown.all.games > 0}<GameCharts since={shown.since} all={shown.all} />{/if}
  {#if showsWeek}
    <WeekBox
      plannedDays={dashboard.plannedDays}
      trainedDays={dashboard.trainedDays}
      today={dashboard.today}
      onsave={savePlan}
    />
  {/if}
  {#if dashboard.trainedDays.length > 0 || dashboard.played}
    <Calendars trainedDays={dashboard.trainedDays} played={dashboard.played} today={dashboard.today} />
  {/if}
  {#if splitParts.length > 0}
    <div class="box split">
      <h2>{text.howSplit}</h2>
      <div class="parts" aria-hidden="true">
        {#each splitParts.filter(({ millis }) => millis > 0) as { name, millis, color } (name)}
          <span style:flex-grow={millis} style:background={color}></span>
        {/each}
      </div>
      <ul class="legend">
        {#each splitParts as { name, millis, color } (name)}
          <li><span class="swatch" style:background={color}></span>{text.splitPart(name, millis, splitTotal)}</li>
        {/each}
      </ul>
    </div>
  {/if}
{/if}

<style>
  .choices {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 20px;
    margin-top: 32px;
  }

  /* How far a fetch has come, below the row. */
  .choices > :global(.working) {
    flex-basis: 100%;
    margin-top: 0;
  }

  .kept {
    display: flex;
    flex-basis: 100%;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 20px;
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 10px;
  }

  .kept label {
    cursor: pointer;
  }

  select {
    max-width: 20em;
  }

  input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  h2 {
    margin: 32px 0 12px;
    font-size: 24px;
    line-height: 1.25;
  }

  h3 {
    margin: 0 0 8px;
    font-size: 16px;
  }

  p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  .choices p {
    margin: 0;
  }

  .muted {
    color: var(--muted);
  }

  .progress {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
  }

  progress {
    accent-color: var(--accent);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .trained li {
    display: grid;
    /* Room for the longest text on one line. */
    grid-template-columns: minmax(0, 1fr) minmax(0, 19em);
    align-items: center;
    gap: 4px 16px;
    padding: 8px 0;
  }

  .what {
    grid-column: 1 / -1;
  }

  .trained progress {
    width: 100%;
  }

  /* From 0 to 100%, with room for half a dot at each end. */
  .line {
    position: relative;
    height: 2px;
    margin: 0 7px;
    background: color-mix(in srgb, var(--surface), var(--text) 25%);
  }

  .dot {
    display: inline-block;
    box-sizing: border-box;
    width: 14px;
    height: 14px;
    border: 2px solid var(--accent);
    border-radius: 50%;
  }

  /* Smaller, so that both are seen where they meet. */
  .now {
    width: 8px;
    height: 8px;
    background: var(--accent);
  }

  .line .dot {
    position: absolute;
    top: 50%;
    translate: -50% -50%;
  }

  .legend .dot {
    margin-right: 6px;
    vertical-align: middle;
  }

  strong {
    font-weight: 600;
    color: var(--text);
  }

  .more {
    margin: 8px 0;
    padding: 6px 12px;
    font-size: 14px;
  }

  .hint {
    margin-top: 8px;
    font-size: 14px;
  }

  .split {
    margin-top: 16px;
  }

  .split h2 {
    margin: 0 0 12px;
    font-size: 20px;
  }

  .split .legend {
    margin-top: 10px;
    font-size: 14px;
  }

  .older {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    margin-bottom: 12px;
  }

  .rating {
    font-size: 18px;
    color: var(--text);
  }

  details {
    margin-top: 12px;
  }

  summary {
    cursor: pointer;
  }

  details p {
    margin: 8px 0 0;
  }
</style>
