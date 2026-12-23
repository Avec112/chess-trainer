<script lang="ts">
  import Board from "./Board.svelte";
  import MoveTree from "./MoveTree.svelte";
  import { numbered } from "./notation";
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";
  import { openArticle, type Opening } from "./trainer";

  interface Props {
    opening: Opening;
    lineIndex: number;
    learned: string[];
    due: string[];
    onstart: (request: SessionRequest) => void;
  }

  let { opening, lineIndex = $bindable(), learned, due, onstart }: Props = $props();

  let step = $state(0);
  let articleFailed = $state(false);

  const line = $derived(opening.lines[lineIndex]);
  const isLearned = $derived(learned.includes(line.id));
  const node = $derived(line.path[step]);
  const position = $derived(opening.tree[node].position);
  const lastStep = $derived(line.path.length - 1);

  function goToStep(target: number) {
    step = Math.min(Math.max(target, 0), lastStep);
  }

  /** Shows a move from the tree, staying on the current Line if the move is in it. */
  function goToNode(target: number) {
    if (!line.path.includes(target)) {
      lineIndex = opening.lines.findIndex(({ path }) => path.includes(target));
    }
    step = opening.lines[lineIndex].path.indexOf(target);
  }

  /** Moves to another Line, at least as far as the first move that sets it apart. */
  function changeLine(change: number) {
    const next = opening.lines[lineIndex + change];
    if (!next) return;
    const split = next.path.findIndex((target, index) => target !== line.path[index]);
    step = Math.min(Math.max(step, split), next.path.length - 1);
    lineIndex += change;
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
  <button class="read-more" onclick={readMore}>{text.readMore}</button>
  {#if articleFailed}<p class="muted" role="alert">{text.readMoreFailed(opening.article)}</p>{/if}
  <div class="explanation" aria-live="polite">
    <h2>{position.lastMove ? numbered(position.lastMove.san, step) : text.start}</h2>
    <p>{position.lastMove?.explanation ?? text.startHint}</p>
  </div>
  <div class="controls">
    <button onclick={() => goToStep(step - 1)} disabled={step === 0}>{text.back}</button>
    <button onclick={() => goToStep(step + 1)} disabled={step === lastStep}>{text.forward}</button>
    {#if isLearned}
      <button class="primary" onclick={() => onstart({ kind: "practice", openingId: opening.id, lineId: line.id })}>{text.practice}</button>
      <button onclick={() => onstart({ kind: "learn", openingId: opening.id, lineId: line.id })}>
        {text.learnAgain}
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
  <div class="tree" role="group" aria-label={text.moves}>
    <MoveTree {opening} {line} current={node} {learned} {due} onselect={goToNode} />
  </div>
</section>

<style>
  .tree {
    flex: 1;
    min-height: 0;
    margin-top: 24px;
    overflow-y: auto;
  }

  .eco {
    font-size: 15px;
    font-weight: 400;
    color: var(--muted);
  }

  .read-more {
    align-self: start;
    margin-top: 4px;
    padding: 0;
    font-size: 14px;
    text-align: left;
    text-decoration: underline;
    color: var(--muted);
    background: none;
  }

  .read-more:hover {
    color: var(--text);
  }

  .explanation {
    min-height: 8.5em;
    margin-top: 20px;
  }
</style>
