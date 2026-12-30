<script lang="ts">
  import { tick } from "svelte";
  import { run } from "./engine.svelte";
  import { takeLostFocus } from "./focus";
  import { cancel, check, fetchOlder, games, keyOf } from "./games.svelte";
  import GameSelection from "./GameSelection.svelte";
  import OpeningPreview from "./OpeningPreview.svelte";
  import { openingPreview } from "./preview.svelte";
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    onstart: (request: SessionRequest) => void;
    /** Called when the player chooses an Opening in the app. */
    onopen: (id: string) => void;
    /** Called when the player goes back to the page with all Openings. */
    onall: () => void;
    onturningpoints: () => void;
    /** Called when the player wants to add an Account. */
    onaccounts: () => void;
    onfail: (error: unknown) => void;
  }

  let { onstart, onopen, onall, onturningpoints, onaccounts, onfail }: Props = $props();

  let yours = $state.raw<trainer.YourGames | null>(null);
  let checkButton = $state<HTMLButtonElement>();
  /** The question asked last, so that a slow answer cannot replace a newer one, or a newer choice. */
  let asked = 0;
  const preview = openingPreview();

  const progress = $derived(games.progress === "starting" ? null : games.progress);
  const isFetching = $derived(games.progress !== null);
  /** A run in Turning Points looks for new games first. */
  const isRunFetching = $derived(run.progress === "starting" || run.progress?.games === 0);
  const chosen = $derived(
    yours?.accounts.filter(({ account }) => yours!.selection.accounts.some((other) => keyOf(other) === keyOf(account))) ?? [],
  );
  /** What must be ticked before there are games to count. */
  const unticked = $derived(
    (["accounts", "speeds"] as const).filter((group) => yours?.selection[group].length === 0),
  );
  /** Until one of them may be checked. */
  const checkOpensIn = $derived(chosen.length > 0 ? Math.min(...chosen.map((kept) => kept.checkOpensIn)) : 0);
  const canCheck = $derived(!isFetching && chosen.length > 0 && checkOpensIn === 0);
  const report = $derived(yours?.report);
  const groups = $derived(
    (Object.keys(text.groups) as trainer.RegisterGroup[])
      .map((group) => ({
        group,
        openings: report?.openings.filter((opening) => opening.group === group) ?? [],
      }))
      .filter(({ openings }) => openings.length > 0),
  );

  async function load() {
    const question = ++asked;
    try {
      const current = await trainer.yourGames();
      if (question !== asked) return;
      const focused = document.activeElement;
      // Its row may go away without the pointer leaving it.
      preview.hide();
      yours = current;
      await tick();
      // Such as Fetch older games, when there are no more.
      if (!focused?.isConnected) checkButton?.focus();
    } catch (error) {
      onfail(error);
    }
  }

  // Again when a fetch ends, whoever started it.
  $effect(() => {
    void isFetching;
    void isRunFetching;
    load();
  });

  // The waits get shorter while the page is open.
  $effect(() => {
    if (!yours?.accounts.some((kept) => kept.checkOpensIn > 0 || kept.olderOpensIn > 0)) return;
    const timer = setTimeout(load, 60_000);
    return () => clearTimeout(timer);
  });

  async function choose(selection: trainer.Selection) {
    if (!yours) return;
    // At once, so that the next change starts from this one.
    yours = { ...yours, selection };
    asked++;
    // What the last run in Turning Points said was about the games chosen then.
    run.result = null;
    try {
      await trainer.setSelection(selection);
    } catch (error) {
      onfail(error);
    }
    load();
  }

  function stateOf({ account, games: count, keptFrom, checkedDaysAgo }: trainer.KeptAccount) {
    const failure = games.failures[keyOf(account)];
    const kept = keptFrom === null ? text.notFetched : text.keptGames(count, keptFrom, checkedDaysAgo);
    if (!failure) return kept;
    const reason = text.lookupFailures[failure];
    return keptFrom === null ? reason : `${reason} (${kept})`;
  }

  async function stop() {
    await cancel(onfail);
    // The button that had the focus is about to disappear.
    await tick();
    checkButton?.focus();
  }

  function train(id: string, lineToLearn: string | null) {
    onstart(
      lineToLearn
        ? { kind: "learn", openingId: id, lineId: lineToLearn }
        : { kind: "practiceOpening", openingId: id },
    );
  }
