<script lang="ts">
  import Board from "./Board.svelte";
  import ChanceBar from "./ChanceBar.svelte";
  import type { Exploring } from "./exploring.svelte";

  interface Props {
    exploring: Exploring;
  }

  let { exploring }: Props = $props();
</script>

<!-- The board of a Turning Point where the player tries moves for both Sides, with the bar that tells who is ahead. -->
<div class="judged">
  <ChanceBar
    white={exploring.explored?.white ?? null}
    score={exploring.explored?.score ?? null}
    side={exploring.point.side}
  />
  <div>
    <Board
      position={exploring.position}
      side={exploring.point.side}
      turn={exploring.explored?.turn}
      arrow={exploring.shownNext
        ? { move: exploring.shownNext.move, by: exploring.isOwnTurn ? "player" : "opponent" }
        : undefined}
      legalMoves={exploring.explored?.legalMoves}
      onmove={exploring.isWaiting ? undefined : exploring.play}
    />
  </div>
</div>

<style>
  .judged {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 8px;
  }
</style>
