<script lang="ts">
  import { text } from "./text";
  import { leaderOf, type Outlook, type Score, type Side } from "./trainer";

  interface Props {
    /** White's chance of winning, from 0 to 100. `null` when the position is not judged. */
    white: number | null;
    /** The Engine's score, if it has one for the position. */
    score: Score | null;
    /** The Side at the bottom, as on the board beside it. */
    side: Side;
  }

  let { white, score, side }: Props = $props();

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
  /** The number is at the end of the one who is ahead, as on chess sites: the player's own, unless the opponent is. */
  const leads = $derived(score && (leaderOf(score) ?? side));
</script>

<div class="judged-by">
  <div
    class={["chances", side, { unjudged: white === null }]}
    role="img"
    aria-label={score ? text.leadInWords(score) : text.judgement(outlook)}
  >
    <!-- Not there until the position is judged, so it does not grow from nothing. -->
    {#if white !== null}<span class="share" style:height="{white}%"></span>{/if}
    {#if score && leads}<span class={["lead", leads, { top: leads !== side }]}>{text.lead(score)}</span>{/if}
  </div>
  <small aria-hidden={white === null}>{text.judgedBy}</small>
</div>

<style>
  .judged-by {
    position: relative;
    display: grid;
  }

  /* Wider than the bar, so it goes out on both sides, beside the taken pieces. */
  small {
    position: absolute;
    bottom: 6px;
    left: 50%;
    transform: translateX(-50%);
    font-size: 10px;
    line-height: 16px;
    color: var(--muted);
  }

  .chances {
    position: relative;
    display: flex;
    /* White's part is at the top when the board is seen from Black's side. */
    align-items: flex-start;
    box-sizing: border-box;
    /* Room for 12.4 and M12. */
    width: 30px;
    /* As tall as the board, which has a row of taken pieces above and below it. */
    margin: 28px 0;
    border: 1px solid var(--faded);
    border-radius: 4px;
    overflow: hidden;
    /* Black and White keep their own colors in every theme. */
    background: #16181b;
  }

  .chances.white {
    align-items: flex-end;
  }

  .chances.unjudged {
    border-style: dashed;
    background: none;
  }

  .share {
    width: 100%;
    background: #e9e7e2;
    transition: height 400ms ease-out;
  }

  /* The larger part is that of the one who is ahead, so the number is on their colour. */
  .lead {
    position: absolute;
    inset: auto 0 3px;
    font-size: 11px;
    font-weight: 600;
    line-height: 1;
    text-align: center;
    color: #e9e7e2;
  }

  .lead.top {
    inset: 3px 0 auto;
  }

  .lead.white {
    color: #16181b;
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
    .share {
      transition: none;
    }
  }
</style>
