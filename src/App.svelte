<script lang="ts">
  import Board from "./lib/Board.svelte";
  import MoveTree from "./lib/MoveTree.svelte";
  import { numbered } from "./lib/notation";
  import Register from "./lib/Register.svelte";
  import { text } from "./lib/text";
  import * as trainer from "./lib/trainer";

  let openings = $state.raw<trainer.OpeningSummary[]>([]);
  let opening = $state.raw<trainer.Opening | null>(null);
  let failed = $state(false);
  let lineIndex = $state(0);
  let step = $state(0);
  /** The Opening asked for last, so a slow reply cannot replace a newer choice. */
  let requested = "";

  const line = $derived(opening?.lines[lineIndex]);
  const node = $derived(line?.path[step] ?? 0);
  const position = $derived(opening?.tree[node].position);
  const lastStep = $derived(line ? line.path.length - 1 : 0);

  async function start() {
    try {
      openings = await trainer.openings();
      await openOpening(openings[0].id);
    } catch (error) {
      fail(error);
    }
  }

  async function openOpening(id: string) {
    requested = id;
    try {
      const chosen = await trainer.opening(id);
      if (requested !== id) return;
      if (!chosen) throw new Error(`Unknown opening: ${id}`);
      opening = chosen;
      lineIndex = 0;
      step = 0;
    } catch (error) {
      fail(error);
    }
  }

  function fail(error: unknown) {
    console.error(error);
    failed = true;
  }

  function goToStep(target: number) {
    step = Math.min(Math.max(target, 0), lastStep);
  }

  /** Shows a move from the tree, staying on the current Line if the move is in it. */
  function goToNode(target: number) {
    if (!opening || !line) return;
    if (!line.path.includes(target)) {
      lineIndex = opening.lines.findIndex(({ path }) => path.includes(target));
    }
    step = opening.lines[lineIndex].path.indexOf(target);
  }

  /** Moves to another Line, at least as far as the first move that sets it apart. */
  function changeLine(change: number) {
    const next = opening?.lines[lineIndex + change];
    if (!line || !next) return;
    const split = next.path.findIndex((target, index) => target !== line.path[index]);
    step = Math.min(Math.max(step, split), next.path.length - 1);
    lineIndex += change;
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

  start();
</script>

<svelte:window {onkeydown} />

{#if failed}
  <p class="failed" role="alert">{text.loadFailed}</p>
{:else if opening && line && position}
  <main>
    <div class="register">
      <Register {openings} selected={opening.id} onselect={openOpening} />
    </div>
    <div class="board"><Board {position} side={opening.side} /></div>
    <section class="details">
      <h1>{opening.name} <span class="eco">{opening.eco}</span></h1>
      <div class="explanation" aria-live="polite">
        <h2>{position.lastMove ? numbered(position.lastMove.san, step) : text.start}</h2>
        <p>{position.lastMove?.explanation ?? text.startHint}</p>
      </div>
      <div class="controls">
        <button onclick={() => goToStep(step - 1)} disabled={step === 0}>{text.back}</button>
        <button onclick={() => goToStep(step + 1)} disabled={step === lastStep}>
          {text.forward}
        </button>
      </div>
      <div class="tree" role="group" aria-label={text.moves}>
        {#key opening.id}
          <MoveTree {opening} {line} current={node} onselect={goToNode} />
        {/key}
      </div>
    </section>
  </main>
{/if}

<style>
  main {
    box-sizing: border-box;
    display: grid;
    grid-template-columns: 210px minmax(0, calc(100vh - 48px)) minmax(280px, 1fr);
    gap: 28px;
    height: 100vh;
    padding: 24px;
  }

  .register {
    overflow-y: auto;
  }

  .details {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .tree {
    flex: 1;
    min-height: 0;
    margin-top: 24px;
    overflow-y: auto;
  }

  h1 {
    margin: 0;
    font-size: 24px;
    line-height: 1.25;
  }

  .eco {
    font-size: 15px;
    font-weight: 400;
    color: var(--muted);
  }

  h2 {
    margin: 0 0 4px;
    font-size: 20px;
  }

  p {
    margin: 0;
  }

  .explanation {
    min-height: 8.5em;
    margin-top: 20px;
  }

  .controls {
    display: flex;
    gap: 10px;
  }

  .failed {
    padding: 28px;
  }
</style>
