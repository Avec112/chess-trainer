<script module lang="ts">
  /** What the player asked for. */
  export interface ExerciseRequest {
    motif: Motif;
    /** Whether the solved examples come before the Exercises. */
    showsExamples: boolean;
  }
</script>

<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import Board from "./Board.svelte";
  import type { Sound } from "./sound";
  import { text } from "./text";
  import * as trainer from "./trainer";
  import type { Motif } from "./trainer";

  interface Props {
    request: ExerciseRequest;
    onleave: () => void;
    onfail: (error: unknown) => void;
    onsound: (sound: Sound) => void;
  }

  let { request, onleave, onfail, onsound }: Props = $props();

  const TAKE_BACK_DELAY_MS = 600;

  let examples = $state.raw<trainer.Example[]>([]);
  let exampleIndex = $state(0);
  let exercise = $state.raw<trainer.ExerciseView | null>(null);
  /** The position after a Wrong Move that is about to be taken back. */
  let attempted = $state.raw<trainer.Position | null>(null);
  let waiting = $state(false);
  /** How many Exercises have been shown, also those that returned. */
  let shown = $state(0);
  let left = false;
  /** When the player saw the position. */
  let shownAt = 0;

  /** The example shown, until the Exercises begin. */
  const example = $derived(exercise ? undefined : examples[exampleIndex]);
  const isSolved = $derived(exercise?.turn === "complete");
  const isDone = $derived(isSolved && exercise?.progress.left === 0);

  /** Asks the Trainer, and ignores the answer if the player has left in the meantime. */
  async function ask<T>(call: Promise<T>, use: (answer: T) => void) {
    try {
      const answer = await call;
      if (!left) use(answer);
    } catch (error) {
      onfail(error);
    }
  }

  /** Shows an Exercise from the start. There is none if the Level has no Exercises. */
  function show(next: trainer.ExerciseView | null) {
    if (!next) return onleave();
    exercise = next;
    shown += 1;
    shownAt = performance.now();
  }

  const start = () => ask(trainer.startExercises(request.motif), show);

  async function play(move: trainer.SquareMove) {
    waiting = true;
    const millis = Math.round(performance.now() - shownAt);
    await ask(trainer.playExerciseMove(move, millis), ({ outcome, exercise: updated }) => {
      exercise = updated;
      if (outcome.kind === "wrongMove") {
        onsound("wrongMove");
        attempted = outcome.attempted;
        return;
      }
      if (outcome.kind === "correct") {
        onsound(updated.position.lastMove?.san.includes("x") ? "capture" : "move");
      }
      waiting = false;
    });
  }

  $effect(() => {
    if (!attempted) return;
    const timer = setTimeout(() => {
      attempted = null;
      waiting = false;
    }, TAKE_BACK_DELAY_MS);
    return () => clearTimeout(timer);
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    // The same key press must not close a dialog that waited for the session to end.
    event.preventDefault();
    onleave();
  }

  onDestroy(() => (left = true));

  onMount(() => {
    if (request.showsExamples) ask(trainer.examples(request.motif), (found) => (examples = found));
    else start();
  });
</script>

<svelte:window {onkeydown} />

<div>
  {#if example}
    {#key example}
      <Board position={example.position} side={example.side} arrow={{ move: example.nextMove, by: "player" }} />
    {/key}
  {:else if exercise}
    <!-- Pieces do not slide from one Exercise to the next. -->
    {#key shown}
      <Board
        position={attempted ?? exercise.position}
        side={exercise.side}
        arrow={exercise.nextMove && !attempted ? { move: exercise.nextMove, by: "player" } : undefined}
        highlight={attempted ? undefined : (exercise.highlight ?? undefined)}
        wrong={attempted !== null}
        legalMoves={exercise.legalMoves}
        onmove={!isSolved && !waiting ? play : undefined}
      />
    {/key}
  {/if}
</div>
<section class="details scrolls">
  <h1>{text.motifNames[request.motif]}</h1>
  {#if example}
    <p class="muted">{text.exampleNumber(exampleIndex + 1, examples.length)}</p>
    <div class="moves" aria-live="polite">
      <h2>{example.name}: {example.nextMove.san}</h2>
      <p>{example.nextMove.explanation}</p>
    </div>
  {:else if exercise}
    <p class="muted">{text.exerciseNumber(exercise.progress.number, exercise.progress.total)}</p>
    <div class="moves" aria-live="polite">
      {#if isSolved}
        <h2 class="success">{text.moveIsRight(exercise.position.lastMove?.san ?? "")}</h2>
        {#if exercise.wrongMoves > 0}<p>{text.positionReturns}</p>{/if}
        {#if isDone}
          <p class="all-done">{text.rightOnFirstTry(exercise.progress.rightFirstTry, exercise.progress.total)}</p>
        {/if}
      {:else}
        <h2>{text.exerciseQuestions[exercise.motif](exercise.side)}</h2>
        <p>{text.exerciseHint}</p>
        {#if exercise.wrongMoves > 0}<p class="objection">{text.notMate}</p>{/if}
        {#if exercise.nextMove}
          <p>{text.hintArrow}</p>
        {:else if exercise.highlight}
          <p>{text.hintPiece}</p>
        {/if}
      {/if}
    </div>
  {/if}
  <div class="controls">
    {#if example && exampleIndex + 1 < examples.length}
      <button class="primary" onclick={() => (exampleIndex += 1)}>{text.nextExample}</button>
    {:else if example}
      <button class="primary" onclick={start}>{text.startExercises}</button>
    {:else if isSolved && !isDone}
      <button class="primary" onclick={() => ask(trainer.nextExercise(), show)}>{text.next}</button>
    {/if}
    <button class={{ primary: isDone }} onclick={onleave}>{text.backToExercises}</button>
  </div>
</section>

<style>
  .moves {
    min-height: 12em;
    margin-top: 24px;
    padding-bottom: 16px;
    box-sizing: border-box;
  }

  .success {
    color: var(--success);
  }

  .details .all-done {
    margin-top: 12px;
  }

  .details .objection {
    margin-top: 16px;
    color: var(--accent);
  }
</style>
