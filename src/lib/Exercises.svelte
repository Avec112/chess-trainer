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
  const groups = $derived([
    { name: text.mate, motifs: screen?.motifs.filter(({ motif }) => !trainer.isTactic(motif)) ?? [] },
    { name: text.tactics, motifs: screen?.motifs.filter(({ motif }) => trainer.isTactic(motif)) ?? [] },
  ]);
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
  {#if screen?.mixedExercises}
    <button class="mixed" onclick={() => onstart({ motif: null, showsExamples: false, canTrain: true })}>
      {text.mixedExercises}
    </button>
  {/if}
  {#each groups as { name, motifs } (name)}
    <h2>{name}</h2>
    {#each motifs as summary (summary.motif)}
      {@render motifRow(summary)}
    {/each}
  {/each}
  <p class="notes">{text.packsPrivacy}</p>
</section>

{#snippet motifRow({ motif, solved, total, fetched, nextPack, returnsInDays, isStarted }: trainer.MotifSummary)}
  <div class="motif">
    <h3 id={motif}>{text.motifNames[motif]}</h3>
    <div class="controls">
      {#if returnsInDays === null}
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
          aria-label={trainer.isTactic(motif) ? text.howMotifWorks(text.motifNames[motif]) : text.examplesOf(text.motifNames[motif])}
          onclick={() => onstart({ motif, showsExamples: true, canTrain: returnsInDays === null })}
        >
          {trainer.isTactic(motif) ? text.howItWorks : text.examples}
        </button>
      {/if}
      {#if nextPack}
        {@render fetchButton(motif, nextPack)}
      {/if}
    </div>
  </div>
  <p class="about">
    {text.motifHints[motif]}
    {text.exercisesSolved(solved, total)}
    {text.exercisesFetched(fetched)}
    {#if returnsInDays !== null}{text.exercisesReturn(returnsInDays)}{/if}
    {#if nextPack?.isRecommended}{text.fetchRecommended}{/if}
  </p>
  <p class="failure" role="status">{failed?.motif === motif ? text.packFailures[failed.failure] : ""}</p>
{/snippet}

{#snippet fetchButton(motif: trainer.Motif, pack: trainer.NextPack)}
  <!-- Not disabled, so it keeps the focus. -->
  <button aria-disabled={isClosed} aria-describedby={motif} onclick={() => isClosed || fetchPack(motif, onfail)}>
    {fetchLabel(motif, pack)}
  </button>
{/snippet}

<style>
  h2 {
    margin: 20px 0 4px;
    font-size: 20px;
  }

  h3 {
    margin: 0;
    font-size: 16px;
  }

  .motif {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 10px;
  }

  .motif button {
    padding: 4px 12px;
    font-size: 14px;
  }

  p {
    margin: 0;
    color: var(--muted);
  }

  .mixed {
    margin-top: 12px;
  }

  .about,
  .failure,
  .notes {
    font-size: 14px;
  }

  .failure {
    color: var(--accent);
  }

  .notes {
    margin-top: 24px;
  }
</style>
