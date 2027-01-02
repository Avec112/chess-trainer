<script lang="ts">
  import { onDestroy } from "svelte";
  import { hasEngine, refreshEngine } from "./engine.svelte";
  import Board from "./Board.svelte";
  import ExploreBoard from "./ExploreBoard.svelte";
  import { Exploring, gameOver, quitEngine, type Start } from "./exploring.svelte";
  import { takeLostFocus } from "./focus";
  import PlayOn from "./PlayOn.svelte";
  import type { Sound } from "./sound";

  interface Props {
    /** Does not change. */
    start: Start;
    title: string;
    backLabel: string;
    onback: () => void;
    onfail: (error: unknown) => void;
    onsound: (sound: Sound) => void;
  }

  let { start, title, backLabel, onback, onfail, onsound }: Props = $props();

  // svelte-ignore state_referenced_locally
  const exploring = new Exploring(start, onfail, onsound);
  // svelte-ignore state_referenced_locally
  refreshEngine(onfail);

  const next = $derived({ label: backLabel, act: onback });

  onDestroy(() => {
    exploring.leave();
    quitEngine(onfail);
  });

  function onkeydown(event: KeyboardEvent) {
    // A dialog takes the key for itself.
    if (event.key !== "Escape" || document.querySelector("dialog[open]")) return;
    event.preventDefault();
    onback();
  }
</script>

<svelte:window {onkeydown} />

<!-- In the place of a page with moves, where the player plays on from the position it shows. -->
<div>
  {#if hasEngine()}
    <ExploreBoard {exploring} side={start.side} {next} />
  {:else}
    <Board
      position={exploring.position}
      side={start.side}
      turn={exploring.explored?.turn}
      legalMoves={exploring.explored?.legalMoves}
      onmove={exploring.canMove ? exploring.play : undefined}
      ending={gameOver(exploring, next)}
    />
  {/if}
</div>
<section class="details scrolls">
  <button class="link" onclick={onback}><span aria-hidden="true">‹</span> {backLabel}</button>
  <h1 tabindex="-1" {@attach takeLostFocus}>{title}</h1>
  <PlayOn {exploring} {onfail} />
</section>

<style>
  .details > :global(*) {
    flex-shrink: 0;
  }

  .details h1 {
    margin-block: 8px 12px;
  }
</style>
