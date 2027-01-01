<script lang="ts">
  import { untrack } from "svelte";
  import { engine, playsOpponent, setEnginePlays } from "./engine.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import type { Exploring } from "./exploring.svelte";
  import { takeLostFocus } from "./focus";
  import { text } from "./text";

  interface Props {
    exploring: Exploring;
    onfail: (error: unknown) => void;
  }

  let { exploring, onfail }: Props = $props();

  /** The buttons come with the first move, and then stay, so that they keep the focus. */
  let hasMoved = $state(false);
  const isAtStart = $derived(exploring.tried.length === 0);
  const isAgainst = $derived(playsOpponent());
  /** Whether the opponent would have moved from here, had the player not gone back to it. */
  const isWaitedFor = $derived(isAgainst && exploring.opponentWaits && !exploring.isOwnTurn);
  const canStartAgain = $derived(!isAtStart || isWaitedFor);
  /** Why the Engine does not play or judge. */
  const missing = $derived(isAgainst ? (exploring.opponentMissing ?? exploring.unjudged) : null);
  /** Whether the Engine was offered here. Then the box takes over the focus from the button that fetched it. */
  let wasOffered = false;

  // At first, and when the opponent is turned on or off.
  $effect(() => {
    void isAgainst;
    untrack(exploring.goOn);
  });

  $effect(() => {
    if (engine.state?.installed === false) wasOffered = true;
  });

  $effect(() => {
    if (!isAtStart) hasMoved = true;
  });
</script>

<!-- What the player does with the board when a Line, a Snapshot or an Exercise is complete. -->
<p aria-live="polite">
  {#if isAtStart}
    {isWaitedFor ? text.opponentWaits : isAgainst ? text.canPlayAgainst : text.canPlayOn}
  {:else}
    <span class="moves">
      {text.movesTried(
        exploring.steps.map(({ move }) => move.san),
        exploring.start.firstStep,
      )}
    </span>
    {exploring.follows}
  {/if}
  {missing ? text.opponentMissing[missing] : ""}
</p>
<div class={{ hidden: !hasMoved }}>
  <button aria-disabled={isAtStart} onclick={exploring.takeBack}>{text.back}</button>
  <button aria-disabled={!canStartAgain} onclick={() => canStartAgain && exploring.startAgain()}>{text.startAgain}</button>
</div>
<section>
  {#if engine.state?.installed}
    <label>
      <input
        type="checkbox"
        bind:checked={() => engine.state?.plays ?? false, (plays) => setEnginePlays(plays, onfail)}
        {@attach (box) => {
          if (wasOffered) takeLostFocus(box);
        }}
      />
      {text.playStockfish}
    </label>
  {:else if engine.state?.available}
    <details>
      <summary>{text.playStockfish}</summary>
      <EngineDownload {onfail} />
    </details>
  {/if}
</section>

<style>
  /* Together 116px, which the text above gives up: what is below stays in place. */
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
  }

  section {
    flex-shrink: 0;
    box-sizing: border-box;
    min-height: 40px;
    padding-block: 8px 12px;
    font-size: 14px;
    line-height: 20px;
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  label,
  summary {
    cursor: pointer;
  }

  input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--accent);
  }

  details[open] summary {
    margin-bottom: 8px;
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
