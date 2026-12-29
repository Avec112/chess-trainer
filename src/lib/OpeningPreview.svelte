<script lang="ts" module>
  /** Between the preview and its card, in pixels. */
  const GAP = 8;
  const WIDTH = 240;
</script>

<script lang="ts">
  import Board from "./Board.svelte";
  import { numberedLine } from "./notation";
  import type { Opening } from "./trainer";

  interface Props {
    opening: Opening;
    /** The index of the Line the player searched for, if it was one. */
    line?: number;
    /** Where the card is in the window. The preview is beside it, so it never covers it. */
    card: DOMRect;
  }

  let { opening, line, card }: Props = $props();

  const path = $derived(opening.lines[line ?? 0].path);
  /** The Opening's typical position, or where the Line parts from all the others. */
  const step = $derived.by(() => {
    if (line === undefined) return opening.shows;
    const splits = opening.lines
      .filter((_, index) => index !== line)
      .map((other) => path.findIndex((node, index) => node !== other.path[index]));
    return Math.min(Math.max(opening.shows, ...splits), path.length - 1);
  });
  const moves = $derived(path.slice(1, step + 1).map((node) => opening.tree[node].position.lastMove!.san));

  const left = $derived(
    card.right + GAP + WIDTH <= window.innerWidth ? card.right + GAP : card.left - GAP - WIDTH,
  );
  let height = $state(0);
  /** Level with the card, but never outside the window. */
  const top = $derived(Math.max(Math.min(card.top, window.innerHeight - GAP - height), GAP));
</script>

<!-- Not read out: it is extra to the card, which leads to the same Opening. -->
<div class="preview" aria-hidden="true" bind:offsetHeight={height} style="left: {left}px; top: {top}px; width: {WIDTH}px">
  <Board position={opening.tree[path[step]].position} side={opening.side} />
  <p>{numberedLine(moves, 1)}</p>
  <p class="description">{opening.description}</p>
</div>

<style>
  .preview {
    position: fixed;
    z-index: 3;
    box-sizing: border-box;
    padding: 8px;
    background: var(--surface);
    border: 1px solid var(--faded);
    border-radius: 8px;
    box-shadow: 0 10px 30px #0007;
    /* The cards under it can still be pointed at. */
    pointer-events: none;
  }

  /* There is no room for the taken pieces, and hardly any are taken yet. The pieces would cover the letters and numbers. */
  .preview :global(:is(.taken, .rank, .file)) {
    display: none;
  }

  p {
    margin: 6px 2px 0;
    font-size: 14px;
    line-height: 1.35;
  }

  .description {
    color: var(--muted);
  }
</style>
