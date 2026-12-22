<script lang="ts">
  import Browse from "./lib/Browse.svelte";
  import Learn from "./lib/Learn.svelte";
  import Register from "./lib/Register.svelte";
  import { text } from "./lib/text";
  import * as trainer from "./lib/trainer";

  let openings = $state.raw<trainer.OpeningSummary[]>([]);
  let learned = $state.raw<string[]>([]);
  let opening = $state.raw<trainer.Opening | null>(null);
  let lineIndex = $state(0);
  let learning = $state(false);
  let failure = $state<trainer.Failure | null>(null);
  /** The Opening asked for last, so a slow reply cannot replace a newer choice. */
  let requested = "";

  const line = $derived(opening?.lines[lineIndex]);

  async function start() {
    await refreshProgress();
    if (openings.length > 0) await openOpening(openings[0].id);
  }

  async function refreshProgress() {
    try {
      [openings, learned] = await Promise.all([trainer.openings(), trainer.learnedLines()]);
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
      learning = false;
    } catch (error) {
      fail(error);
    }
  }

  function learn(lineId: string) {
    lineIndex = opening!.lines.findIndex(({ id }) => id === lineId);
    learning = true;
  }

  function fail(error: unknown) {
    console.error(error);
    failure = typeof error === "string" && error in text.failures ? (error as trainer.Failure) : "other";
  }

  start();
</script>

{#if failure}
  <p class="failed" role="alert">{text.failures[failure]}</p>
{:else if opening && line}
  <main>
    <div class="register">
      <Register {openings} selected={opening.id} onselect={openOpening} />
    </div>
    {#if learning}
      {#key line.id}
        <Learn
          {opening}
          {line}
          onlearned={refreshProgress}
          onlearn={learn}
          onleave={() => (learning = false)}
          onfail={fail}
        />
      {/key}
    {:else}
      {#key opening.id}
        <Browse {opening} bind:lineIndex {learned} onlearn={() => learn(line.id)} />
      {/key}
    {/if}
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

  .failed {
    padding: 28px;
  }
</style>
