<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import Board from "./Board.svelte";
  import { numbered } from "./notation";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    /** The mode asked for. The Trainer may choose Learn instead of Practice. */
    mode: trainer.Mode;
    opening: trainer.Opening;
    line: trainer.Line;
    /** Called when the Line is complete, which may have changed the player's progress. */
    oncompleted: () => void;
    onstart: (mode: trainer.Mode, lineId: string) => void;
    onleave: () => void;
    onfail: (error: unknown) => void;
  }

  let { mode, opening, line, oncompleted, onstart, onleave, onfail }: Props = $props();

  const OPPONENT_DELAY_MS = 1100;
  const TAKE_BACK_DELAY_MS = 600;

  let session = $state.raw<trainer.SessionView | null>(null);
  /** The position after a move that is about to be taken back. */
  let attempted = $state.raw<trainer.Position | null>(null);
  /** Whether the player's last try in this position was taken back. */
  let takenBack = $state(false);
  let waiting = $state(false);
  let left = false;

  const next = $derived(session?.nextMove);
  const nextLabel = $derived(session && next ? numbered(next.san, session.step + 1) : "");
  const last = $derived(session?.position.lastMove);
  const lastLabel = $derived(session && last ? numbered(last.san, session.step) : "");
  const canMove = $derived(session?.turn === "player" && !waiting);

  const nextLine = $derived(opening.lines.find(({ id }) => id === session?.nextLine));

  /** Asks the Trainer, and ignores the answer if the player has left in the meantime. */
  async function ask<T>(call: Promise<T>, use: (answer: T) => void) {
    try {
      const answer = await call;
      if (!left) use(answer);
    } catch (error) {
      onfail(error);
    }
  }

  async function play(move: trainer.SquareMove) {
    waiting = true;
    const played = trainer.playMove(move).then((result) => {
      // The Line is saved even if the player leaves before the answer arrives.
      if (result.session.turn === "complete") oncompleted();
      return result;
    });
    await ask(played, ({ outcome, session: updated }) => {
      session = updated;
      if (outcome.kind === "takenBack" || outcome.kind === "wrongMove") {
        attempted = outcome.attempted;
        takenBack = true;
        return;
      }
      if (outcome.kind === "correct") takenBack = false;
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

  $effect(() => {
    if (session?.turn !== "opponent") return;
    const timer = setTimeout(
      () => ask(trainer.playOpponentMove(), (updated) => (session = updated)),
      OPPONENT_DELAY_MS,
    );
    return () => clearTimeout(timer);
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") onleave();
  }

  onDestroy(() => (left = true));

  onMount(() => {
    const start = mode === "practice" ? trainer.startPractice : trainer.startLearning;
    ask(start(line.id), (started) => (session = started));
  });
</script>

<svelte:window {onkeydown} />

<div>
  {#if session}
    <Board
      position={attempted ?? session.position}
      side={opening.side}
      arrow={next && !attempted
        ? { move: next, by: session.turn === "player" ? "player" : "opponent" }
        : undefined}
      highlight={attempted ? undefined : (session.highlight ?? undefined)}
      wrong={attempted !== null && session.mode === "practice"}
      legalMoves={session.legalMoves}
      onmove={canMove ? play : undefined}
    />
  {/if}
</div>
<section class="details">
  <h1>{line.name}</h1>
  <p class="muted">{opening.name}</p>
  {#if session}
    <div class="moves" aria-live="polite">
      {#if session.mode === "practice"}
        {#if session.turn === "complete"}
          {#if session.wrongMoves === 0}
            <h2 class="success">{text.flawless}</h2>
            <p>{text.flawlessHint}</p>
          {:else}
            <h2>{text.lineComplete}</h2>
            <p>{text.wrongMoveCount(session.wrongMoves)}</p>
          {/if}
        {:else}
          {#if last}
            <div class="muted">
              <h3>
                {session.turn === "player"
                  ? text.opponentPlayed(opening.side, lastLabel)
                  : text.youPlayed(lastLabel)}
              </h3>
              <!-- Explaining the opponent's move could give the player's answer away. -->
              {#if session.turn === "opponent"}<p>{last.explanation}</p>{/if}
            </div>
          {/if}
          {#if session.turn === "player"}
            <h2>{text.fromMemory}</h2>
            <p>{text.fromMemoryHint}</p>
            {#if takenBack}<p class="taken-back">{text.wrongMove}</p>{/if}
            {#if next}
              <p>{text.hintArrow}</p>
            {:else if session.highlight}
              <p>{text.hintPiece}</p>
            {/if}
          {/if}
        {/if}
      {:else if session.turn === "complete"}
        <h2 class="success">{text.lineLearned}</h2>
        <p>{text.lineLearnedHint}</p>
      {:else if next}
        {#if session.turn === "player"}
          {#if last}
            <div class="muted">
              <h3>{text.opponentPlayed(opening.side, lastLabel)}</h3>
              <p>{last.explanation}</p>
            </div>
          {/if}
          <h2>{text.yourMove(nextLabel)}</h2>
        {:else}
          <h2>{text.opponentPlays(opening.side, nextLabel)}</h2>
        {/if}
        <p>{next.explanation}</p>
        {#if takenBack}<p class="taken-back">{text.followArrow}</p>{/if}
      {/if}
    </div>
    <div class="controls">
      {#if session.turn === "complete"}
        <button class="primary" onclick={() => onstart("practice", line.id)}>
          {session.mode === "practice" ? text.practiceAgain : text.practice}
        </button>
      {/if}
      {#if nextLine}
        <button onclick={() => onstart("learn", nextLine.id)}>
          {text.learnNext(nextLine.name)}
        </button>
      {/if}
      <button onclick={onleave}>{text.leaveSession}</button>
    </div>
  {/if}
</section>

<style>
  .moves {
    min-height: 17em;
    margin-top: 24px;
  }

  .moves .muted {
    margin-bottom: 20px;
  }

  h3 {
    margin: 0;
    font-size: 16px;
  }

  .success {
    color: var(--success);
  }

  .details .taken-back {
    margin-top: 16px;
    color: var(--accent);
  }
</style>
