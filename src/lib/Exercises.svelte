<script lang="ts">
  import { onMount } from "svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    onstart: (request: ExerciseRequest) => void;
    onfail: (error: unknown) => void;
  }

  const REFRESH_MS = 60_000;

  let { onstart, onfail }: Props = $props();

  let screen = $state.raw<trainer.ExercisesScreen | null>(null);

  function refresh() {
    trainer.exercisesScreen().then((current) => (screen = current), onfail);
  }

  // Exercises return when a new day begins, also while the page is open.
  onMount(() => {
    refresh();
    const timer = setInterval(refresh, REFRESH_MS);
    return () => clearInterval(timer);
  });
</script>

<svelte:window onfocus={refresh} />

<section class="page">
  <h1>{text.exercises}</h1>
  <p>{text.exercisesHint}</p>
  {#each screen?.motifs as { motif, solved, total, returnsInDays, isStarted } (motif)}
    <h2>{text.motifNames[motif]}</h2>
    <p>{text.motifHints[motif]} {text.exercisesSolved(solved, total)}</p>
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
    </div>
  {/each}
  {#if screen?.mixedExercises}
    <div class="controls mixed">
      <button onclick={() => onstart({ motif: null, showsExamples: false, canTrain: true })}>{text.mixedExercises}</button>
    </div>
  {/if}
</section>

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
</style>
