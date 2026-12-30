<script lang="ts" module>
  import type { LevelSearch } from "./trainer";

  /** The search in progress. It goes on when the player leaves Settings, so they must not start another. */
  let running: Promise<LevelSearch> | null = null;
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { games, keyOf } from "./games.svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    level: trainer.Level;
    /** Whether the player came to add an Account. */
    hasFocus: boolean;
    onlevelchange: (level: trainer.Level) => void;
    onfail: (error: unknown) => void;
  }

  let { level, hasFocus, onlevelchange, onfail }: Props = $props();

  let accounts = $state.raw<trainer.KeptAccount[]>([]);
  let site = $state<trainer.Site>("lichess");
  let username = $state("");
  let isImpossible = $state(false);
  let isSearching = $state(false);
  /** Whether the app has just begun to look for new games of the first Account. */
  let wasFirst = $state(false);
  /** The answer for the Accounts in the list. Gone when the list changes. */
  let search = $state.raw<trainer.LevelSearch | null>(null);
  let usernameField: HTMLInputElement;
  let answer: HTMLElement;

  const suggestion = $derived(search?.suggestion);

  load().catch((error) => onfail(error));
  if (running) findLevel();
  onMount(() => {
    if (hasFocus) usernameField.focus();
  });

  async function load() {
    ({ accounts } = await trainer.yourGames());
  }

  async function keepUpToDate(account: trainer.Account, on: boolean) {
    try {
      await trainer.setKeptUpToDate(account, on);
      wasFirst = false;
      await load();
    } catch (error) {
      onfail(error);
    }
  }

  /** What the last search says about the Account at a place in the list. */
  function found(index: number) {
    const lookup = search?.lookups[index];
    if (lookup?.failure) return text.lookupFailures[lookup.failure];
    if (!lookup?.rating) return "";
    const { speed, value, level, isUncertain } = lookup.rating;
    return text.foundRating(speed, value, text.levelNames[level], isUncertain);
  }

  async function add(event: SubmitEvent) {
    event.preventDefault();
    try {
      isImpossible = !(await trainer.addAccount({ site, username }));
      if (isImpossible) return;
      username = "";
      search = null;
      await load();
      wasFirst = accounts.length === 1 && accounts[0].isKeptUpToDate;
    } catch (error) {
      onfail(error);
    }
  }

  async function remove(account: trainer.Account) {
    try {
      await trainer.removeAccount(account);
      delete games.failures[keyOf(account)];
      search = null;
      await load();
      wasFirst = false;
      // The button that had the focus is gone.
      usernameField.focus();
    } catch (error) {
      onfail(error);
    }
  }

  function useLevel(suggested: trainer.Level) {
    onlevelchange(suggested);
    // The button disappears.
    answer.focus();
  }

  async function findLevel() {
    if (isSearching) return;
    isSearching = true;
    search = null;
    try {
      running ??= trainer.findLevel();
      search = await running;
    } catch (error) {
      onfail(error);
    }
    running = null;
    isSearching = false;
  }
</script>

<p>{text.accountsHint}</p>

<form onsubmit={add}>
  <select aria-label={text.site} bind:value={site} disabled={isSearching}>
    {#each Object.entries(text.sites) as [value, name] (value)}
      <option {value}>{name}</option>
    {/each}
  </select>
  <input
    aria-label={text.username}
    placeholder={text.username}
    autocomplete="off"
    autocapitalize="off"
    spellcheck="false"
    bind:value={username}
    bind:this={usernameField}
    disabled={isSearching}
  />
  <button disabled={isSearching || !username.trim()}>{text.addAccount}</button>
</form>
{#if isImpossible}<p role="alert">{text.impossibleUsername}</p>{/if}

{#if accounts.length > 0}
  <ul>
    {#each accounts as { account, isKeptUpToDate }, index (`${account.site} ${account.username}`)}
      <li>
        <span class="name" id="account-{index}">{account.username}</span>
        <span>{text.sites[account.site]}</span>
        <span class="found">{found(index)}</span>
        <button
          aria-label={text.removeAccountOf(account.username, text.sites[account.site])}
          disabled={isSearching}
          onclick={() => remove(account)}>{text.removeAccount}</button
        >
        <label>
          <input
            type="checkbox"
            aria-describedby="account-{index}"
            bind:checked={() => isKeptUpToDate, (on) => keepUpToDate(account, on)}
          />
          {text.keepUpToDate}
        </label>
      </li>
    {/each}
  </ul>
{/if}
<p role="status">{wasFirst ? text.isKeptUpToDate : ""}</p>
{#if accounts.length > 0}
  <!-- Not disabled, so it keeps the focus. -->
  <button aria-disabled={isSearching} onclick={findLevel}>{isSearching ? text.findingLevel : text.findMyLevel}</button>
{/if}

<div role="status" tabindex="-1" bind:this={answer}>
  {#if suggestion}
    <p class="suggestion">
      {text.suggestedLevel(text.levelNames[suggestion.level], suggestion.isUncertain)}
      {#if suggestion.level === level}{text.sameLevel}{/if}
    </p>
  {:else if search}
    <p class="suggestion">{text.noLevelFound}</p>
  {:else if isSearching && games.progress}
    <p>{text.levelWaitsForGames}</p>
  {/if}
</div>
{#if suggestion && suggestion.level !== level}
  <button class="primary" onclick={() => useLevel(suggestion.level)}>{text.useLevel}</button>
{/if}
<p class="privacy">{text.accountsPrivacy}</p>

<style>
  p {
    margin: 8px 0;
  }

  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  select,
  form input {
    box-sizing: border-box;
    padding: 8px 12px;
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--muted);
    border-radius: 8px;
  }

  form input {
    width: 200px;
  }

  label {
    display: inline-flex;
    flex-basis: 100%;
    align-items: center;
    gap: 10px;
    cursor: pointer;
  }

  label input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  ul {
    margin: 8px 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
    padding: 4px 0;
    border-bottom: 1px solid var(--surface);
  }

  .name,
  .found,
  .suggestion {
    color: var(--text);
  }

  .name {
    overflow-wrap: anywhere;
  }

  .found {
    flex: 1;
  }

  .privacy {
    margin-bottom: 16px;
  }
</style>
