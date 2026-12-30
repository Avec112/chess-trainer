<script lang="ts">
  import { tick } from "svelte";
  import CheckControls from "./CheckControls.svelte";
  import { isRunFetching } from "./engine.svelte";
  import FetchOlder from "./FetchOlder.svelte";
  import { checkOne, games, keyOf } from "./games.svelte";
  import RatingChart from "./RatingChart.svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    /** A new one each time something may have changed. */
    screen: trainer.StartScreen;
    /** Called when the player wants to add an Account. */
    onaccounts: () => void;
    /** Called when the player has chosen whether an Account is kept up to date. */
    onkept: () => void;
    onfail: (error: unknown) => void;
  }

  let { screen, onaccounts, onkept, onfail }: Props = $props();

  let dashboard = $state.raw<trainer.Dashboard | null>(null);
  /** What the player chose to see, until the answer about it is there. */
  let choice = $state.raw<{ account: trainer.Account; speed: trainer.Speed | null } | null>(null);
  let controls = $state<CheckControls>();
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
      dashboard = current;
      choice = null;
      await tick();
      // Such as Fetch older games, when there are no more.
      if (!focused?.isConnected) controls?.focus();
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
      </div>
    {:else}
      <p>{text.dashboardAccountNeeded}</p>
      <button onclick={onaccounts}>{text.addAnAccount}</button>
    {/if}
  </div>

  {#if shown && answer}
    <h2>{text.sinceYouBegan(dashboard.beganOn, answer)}</h2>
    <div class="columns">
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
          <RatingChart ratings={shown.ratings} from={shown.ratingsFrom} beganOn={dashboard.beganOn} />
        {/if}
        <details>
          <summary>{text.howDoWeKnow}</summary>
          <p>{text.howWeKnow}</p>
        </details>
      </div>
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
