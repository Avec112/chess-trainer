<script module lang="ts">
  /** What the player asked for. */
  export interface ExerciseRequest {
    /** `null` mixes all the player has started. */
    motif: Motif | null;
    /** Whether to ask only the missed ones that have returned. */
    onlyDue?: boolean;
    /** Whether the solved examples come before the Exercises, and for a tactic the introduction before them. */
    showsExamples: boolean;
    /** Whether there are Exercises to ask today. */
    canTrain: boolean;
  }
</script>

<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import Board from "./Board.svelte";
  import ExploreBoard from "./ExploreBoard.svelte";
  import ExploreTools from "./ExploreTools.svelte";
  import { Exploring } from "./exploring.svelte";
  import { afterLastMove, moveSound, type Sound } from "./sound";
  import { text } from "./text";
  import * as trainer from "./trainer";
  import type { Motif } from "./trainer";

  interface Props {
    request: ExerciseRequest;
    /** The label of the button that leaves the session. */
    leaveLabel: string;
    /** Called when an Exercise is solved, which may change what is Due. */
    onsolved: () => void;
    onleave: () => void;
    onfail: (error: unknown) => void;
    onsound: (sound: Sound) => void;
  }

  let { request, leaveLabel, onsolved, onleave, onfail, onsound }: Props = $props();

  const OPPONENT_DELAY_MS = 1100;
  const TAKE_BACK_DELAY_MS = 600;
  /** Long enough to see why it is mate. */
  const MATE_DELAY_MS = 3000;

  let examples = $state.raw<trainer.Example[]>([]);
  let introduced = $state(false);
  let exampleIndex = $state(0);
  let stepIndex = $state(0);
  let exercise = $state.raw<trainer.ExerciseView | null>(null);
  /** The position after a Wrong Move that is about to be taken back, or after the mate it allowed. */
  let attempted = $state.raw<trainer.Position | null>(null);
  /** The opponent's mate, if the last Wrong Move allowed one. */
  let allowedMate = $state.raw<trainer.Position | null>(null);
  /** Why the player's last try in this position was taken back. */
  let objection = $state<string | null>(null);
  let waiting = $state(false);
  /** The board of the Turning Point a solved Exercise is made from, where the player goes on from the move that solved it. */
  let exploring = $state.raw<Exploring | null>(null);
  /** How many Exercises have been shown, also those that returned. */
  let shown = $state(0);
  let left = false;
  /** When the player saw the position. Moved ahead by the time spent waiting for the opponent. */
  let shownAt = 0;
  let playedAt = 0;

  /** The example shown, until the Exercises begin. */
  const example = $derived(exercise ? undefined : examples[exampleIndex]);
  const step = $derived(example?.steps[stepIndex]);
  /** `null` while the player should not be told. */
  const motif = $derived(exercise ? exercise.motif : request.motif);
  /** Until the player goes on from it. The board shows the first example after the player's move. */
  const intro = $derived(
    example && !introduced && motif && trainer.isTactic(motif)
      ? { ...text.tacticIntros[motif], position: example.steps[1].position, side: example.side }
      : undefined,
  );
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

  /** Shows an Exercise from the start. There is none if nothing is to be asked today. */
  function show(next: trainer.ExerciseView | null) {
    if (!next) return onleave();
    if (shown === 0) onsound("gameStart");
    exercise = next;
    exploring = null;
    objection = null;
    shown += 1;
    shownAt = performance.now();
  }

  function stepTitle({ kind, nextMove }: trainer.ExampleStep, side: trainer.Side) {
    if (kind === "threat") return text.opponentThreatens(side, nextMove.san);
    return kind === "player" ? text.yourMove(nextMove.san) : text.opponentPlays(side, nextMove.san);
  }

  function objectionTo(mate: trainer.Position | null, { motif, side, movesLeft }: trainer.ExerciseView) {
    if (mate?.lastMove) return text.opponentMates(side, mate.lastMove.san);
    // Another move in a tactic or in the player's own game may win something too.
    if (!motif || motif === "your-games" || trainer.isTactic(motif)) return text.notBestMove;
    if (motif === "defend-against-mate") return text.notTheDefence;
    return movesLeft > 1 ? text.notMateInTwo : text.notMate;
  }

  const start = () => ask(request.onlyDue ? trainer.startDueExercises() : trainer.startExercises(request.motif), show);

  function showNextExample() {
    exampleIndex += 1;
    stepIndex = 0;
  }

  async function play(move: trainer.SquareMove) {
    waiting = true;
    playedAt = performance.now();
    const millis = Math.round(playedAt - shownAt);
    await ask(trainer.playExerciseMove(move, millis), ({ outcome, allowedMate: mate, exercise: updated }) => {
      exercise = updated;
      if (outcome.kind === "wrongMove") {
        onsound("wrongMove");
        attempted = outcome.attempted;
        allowedMate = mate;
        objection = objectionTo(mate, updated);
        return;
      }
      if (outcome.kind === "correct") {
        onsound(moveSound(updated.position, "self"));
        objection = null;
        if (updated.turn === "complete") onsolved();
      }
      waiting = false;
    });
  }

  $effect(() => {
    if (!attempted) return;
    const showsMate = attempted === allowedMate;
    const timer = setTimeout(
      () => {
        if (allowedMate && !showsMate) {
          attempted = allowedMate;
          onsound(moveSound(allowedMate, "opponent"));
          return;
        }
        attempted = null;
        waiting = false;
      },
      showsMate ? MATE_DELAY_MS : TAKE_BACK_DELAY_MS,
    );
    return () => clearTimeout(timer);
  });

  $effect(() => {
    if (exercise?.turn !== "opponent") return;
    const timer = setTimeout(
      () =>
        ask(trainer.playExerciseReply(), (updated) => {
          exercise = updated;
          shownAt += performance.now() - playedAt;
          onsound(moveSound(updated.position, "opponent"));
        }),
      OPPONENT_DELAY_MS,
    );
    return () => clearTimeout(timer);
  });

  // Only when it is solved: before that, the Engine and the bar would give the answer away.
  $effect(() => {
    const solved = isSolved ? exercise : null;
    const { inGame, position } = solved ?? {};
    if (!solved || !inGame || !position?.lastMove || exploring) return;
    const { from, to, san } = position.lastMove;
    // The Trainer makes a pawn a queen unless the move says otherwise.
    const piece = san.match(/=([RBN])/)?.[1].toLowerCase() ?? "";
    // shortcut: reads every Turning Point to find one; give the Trainer a command for one if that gets slow
    ask(trainer.turningPoints(), ({ turningPoints }) => {
      const point = turningPoints.find(({ id }) => id === inGame.turningPoint);
      // Not if the player has gone on to the next Exercise, or the Turning Point is no longer among those chosen.
      if (!point || exercise !== solved) return;
      exploring = new Exploring(point, onfail);
      exploring.explore([...inGame.before, from + to + piece], position);
    });
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    // The same key press must not close a dialog that waited for the session to end.
    event.preventDefault();
    onleave();
  }

  $effect(() => {
    if (isDone) return afterLastMove(onsound);
  });

  onDestroy(() => (left = true));

  onMount(() => {
    if (request.motif && request.showsExamples) ask(trainer.examples(request.motif), (found) => (examples = found));
    else start();
  });
</script>

<svelte:window {onkeydown} />

<div>
  {#if intro}
    <Board position={intro.position} side={intro.side} />
  {:else if example && step}
    {#key example}
      <Board position={step.position} side={example.side} arrow={{ move: step.nextMove, by: step.kind === "player" ? "player" : "opponent" }} />
    {/key}
  {:else if exploring && exercise}
    <ExploreBoard {exploring} side={exercise.side} />
  {:else if exercise}
    <!-- Pieces do not slide from one Exercise to the next. -->
    {#key shown}
      <Board
        position={attempted ?? exercise.position}
        side={exercise.side}
        arrow={exercise.nextMove && !attempted ? { move: exercise.nextMove, by: "player" } : undefined}
        highlight={attempted ? undefined : (exercise.highlight ?? undefined)}
        wrong={attempted !== null && attempted !== allowedMate}
        legalMoves={exercise.legalMoves}
        onmove={exercise.turn === "player" && !waiting ? play : undefined}
      />
    {/key}
  {/if}
</div>
<section class="details scrolls">
  <h1>{motif ? text.motifNames[motif] : request.onlyDue ? text.repeatExercises : text.mixedExercises}</h1>
  {#if intro}
    <div class="moves">
      <p>{intro.idea}</p>
      <p>{intro.why}</p>
      <p><strong>{text.lookFor}</strong> {intro.find}</p>
    </div>
  {:else if example && step}
    <p class="muted">{text.exampleNumber(exampleIndex + 1, examples.length)}</p>
    <div class="moves" aria-live="polite">
      <h2>{example.name}</h2>
      <h3>{stepTitle(step, example.side)}</h3>
      <p>{step.nextMove.explanation}</p>
    </div>
  {:else if exercise}
    <p class="muted">{text.exerciseNumber(exercise.progress.number, exercise.progress.total)}</p>
    <div class={["moves", { short: exploring }]} aria-live="polite">
      {#if isSolved}
        <h2 class="success">{text.moveIsRight(exercise.position.lastMove?.san ?? "")}</h2>
        {#if motif && trainer.isTactic(motif)}<p>{text.tacticRules[motif]}</p>{/if}
        {#if exercise.inGame}<p>{text.playedInGame(exercise.inGame)}</p>{/if}
        {#if exercise.wrongMoves > 0}<p>{text.positionReturns}</p>{/if}
        {#if isDone}
          <p class="all-done">{text.rightOnFirstTry(exercise.progress.rightFirstTry, exercise.progress.total)}</p>
        {/if}
      {:else if exercise.turn === "opponent"}
        <h2 class="success">{text.moveIsRight(exercise.position.lastMove?.san ?? "")}</h2>
      {:else}
        <h2>
          {motif ? text.exerciseQuestions[motif](exercise.side, exercise.movesLeft) : text.mixedQuestion(exercise.side)}
        </h2>
        <!-- Only some Motifs lack the last move, so a mixed session does not mention it. -->
        {#if motif && exercise.position.lastMove}<p>{text.exerciseHint}</p>{/if}
        {#if objection}<p class="objection">{objection}</p>{/if}
        {#if exercise.nextMove && !attempted}
          <p>{text.hintArrow}</p>
        {:else if exercise.highlight && !attempted}
          <p>{text.hintPiece}</p>
        {/if}
      {/if}
    </div>
    <!-- Not in what is read out when the answer comes. -->
    {#if exploring}
      <p>{text.playOn}</p>
      <ExploreTools {exploring} />
    {/if}
  {/if}
  <div class="controls">
    {#if intro}
      <button class="primary" onclick={() => (introduced = true)}>{text.seeExamples}</button>
      {#if request.canTrain}<button onclick={start}>{text.startExercises}</button>{/if}
    {:else if example && stepIndex + 1 < example.steps.length}
      <button class="primary" onclick={() => (stepIndex += 1)}>{text.nextMove}</button>
    {:else if example && exampleIndex + 1 < examples.length}
      <button class="primary" onclick={showNextExample}>{text.nextExample}</button>
    {:else if example && request.canTrain}
      <button class="primary" onclick={start}>{text.startExercises}</button>
    {:else if isSolved && !isDone}
      <button class="primary" onclick={() => ask(trainer.nextExercise(), show)}>{text.next}</button>
    {/if}
    <button class={{ primary: isDone }} onclick={onleave}>{leaveLabel}</button>
  </div>
</section>

<style>
  .moves {
    min-height: 16em;
    margin-top: 24px;
    padding-bottom: 16px;
    box-sizing: border-box;
  }

  /* What the player does with the board comes right under it. */
  .moves.short {
    min-height: 0;
  }

  .success {
    color: var(--success);
  }

  .details .moves p + p {
    margin-top: 12px;
  }

  .details .all-done {
    margin-top: 12px;
  }

  .details .objection {
    margin-top: 16px;
    color: var(--accent);
  }
</style>
