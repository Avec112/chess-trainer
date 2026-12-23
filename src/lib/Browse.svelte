<script lang="ts">
  import { untrack } from "svelte";
  import Board from "./Board.svelte";
  import MoveTree from "./MoveTree.svelte";
  import { numbered } from "./notation";
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";
  import { openArticle, type Guide, type Opening } from "./trainer";

  interface Props {
    opening: Opening;
    guide: Guide;
    lineIndex: number;
    onstart: (request: SessionRequest) => void;
  }

  let { opening, guide, lineIndex = $bindable(), onstart }: Props = $props();

  // Starts at the Opening's typical position, also when the player comes back from a session.
  let step = $state(untrack(() => Math.min(opening.shows, opening.lines[lineIndex].path.length - 1)));
  let articleFailed = $state(false);

  const line = $derived(opening.lines[lineIndex]);
  const progress = $derived(guide.lines.find(({ id }) => id === line.id));
  const node = $derived(line.path[step]);
  const position = $derived(opening.tree[node].position);
  const lastStep = $derived(line.path.length - 1);

  function goToStep(target: number) {
    step = Math.min(Math.max(target, 0), lastStep);
  }

  const indexOf = (lineId: string) => opening.lines.findIndex(({ id }) => id === lineId);

  /** Shows a move from the tree, staying on the current Line if the move is in it. */
  function goToNode(target: number) {
    if (!line.path.includes(target)) {
      lineIndex = guide.lines.map(({ id }) => indexOf(id)).find((index) => opening.lines[index].path.includes(target))!;
    }
    step = opening.lines[lineIndex].path.indexOf(target);
  }

  /** Moves to another Line in the order of the tree, at least as far as the first move that sets it apart. */
  function changeLine(change: number) {
    const current = guide.lines.findIndex(({ id }) => id === line.id);
    const nextIndex = indexOf(guide.lines[current + change]?.id);
    if (nextIndex === -1) return;
    const next = opening.lines[nextIndex];
    const split = next.path.findIndex((target, index) => target !== line.path[index]);
    step = Math.min(Math.max(step, split), next.path.length - 1);
    lineIndex = nextIndex;
  }

  async function readMore() {
    articleFailed = false;
    try {
      await openArticle(opening.id);
    } catch (error) {
      // Training does not depend on the browser, so only say it here.
      console.error(error);
      articleFailed = true;
    }
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (event.key === "ArrowLeft") goToStep(step - 1);
    else if (event.key === "ArrowRight") goToStep(step + 1);
    else if (event.key === "ArrowUp") changeLine(-1);
    else if (event.key === "ArrowDown") changeLine(1);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<div><Board {position} side={opening.side} /></div>
<section class="details">
  <h1>{opening.name} <span class="eco">{opening.eco}</span></h1>
  <button class="link" onclick={readMore}>{text.readMore}</button>
  {#if articleFailed}<p class="muted" role="alert">{text.browserFailed(opening.article)}</p>{/if}
  <div class="explanation" aria-live="polite">
    <h2>{position.lastMove ? numbered(position.lastMove.san, step) : text.start}</h2>
    <p>{position.lastMove?.explanation ?? text.startHint}</p>
  </div>
  <div class="controls">
    <button onclick={() => goToStep(step - 1)} disabled={step === 0}>{text.back}</button>
    <button onclick={() => goToStep(step + 1)} disabled={step === lastStep}>{text.forward}</button>
    {#if progress?.learned}
      <button
        class={{ primary: !progress.hasRest }}
        onclick={() => onstart({ kind: "practice", openingId: opening.id, lineId: line.id })}
      >
        {text.practice}
      </button>
      <button
        class={{ primary: progress.hasRest }}
        onclick={() => onstart({ kind: "learn", openingId: opening.id, lineId: line.id })}
      >
        {progress.hasRest ? text.learnRest : text.learnAgain}
      </button>
    {:else}
      <button class="primary" onclick={() => onstart({ kind: "learn", openingId: opening.id, lineId: line.id })}>
        {text.learn}
      </button>
    {/if}
    <button onclick={() => onstart({ kind: "practiceOpening", openingId: opening.id })}>
      {text.practiceOpening}
    </button>
  </div>
  <p class="muted keys">{text.keysHint}</p>
  {#if guide.laterMoves.length > 0}<p class="muted later">{text.laterMovesHint}</p>{/if}
  <div class="tree" role="group" aria-label={text.moves}>
    <MoveTree {opening} {guide} {line} current={node} onselect={goToNode} />
  </div>
</section>

<style>
  .tree {
    flex: 1;
    min-height: 0;
    margin-top: 12px;
    overflow-y: auto;
  }

  .details .keys {
    margin-top: 20px;
  }

  .details .keys,
  .details .later {
    font-size: 13px;
  }

  .eco {
    font-size: 15px;
    font-weight: 400;
    color: var(--muted);
  }

  .link {
    align-self: start;
    margin-top: 4px;
  }

  .explanation {
    min-height: 8.5em;
    margin-top: 20px;
  }
</style>
