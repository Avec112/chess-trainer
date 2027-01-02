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
  import { hasEngine, refreshEngine } from "./engine.svelte";
  import ExploreBoard from "./ExploreBoard.svelte";
  import { Exploring, fromEnd, gameOver, fromTurningPoint, quitEngine } from "./exploring.svelte";
  import PlayOn from "./PlayOn.svelte";
  import { afterLastMove, moveSound, stepSound, type Sound } from "./sound";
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
  /** Room for the sound that starts the session before the opponent's move is heard. */
  const AFTER_START_MS = 450;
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
  /** The board of the Turning Point an Exercise is made from: its bar from the start, and where the player goes on once it is solved. */
  let exploring = $state.raw<Exploring | null>(null);
  /** Where the player goes on once another Exercise is solved. */
  let playingOn = $state.raw<Exploring | null>(null);
  /** Whether the player has asked for the move in an Exercise from their own game. Off for each new one: they try first. */
  let showsAnswer = $state(false);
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
  /** What follows a solved Exercise. */
  const next = $derived(
    isSolved && !isDone
      ? { label: text.next, act: () => ask(trainer.nextExercise(), show) }
      : { label: leaveLabel, act: onleave },
  );
  const ending = $derived.by(() => {
    if (playingOn) return gameOver(playingOn, next);
    const isMate = isSolved && exercise?.position.lastMove?.san.endsWith("#");
    return isMate ? { title: text.gameOver.won, isGood: true, actions: [next] } : null;
  });

  /** The move pointed out before the answer. Where the player has the box for the engine's move, only while it is ticked. */
  const hint = $derived(
    exercise?.nextMove && !attempted && (!exploring || showsAnswer) ? exercise.nextMove : null,
  );

  /** Asks the Trainer, and ignores the answer if the player has left in the meantime. */
  async function ask<T>(call: Promise<T>, use: (answer: T) => void) {
    try {
      const answer = await call;
      if (!left) use(answer);
    } catch (error) {
      onfail(error);
    }
  }

  /** Finds the board of the Turning Point an Exercise is made from. `null` if it is no longer among those chosen. */
  const findBoard = ({ turningPoint }: trainer.PlayedInGame, side: trainer.Side, use: (found: Exploring | null) => void) =>
    // shortcut: reads every Turning Point to find one; give the Trainer a command for one if that gets slow
    ask(trainer.turningPoints(), ({ turningPoints }) => {
      const point = turningPoints.find(({ id }) => id === turningPoint);
      use(point ? new Exploring(fromTurningPoint(point, side), onfail, onsound) : null);
    });

  /** Takes the board of the Turning Point to where the Exercise is: its start, or the move that solved it. The Exercise has its own sounds for both. */
  function follow(board: Exploring, { inGame, position, turn }: trainer.ExerciseView) {
    if (!inGame) return;
    if (turn !== "complete" || !position.lastMove) return void board.explore(inGame.before, null, false, true);
    const { from, to, san } = position.lastMove;
    // The Trainer makes a pawn a queen unless the move says otherwise.
    const piece = san.match(/=([RBN])/)?.[1].toLowerCase() ?? "";
    board.explore([...inGame.before, from + to + piece], position, false, true);
  }

  /** Lets the player go on from a solved Exercise without the board of a Turning Point, unless the game is over. */
  function playOn({ position, side, playOnFrom }: trainer.ExerciseView) {
    if (!playOnFrom) return;
    playingOn = new Exploring(fromEnd(position, side, playOnFrom), onfail, onsound);
  }

  /** Shows an Exercise from the start. There is none if nothing is to be asked today. */
  function show(next: trainer.ExerciseView | null) {
    if (!next) return onleave();
    const present = (board: Exploring | null) => {
      // An Exercise with a move before it starts as the opponent makes it: then it is the player's turn.
      const made = next.position.lastMove ? moveSound(next.position, "opponent") : null;
      if (shown === 0) onsound("gameStart");
      if (made) setTimeout(() => left || onsound(made), shown === 0 ? AFTER_START_MS : 0);
      exercise = next;
      showsAnswer = false;
      // A new one for each Exercise.
      exploring?.leave();
      exploring = board;
      playingOn?.leave();
      playingOn = null;
      if (board) follow(board, next);
      objection = null;
      shown += 1;
      shownAt = performance.now();
    };
    // The bar is there with the board, so the board waits for it.
    if (next.inGame) findBoard(next.inGame, next.side, present);
    else present(null);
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

  function showNextStep() {
    stepIndex += 1;
    if (step && example) onsound(stepSound(step.position, example.side));
  }

  function showNextExample() {
    exampleIndex += 1;
    stepIndex = 0;
  }

  async function play(move: trainer.OwnMove) {
    waiting = true;
    playedAt = performance.now();
    const millis = Math.round(playedAt - shownAt);
    await ask(trainer.playExerciseMove(move, millis), ({ outcome, allowedMate: mate, exercise: updated }) => {
      // The arrow that comes after Wrong Moves is the one the box asks for.
      if (exploring && updated.nextMove && !exercise?.nextMove) showsAnswer = true;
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
        if (updated.turn === "complete") {
          onsolved();
          if (exploring) follow(exploring, updated);
          // Where it comes from was secret until now, in a session that mixes Motifs.
          else if (updated.inGame) {
            findBoard(updated.inGame, updated.side, (board) => {
              if (exercise !== updated) return;
              if (!board) return playOn(updated);
              exploring = board;
              follow(board, updated);
            });
          } else playOn(updated);
        }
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

  // Ticking the box before the answer brings the Trainer's arrow at once, which counts as a Wrong Move.
  $effect(() => {
    if (!showsAnswer || exercise?.turn !== "player" || exercise.nextMove) return;
    ask(trainer.showExerciseMove(Math.round(performance.now() - shownAt)), (updated) => (exercise = updated));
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

  onDestroy(() => {
    left = true;
    exploring?.leave();
    playingOn?.leave();
    quitEngine(onfail);
  });

  onMount(async () => {
    // Whether there is a bar is known before the board is shown, so that it does not change size.
    await refreshEngine(onfail);
    if (left) return;
    if (request.motif && request.showsExamples) ask(trainer.examples(request.motif), (found) => (examples = found));
    else start();
  });
</script>

<svelte:window {onkeydown} />

{#snippet board()}
  {#if intro}
    <Board position={intro.position} side={intro.side} />
  {:else if example && step}
    {#key example}
      <Board
        position={step.position}
        side={example.side}
        arrows={[{ move: step.nextMove, by: step.kind === "player" ? "player" : "opponent" }]}
      />
    {/key}
  {:else if exercise}
    <!-- Pieces do not slide from one Exercise to the next. -->
    {#key shown}
      <Board
        position={playingOn?.position ?? attempted ?? exercise.position}
        side={exercise.side}
        turn={playingOn?.explored?.turn}
        arrows={playingOn ? playingOn.arrows : hint ? [{ move: hint, by: "player" }] : []}
        highlight={attempted ? undefined : (exercise.highlight ?? undefined)}
        wrong={attempted !== null && attempted !== allowedMate}
        legalMoves={playingOn ? playingOn.explored?.legalMoves : exercise.legalMoves}
        onmove={playingOn
          ? playingOn.canMove ? playingOn.play : undefined
          : exercise.turn === "player" && !waiting ? play : undefined}
        {ending}
      />
    {/key}
  {/if}
{/snippet}

<div>
  {#if exploring && exercise && isSolved}
    <ExploreBoard {exploring} side={exercise.side} {next} />
  {:else if exploring || hasEngine()}
    <!-- In an Exercise from the player's own game, the bar tells how much there is to find, not which move. -->
    <ExploreBoard
      exploring={exploring ?? playingOn}
      side={exercise?.side ?? example?.side ?? "white"}
      end={isSolved ? exercise?.position : undefined}
    >
      {@render board()}
    </ExploreBoard>
  {:else}
    {@render board()}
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
    <div class={["moves", { short: exploring && isSolved, shorter: playingOn }]} aria-live="polite">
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
        {#if exploring}<label class="ask"><input type="checkbox" bind:checked={showsAnswer} />{text.showEngineMove}</label>{/if}
        {#if objection}<p class="objection">{objection}</p>{/if}
        {#if hint}
          <p>{text.hintArrow}</p>
        {:else if exercise.highlight && !attempted}
          <p>{text.hintPiece}</p>
        {/if}
      {/if}
    </div>
    <!-- Not in what is read out when the answer comes. -->
    {#if exploring && isSolved}
      <PlayOn {exploring} {onfail} />
    {:else if playingOn}
      <PlayOn exploring={playingOn} {onfail} />
    {/if}
  {/if}
  <div class="controls">
    {#if intro}
      <button class="primary" onclick={() => (introduced = true)}>{text.seeExamples}</button>
      {#if request.canTrain}<button onclick={start}>{text.startExercises}</button>{/if}
    {:else if example && stepIndex + 1 < example.steps.length}
      <button class="primary" onclick={showNextStep}>{text.nextMove}</button>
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

  /* PlayOn.svelte comes in the room it leaves. */
  .moves.shorter {
    min-height: calc(16em - 188px);
  }

  .success {
    color: var(--success);
  }

  .details .moves p + p {
    margin-top: 12px;
  }

  /* Apart from the question above and the hints below. */
  .ask {
    display: flex;
    align-items: center;
    gap: 6px;
    width: fit-content;
    margin-block: 16px;
    font-size: 13px;
    cursor: pointer;
  }

  .ask input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--accent);
  }

  .details .all-done {
    margin-top: 12px;
  }

  .details .objection {
    margin-top: 16px;
    color: var(--accent);
  }
</style>
