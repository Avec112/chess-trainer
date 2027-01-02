<!-- See what attacks and what defends, and then tell it without help. Nothing is stored. -->
<script lang="ts">
  import Board from "./Board.svelte";
  import { takeLostFocus } from "./focus";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    onfail: (error: unknown) => void;
  }

  interface Answers {
    attackers: number | null;
    defenders: number | null;
    outcome: trainer.Outcome | null;
  }

  /** Time to see the symbols before the first capture, and each capture after it. */
  const CAPTURE_MS = 1500;
  const COUNTS = [0, 1, 2, 3, 4];
  const OUTCOMES = Object.keys(text.exchangeOutcomes) as trainer.Outcome[];
  const QUESTIONS = ["attackers", "defenders", "outcome"] as const;
  const QUESTION_TEXTS = {
    attackers: text.attackersQuestion,
    defenders: text.defendersQuestion,
    outcome: text.outcomeQuestion,
  };
  const noAnswers = (): Answers => ({ attackers: null, defenders: null, outcome: null });

  let { onfail }: Props = $props();

  let examples = $state.raw<trainer.ExchangeTask[]>([]);
  let exampleIndex = $state(0);
  /** The round of tasks. `null` while the player looks at the examples. */
  let round = $state.raw<trainer.ExchangeTask[] | null>(null);
  let taskIndex = $state(0);
  let answers = $state(noAnswers());
  let isChecked = $state(false);
  /** How many of the captures are on the board. */
  let captures = $state(0);
  /** How many answers of each kind were right in this round. */
  let right = $state({ attackers: 0, defenders: 0, outcome: 0 });
  /** The move the player would make by letting go of a piece. */
  let preview = $state.raw<trainer.SquareMove | null>(null);
  let relations = $state.raw<trainer.Relation[] | undefined>();
  let pointed = $state.raw<trainer.Relation | null>(null);

  const isDone = $derived(round !== null && taskIndex === round.length);
  /** Whether there is a task to answer. */
  const asks = $derived(round !== null && !isDone);
  /** After the last task, that one stays on the board. */
  const task = $derived(round ? round[Math.min(taskIndex, round.length - 1)] : examples[exampleIndex]);
  const steps = $derived(task?.exchange.steps ?? []);
  const position = $derived(captures > 0 ? steps[captures - 1].position : task?.position);
  const showsSymbols = $derived(!round || isChecked);
  const isAnswered = $derived(QUESTIONS.every((question) => answers[question] !== null));

  /** Why the captures end while one side has more pieces to take with. */
  const stops = $derived.by(() => {
    if (!task) return null;
    const byOpponent = Math.floor(steps.length / 2);
    if (steps.length % 2 === 1) return task.defenders > byOpponent ? text.opponentStops : null;
    return task.attackers > byOpponent ? text.playerStops : null;
  });

  $effect(() => {
    trainer.exchangeExamples().then((found) => (examples = found), onfail);
  });

  $effect(() => {
    const pieces = position?.pieces;
    if (!showsSymbols || !pieces) {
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
    if (!isChecked || isDone || pointed || captures === steps.length) return;
    const timer = setTimeout(() => captures++, CAPTURE_MS);
    return () => clearTimeout(timer);
  });

  function startRound() {
    trainer.exchangeTasks().then((tasks) => {
      round = tasks;
      right = { attackers: 0, defenders: 0, outcome: 0 };
      showTask(0);
    }, onfail);
  }

  function showTask(index: number) {
    taskIndex = index;
    answers = noAnswers();
    isChecked = false;
    captures = 0;
    preview = null;
  }

  function seeExamples() {
    round = null;
    showTask(0);
  }

  function check() {
    if (!task || !isAnswered) return;
    for (const question of QUESTIONS) if (answers[question] === task[question]) right[question]++;
    isChecked = true;
  }

  function next() {
    if (taskIndex + 1 === round?.length) taskIndex++;
    else showTask(taskIndex + 1);
  }

  const answerText = (question: (typeof QUESTIONS)[number], answer: string | number | null) =>
    question === "outcome" ? text.exchangeOutcomes[answer as trainer.Outcome] : `${answer}`;
</script>

{#snippet sum(task: trainer.ExchangeTask, shown: number)}
  <p class="sum">
    {#each steps.slice(0, shown) as { position, gain }, index (index)}
      <span>{text.capture(position.lastMove?.san ?? "", gain)}</span>
    {/each}
    {#if shown === steps.length}<strong>{text.exchangeTotal(task.exchange.total)}</strong>{/if}
  </p>
{/snippet}

{#snippet question(name: (typeof QUESTIONS)[number], choices: readonly (number | trainer.Outcome)[])}
  <div class="question">
    <h3 id="question-{name}">{QUESTION_TEXTS[name]}</h3>
    {#if isChecked && task}
      <p>
        <strong>{answerText(name, task[name])}</strong>
        {#if answers[name] === task[name]}
          <span class="right">{text.answerRight}</span>
        {:else}
          <span class="wrong">{text.answerWrong(answerText(name, answers[name]))}</span>
        {/if}
      </p>
    {:else}
      <div class="switch" role="group" aria-labelledby="question-{name}">
        {#each choices as choice (choice)}
          <button
            aria-pressed={answers[name] === choice}
            onclick={() => (answers = { ...answers, [name]: choice })}
          >
            {answerText(name, choice)}
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/snippet}

<div>
  {#if task && position}
    <Board
      {position}
      side={task.side}
      highlight={captures === 0 ? task.square : undefined}
      {relations}
      bind:pointed
      legalMoves={round ? [] : task.legalMoves}
      onmove={round ? undefined : () => {}}
      onpreview={round ? undefined : (move) => (preview = move)}
    />
  {/if}
</div>
<section class="details scrolls">
  <h1 tabindex="-1" {@attach takeLostFocus}>{text.attackAndDefend}</h1>
  {#if task}
    <div aria-live="polite">
      {#if !round}
        <p class="muted">{text.pointAtPieces}</p>
        <div class="switch examples" role="group" aria-label={text.exchangeExamples}>
          {#each examples as example, index (example.id)}
            <button aria-pressed={index === exampleIndex} onclick={() => (exampleIndex = index)}>
              {text.exchangeOutcomes[example.outcome]}
            </button>
          {/each}
        </div>
        {@render sum(task, steps.length)}
      {:else if isDone}
        <div class="result">
          <h2>{text.roundDone}</h2>
          {#each QUESTIONS as name (name)}
            <p>{QUESTION_TEXTS[name]} <strong>{text.rightOf(right[name], round.length)}</strong></p>
          {/each}
        </div>
      {:else}
        <p class="muted">{text.exchangeNumber(taskIndex + 1, round.length)}</p>
        <h2>{text.piece(task.position.pieces.find(({ square }) => square === task.square)!.piece, task.square)}</h2>
        {@render question("attackers", COUNTS)}
        {@render question("defenders", COUNTS)}
        {@render question("outcome", OUTCOMES)}
        {#if isChecked}
          <div class="played">
            {@render sum(task, captures)}
            {#if captures === steps.length}
              {#if stops}<p>{stops}</p>{/if}
              {#if task.missing}<p>{text.missing[task.missing]}</p>{/if}
            {/if}
          </div>
        {/if}
      {/if}
    </div>
    <!-- As high when nothing is pointed at, so what is below stays in place. -->
    {#if showsSymbols}<p class="pointed" role="status">{pointed ? text.relation(pointed) : ""}</p>{/if}
    <div class="controls">
      <!-- One button, so it keeps the focus. -->
      <button class="primary" aria-disabled={asks && !isAnswered} onclick={!asks ? startRound : isChecked ? next : check}>
        {asks ? (isChecked ? text.next : text.check) : round ? text.tenMore : text.countAndJudge}
      </button>
      {#if asks && isChecked && captures === steps.length}
        <button onclick={() => (captures = 0)}>{text.playAgain}</button>
      {/if}
      {#if round}<button onclick={seeExamples}>{text.seeExchangeExamples}</button>{/if}
    </div>
    {#if !round}
      <div class="rule">
        {#each text.exchangeRule as part (part)}<p>{part}</p>{/each}
        <p class="muted">{text.relationCounts}</p>
      </div>
    {/if}
    <p class="muted only">{text.onlyThisSquare}</p>
  {/if}
</section>

<style>
  .details > * {
    flex-shrink: 0;
  }

  .examples {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 16px 0 8px;
  }

  h3 {
    margin: 12px 0 4px;
    font-size: 15px;
  }

  .question .switch {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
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

  .details .pointed {
    margin-top: 8px;
  }

  .controls {
    margin-top: 8px;
  }

  .details .rule p {
    margin-top: 12px;
  }

  .details .only {
    margin-top: 16px;
    font-size: 14px;
  }
</style>
