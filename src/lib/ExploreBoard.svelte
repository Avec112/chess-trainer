<script lang="ts">
  import type { Snippet } from "svelte";
  import Board from "./Board.svelte";
  import ChanceBar from "./ChanceBar.svelte";
  import type { Exploring } from "./exploring.svelte";
  import type { Side } from "./trainer";

  interface Props {
    exploring: Exploring;
    /** The Side at the bottom. The player's in the game, unless an Exercise was solved from the other. */
    side?: Side;
    /** The board of an Exercise that is not solved yet, in the place of this one beside the bar. */
    children?: Snippet;
  }

  let { exploring, side = exploring.point.side, children }: Props = $props();
</script>

<!-- The board of a Turning Point where the player tries moves for both Sides, with the bar that tells who is ahead. -->
<div class="judged">
  <ChanceBar
    white={exploring.explored?.white ?? null}
    score={exploring.explored?.score ?? null}
    {side}
  />
  <div>
    {#if children}
      {@render children()}
    {:else}
      <Board
        position={exploring.position}
        {side}
        turn={exploring.explored?.turn}
        arrow={exploring.shownNext
          ? { move: exploring.shownNext.move, by: exploring.isOwnTurn ? "player" : "opponent" }
          : undefined}
        legalMoves={exploring.explored?.legalMoves}
        onmove={exploring.isWaiting ? undefined : exploring.play}
      />
    {/if}
  </div>
</div>

<style>
  .judged {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 8px;
  }
</style>
