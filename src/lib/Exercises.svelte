<script lang="ts">
  import { onMount } from "svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    onstart: (request: ExerciseRequest) => void;
    onfail: (error: unknown) => void;
  }

  let { onstart, onfail }: Props = $props();

  let motifs = $state.raw<trainer.MotifSummary[]>([]);

  onMount(() => {
    trainer.motifs().then((current) => (motifs = current), onfail);
  });
</script>

<section class="page">
  <h1>{text.exercises}</h1>
  <p>{text.exercisesHint}</p>
  {#each motifs as { motif, solved, total, isStarted } (motif)}
    <h2>{text.motifNames[motif]}</h2>
    <p>{text.motifHints[motif]} {text.exercisesSolved(solved, total)}</p>
    <div class="controls">
      <button
        class="primary"
        aria-label={text.trainMotif(text.motifNames[motif])}
        onclick={() => onstart({ motif, showsExamples: !isStarted })}
      >
        {text.trainExercises}
      </button>
      {#if isStarted}
        <button aria-label={text.examplesOf(text.motifNames[motif])} onclick={() => onstart({ motif, showsExamples: true })}>
          {text.examples}
        </button>
      {/if}
    </div>
  {/each}
</section>

<style>
  h2 {
    margin: 28px 0 4px;
    font-size: 20px;
  }

  p {
    margin: 0 0 12px;
    color: var(--muted);
  }
</style>
