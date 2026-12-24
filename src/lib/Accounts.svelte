<script lang="ts">
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    level: trainer.Level;
    onlevelchange: (level: trainer.Level) => void;
    onfail: (error: unknown) => void;
  }

  let { level, onlevelchange, onfail }: Props = $props();

  let accounts = $state.raw<trainer.Account[]>([]);
  let site = $state<trainer.Site>("lichess");
  let username = $state("");
  let isImpossible = $state(false);
  let isSearching = $state(false);
  /** The answer for the Accounts in the list. Gone when the list changes. */
  let search = $state.raw<trainer.LevelSearch | null>(null);

  const suggestion = $derived(search?.suggestion);

  trainer.accounts().then((current) => (accounts = current), (error) => onfail(error));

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
      accounts = await trainer.accounts();
    } catch (error) {
      onfail(error);
    }
  }

  async function remove(account: trainer.Account) {
    try {
      await trainer.removeAccount(account);
      search = null;
      accounts = await trainer.accounts();
    } catch (error) {
      onfail(error);
    }
  }

  async function findLevel() {
    isSearching = true;
    search = null;
    try {
      search = await trainer.findLevel();
    } catch (error) {
      onfail(error);
    }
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
    disabled={isSearching}
  />
  <button disabled={isSearching || !username.trim()}>{text.addAccount}</button>
</form>
{#if isImpossible}<p role="alert">{text.impossibleUsername}</p>{/if}

{#if accounts.length > 0}
  <ul>
    {#each accounts as account, index (`${account.site} ${account.username}`)}
      <li>
        <span class="name">{account.username}</span>
        <span>{text.sites[account.site]}</span>
        <span class="found">{found(index)}</span>
        <button
          aria-label={text.removeAccountOf(account.username, text.sites[account.site])}
          disabled={isSearching}
          onclick={() => remove(account)}>{text.removeAccount}</button
        >
      </li>
    {/each}
  </ul>
  <button disabled={isSearching} onclick={findLevel}>{isSearching ? text.findingLevel : text.findMyLevel}</button>
{/if}

<div role="status">
  {#if suggestion}
    <p class="suggestion">
      {text.suggestedLevel(text.levelNames[suggestion.level], suggestion.isUncertain)}
      {#if suggestion.level === level}{text.sameLevel}{/if}
    </p>
  {/if}
</div>
{#if suggestion && suggestion.level !== level}
  <button class="primary" onclick={() => onlevelchange(suggestion.level)}>{text.useLevel}</button>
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
  input {
    box-sizing: border-box;
    padding: 8px 12px;
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--muted);
    border-radius: 8px;
  }

  input {
    width: 200px;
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
