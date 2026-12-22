<script lang="ts">
  import { text } from "./text";
  import type { Position, Side } from "./trainer";

  let { position, side }: { position: Position; side: Side } = $props();

  const FILES = [..."abcdefgh"];
  const RANKS = [..."87654321"];

  const files = $derived(side === "white" ? FILES : [...FILES].reverse());
  const ranks = $derived(side === "white" ? RANKS : [...RANKS].reverse());
  const pieces = $derived(new Map(position.pieces.map((p) => [p.square, p.piece])));
  const squares = $derived(
    ranks.flatMap((rank, row) =>
      files.map((file, column) => ({
        name: file + rank,
        rankLabel: column === 0 ? rank : null,
        fileLabel: row === 7 ? file : null,
        dark: isDark(file, rank),
        lastMove: isLastMove(file + rank),
        piece: pieces.get(file + rank),
      })),
    ),
  );

  const isDark = (file: string, rank: string) => (FILES.indexOf(file) + Number(rank)) % 2 === 1;
  const isLastMove = (square: string) =>
    square === position.lastMove?.from || square === position.lastMove?.to;
</script>

<div class="board" role="group" aria-label={text.board(side)}>
  {#each squares as { name, rankLabel, fileLabel, dark, lastMove, piece } (name)}
    <div class={["square", { dark, "last-move": lastMove }]}>
      {#if rankLabel}<span class="rank" aria-hidden="true">{rankLabel}</span>{/if}
      {#if fileLabel}<span class="file" aria-hidden="true">{fileLabel}</span>{/if}
      {#if piece}
        <img src="/pieces/{piece}.svg" alt={text.piece(piece, name)} draggable="false" />
      {/if}
    </div>
  {/each}
</div>

<style>
  .board {
    --light: #ebecd0;
    --dark: #6f9152;
    --light-last-move: #f5f27a;
    --dark-last-move: #b9c840;
    container-type: inline-size;
    display: grid;
    grid-template: repeat(8, 1fr) / repeat(8, 1fr);
    aspect-ratio: 1;
    border-radius: 6px;
    overflow: hidden;
    box-shadow: 0 10px 30px #0007;
    user-select: none;
  }

  .square {
    position: relative;
    min-width: 0;
    min-height: 0;
    background: var(--light);
    color: var(--dark);
  }

  .square.last-move {
    background: var(--light-last-move);
  }

  .square.dark {
    background: var(--dark);
    color: var(--light);
  }

  .square.dark.last-move {
    background: var(--dark-last-move);
  }

  .rank,
  .file {
    position: absolute;
    font-size: clamp(8px, 2cqi, 13px);
    font-weight: 600;
    line-height: 1;
  }

  .rank {
    top: 5px;
    left: 4px;
  }

  .file {
    right: 5px;
    bottom: 4px;
  }

  img {
    position: absolute;
    inset: 3%;
    width: 94%;
    height: 94%;
  }
</style>
