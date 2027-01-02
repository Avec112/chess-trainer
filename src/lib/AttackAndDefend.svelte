<!-- First what a trade is, then counting who attacks and who defends. Nothing is stored. -->
<script lang="ts">
  import Board from "./Board.svelte";
  import { takeLostFocus } from "./focus";
  import { look } from "./look.svelte";
  import { valueOf } from "./material";
  import { cheapestFirst, inTurns } from "./queue";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    onfail: (error: unknown) => void;
  }

  /** Time to see the symbols before the first capture, and each capture after it. */
  const CAPTURE_MS = 1500;
  const OUTCOMES = ["win", "even", "lose"] as const;
  /** What is counted as right or wrong in a task. */
  const KINDS = ["attackers", "defenders", "order", "outcome"] as const;
  type Kind = (typeof KINDS)[number];
  const KIND_TEXTS = {
    attackers: text.yourPieces,
    defenders: text.theirPieces,
    order: text.takingOrder,
    outcome: text.outcomeQuestion,
  };
  const noneRight = () => ({ attackers: 0, defenders: 0, order: 0, outcome: 0 });

  let { onfail }: Props = $props();

  let examples = $state.raw<trainer.ExchangeTask[]>([]);
  let exampleIndex = $state(0);
  /** The round of tasks. `null` while the player looks at the trades. */
  let round = $state.raw<trainer.ExchangeTask[] | null>(null);
  let taskIndex = $state(0);
  /** What the player has to do now. In the last one they only watch. */
  let stage = $state<"pick" | "judge" | "watch">("pick");
  /** The squares the player has picked, the last one last. */
  let picks = $state.raw<string[]>([]);
  let outcome = $state<trainer.Outcome | null>(null);
  /** The captures in the player's order. `null` until it is known. */
  let ordered = $state.raw<trainer.Exchange | null>(null);
  /** Whether the player went to one capture, to look at it. */
  let isPaused = $state(false);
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
  const exchange = $derived(ordered ?? task?.exchange);
  const steps = $derived(exchange?.steps ?? []);
  const position = $derived(captures > 0 ? steps[captures - 1].position : task?.position);
  /** Whether the player has something to answer, so that the symbols would tell it. */
  const asks = $derived(round !== null && !isDone && stage !== "watch");
  const plays = $derived(round ? !isDone && stage === "watch" : showsTrade);

  const picked = $derived({
    attackers: picks.filter((square) => isOwn(square)),
    defenders: picks.filter((square) => !isOwn(square)),
  });
  /** The pieces in the order they take. What the player has picked, and then what is right. */
  const queue = $derived.by(() => {
    if (!round || !task) return [];
    const side = (name: "attackers" | "defenders") => {
      const queued = (square: string) => ({ square, piece: pieceOn(square), missed: !picks.includes(square) });
      if (stage === "pick") return picked[name].map(queued);
      const right = picked[name].filter((square) => task[name].includes(square));
      return cheapestFirst([...right, ...missed(name)], worth).map(queued);
    };
    return inTurns(side("attackers"), side("defenders"));
  });
  const marks = $derived(
    asks
      ? queue.map(({ square, missed }, index) => ({
          square,
          kind: isOwn(square) ? ("sword" as const) : ("shield" as const),
          missed: stage === "judge" && missed,
          number: index + 1,
        }))
      : [],
  );

  $effect(() => {
    trainer.exchangeExamples().then((found) => (examples = found), onfail);
  });

  $effect(() => {
    const pieces = position?.pieces;
    if (asks || !pieces) {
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
    if (!plays || isPaused || pointed || captures === steps.length) return;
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
    stage = "pick";
    picks = [];
    outcome = null;
    ordered = null;
    isPaused = false;
    showsTrade = false;
    captures = 0;
    preview = null;
  }

  function pick(square: string) {
    if (stage !== "pick" || square === task?.square) return;
    picks = picks.includes(square) ? picks.filter((it) => it !== square) : [...picks, square];
  }

  /** While the player picks, the piece becomes the last one picked. Later, its capture is shown. */
  function goTo(square: string, index: number) {
    if (stage === "pick") picks = picks.slice(0, picks.indexOf(square) + 1);
    else if (stage === "watch" && index < steps.length) {
      captures = index + 1;
      isPaused = true;
    }
  }

  function playAgain() {
    captures = 0;
    isPaused = false;
  }

  const isOwn = (square: string) => pieceOn(square)[0] === task!.side[0];
  const pieceOn = (square: string) => task!.position.pieces.find((it) => it.square === square)!.piece;
  const tradeText = (given: trainer.Piece, got: trainer.Piece) =>
    text.tradeFor(given, valueOf(given) ?? 0, got, valueOf(got) ?? 0);
  const nameOf = (square: string) => `${text.pieceKind(pieceOn(square))} on ${square}`;
  const missed = (name: "attackers" | "defenders") => task![name].filter((it) => !picks.includes(it));
  const wrong = (name: "attackers" | "defenders") => picked[name].filter((it) => !task![name].includes(it));
  const worth = (square: string) => valueOf(pieceOn(square)) ?? Infinity;
  const isInOrder = (squares: string[]) =>
    cheapestFirst(squares, worth).every((square, index) => square === squares[index]);
  const isRight = (kind: Kind) => {
    if (kind === "outcome") return outcome === task?.outcome;
    if (kind === "order") return isInOrder(picked.attackers) && isInOrder(picked.defenders);
    return missed(kind).length + wrong(kind).length === 0;
  };

  function check() {
    for (const kind of KINDS) if (kind !== "outcome" && isRight(kind)) right[kind]++;
    stage = "judge";
    const order = queue.slice(0, steps.length).map(({ square }) => square);
    const asked = task!;
    trainer.exchangeInOrder(asked, order).then((found) => {
      if (task === asked && stage !== "pick") ordered = found;
    }, onfail);
  }

  function judge() {
    if (!outcome) return;
    if (isRight("outcome")) right.outcome++;
    stage = "watch";
  }

  function next() {
    if (taskIndex + 1 === round?.length) taskIndex++;
    else showTask(taskIndex + 1);
  }

  const main = $derived.by(() => {
    if (!round) return { label: text.startCounting, act: startRound };
    if (isDone) return { label: text.tenMore, act: startRound };
    if (stage === "watch") return { label: text.next, act: next };
    return { label: text.check, act: stage === "pick" ? check : judge };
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

{#snippet verdict(kind: Kind)}
  {#if isRight(kind)}
    <span class="right">{text.answerRight}</span>
  {:else if kind === "outcome"}
    <span class="wrong">{text.answerWrong(text.exchangeOutcomes[outcome!])}</span>
  {:else if kind === "order"}
    <span class="wrong">{text.cheapestFirst}</span>
  {:else}
    <span class="wrong">
      {#if missed(kind).length > 0}{text.missedPieces(missed(kind).map(nameOf))}{/if}
      {#if wrong(kind).length > 0}{text.wrongPieces(wrong(kind).map(nameOf))}{/if}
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
      onpick={asks && stage === "pick" ? pick : undefined}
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
          {#each KINDS as kind (kind)}
            <p>{kind === "outcome" ? text.result : KIND_TEXTS[kind]}: <strong>{text.rightOf(right[kind], round.length)}</strong></p>
          {/each}
        </div>
      {:else}
        <p class="muted">{text.exchangeNumber(taskIndex + 1, round.length)}</p>
        <h2>{text.piece(pieceOn(task.square), task.square)}</h2>
        {#if stage === "pick"}
          <h3>{text.whoTakes}</h3>
          <p>{text.clickPieces}</p>
        {:else}
          {#each KINDS.slice(0, 3) as kind (kind)}<p>{KIND_TEXTS[kind]}: {@render verdict(kind)}</p>{/each}
        {/if}
      {/if}
    </div>
    {#if round && !isDone}
      <ol class="queue" aria-label={text.queue}>
        {#each queue as { square, piece, missed }, index (square)}
          <li>
            <button
              class={{
                missed: stage === "judge" && missed,
                late: stage !== "pick" && index >= steps.length,
                shown: stage === "watch" && index === captures - 1,
              }}
              aria-disabled={stage === "judge" || (stage === "watch" && index >= steps.length)}
              aria-label="{index + 1}. {stage === 'pick' ? text.goBackTo(nameOf(square)) : text.showCapture(nameOf(square))}"
              title={stage !== "pick" && index >= steps.length ? text.tooLate : undefined}
              onclick={() => goTo(square, index)}
            >
              <span class="number">{index + 1}</span>
              <img src="/pieces/{look.pieces}/{piece}.svg" alt="" />
              <span>{square}</span>
              <span class="gain">{stage === "watch" && index < captures ? text.signedGain(steps[index].gain) : ""}</span>
            </button>
          </li>
        {/each}
      </ol>
    {/if}
    {#if round && !isDone && stage !== "pick"}
      <div aria-live="polite">
        {#if stage === "judge"}
          <h3 id="outcome">{text.outcomeQuestion}</h3>
          <div class="switch choices" role="group" aria-labelledby="outcome">
            {#each OUTCOMES as choice (choice)}
              <button aria-pressed={outcome === choice} onclick={() => (outcome = choice)}>
                {text.exchangeOutcomes[choice]}
              </button>
            {/each}
          </div>
        {:else}
          <p class="outcome"><strong>{text.exchangeOutcomes[task.outcome]}</strong> {@render verdict("outcome")}</p>
          <p>
            {text.counted(task.attackers.length, task.defenders.length)}
            {#if captures === steps.length}<strong>{text.exchangeTotal(exchange!.total)}</strong>{/if}
          </p>
        {/if}
      </div>
    {/if}
    <div class="controls">
      {#if !round}
        <button onclick={() => ((showsTrade = true), (captures = 0))}>{text.showTrade}</button>
      {/if}
      <!-- One button, so it keeps the focus. -->
      <button class="primary" aria-disabled={asks && stage === "judge" && !outcome} onclick={main.act}>{main.label}</button>
      {#if asks && stage === "pick"}
        <button aria-disabled={picks.length === 0} onclick={() => (picks = picks.slice(0, -1))}>{text.undo}</button>
      {:else if round && plays && (isPaused || captures === steps.length)}
        <button onclick={playAgain}>{text.playAgain}</button>
      {/if}
    </div>
    <!-- As high when nothing is pointed at, so the notes stay in place. -->
    {#if !asks}<p class="pointed" role="status">{pointed ? text.relation(pointed) : ""}</p>{/if}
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

  .details .outcome {
    margin-top: 8px;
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

  /* As high when it is empty, so what is below stays in place. */
  .queue {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-height: 80px;
    margin: 12px 0 0;
    padding: 0;
    list-style: none;
  }

  .queue button {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 50px;
    padding: 4px 0 2px;
    font-size: 13px;
    line-height: 1.3;
    opacity: 1;
  }

  /* Between the white and the black pieces, so that both can be seen in every theme. */
  .queue img {
    width: 36px;
    height: 36px;
    border-radius: 4px;
    background: #8f9aa3;
  }

  .queue .number {
    position: absolute;
    top: -3px;
    left: -3px;
    min-width: 1.35em;
    border-radius: 4px;
    font-weight: 700;
    color: #1b1b1b;
    background: #ffd84d;
  }

  .queue .gain {
    min-height: 1.3em;
    font-weight: 700;
  }

  .queue .missed {
    outline: 2px dashed var(--failure);
    outline-offset: -2px;
  }

  .queue .shown {
    box-shadow: inset 0 -3px var(--accent);
  }

  .queue .late {
    opacity: 0.4;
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
