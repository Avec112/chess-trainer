<!-- First what a trade is, then counting who attacks and who defends. Nothing is stored. -->
<script lang="ts">
  import Board from "./Board.svelte";
  import { takeLostFocus } from "./focus";
  import { valueOf } from "./material";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    onfail: (error: unknown) => void;
  }

  /** Time to see the symbols before the first capture, and each capture after it. */
  const CAPTURE_MS = 1500;
  const OUTCOMES = ["win", "even", "lose"] as const;
  /** What the player does in a task, in this order. */
  const QUESTIONS = ["attackers", "defenders", "outcome"] as const;
  type Question = (typeof QUESTIONS)[number];
  const QUESTION_TEXTS = {
    attackers: text.attackersQuestion,
    defenders: text.defendersQuestion,
    outcome: text.outcomeQuestion,
  };
  const noPicks = () => ({ attackers: [] as string[], defenders: [] as string[] });
  const noneRight = () => ({ attackers: 0, defenders: 0, outcome: 0 });

  let { onfail }: Props = $props();

  let examples = $state.raw<trainer.ExchangeTask[]>([]);
  let exampleIndex = $state(0);
  /** The round of tasks. `null` while the player looks at the trades. */
  let round = $state.raw<trainer.ExchangeTask[] | null>(null);
  let taskIndex = $state(0);
  /** How many of the questions are answered. */
  let answered = $state(0);
  /** The squares the player has picked. */
  let picks = $state.raw(noPicks());
  let outcome = $state<trainer.Outcome | null>(null);
  /** Whether the captures are played in an example. In a task they are when all is answered. */
  let showsTrade = $state(false);
  /** How many of the captures are on the board. */
  let captures = $state(0);
  /** How many answers of each kind were right in this round. */
  let right = $state(noneRight());
  /** The move the player would make by letting go of a piece. */
  let preview = $state.raw<trainer.SquareMove | null>(null);
  let relations = $state.raw<trainer.Relation[] | undefined>();
  let pointed = $state.raw<trainer.Relation | null>(null);

  const isDone = $derived(round !== null && taskIndex === round.length);
  /** After the last task, that one stays on the board. */
  const task = $derived(round ? round[Math.min(taskIndex, round.length - 1)] : examples[exampleIndex]);
  const steps = $derived(task?.exchange.steps ?? []);
  const position = $derived(captures > 0 ? steps[captures - 1].position : task?.position);
  /** What the player has to answer now. `null` when nothing is asked. */
  const question = $derived<Question | null>(round && !isDone ? (QUESTIONS[answered] ?? null) : null);
  const plays = $derived(round ? !isDone && !question : showsTrade);

  /** The pieces that take part, as far as the player has told them. */
  const marks = $derived.by(() => {
    if (!task || !question) return [];
    const marked = (name: "attackers" | "defenders", kind: "sword" | "shield") => {
      if (name === question) return picks[name].map((square) => ({ square, kind, missed: false }));
      if (QUESTIONS.indexOf(name) > answered) return [];
      return task[name].map((square) => ({ square, kind, missed: !picks[name].includes(square) }));
    };
    return [...marked("attackers", "sword"), ...marked("defenders", "shield")];
  });

  $effect(() => {
    trainer.exchangeExamples().then((found) => (examples = found), onfail);
  });

  $effect(() => {
    const pieces = position?.pieces;
    if (question || !pieces) {
      relations = undefined;
      return;
    }
    // The answer for a position that is no longer shown is not used.
    let isLate = false;
    trainer.relations(pieces, preview).then((found) => {
      if (!isLate) relations = found ?? undefined;
    }, onfail);
    return () => (isLate = true);
  });

  $effect(() => {
    // Waits while the player looks at a piece, to have time to count again.
    if (!plays || pointed || captures === steps.length) return;
    const timer = setTimeout(() => captures++, CAPTURE_MS);
    return () => clearTimeout(timer);
  });

  function startRound() {
    trainer.exchangeTasks().then((tasks) => {
      round = tasks;
      right = noneRight();
      showTask(0);
    }, onfail);
  }

  function showTask(index: number) {
    taskIndex = index;
    reset();
  }

  function showExample(index: number) {
    round = null;
    exampleIndex = index;
    reset();
  }

  function reset() {
    answered = 0;
    picks = noPicks();
    outcome = null;
    showsTrade = false;
    captures = 0;
    preview = null;
  }

  function pick(square: string) {
    if (!task || !question || question === "outcome" || square === task.square) return;
    const color = (question === "attackers") === (task.side === "white") ? "w" : "b";
    if (!pieceOn(square).startsWith(color)) return;
    const picked = picks[question];
    picks = {
      ...picks,
      [question]: picked.includes(square) ? picked.filter((it) => it !== square) : [...picked, square],
    };
  }

  const pieceOn = (square: string) => task!.position.pieces.find((it) => it.square === square)!.piece;
  const tradeText = (given: trainer.Piece, got: trainer.Piece) =>
    text.tradeFor(given, valueOf(given) ?? 0, got, valueOf(got) ?? 0);
  const nameOf = (square: string) => `${text.pieceKind(pieceOn(square))} on ${square}`;
  const missed = (name: "attackers" | "defenders") => task![name].filter((it) => !picks[name].includes(it));
  const wrong = (name: "attackers" | "defenders") => picks[name].filter((it) => !task![name].includes(it));
  const isRight = (name: Question) =>
    name === "outcome" ? outcome === task?.outcome : missed(name).length + wrong(name).length === 0;

  function check() {
    if (!question || (question === "outcome" && !outcome)) return;
    if (isRight(question)) right[question]++;
    answered++;
  }

  function next() {
    if (taskIndex + 1 === round?.length) taskIndex++;
    else showTask(taskIndex + 1);
  }

  const main = $derived.by(() => {
    if (!round) return { label: text.startCounting, act: startRound };
    if (isDone) return { label: text.tenMore, act: startRound };
    return question ? { label: text.check, act: check } : { label: text.next, act: next };
  });
