<script lang="ts" module>
  import * as trainer from "./trainer";

  /** The Motif of the Pack being fetched. It goes on when the player leaves the page. */
  let fetching = $state<trainer.Motif | null>(null);
  /** What went wrong in the last fetch, and for which Motif. */
  let failed = $state.raw<{ motif: trainer.Motif; failure: trainer.PackFailure } | null>(null);

  async function fetchPack(motif: trainer.Motif, onfail: (error: unknown) => void) {
    if (fetching) return;
    fetching = motif;
    failed = null;
    try {
      const failure = await trainer.fetchPack(motif);
      if (failure) failed = { motif, failure };
    } catch (error) {
      onfail(error);
    }
    fetching = null;
  }

  /** The card that led away from the page. */
  let left = $state<trainer.Motif | null>(null);
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { takeLostFocus } from "./focus";
  import MotifPage from "./MotifPage.svelte";
  import { text } from "./text";

  interface Props {
    /** The Motif whose page is open. Without one, all are shown. */
    motif: trainer.Motif | null;
    onstart: (request: ExerciseRequest) => void;
    onfail: (error: unknown) => void;
  }

  const REFRESH_MS = 60_000;

  let { motif: opened = $bindable(), onstart, onfail }: Props = $props();

  let screen = $state.raw<trainer.ExercisesScreen | null>(null);

  const wait = $derived(screen?.fetchOpensInMinutes ?? null);
  const groups = $derived([
    { name: text.mate, motifs: screen?.motifs.filter(({ motif }) => !trainer.isTactic(motif)) ?? [] },
    { name: text.tactics, motifs: screen?.motifs.filter(({ motif }) => trainer.isTactic(motif)) ?? [] },
  ]);
  const summary = $derived(screen?.motifs.find(({ motif }) => motif === opened));
  const isClosed = $derived(fetching !== null || wait !== null);

  function refresh() {
    trainer.exercisesScreen().then((current) => (screen = current), onfail);
  }

  // Again when a fetch ends, also one that was started before the player left and returned.
  $effect(() => {
    void fetching;
    refresh();
  });

  // Exercises return when a new day begins, and the wait gets shorter, also while the page is open.
  onMount(() => {
    const timer = setInterval(refresh, REFRESH_MS);
    return () => clearInterval(timer);
  });

  function fetchLabel(motif: trainer.Motif, { exercises, bytes }: trainer.NextPack) {
    if (fetching === motif) return text.fetchingPack;
    if (wait !== null && !fetching) return text.fetchOpens(exercises, wait);
    return text.fetchPack(exercises, bytes);
  }
</script>

<svelte:window onfocus={refresh} />

{#if summary}
  <MotifPage
    {summary}
    fetchLabel={summary.nextPack ? fetchLabel(summary.motif, summary.nextPack) : ""}
    {isClosed}
    failure={failed?.motif === opened ? failed.failure : null}
    onfetch={() => fetchPack(summary.motif, onfail)}
    {onstart}
    onall={() => (opened = null)}
    {onfail}
  />
{:else if screen}
  <section class="exercises scrolls">
    <h1>{text.exercises}</h1>
    {#if screen.mixedExercises}
      <div class="mixed">
        <div>
          <h2>{text.mixedExercises}</h2>
          <p>{text.mixedHint}</p>
        </div>
        <button
          class="primary"
          aria-label={text.trainMotif(text.mixedExercises)}
          onclick={() => onstart({ motif: null, showsExamples: false, canTrain: true })}
        >
          {text.trainExercises}
        </button>
      </div>
    {/if}
    {#each groups as { name, motifs } (name)}
      <h2>{name}</h2>
      <div class="cards">
        {#each motifs as summary (summary.motif)}
          {@render card(summary)}
        {/each}
      </div>
    {/each}
  </section>
{/if}

{#snippet card({ motif, solved, total, due, returnsInDays }: trainer.MotifSummary)}
  <button
    class="card"
    {@attach left === motif && takeLostFocus}
    onclick={() => {
      left = motif;
      opened = motif;
    }}
  >
    <span class="name">{text.motifNames[motif]}</span>
    <span class="hint">{text.motifHintsShort[motif]}</span>
    <span class="bar"><span style:width="{(100 * solved) / total}%"></span></span>
    <span class="row">
      <span>{text.solvedCount(solved, total)}</span>
      {#if due > 0}
        <span class="due">{text.dueShort(due)}</span>
      {:else if returnsInDays !== null}
        <span>{text.moreIn(returnsInDays)}</span>
      {/if}
    </span>
  </button>
{/snippet}

<style>
  .exercises {
    /* Keeps hidden labels inside, so they do not make the page taller than the window. */
    position: relative;
    grid-column: 2 / -1;
  }

  h1 {
    margin: 0;
    font-size: 32px;
    line-height: 1.25;
  }

  h2 {
    margin: 20px 0 8px;
    font-size: 16px;
  }

  .mixed {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-top: 16px;
    padding: 12px 16px;
    border: 1px solid var(--surface);
    border-radius: 8px;
  }

  .mixed h2 {
    margin: 0;
  }

  p {
    margin: 0;
    font-size: 14px;
    color: var(--muted);
  }

  .hint {
    font-size: 13px;
    line-height: 1.4;
    color: var(--muted);
  }

  /* The page cuts off what is outside it. */
  .exercises :focus-visible {
    outline-offset: -2px;
  }
</style>
