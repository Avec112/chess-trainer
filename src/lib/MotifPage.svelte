<script lang="ts">
  import AddToFocus from "./AddToFocus.svelte";
  import Board from "./Board.svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { takeLostFocus } from "./focus";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    summary: trainer.MotifSummary;
    fetchLabel: string;
    /** Whether the player has to wait before fetching. */
    isClosed: boolean;
    failure: trainer.PackFailure | null;
    onfetch: () => void;
    onstart: (request: ExerciseRequest) => void;
    focusChoices: trainer.FocusChoices;
    onfocuschange: (change: () => Promise<unknown>) => void;
    /** The page this one was opened from. */
    backLabel: string;
    /** Called when the player goes back to it. */
    onall: () => void;
    onfail: (error: unknown) => void;
  }

  let { summary, fetchLabel, isClosed, failure, onfetch, onstart, focusChoices, onfocuschange, backLabel, onall, onfail }: Props = $props();

  const { motif, solved, total, fetched, due, nextPack, returnsInDays, isStarted } = $derived(summary);

  let example = $state.raw<trainer.Example | null>(null);

  /** For a tactic, the position after the player's move, so the board shows what it attacks. */
  const shown = $derived.by(() => {
    if (!example) return null;
    const { side, steps } = example;
    if (trainer.isTactic(motif)) return { position: steps[1].position, side };
    const [{ position, nextMove, kind }] = steps;
    return { position, side, arrow: { move: nextMove, by: kind === "player" ? ("player" as const) : ("opponent" as const) } };
  });

  $effect(() => {
    trainer.examples(motif).then(([first]) => (example = first), onfail);
  });
</script>

<div>
  {#if shown}<Board {...shown} />{/if}
</div>
<section class="details scrolls">
  <button class="link" onclick={onall}><span aria-hidden="true">‹</span> {backLabel}</button>
  <h1 tabindex="-1" {@attach takeLostFocus}>{text.motifNames[motif]}</h1>
  <p>{text.motifHints[motif]}</p>
  <div class="progress">
    <span class="bar"><span style:width="{(100 * solved) / total}%"></span></span>
    <span class="row">
      <span>{text.solvedCount(solved, total)}</span>
      {#if due > 0}<span class="due">{text.dueShort(due)}</span>{/if}
    </span>
  </div>
  {#if returnsInDays !== null}<p class="waiting">{text.exercisesReturn(returnsInDays)}</p>{/if}
  <div class="controls">
    {#if returnsInDays === null}
      <button class="primary" onclick={() => onstart({ motif, showsExamples: !isStarted, canTrain: true })}>
        {text.trainExercises}
      </button>
    {/if}
    {#if isStarted}
      <button onclick={() => onstart({ motif, showsExamples: true, canTrain: returnsInDays === null })}>
        {trainer.isTactic(motif) ? text.howItWorks : text.examples}
      </button>
    {/if}
    <AddToFocus item={{ kind: "motif", motif }} choices={focusChoices} onchange={onfocuschange} />
  </div>
  <div class="more">
    <h2>{text.moreExercises}</h2>
    {#if nextPack}
      <!-- Not disabled, so it keeps the focus. -->
      <button aria-disabled={isClosed} onclick={() => isClosed || onfetch()}>{fetchLabel}</button>
      {#if nextPack.isRecommended}<p>{text.fetchRecommended}</p>{/if}
      <p>{text.packsPrivacy}</p>
    {:else}
      <p>{text.allFetched}</p>
    {/if}
    {#if fetched > 0}<p>{text.exercisesFetched(fetched)}</p>{/if}
    <p class="failure" role="status">{failure ? text.packFailures[failure] : ""}</p>
  </div>
</section>

<style>
  .details > * {
    flex-shrink: 0;
  }

  .progress {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 20px 0;
  }

  .details .waiting {
    margin-bottom: 20px;
  }

  .more {
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid var(--surface);
  }

  .more h2 {
    font-size: 16px;
  }

  .more button {
    margin: 4px 0 8px;
    padding: 6px 12px;
    font-size: 14px;
  }

  .more p {
    font-size: 13px;
    color: var(--muted);
  }

  .details .failure {
    margin-top: 8px;
    color: var(--accent);
  }
</style>
