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
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { text } from "./text";

  interface Props {
    onstart: (request: ExerciseRequest) => void;
    onfail: (error: unknown) => void;
  }

  const REFRESH_MS = 60_000;

  let { onstart, onfail }: Props = $props();

  let screen = $state.raw<trainer.ExercisesScreen | null>(null);

  const wait = $derived(screen?.fetchOpensInMinutes ?? null);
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

<section class="page">
  <h1>{text.exercises}</h1>
  <p>{text.exercisesHint}</p>
  {#each screen?.motifs as { motif, solved, total, fetched, nextPack, returnsInDays, isStarted } (motif)}
    <h2 id={motif}>{text.motifNames[motif]}</h2>
    <p>
      {text.motifHints[motif]}
      {text.exercisesSolved(solved, total)}
      {text.exercisesFetched(fetched)}
      {#if nextPack?.isRecommended}{text.fetchRecommended}{/if}
    </p>
    <div class="controls">
      {#if returnsInDays !== null}
        <span>{text.exercisesReturn(returnsInDays)}</span>
      {:else}
        <button
          class="primary"
          aria-label={text.trainMotif(text.motifNames[motif])}
          onclick={() => onstart({ motif, showsExamples: !isStarted, canTrain: true })}
        >
          {text.trainExercises}
        </button>
      {/if}
      {#if isStarted}
        <button
          aria-label={text.examplesOf(text.motifNames[motif])}
          onclick={() => onstart({ motif, showsExamples: true, canTrain: returnsInDays === null })}
        >
          {text.examples}
        </button>
      {/if}
      {#if nextPack}
        {@render fetchButton(motif, nextPack)}
      {/if}
    </div>
    <p class="failure" role="status">{failed?.motif === motif ? text.packFailures[failed.failure] : ""}</p>
  {/each}
  {#if screen?.mixedExercises}
    <div class="controls mixed">
      <button onclick={() => onstart({ motif: null, showsExamples: false, canTrain: true })}>{text.mixedExercises}</button>
    </div>
  {/if}
  <p class="notes">{text.packsPrivacy}</p>
</section>

{#snippet fetchButton(motif: trainer.Motif, pack: trainer.NextPack)}
  <!-- Not disabled, so it keeps the focus. -->
  <button aria-disabled={isClosed} aria-describedby={motif} onclick={() => isClosed || fetchPack(motif, onfail)}>
    {fetchLabel(motif, pack)}
  </button>
{/snippet}

<style>
  h2 {
    margin: 18px 0 4px;
    font-size: 20px;
  }

  .controls {
    align-items: center;
  }

  .mixed {
    margin-top: 24px;
  }

  p {
    margin: 0 0 12px;
  }

  p,
  span {
    color: var(--muted);
  }

  .failure {
    margin: 8px 0 0;
    color: var(--accent);
  }

  .notes {
    margin-top: 24px;
    font-size: 14px;
  }
</style>
