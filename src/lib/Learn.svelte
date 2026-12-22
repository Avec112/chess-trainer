<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import Board from "./Board.svelte";
  import { numbered } from "./notation";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    opening: trainer.Opening;
    line: trainer.Line;
    /** Called when the Line has become a Learned Line. */
    onlearned: () => void;
    onlearn: (lineId: string) => void;
    onleave: () => void;
    onfail: (error: unknown) => void;
  }

  let { opening, line, onlearned, onlearn, onleave, onfail }: Props = $props();

  const OPPONENT_DELAY_MS = 1100;
  const TAKE_BACK_DELAY_MS = 600;

  let session = $state.raw<trainer.LearnView | null>(null);
  /** The position after a move that is about to be taken back. */
  let attempted = $state.raw<trainer.Position | null>(null);
  let offLine = $state(false);
  let waiting = $state(false);
  let left = false;

  const next = $derived(session?.nextMove);
  const nextLabel = $derived(session && next ? numbered(next.san, session.step + 1) : "");
  const last = $derived(session?.position.lastMove);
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
      if (result.session.turn === "complete") onlearned();
      return result;
    });
    await ask(played, ({ outcome, session: updated }) => {
      if (outcome.kind === "takenBack") {
        attempted = outcome.attempted;
        offLine = true;
        return;
      }
      if (outcome.kind === "correct") offLine = false;
      session = updated;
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
    ask(trainer.startLearning(line.id), (started) => (session = started));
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
      {#if session.turn === "complete"}
        <h2 class="success">{text.lineLearned}</h2>
        <p>{text.lineLearnedHint}</p>
      {:else if next}
        {#if session.turn === "player"}
          {#if last}
            <div class="muted">
              <h3>{text.opponentPlayed(opening.side, numbered(last.san, session.step))}</h3>
              <p>{last.explanation}</p>
            </div>
          {/if}
          <h2>{text.yourMove(nextLabel)}</h2>
        {:else}
          <h2>{text.opponentPlays(opening.side, nextLabel)}</h2>
        {/if}
        <p>{next.explanation}</p>
        {#if offLine}<p class="off-line">{text.followArrow}</p>{/if}
      {/if}
    </div>
    <div class="controls">
      {#if nextLine}
        <button class="primary" onclick={() => onlearn(nextLine.id)}>
          {text.learnNext(nextLine.name)}
        </button>
      {/if}
      <button onclick={onleave}>{text.leaveLearn}</button>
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

  .details .off-line {
    margin-top: 16px;
    color: var(--accent);
  }
</style>
