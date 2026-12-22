<script lang="ts">
  import Board from "./lib/Board.svelte";
  import { text } from "./lib/text";
  import { line, openings, type LineView } from "./lib/trainer";

  let current = $state.raw<LineView | null>(null);
  let failed = $state(false);
  let step = $state(0);

  const position = $derived(current?.positions[step]);
  const lastStep = $derived(current ? current.positions.length - 1 : 0);

  async function showFirstLine() {
    try {
      const [opening] = await openings();
      current = await line(opening.lines[0].id);
      failed = current === null;
    } catch (error) {
      console.error(error);
      failed = true;
    }
  }

  function go(change: number) {
    step = Math.min(Math.max(step + change, 0), lastStep);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft") go(-1);
    else if (event.key === "ArrowRight") go(1);
    else return;
    event.preventDefault();
  }

  /** "3. Bc4" for White's third move, "3... Bc5" for Black's reply. */
  function numbered(san: string) {
    return `${Math.ceil(step / 2)}${step % 2 === 1 ? "." : "..."} ${san}`;
  }

  showFirstLine();
</script>

<svelte:window {onkeydown} />

{#if failed}
  <p class="failed" role="alert">{text.loadFailed}</p>
{:else if current && position}
  <main>
    <div class="board"><Board {position} side={current.side} /></div>
    <section>
      <h1>{current.opening}</h1>
      <p class="line">{current.name}</p>
      <div class="move" aria-live="polite">
        <h2>{position.lastMove ? numbered(position.lastMove.san) : text.start}</h2>
        <p>{position.lastMove?.explanation ?? text.startHint}</p>
      </div>
      <div class="controls">
        <button onclick={() => go(-1)} disabled={step === 0}>{text.back}</button>
        <button onclick={() => go(1)} disabled={step === lastStep}>{text.forward}</button>
      </div>
    </section>
  </main>
{/if}

<style>
  main {
    display: grid;
    grid-template-columns: min(calc(100vh - 56px), 62vw) minmax(240px, 1fr);
    gap: 32px;
    padding: 28px;
  }

  h1 {
    margin: 0;
    font-size: 24px;
    line-height: 1.25;
  }

  h2 {
    margin: 0 0 4px;
    font-size: 20px;
  }

  p {
    margin: 0;
  }

  .line {
    color: var(--muted);
  }

  .move {
    min-height: 8.5em;
    margin-top: 28px;
  }

  .controls {
    display: flex;
    gap: 10px;
  }

  .failed {
    padding: 28px;
  }
</style>
