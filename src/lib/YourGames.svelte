<script lang="ts" module>
  import * as trainer from "./trainer";

  /** The search in progress. It goes on when the player leaves the page, so they must not start another. */
  let progress = $state.raw<trainer.GameProgress | "starting" | null>(null);
  /** What went wrong in the last search. */
  let lookups = $state.raw<trainer.GameLookup[]>([]);

  async function lookUp(onfail: (error: unknown) => void, onlookedup: () => void) {
    if (progress) return;
    progress = "starting";
    lookups = [];
    try {
      lookups = await trainer.countGames((current) => (progress = current));
    } catch (error) {
      onfail(error);
    }
    progress = null;
    onlookedup();
  }
</script>

<script lang="ts">
  import { tick } from "svelte";
  import { takeLostFocus } from "./focus";
  import OpeningPreview from "./OpeningPreview.svelte";
  import { openingPreview } from "./preview.svelte";
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";

  interface Props {
    onstart: (request: SessionRequest) => void;
    /** Called when the player chooses an Opening in the app. */
    onopen: (id: string) => void;
    /** Called when the player goes back to the page with all Openings. */
    onall: () => void;
    onturningpoints: () => void;
    /** Called when the player wants to add an Account. */
    onaccounts: () => void;
    /** Called when a search ends, also after the player left the page. */
    onlookedup: () => void;
    onfail: (error: unknown) => void;
  }

  let { onstart, onopen, onall, onturningpoints, onaccounts, onlookedup, onfail }: Props = $props();

  let yours = $state.raw<trainer.YourGames | null>(null);
  let lookUpButton = $state<HTMLButtonElement>();
  const preview = openingPreview();

  const isSearching = $derived(progress !== null);
  const report = $derived(yours?.report);
  const isCounted = $derived(yours?.accounts.some(({ countedDaysAgo }) => countedDaysAgo !== null) ?? false);
  const groups = $derived(
    (Object.keys(text.groups) as trainer.RegisterGroup[])
      .map((group) => ({
        group,
        openings: report?.openings.filter((opening) => opening.group === group) ?? [],
      }))
      .filter(({ openings }) => openings.length > 0),
  );

  // Again when a search ends, also one that was started before the player left and returned.
  $effect(() => {
    void isSearching;
    trainer.yourGames().then((current) => {
      // Its row may go away without the pointer leaving it.
      preview.hide();
      yours = current;
    }, onfail);
  });

  function stateOf({ account, games, countedDaysAgo }: trainer.CountedAccount) {
    const failure = lookups.find(({ account: { site, username } }) => site === account.site && username === account.username)?.failure;
    const counted = countedDaysAgo === null ? text.notCounted : text.counted(games, countedDaysAgo);
    if (!failure) return counted;
    const reason = text.lookupFailures[failure];
    return countedDaysAgo === null ? reason : `${reason} (${counted})`;
  }

  async function changePeriod(period: trainer.Period) {
    try {
      await trainer.setGamesPeriod(period);
      yours = await trainer.yourGames();
    } catch (error) {
      onfail(error);
    }
  }

  async function cancel() {
    try {
      await trainer.cancelCounting();
    } catch (error) {
      onfail(error);
    }
    // The button that had the focus is about to disappear.
    await tick();
    lookUpButton?.focus();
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
          <p>{text.yourGamesHint}</p>
          <ul class="accounts">
            {#each yours.accounts as counted (`${counted.account.site} ${counted.account.username}`)}
              <li><span class="name">{counted.account.username}</span> {text.sites[counted.account.site]}: {stateOf(counted)}</li>
            {/each}
          </ul>
          {#if yours.accounts.some(({ isOutdated }) => isOutdated)}
            <p>{text.openingsChanged}</p>
          {/if}
          <div class="controls">
            <!-- Not disabled, so it keeps the focus. -->
            <button aria-disabled={isSearching} bind:this={lookUpButton} onclick={() => lookUp(onfail, onlookedup)}>
              {isSearching ? text.lookingUpGames : text.lookUpGames}
            </button>
            {#if isSearching}<button onclick={cancel}>{text.cancel}</button>{/if}
          </div>
          <p class="visually-hidden" role="status">
            {progress && progress !== "starting" ? text.fetchingGames(progress.account) : ""}
          </p>
          {#if progress && progress !== "starting"}
            <div class="working">
              <progress aria-label={text.fetchingGames(progress.account)} max={progress.mostGames} value={progress.games}
              ></progress>
              <span aria-hidden="true">{text.fetchedGames(progress.account, progress.games)}</span>
            </div>
          {/if}
        {/if}

        {#if isCounted}
          <label class="period">
            {text.gamesFrom}
            <select bind:value={() => yours!.period, changePeriod}>
              {#each Object.entries(text.periods) as [value, name] (value)}
                <option {value}>{name}</option>
              {/each}
            </select>
          </label>
          {#if yours.usedPeriod !== yours.period && report?.games}
            <p>{text.longerPeriod(yours.period, yours.usedPeriod)}</p>
          {/if}
          {#if yours.gamesWithoutMonth > 0 && yours.usedPeriod !== "all"}
            <p>{text.withoutMonth(yours.gamesWithoutMonth)}</p>
          {/if}
        {/if}
      </div>
      {#if report && report.games > 0}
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

  .period {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 20px 0 8px;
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
