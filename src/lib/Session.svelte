<script module lang="ts">
  /** What the player asked for. The Trainer may choose Learn instead of Practice. */
  export type SessionRequest =
    | { kind: "learn" | "practice"; openingId: string; lineId: string }
    | { kind: "practiceOpening"; openingId: string }
    /** A session with all Due Lines, and the Lines that follow in it. */
    | { kind: "due" | "nextDue" }
    /** Single moves from the Learned Lines in an Opening, or from all of them mixed. */
    | { kind: "snapshots"; openingId: string | null }
    /** Snapshots of the positions where the player's games leave the Lines. */
    | { kind: "snapshotsFromGames"; openingId: string }
    | { kind: "nextSnapshot" };

  /** Whether the reason for the player's last move stays open. Kept for the next moves and Lines. */
  let showsReason = $state(false);
</script>

<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import Board from "./Board.svelte";
  import type { Action, Ending } from "./EndingBar.svelte";
  import { hasEngine, refreshEngine } from "./engine.svelte";
  import ExploreBoard from "./ExploreBoard.svelte";
  import { Exploring, fromEnd, fromLine, gameOver, quitEngine } from "./exploring.svelte";
  import { numbered } from "./notation";
  import PlayOn from "./PlayOn.svelte";
  import { keepVisible } from "./scroll";
  import { afterLastMove, moveSound, type Sound } from "./sound";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    request: SessionRequest;
    leaveLabel: string;
    /** Called when the Line is complete, which may have changed the player's progress. */
    oncompleted: () => void;
    onstart: (request: SessionRequest) => void;
    onleave: () => void;
    onfail: (error: unknown) => void;
    onsound: (sound: Sound) => void;
  }

  let {
    request,
    leaveLabel,
    oncompleted,
    onstart,
    onleave,
    onfail,
    onsound,
  }: Props = $props();

  const OPPONENT_DELAY_MS = 1100;
  const TAKE_BACK_DELAY_MS = 600;

  let session = $state.raw<trainer.SessionView | null>(null);
  let opening = $state.raw<trainer.Opening | null>(null);
  let guide = $state.raw<trainer.Guide | null>(null);
  /** The position after a move that is about to be taken back. */
  let attempted = $state.raw<trainer.Position | null>(null);
  /** Why the player's last try in this position was taken back. */
  let objection = $state<string | null>(null);
  /** The player's last right move, which can be read about after the opponent's reply. */
  let ownMove = $state.raw<{ label: string; explanation: string } | null>(null);
  let waiting = $state(false);
  /** Where the player goes on once it is complete. Nothing of it is stored. */
  let playingOn = $state.raw<Exploring | null>(null);
  /** Whether the player has chosen to go on from the end of the Line. */
  let goesOn = $state(false);
  let left = false;
  /** When the player saw the position. */
  let shownAt = 0;

  /** The Line, unless it is a secret for now. */
  const line = $derived(opening?.lines.find(({ id }) => id === session?.line));
  const next = $derived(session?.nextMove);
  const nextLabel = $derived(session && next ? numbered(next.san, session.step + 1) : "");
  const last = $derived(session?.position.lastMove);
  const lastLabel = $derived(session && last ? numbered(last.san, session.step) : "");
  const canMove = $derived(session?.turn === "player" && !waiting);

  const nextLine = $derived(session?.nextLine);
  /** The Lines to choose from, in the order to learn them. Not while the Line is a secret, or when Due Lines follow. */
  const choices = $derived(
    guide && line && session?.dueLinesLeft === null
      ? guide.learningOrder.map((lineId) => guide!.lines.find(({ id }) => id === lineId)!)
      : [],
  );
  const lineAfter = $derived(choices[choices.findIndex(({ id }) => id === line?.id) + 1]);
  const snapshot = $derived(session?.snapshot);

  /** Asks the Trainer, and ignores the answer if the player has left in the meantime. */
  async function ask<T>(call: Promise<T>, use: (answer: T) => void) {
    try {
      const answer = await call;
      if (!left) use(answer);
    } catch (error) {
      onfail(error);
    }
  }

  const wrongMoveText = (otherOpenings: string[]) =>
    otherOpenings.length > 0 ? text.otherOpening(otherOpenings) : text.wrongMove;

  function startRequested() {
    switch (request.kind) {
      case "learn":
        return trainer.startLearning(request.lineId);
      case "practice":
        return trainer.startPractice(request.lineId);
      case "practiceOpening":
        return trainer.startOpeningPractice(request.openingId);
      case "due":
        return trainer.startDuePractice();
      case "nextDue":
        return trainer.nextDueLine();
      case "snapshots":
        return trainer.startSnapshots(request.openingId);
      case "snapshotsFromGames":
        return trainer.startSnapshotsFromGames(request.openingId);
      case "nextSnapshot":
        return trainer.nextSnapshot();
    }
  }

  async function begin() {
    // Whether there is a bar is known before the board is shown, so that it does not change size.
    const [started] = await Promise.all([startRequested(), refreshEngine(onfail)]);
    if (!started) return null;
    const [opening, guide] = await Promise.all([trainer.opening(started.opening), trainer.guide(started.opening)]);
    return { started, opening, guide };
  }

  const nameOf = (lineId: string) => opening?.lines.find(({ id }) => id === lineId)?.name ?? "";

  /** Practices a Line the player has learned. Otherwise teaches it. */
  function choose({ id, learned, hasRest }: trainer.LineGuide) {
    onstart({ kind: learned && !hasRest ? "practice" : "learn", openingId: session!.opening, lineId: id });
  }

  /** What the button with a color leads to when it is complete. */
  const onward = $derived.by((): Action | undefined => {
    if (session?.turn !== "complete") return undefined;
    const { dueLinesLeft, mode, opening: openingId } = session;
    if (snapshot?.left) return { label: text.next, act: () => onstart({ kind: "nextSnapshot" }) };
    if (dueLinesLeft) return { label: text.nextLineShort, act: () => onstart({ kind: "nextDue" }) };
    if (snapshot || dueLinesLeft === 0) return { label: leaveLabel, act: onleave };
    if (mode === "practice") return { label: text.practiceAgain, act: () => onstart({ ...request }) };
    return line && { label: text.practice, act: () => onstart({ kind: "practice", openingId, lineId: line.id }) };
  });
  /** The Line after it. Not while Due Lines are left, since the button above leads to those. */
  const following = $derived.by((): Action | undefined => {
    if (session?.dueLinesLeft) return undefined;
    if (nextLine) {
      const { opening: openingId, line: lineId } = nextLine;
      return { label: text.nextLineShort, act: () => onstart({ kind: "learn", openingId, lineId }) };
    }
    return lineAfter && { label: text.nextLineShort, act: () => choose(lineAfter) };
  });
  const ending = $derived.by((): Ending | null => {
    if (playingOn && playingOn.tried.length > 0) return gameOver(playingOn, onward);
    if (session?.turn !== "complete" || snapshot || goesOn) return null;
    const isFlawless = session.wrongMoves === 0;
    const goOn = () => {
      goesOn = true;
      playingOn?.startAgain();
    };
    return {
      title: session.mode === "learn" ? text.lineLearned : isFlawless ? text.flawless : text.lineComplete,
      isGood: session.mode === "learn" || isFlawless,
      actions: [playingOn && { label: text.playOn, act: goOn }, following, onward].filter((it) => !!it),
    };
  });

  async function play(move: trainer.OwnMove) {
    waiting = true;
    const answer = snapshot
      ? trainer.playSnapshotMove(move, Math.round(performance.now() - shownAt))
      : trainer.playMove(move);
    const played = answer.then((result) => {
      // The Line is saved even if the player leaves before the answer arrives.
      if (result.session.turn === "complete") oncompleted();
      return result;
    });
    await ask(played, ({ outcome, session: updated }) => {
      session = updated;
      if (updated.turn === "complete") ask(trainer.guide(updated.opening), (current) => (guide = current));
      switch (outcome.kind) {
        case "takenBack":
          onsound(moveSound(outcome.attempted, "self"));
          attempted = outcome.attempted;
          objection = text.followArrow;
          break;
        case "wrongMove":
          onsound("wrongMove");
          attempted = outcome.attempted;
          objection = wrongMoveText(outcome.otherOpenings);
          break;
        case "correct":
          onsound(moveSound(updated.position, "self"));
          objection = null;
          ownMove = last ? { label: lastLabel, explanation: last.explanation } : null;
          waiting = false;
          break;
        case "illegal":
          waiting = false;
      }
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
      () =>
        ask(trainer.playOpponentMove(), (updated) => {
          session = updated;
          onsound(moveSound(updated.position, "opponent"));
        }),
      OPPONENT_DELAY_MS,
    );
    return () => clearTimeout(timer);
  });

  $effect(() => {
    if (!session?.playOnFrom || !opening) return;
    const board = new Exploring(
      (snapshot ? fromEnd : fromLine)(session.position, opening.side, session.playOnFrom),
      onfail,
      onsound,
    );
    playingOn = board;
    goesOn = false;
    return () => board.leave();
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    // The same key press must not close a dialog that waited for the session to end.
    event.preventDefault();
    onleave();
  }

  $effect(() => {
    if (session?.turn === "complete" && !session.dueLinesLeft && !session.snapshot?.left) return afterLastMove(onsound);
  });

  onDestroy(() => {
    left = true;
    quitEngine(onfail);
  });

  onMount(() => {
    ask(begin(), (begun) => {
      // Nothing is Due any more, or there are no Snapshots.
      if (!begun) return onleave();
      if (request.kind !== "nextDue" && request.kind !== "nextSnapshot") onsound("gameStart");
      session = begun.started;
      opening = begun.opening;
      guide = begun.guide;
      shownAt = performance.now();
    });
  });
</script>

<svelte:window {onkeydown} />

<!-- Closed at first, since it could give the next move away. -->
{#snippet reason()}
  {#if ownMove}
    <details class="muted" bind:open={showsReason}>
      <summary>{text.whyMove(ownMove.label)}</summary>
      <p>{ownMove.explanation}</p>
    </details>
  {/if}
{/snippet}

{#snippet help()}
  {#if objection}<p class="objection">{objection}</p>{/if}
  {#if next}
    <p>{text.hintArrow}</p>
  {:else if session?.highlight}
    <p>{text.hintPiece}</p>
  {/if}
{/snippet}

{#snippet board(session: trainer.SessionView, side: trainer.Side)}
  <Board
    position={playingOn?.position ?? attempted ?? session.position}
    {side}
    turn={playingOn?.explored?.turn}
    arrows={playingOn
      ? playingOn.arrows
      : next && !attempted
        ? [{ move: next, by: session.turn === "player" ? "player" : "opponent" }]
        : []}
    highlight={attempted ? undefined : (session.highlight ?? undefined)}
    wrong={attempted !== null && session.mode !== "learn"}
    legalMoves={playingOn ? playingOn.explored?.legalMoves : session.legalMoves}
    onmove={playingOn ? (playingOn.canMove ? playingOn.play : undefined) : canMove ? play : undefined}
    {ending}
  />
{/snippet}

<div>
  {#if session && opening}
    {#if hasEngine()}
      <ExploreBoard
        exploring={playingOn}
        side={opening.side}
        end={session.turn === "complete" ? session.position : undefined}
      >
        {@render board(session, opening.side)}
      </ExploreBoard>
    {:else}
      {@render board(session, opening.side)}
    {/if}
  {/if}
</div>
<section class="details scrolls">
  {#if session && opening}
    {#if snapshot}
      <h1>{snapshot.originIsSecret ? text.mixedSnapshots : opening.name}</h1>
      <p class="muted">{text.snapshotNumber(snapshot.number, snapshot.total)}</p>
    {:else}
      <h1>{line?.name ?? opening.name}</h1>
      <p class="muted">{line ? opening.name : text.practiceOpeningHint}</p>
    {/if}
    {#if request.kind === "practiceOpening" && session.mode === "learn" && session.turn !== "complete"}
      <p class="learn-first">{text.learnFirst}</p>
    {/if}
    <div class={["moves", { short: playingOn }]} aria-live="polite">
      <!-- First, so it stays in place when the opponent moves. -->
      {#if !snapshot}{@render reason()}{/if}
      {#if snapshot}
        {#if session.turn === "complete"}
          <h2 class="success">{text.moveIsRight(lastLabel)}</h2>
          <p>{last?.explanation}</p>
          {#if session.wrongMoves > 0}<p>{text.positionReturns}</p>{/if}
          {#if snapshot.left === 0}
            <p class="all-done">{text.rightOnFirstTry(snapshot.rightFirstTry, snapshot.total)}</p>
          {/if}
        {:else}
          <h2>{text.snapshotQuestion}</h2>
          <p>{text.snapshotHint}</p>
          {@render help()}
        {/if}
      {:else if session.mode === "practice"}
        {#if session.turn === "complete"}
          {#if session.wrongMoves === 0}
            <h2 class="success">{text.flawless}</h2>
            <p>{text.flawlessHint}</p>
          {:else}
            <h2>{text.lineComplete}</h2>
            <p>{text.wrongMoveCount(session.wrongMoves)}</p>
          {/if}
          {#if session.returnsInDays !== null}
            <p>
              {session.returnsThisSession
                ? text.returnsThisSession(session.returnsInDays)
                : text.returns(session.returnsInDays)}
            </p>
          {/if}
          {#if session.dueLinesLeft === 0}<p class="all-done">{text.allDueDone}</p>{/if}
        {:else}
          {#if session.turn === "player"}
            <!-- Explaining the opponent's move could give the player's answer away. -->
            {#if last}<h3 class="muted">{text.opponentPlayed(opening.side, lastLabel)}</h3>{/if}
            <h2>{text.fromMemory}</h2>
            <p>{text.fromMemoryHint}</p>
            {@render help()}
          {/if}
        {/if}
      {:else if session.turn === "complete"}
        <h2 class="success">{text.lineLearned}</h2>
        <p>{text.lineLearnedHint}</p>
        {#if session.returnsInDays !== null}<p>{text.returns(session.returnsInDays)}</p>{/if}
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
        {#if objection}<p class="objection">{objection}</p>{/if}
      {/if}
    </div>
    {#if playingOn}<PlayOn exploring={playingOn} {onfail} />{/if}
    <div class="controls">
      {#if session.turn === "complete"}
        {#if snapshot?.left}
          <button class="primary" onclick={() => onstart({ kind: "nextSnapshot" })}>{text.next}</button>
        {:else if session.dueLinesLeft}
          <button class="primary" onclick={() => onstart({ kind: "nextDue" })}>
            {text.nextDueLine(session.dueLinesLeft, session.dueLinesToRepeat)}
          </button>
        {:else if session.dueLinesLeft === null && session.mode === "practice"}
          <button class="primary" onclick={() => onstart({ ...request })}>{text.practiceAgain}</button>
        {:else if session.mode === "learn" && line}
          <button
            class="primary"
            onclick={() => onstart({ kind: "practice", openingId: session!.opening, lineId: line.id })}
          >
            {text.practice}
          </button>
        {/if}
      {/if}
      <!-- Not among Due Lines, since it would end that session. -->
      {#if line && session.dueLinesLeft === null && (session.mode === "practice" || session.turn === "complete")}
        <button onclick={() => onstart({ kind: "learn", openingId: session!.opening, lineId: line.id })}>
          {text.learnAgain}
        </button>
      {/if}
      {#if nextLine}
        <button onclick={() => onstart({ kind: "learn", openingId: nextLine.opening, lineId: nextLine.line })}>
          {text.learnNext(nextLine)}
        </button>
      {:else if lineAfter}
        <button onclick={() => choose(lineAfter)}>{text.nextLine(nameOf(lineAfter.id))}</button>
      {/if}
      <button
        class={{ primary: (session.dueLinesLeft === 0 || snapshot?.left === 0) && session.turn === "complete" }}
        onclick={onleave}
      >
        {leaveLabel}
      </button>
    </div>
    {#if choices.length > 1}
      <h3 class="lines-title" id="lines">{text.linesInOpening}</h3>
      <ol class="lines scrolls" aria-labelledby="lines">
        {#each choices as choice, index (choice.id)}
          <li>
            <button
              aria-current={choice.id === line?.id}
              onclick={() => choose(choice)}
              {@attach keepVisible(choice.id === line?.id)}
            >
              {index + 1}. {nameOf(choice.id)}
              {#if choice.learned}<span class="learned">✓ {text.learned}</span>{/if}
              {#if choice.due}<span class="due">{text.due}</span>{/if}
            </button>
          </li>
        {/each}
      </ol>
    {/if}
  {/if}
</section>

<style>
  /* When the window is low, the whole pane scrolls instead of hiding the Lines. */
  .details > * {
    flex-shrink: 0;
  }

  .lines-title {
    margin-top: 20px;
  }

  .lines {
    flex: 1;
    min-height: 7em;
    margin: 4px -14px 0 0;
    padding-left: 0;
    list-style: none;
  }

  .lines button {
    width: 100%;
    padding: 4px 8px;
    font-size: 14px;
    text-align: left;
    background: none;
  }

  .lines button:hover,
  .lines button[aria-current="true"] {
    background: var(--surface);
  }

  .lines button[aria-current="true"] {
    box-shadow: inset 3px 0 var(--accent);
  }

  .learned,
  .due {
    margin-left: 6px;
    color: var(--success);
  }

  .due {
    color: var(--accent);
  }

  .moves {
    min-height: 17em;
    margin-top: 24px;
    padding-bottom: 16px;
    box-sizing: border-box;
  }

  /* PlayOn.svelte comes right under it, in the room it leaves. */
  .moves.short {
    min-height: calc(17em - 188px);
  }

  .moves .muted {
    margin-bottom: 20px;
  }

  summary {
    cursor: pointer;
  }

  h3 {
    margin: 0;
    font-size: 16px;
  }

  .success {
    color: var(--success);
  }

  .details .all-done,
  .details .learn-first {
    margin-top: 12px;
  }

  .details .objection {
    margin-top: 16px;
    color: var(--accent);
  }
</style>
