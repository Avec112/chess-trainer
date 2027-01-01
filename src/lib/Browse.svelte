<script lang="ts">
  import { tick, untrack } from "svelte";
  import AddToFocus from "./AddToFocus.svelte";
  import Board from "./Board.svelte";
  import { fromOpening, type Start } from "./exploring.svelte";
  import { takeLostFocus } from "./focus";
  import { games as fetched } from "./games.svelte";
  import LevelName from "./LevelName.svelte";
  import MoveTree from "./MoveTree.svelte";
  import { numbered } from "./notation";
  import PlayFrom from "./PlayFrom.svelte";
  import type { SessionRequest } from "./Session.svelte";
  import { stepSound, type Sound } from "./sound";
  import { text } from "./text";
  import { fromGames, openPage, type FocusChoices, type FromGames, type Guide, type LeftPosition, type Level, type Opening } from "./trainer";

  interface Props {
    opening: Opening;
    guide: Guide;
    /** `null` for an answer to particular moves. */
    suits: Level | null;
    lineIndex: number;
    /** Where in the Line to begin. The Opening's typical position if it is `null`. */
    startStep: number | null;
    onstart: (request: SessionRequest) => void;
    focusChoices: FocusChoices;
    onfocuschange: (change: () => Promise<unknown>) => void;
    /** Called when the player goes back to the page with all Openings. */
    onall: () => void;
    onfail: (error: unknown) => void;
    onsound: (sound: Sound) => void;
  }

  let { opening, guide, suits, lineIndex = $bindable(), startStep, onstart, focusChoices, onfocuschange, onall, onfail, onsound }: Props = $props();

  // Starts at the Opening's typical position unless the player came from another one, also when the player comes back from a session.
  let step = $state(untrack(() => Math.min(startStep ?? opening.shows, opening.lines[lineIndex].path.length - 1)));
  /** The address that could not be opened. */
  let failedAddress = $state<string | null>(null);
  /** The least height of the window, in pixels, where the rows and the buttons both fit. */
  const ROOM_FOR_GAMES = 800;
  let games = $state.raw<FromGames | null>(null);
  let controls = $state<HTMLElement>();
  /** Where the player plays on from, in the place of the page. */
  let playingFrom = $state.raw<Start | null>(null);

  const isFetching = $derived(fetched.progress !== null);

  // A new guide comes when the progress may have changed, and regularly after that.
  $effect(() => {
    void guide;
    void isFetching;
    fromGames(opening.id).then(
      (current) => (games = current),
      // The page works without it.
      (error) => console.error(error),
    );
  });

  const assessment = $derived(opening.assessment);
  const line = $derived(opening.lines[lineIndex]);
  const progress = $derived(guide.lines.find(({ id }) => id === line.id));
  const node = $derived(line.path[step]);
  const position = $derived(opening.tree[node].position);
  const lastStep = $derived(line.path.length - 1);

  // Going through the moves sounds like playing them, however the player gets to a position. Not the one the page opens with.
  let heard: typeof position | undefined;
  $effect(() => {
    if (heard && heard !== position) onsound(stepSound(position, opening.side));
    heard = position;
  });

  function goToStep(target: number) {
    step = Math.min(Math.max(target, 0), lastStep);
  }

  const indexOf = (lineId: string) => opening.lines.findIndex(({ id }) => id === lineId);

  /** Shows a move from the tree, staying on the current Line if the move is in it. */
  function goToNode(target: number) {
    if (!line.path.includes(target)) {
      lineIndex = guide.lines.map(({ id }) => indexOf(id)).find((index) => opening.lines[index].path.includes(target))!;
    }
    step = opening.lines[lineIndex].path.indexOf(target);
  }

  async function show({ line: lineId, step: target }: LeftPosition) {
    lineIndex = indexOf(lineId);
    step = target;
    // The rows may have pushed the buttons below the window.
    await tick();
    controls?.scrollIntoView({ block: "nearest" });
  }

  /** The opponent's move that led to the position. */
  function moveBefore({ line: lineId, step: target }: LeftPosition) {
    return opening.tree[opening.lines[indexOf(lineId)].path[target]].position.lastMove?.san;
  }

  /** Moves to another Line in the order of the tree, at least as far as the first move that sets it apart. */
  function changeLine(change: number) {
    const current = guide.lines.findIndex(({ id }) => id === line.id);
    const nextIndex = indexOf(guide.lines[current + change]?.id);
    if (nextIndex === -1) return;
    const next = opening.lines[nextIndex];
    const split = next.path.findIndex((target, index) => target !== line.path[index]);
    step = Math.min(Math.max(step, split), next.path.length - 1);
    lineIndex = nextIndex;
  }

  async function open(address: string) {
    failedAddress = null;
    try {
      await openPage(opening.id, address);
    } catch (error) {
      // Training does not depend on the browser, so only say it here.
      console.error(error);
      failedAddress = address;
    }
  }

  function onkeydown(event: KeyboardEvent) {
    if (playingFrom) return;
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (event.key === "ArrowLeft") goToStep(step - 1);
    else if (event.key === "ArrowRight") goToStep(step + 1);
    else if (event.key === "ArrowUp") changeLine(-1);
    else if (event.key === "ArrowDown") changeLine(1);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

{#snippet link(label: string, address: string)}
  <button class="link" onclick={() => open(address)}>{label}</button>
{/snippet}

{#if playingFrom}
  <PlayFrom
    start={playingFrom}
    title={opening.name}
    backLabel={text.backToOpening}
    onback={() => (playingFrom = null)}
    {onfail}
    {onsound}
  />
{:else}
  <div><Board {position} side={opening.side} /></div>
  <section class="details browse scrolls">
    <button class="link" onclick={onall}><span aria-hidden="true">‹</span> {text.allOpenings}</button>
    <h1 tabindex="-1" {@attach takeLostFocus}>{opening.name} <span class="eco">{opening.eco}</span></h1>
    {#if suits}<p class="suits"><LevelName level={suits} /></p>{/if}
    <p class="description">{opening.description}</p>
    {#if games && games.positions.length > 0}
      <details class="games" open={window.innerHeight >= ROOM_FOR_GAMES}>
        <summary>
          {text.fromGames(games.positions.length)}
          {#if games.lookedUpDaysAgo !== null}<span>· {text.gamesChecked(games.lookedUpDaysAgo)}</span>{/if}
        </summary>
        <ul>
          {#each games.positions as left (left.position)}
            <li>
              <button aria-current={left.line === line.id && left.step === step} onclick={() => show(left)}>
                <strong>{text.atMove(left.moveNumber, moveBefore(left))}</strong>
                {text.playedInstead(left.played)} · {text.linePlays(left.lineMove)}
                {#if !left.learned}<span>· {text.notLearnedYet}</span>{/if}
              </button>
            </li>
          {/each}
        </ul>
        {#if games.positions.some(({ learned }) => learned)}
          <button class="practice" onclick={() => onstart({ kind: "snapshotsFromGames", openingId: opening.id })}>
            {text.practicePositions}
          </button>
        {/if}
      </details>
    {/if}
    <details class="about">
      <summary>{text.moreAbout}</summary>
      {#if assessment}
        <p>
          {text.learningCurve}: {text.learningCurves[assessment.learningCurve]}. {text.suitedFor(assessment.ratings)}.
          {@render link(text.assessedBy(assessment.author), assessment.page)}
        </p>
      {/if}
      {#if opening.recommendations.length > 0}
        <p class="sources">
          {text.recommendedBy(opening.recommendedAs)}
          {#each opening.recommendations as { source, page } (page)}{@render link(source, page)}{/each}
        </p>
      {/if}
      <p>{@render link(text.readMore, opening.article)}</p>
      {#if failedAddress}<p role="alert">{text.browserFailed(failedAddress)}</p>{/if}
    </details>
    <div class="explanation" aria-live="polite">
      <h2>{position.lastMove ? numbered(position.lastMove.san, step) : text.start}</h2>
      <p>{position.lastMove?.explanation ?? text.startHint}</p>
    </div>
    <div class="controls" bind:this={controls}>
      <button onclick={() => goToStep(step - 1)} disabled={step === 0}>{text.back}</button>
      <button onclick={() => goToStep(step + 1)} disabled={step === lastStep}>{text.forward}</button>
      {#if progress?.learned}
        <button
          class={{ primary: !progress.hasRest }}
          onclick={() => onstart({ kind: "practice", openingId: opening.id, lineId: line.id })}
        >
          {text.practice}
        </button>
        <button
          class={{ primary: progress.hasRest }}
          onclick={() => onstart({ kind: "learn", openingId: opening.id, lineId: line.id })}
        >
          {progress.hasRest ? text.learnRest : text.learnAgain}
        </button>
      {:else}
        <button class="primary" onclick={() => onstart({ kind: "learn", openingId: opening.id, lineId: line.id })}>
          {text.learn}
        </button>
      {/if}
      <button onclick={() => onstart({ kind: "practiceOpening", openingId: opening.id })}>
        {text.practiceOpening}
      </button>
      <button
        onclick={() => (playingFrom = fromOpening(line.path.slice(0, step + 1).map((at) => opening.tree[at].position), opening.side))}
      >
        {text.playOnFromHere}
      </button>
      {#if guide.lines.some(({ learned }) => learned)}
        <button onclick={() => onstart({ kind: "snapshots", openingId: opening.id })}>{text.snapshots}</button>
      {/if}
      <AddToFocus what={{ kind: "opening", id: opening.id, name: opening.name, side: opening.side }} choices={focusChoices} onchange={onfocuschange} />
    </div>
    <p class="muted keys">{text.lineCount(opening.lines.length, guide.suggestedLines)} {text.keysHint}</p>
    <div class="tree scrolls" role="group" aria-label={text.moves}>
      <MoveTree {opening} {guide} {line} current={node} onselect={goToNode} />
    </div>
  </section>
{/if}

<style>
  /* When the window is low, the whole pane scrolls instead of hiding the tree. */
  .browse > * {
    flex-shrink: 0;
  }

  .tree {
    flex: 1;
    min-height: 7em;
    margin-top: 12px;
  }

  .details .keys {
    margin-top: 20px;
  }

  .details .keys,
  .eco {
    font-size: 15px;
    font-weight: 400;
    color: var(--muted);
  }

  .suits,
  .description,
  details {
    margin-top: 4px;
    font-size: 14px;
  }

  .about {
    color: var(--muted);
  }

  .about p {
    margin-top: 4px;
    overflow-wrap: anywhere;
  }

  summary {
    cursor: pointer;
  }

  .sources .link {
    margin-right: 0.6em;
  }

  .games summary {
    font-weight: 600;
  }

  .games span {
    font-weight: 400;
    color: var(--muted);
  }

  .games ul {
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
  }

  .games li {
    margin-bottom: 4px;
  }

  .games li button {
    width: 100%;
    padding: 4px 8px;
    line-height: 1.35;
    text-align: left;
  }

  .games button[aria-current="true"] {
    box-shadow: inset 3px 0 var(--accent);
  }

  .games .practice {
    padding: 6px 12px;
  }

  .explanation {
    min-height: 8.5em;
    margin-top: 12px;
  }
</style>