</script>

{#snippet sum(total: number)}
  <p class="sum">
    {#each steps.slice(0, captures) as { position, gain }, index (index)}
      <span>{text.capture(position.lastMove?.san ?? "", gain)}</span>
    {/each}
    {#if captures === steps.length}<strong>{text.exchangeTotal(total)}</strong>{/if}
  </p>
{/snippet}

{#snippet verdict(name: Question)}
  {#if isRight(name)}
    <span class="right">{text.answerRight}</span>
  {:else if name === "outcome"}
    <span class="wrong">{text.answerWrong(text.exchangeOutcomes[outcome!])}</span>
  {:else}
    <span class="wrong">
      {#if missed(name).length > 0}{text.missedPieces(missed(name).map(nameOf))}{/if}
      {#if wrong(name).length > 0}{text.wrongPieces(wrong(name).map(nameOf))}{/if}
    </span>
  {/if}
{/snippet}

<div>
  {#if task && position}
    <Board
      {position}
      side={task.side}
      highlight={captures === 0 ? task.square : undefined}
      showsValues
      {marks}
      {relations}
      bind:pointed
      onpick={question === "attackers" || question === "defenders" ? pick : undefined}
      legalMoves={round || captures > 0 ? [] : task.legalMoves}
      onmove={round || captures > 0 ? undefined : () => {}}
      onpreview={round || captures > 0 ? undefined : (move) => (preview = move)}
    />
  {/if}
</div>
<section class="details scrolls">
  <h1 tabindex="-1" {@attach takeLostFocus}>{text.attackAndDefend}</h1>
  <div class="switch steps" role="group" aria-label={text.attackAndDefend}>
    <button aria-pressed={!round} onclick={() => showExample(0)}>{text.trades}</button>
    <button aria-pressed={round !== null} onclick={() => round || startRound()}>{text.countAttackers}</button>
  </div>
  {#if task}
    <div aria-live="polite">
      {#if !round}
        <p>{text.tradesHint}</p>
        <div class="switch choices" role="group" aria-label={text.tradeExamples}>
          {#each examples as example, index (example.id)}
            <button aria-pressed={index === exampleIndex} onclick={() => showExample(index)}>
              {text.tradeKinds[example.outcome]}
            </button>
          {/each}
        </div>
        <div class="played">
          {#if showsTrade}
            {@render sum(task.exchange.total)}
            {#if captures === steps.length}
              <p>{tradeText(pieceOn(task.attackers[0]), pieceOn(task.square))}</p>
            {/if}
          {/if}
        </div>
      {:else if isDone}
        <div class="result">
          <h2>{text.roundDone}</h2>
          {#each QUESTIONS as name (name)}
            <p>{QUESTION_TEXTS[name]} <strong>{text.rightOf(right[name], round.length)}</strong></p>
          {/each}
        </div>
      {:else}
        <p class="muted">{text.exchangeNumber(taskIndex + 1, round.length)}</p>
        <h2>{text.piece(pieceOn(task.square), task.square)}</h2>
        {#each QUESTIONS.slice(0, answered + 1) as name (name)}
          <h3 id="question-{name}">{QUESTION_TEXTS[name]}</h3>
          {#if name !== question}
            <p>
              <strong>{name === "outcome" ? text.exchangeOutcomes[task.outcome] : task[name].length}</strong>
              {@render verdict(name)}
            </p>
          {:else if name === "outcome"}
            <div class="switch choices" role="group" aria-labelledby="question-{name}">
              {#each OUTCOMES as choice (choice)}
                <button aria-pressed={outcome === choice} onclick={() => (outcome = choice)}>
                  {text.exchangeOutcomes[choice]}
                </button>
              {/each}
            </div>
          {:else}
            <p>{name === "attackers" ? text.clickAttackers : text.clickDefenders}</p>
            <p class="muted">{text.picked(picks[name].length)}</p>
          {/if}
        {/each}
        {#if plays}
          <div class="played">
            <p>{text.counted(task.attackers.length, task.defenders.length)}</p>
            {@render sum(task.exchange.total)}
          </div>
        {/if}
      {/if}
    </div>
    <!-- As high when nothing is pointed at, so what is below stays in place. -->
    {#if !question}<p class="pointed" role="status">{pointed ? text.relation(pointed) : ""}</p>{/if}
    <div class="controls">
      {#if !round}
        <button onclick={() => ((showsTrade = true), (captures = 0))}>{text.showTrade}</button>
      {/if}
      <!-- One button, so it keeps the focus. -->
      <button class="primary" aria-disabled={question === "outcome" && !outcome} onclick={main.act}>{main.label}</button>
      {#if round && plays && captures === steps.length}
        <button onclick={() => (captures = 0)}>{text.playAgain}</button>
      {/if}
    </div>
    <div class="notes muted">
      {#if !round}
        <p>{text.pointAtPieces}</p>
        <p>{text.relationCounts}</p>
        <p>{text.kingValue}</p>
      {:else}
        <p>{text.countRule}</p>
        <p>{text.countLimits}</p>
        <p>{text.onlyThisSquare}</p>
      {/if}
    </div>
  {/if}
</section>

<style>
  .details > * {
    flex-shrink: 0;
  }

  .steps {
    display: flex;
    gap: 6px;
    margin: 10px 0 14px;
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 8px 0;
  }

  h3 {
    margin: 12px 0 4px;
    font-size: 15px;
  }

  .right {
    color: var(--success);
  }

  .wrong {
    color: var(--failure);
  }

  .sum {
    display: flex;
    flex-wrap: wrap;
    gap: 0 14px;
    min-height: 1.5em;
    font-variant-numeric: tabular-nums;
  }

  .played {
    min-height: 4.5em;
    margin-top: 12px;
  }

  .pointed {
    min-height: 3em;
    color: var(--accent);
  }

  .controls {
    margin-top: 12px;
  }

  .details .notes p {
    margin-top: 12px;
    font-size: 14px;
  }
</style>
