<script lang="ts">
  import { tick } from "svelte";
  import { cancel, games } from "./games.svelte";
  import { text } from "./text";

  interface Props {
    /** Whether there is something to check that may be checked now. */
    canCheck: boolean;
    /** Whole minutes until it may be, 0 if there is no wait. */
    checkOpensIn: number;
    isPrimary?: boolean;
    /** Something to know about the check. */
    note: string;
    oncheck: () => void;
    onfail: (error: unknown) => void;
  }

  let { canCheck, checkOpensIn, isPrimary = false, note, oncheck, onfail }: Props = $props();

  let checkButton: HTMLButtonElement;

  const progress = $derived(games.progress === "starting" ? null : games.progress);
  const isFetching = $derived(games.progress !== null);
  const isOpen = $derived(canCheck && !isFetching);

  export function focus() {
    checkButton.focus();
  }

  async function stop() {
    await cancel(onfail);
    // The button that had the focus is about to disappear.
    await tick();
    // The player may have left the page meanwhile.
    checkButton?.focus();
  }
</script>

<div class="controls">
  <!-- Not disabled, so it keeps the focus. -->
  <button
    class={{ primary: isPrimary }}
    aria-disabled={!isOpen}
    aria-describedby="check-note check-opens fetching"
    bind:this={checkButton}
    onclick={() => isOpen && oncheck()}
  >
    {isFetching ? text.checkingGames : text.checkNow}
  </button>
  {#if isFetching}<button onclick={stop}>{text.cancel}</button>{/if}
  <span id="check-note" class="reason" role="status">{note}</span>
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

<style>
  .reason {
    align-self: center;
    color: var(--muted);
  }
</style>
