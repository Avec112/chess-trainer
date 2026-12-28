<script lang="ts">
  import { text } from "./text";
  import type { Outlook, Side } from "./trainer";

  interface Props {
    /** White's chance of winning, from 0 to 100. `null` when the position is not judged. */
    white: number | null;
    /** The Side at the bottom, as on the board beside it. */
    side: Side;
  }

  let { white, side }: Props = $props();

  /** The least chance of each, as where the Trainer puts the chances before and after a Turning Point into words. */
  const OUTLOOKS: [number, Outlook][] = [
    [80, "winning"],
    [60, "better"],
    [40, "even"],
    [20, "worse"],
    [0, "losing"],
  ];

  const own = $derived(white === null ? null : side === "white" ? white : 100 - white);
  const outlook = $derived(own === null ? null : OUTLOOKS.find(([least]) => own >= least)![1]);
</script>

<!-- No number: the words for it are as exact as the judgement is. -->
<div class={["chances", side, { unjudged: white === null }]} role="img" aria-label={text.judgement(outlook)}>
  <!-- Not there until the position is judged, so it does not grow from nothing. -->
  {#if white !== null}<span style:height="{white}%"></span>{/if}
</div>

<style>
  .chances {
    position: relative;
    display: flex;
    /* White's part is at the top when the board is seen from Black's side. */
    align-items: flex-start;
    box-sizing: border-box;
    width: 16px;
    /* As tall as the board, which has a row of taken pieces above and below it. */
    margin: 28px 0;
    border: 1px solid var(--faded);
    border-radius: 4px;
    overflow: hidden;
    background: #16181b;
  }

  .chances.white {
    align-items: flex-end;
  }

  .chances.unjudged {
    border-style: dashed;
    background: none;
  }

  span {
    width: 100%;
    background: var(--text);
    transition: height 400ms ease-out;
  }

  /* Where the two have the same chance. */
  .chances:not(.unjudged)::after {
    content: "";
    position: absolute;
    inset: calc(50% - 1px) 0 auto;
    height: 2px;
    background: var(--accent);
  }

  @media (prefers-reduced-motion: reduce) {
    span {
      transition: none;
    }
  }
</style>