</script>

<section class="page" onscroll={preview.hide}>
  <button class="link" onclick={onall}><span aria-hidden="true">‹</span> {text.allOpenings}</button>
  <header>
    <h1 tabindex="-1" {@attach takeLostFocus}>{text.yourGames}</h1>
    <button onclick={onturningpoints}>{text.turningPoints}</button>
  </header>
  {#if yours}
    <div class="columns">
      <div class="box">
        {#if yours.accounts.length === 0}
          <p>{text.accountNeeded}</p>
          <button class="primary" onclick={onaccounts}>{text.addAnAccount}</button>
        {:else}
          <GameSelection
            accounts={yours.accounts.map(({ account }) => account)}
            selection={yours.selection}
            firstMonth={yours.firstMonth}
            thisMonth={yours.thisMonth}
            disabled={run.progress !== null}
            onchange={choose}
          />
          <p>{text.yourGamesHint}</p>
          <ul class="accounts">
            {#each yours.accounts as kept, index (keyOf(kept.account))}
              <li>
                <span class="state">
                  <span class="name">{kept.account.username}</span>
                  {text.sites[kept.account.site]}: {stateOf(kept)}
                  {#if kept.canFetchOlder && kept.olderOpensIn > 0 && !isFetching}
                    <span id="older-{index}" class="wait">{text.olderOpens(kept.olderOpensIn)}</span>
                  {/if}
                </span>
                {#if kept.canFetchOlder}
                  <button
                    aria-label={text.fetchOlderGamesOf(kept.account)}
                    aria-disabled={isFetching || kept.olderOpensIn > 0}
                    aria-describedby="older-{index} fetching"
                    onclick={() => kept.olderOpensIn === 0 && fetchOlder(kept.account, onfail)}
                  >
                    {text.fetchOlderGames}
                  </button>
                {/if}
              </li>
            {/each}
          </ul>
          <div class="controls">
            <!-- Not disabled, so it keeps the focus. -->
            <button
              class={{ primary: yours.accounts.every(({ keptFrom }) => keptFrom === null) }}
              aria-disabled={!canCheck}
              aria-describedby="unticked check-opens fetching"
              bind:this={checkButton}
              onclick={() => canCheck && check(onfail)}
            >
              {isFetching ? text.checkingGames : text.checkNow}
            </button>
            {#if isFetching}<button onclick={stop}>{text.cancel}</button>{/if}
            <span id="unticked" class="reason" role="status">
              {unticked.map((group) => text.nothingTicked[group]).join(" ")}
            </span>
            {#if checkOpensIn > 0 && !isFetching}
              <span id="check-opens" class="reason">{text.checkOpens(checkOpensIn)}</span>
            {/if}
          </div>
          <p id="fetching" class="visually-hidden" role="status">
            {progress ? text.fetchingGames(progress.account) : ""}
          </p>
          {#if progress}
            <div class="working">
              <!-- Without a value it only shows that something goes on, as nobody knows how many are new. A new one, since a value cannot be taken back. -->
              {#key progress.mostGames}
                <progress
                  aria-label={text.fetchingGames(progress.account)}
                  max={progress.mostGames}
                  value={progress.mostGames === null ? undefined : progress.games}
                ></progress>
              {/key}
              <span aria-hidden="true">{text.fetchedGames(progress.account, progress.games)}</span>
            </div>
          {/if}
        {/if}
      </div>
      {#if report && (report.games > 0 || chosen.some(({ keptFrom }) => keptFrom))}
        <div class="box">
          {#if report.hasAdvice}
            <h2>{text.focusOn}</h2>
            <ul class="advice">
              {#each report.focus as focus (`${focus.kind} ${focus.name}`)}
                <li>
                  {#if focus.kind === "taught"}
                    <div>
                      <h3>{focus.name}</h3>
                      <p>{text.oftenLeft(focus.left, focus.games, focus.moveNumber)}</p>
                    </div>
                    <button
                      aria-label={focus.lineToLearn ? text.learnOpening(focus.name) : text.practiceNamed(focus.name)}
                      onclick={() => train(focus.id, focus.lineToLearn)}
                      >{focus.lineToLearn ? text.learnShort : text.practiceShort}</button
                    >
                  {:else}
                    <div>
                      <h3>{focus.name}</h3>
                      <p>{text.oftenMet(focus.games, focus.ofGames, focus.side)}</p>
                    </div>
                    <span class="missing">{text.notInApp(focus.taughtFor)}</span>
                  {/if}
                </li>
              {:else}
                <li>{text.nothingToFocusOn}</li>
              {/each}
            </ul>
            {#if report.lessImportant.length > 0}
              <h2>{text.lessImportant}</h2>
              <ul>
                {#each report.lessImportant as { id, name } (id)}<li>{text.neverPlayed(name)}</li>{/each}
              </ul>
            {/if}
          {:else}
            <p>{text.tooFewGames}</p>
          {/if}
        </div>
      {/if}
    </div>

    {#if report && report.games > 0}
      <h2>{text.allOpeningsInGames}</h2>
      <p>{text.leavingHint}</p>
      <div class="columns tables">
        {#each groups as { group, openings } (group)}
          <div class="box">
            <table>
              <caption>{text.groups[group]}</caption>
              <thead>
                <tr>
                  <th scope="col">{text.opening}</th>
                  <th scope="col">{text.games}</th>
                  <th scope="col">{text.leftByYou}</th>
                  <th scope="col">{text.results}</th>
                  <th scope="col">{text.score}</th>
                </tr>
              </thead>
              <tbody>
                {#each openings as { id, name, taughtFor, games, leftByPlayer, results, scorePercent } (`${id} ${name}`)}
                  <tr>
                    <th scope="row">
                      {#if id}
                        <button class="link" onclick={() => onopen(id)} {...preview.on(id)}>{name}</button>
                      {:else}
                        {name}<span class="missing">{text.notInApp(taughtFor)}</span>
                      {/if}
                    </th>
                    <td>{games}</td>
                    <td>{id ? leftByPlayer : "–"}</td>
                    <td class="results">{results.won}–{results.drawn}–{results.lost}</td>
                    <td>{scorePercent === null ? "–" : `${scorePercent}%`}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/each}
      </div>
    {/if}

    <p class="notes">{text.fairPlay}</p>
    <p class="notes">{text.gamesPrivacy}</p>
  {/if}
</section>
{#if preview.shown}
  <!-- A new one for each Opening, so that pieces do not slide from one to the next. -->
  {#key preview.shown}<OpeningPreview {...preview.shown} />{/key}
{/if}
<svelte:window onkeydown={({ key }) => key === "Escape" && preview.hide()} />

<style>
  header {
    display: flex;
    align-items: start;
    justify-content: space-between;
    gap: 16px;
  }

  h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  h3 {
    margin: 0;
    font-size: 16px;
  }

  p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  ul {
    margin: 0 0 12px;
    padding: 0;
    list-style: none;
  }

  .accounts {
    color: var(--muted);
  }

  .accounts li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 4px 16px;
    padding: 4px 0;
  }

  /* The button goes below it when there is little room. */
  .state {
    flex: 1 1 16em;
  }

  .wait {
    display: block;
  }

  .accounts button {
    padding: 6px 12px;
    font-size: 14px;
  }

  .reason {
    align-self: center;
    color: var(--muted);
  }

  .name {
    margin-right: 8px;
    color: var(--text);
    overflow-wrap: anywhere;
  }

  .advice li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 10px 0;
    border-bottom: 1px solid var(--surface);
  }

  .advice p {
    margin: 0;
  }

  .missing {
    font-size: 13px;
    font-weight: 400;
    color: var(--muted);
    white-space: nowrap;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  caption {
    font-weight: 600;
    text-align: left;
  }

  th,
  td {
    padding: 4px 0 4px 16px;
    font-weight: 400;
    text-align: right;
    border-bottom: 1px solid var(--surface);
  }

  th:first-child {
    width: 100%;
    padding-left: 0;
    text-align: left;
  }

  thead th {
    font-size: 13px;
    color: var(--muted);
    white-space: nowrap;
  }

  th .link {
    font-size: inherit;
    color: var(--text);
  }

  th .link:hover {
    color: var(--accent);
  }

  .results {
    white-space: nowrap;
  }

  tbody .missing {
    display: block;
  }

  /* As many as there are groups. */
  @media (min-width: 2300px) {
    .tables {
      grid-template-columns: repeat(auto-fit, minmax(30em, 1fr));
    }
  }

  .notes {
    max-width: 60em;
    margin-top: 12px;
    font-size: 14px;
  }
</style>
