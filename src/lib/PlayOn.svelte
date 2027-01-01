<script lang="ts">
  import type { Exploring } from "./exploring.svelte";
  import { text } from "./text";

  interface Props {
    exploring: Exploring;
  }

  let { exploring }: Props = $props();

  /** The buttons come with the first move, and then stay, so that they keep the focus. */
  let hasMoved = $state(false);
  const isAtStart = $derived(exploring.tried.length === 0);

  $effect(() => {
    if (!isAtStart) hasMoved = true;
  });
</script>

<!-- What the player does with the board when a Line, a Snapshot or an Exercise is complete. -->
<p aria-live="polite">
  {#if isAtStart}
    {text.canPlayOn}
  {:else}
    <span class="moves">
      {text.movesTried(
        exploring.steps.map(({ move }) => move.san),
        exploring.start.firstStep,
      )}
    </span>
    {exploring.follows}
  {/if}
</p>
<div class={{ hidden: !hasMoved }}>
  <button aria-disabled={isAtStart} onclick={exploring.takeBack}>{text.back}</button>
  <button aria-disabled={isAtStart} onclick={() => isAtStart || exploring.explore([])}>{text.startAgain}</button>
</div>

<style>
  /* Together 88px, which the text above gives up: what is below stays in place. */
  p {
    box-sizing: border-box;
    flex-shrink: 0;
    /* As high with one line as with two. */
    min-height: 44px;
    margin: 0;
    font-size: 14px;
    line-height: 20px;
    color: var(--muted);
  }

  .moves {
    color: var(--text);
  }

  div {
    display: flex;
    flex-shrink: 0;
    gap: 8px;
    height: 32px;
    margin-bottom: 12px;
  }

  /* The room is there from the start. */
  .hidden {
    visibility: hidden;
  }

  button {
    padding: 4px 12px;
    font-size: 14px;
  }
</style>
