<script lang="ts">
  import { fetchOlder, games } from "./games.svelte";
  import { text } from "./text";
  import type { KeptAccount } from "./trainer";

  interface Props {
    kept: KeptAccount;
    onfail: (error: unknown) => void;
  }

  let { kept, onfail }: Props = $props();

  const id = $props.id();
  const isFetching = $derived(games.progress !== null);
</script>

{#if kept.canFetchOlder}
  <button
    aria-label={text.fetchOlderGamesOf(kept.account)}
    aria-disabled={isFetching || kept.olderOpensIn > 0}
    aria-describedby="{id} fetching"
    onclick={() => kept.olderOpensIn === 0 && fetchOlder(kept.account, onfail)}
  >
    {text.fetchOlderGames}
  </button>
  {#if kept.olderOpensIn > 0 && !isFetching}
    <span {id}>{text.olderOpens(kept.olderOpensIn)}</span>
  {/if}
{/if}

<style>
  button {
    padding: 6px 12px;
    font-size: 14px;
  }

  /* Below, when the parent puts things beside each other. */
  span {
    flex-basis: 100%;
    color: var(--muted);
  }
</style>
