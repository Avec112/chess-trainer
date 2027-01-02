<script lang="ts">
  import type { Snippet } from "svelte";
  import Board from "./Board.svelte";
  import ChanceBar from "./ChanceBar.svelte";
  import type { Action } from "./EndingBar.svelte";
  import { gameOver, type Exploring } from "./exploring.svelte";
  import type { Position, Side } from "./trainer";

  interface Props {
    /** `null` until there are moves to try. The bar is empty then. */
    exploring: Exploring | null;
    /** The Side at the bottom. The player's in the game, unless an Exercise was solved from the other. */
    side: Side;
    /** Where the Line or the Exercise was complete. The bar tells if it was with mate, where there are no moves to try. */
    end?: Position;
    /** What follows when the game is over, where the page has something. */
    next?: Action;
    /** Another board in the place of this one beside the bar, as before an Exercise is solved. */
    children?: Snippet;
  }

  let { exploring, side, end, next, children }: Props = $props();

  /** White's chance where the game ended with mate. */
  const mated = $derived.by(() => {
    const last = end?.lastMove;
    if (!last?.san.endsWith("#")) return null;
    const winner = end?.pieces.find(({ square }) => square === last.to)?.piece[0];
    return winner === "w" ? 100 : 0;
  });
</script>

<!-- A board where the player tries moves, with the bar that tells who is ahead. -->
<div class="judged">
  <ChanceBar
    white={exploring ? (exploring.explored?.white ?? null) : mated}
    score={exploring?.explored?.score ?? null}
    {side}
  />
  <div>
    {#if children}
      {@render children()}
    {:else if exploring}
      <Board
        position={exploring.position}
        {side}
        turn={exploring.explored?.turn}
        arrows={exploring.arrows}
        legalMoves={exploring.explored?.legalMoves}
        onmove={exploring.canMove ? exploring.play : undefined}
        ending={gameOver(exploring, next)}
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
