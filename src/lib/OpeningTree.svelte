<script lang="ts" module>
  import type { Side } from "./trainer";

  // Kept when the player leaves the page, so they come back to the same place.
  let side = $state<Side>("white");
  /** The moves to the current one, for each Side. At first where the player has something to choose. */
  const places: Record<Side, string[]> = { white: ["e4", "e5", "Nf3", "Nc6"], black: ["e4"] };
</script>

<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { fly } from "svelte/transition";
  import Board from "./Board.svelte";
  import { fromOpening, type Start } from "./exploring.svelte";
  import { takeLostFocus } from "./focus";
  import LevelPicker from "./LevelPicker.svelte";
  import { numbered } from "./notation";
  import PlayFrom from "./PlayFrom.svelte";
  import { stepSound, type Sound } from "./sound";
  import { text } from "./text";
  import { openingTree, type Level, type MoveNode, type OpeningSummary, type OwnMove } from "./trainer";
  import { besideEachOther, layOut, NODE_HEIGHT, NODE_WIDTH, pathTo, ranked, ROW } from "./treeLayout";

  interface Props {
    openings: OpeningSummary[];
    level: Level;
    onlevelchange: (level: Level) => void;
    /** Opens an Opening at the position these moves lead to. */
    onopen: (id: string, moves: string[]) => void;
    /** Called when the player goes back to the page with all Openings. */
    onall: () => void;
    onfail: (error: unknown) => void;
    onsound: (sound: Sound) => void;
  }

  let { openings, level, onlevelchange, onopen, onall, onfail, onsound }: Props = $props();

  /** To the left of the moves, for the number and whose turn it is. */
  const GUTTER = 62;
  /** Above the first row and below the last. */
  const EDGE = 8;
  /** So that the board does not change back between two moves. */
  const LEAVE_AFTER_MS = 120;
  const SLIDE_MS = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 250;
  const LEVELS = Object.keys(text.levelNames) as Level[];
  const MOST_NAMES = 4;

  let tree = $state.raw<MoveNode[] | null>(null);
  let current = $state(0);
  /** The move the player points at, or has reached with the Tab key. */
  let pointed = $state<number | null>(null);
  /** The nodes where all moves are shown. */
  let unfolded = $state.raw<ReadonlySet<number>>(new Set());
  let area = $state<HTMLElement>();
  /** Where the player plays on from, in the place of the page. */
  let playingFrom = $state.raw<Start | null>(null);
  let areaWidth = $state(0);
  let leaving: ReturnType<typeof setTimeout> | undefined;
  /** Where the pointer was last. */
  let pointer = "";

  const layout = $derived(tree && areaWidth > 0 ? layOut(tree, current, level, unfolded, areaWidth - GUTTER) : null);
  const path = $derived(tree ? pathTo(tree, current) : []);
  /** What the board and the text are about. */
  const shown = $derived(pointed ?? current);
  const shownPath = $derived(tree ? pathTo(tree, shown) : []);

  /** The only Opening left. A few Lines are in two Openings, and then both when the Line ends. */
  const openingsToOpen = $derived.by(() => {
    if (!tree || current === 0) return [];
    const { openings: ids, children } = tree[current];
    return ids.length === 1 || children.length === 0 ? ids : [];
  });

  const rowTop = (step: number) => EDGE + step * ROW;
  const isOwn = (step: number) => (step % 2 === 1) === (side === "white");
  const nameOf = (id: string) => openings.find((opening) => opening.id === id)?.name ?? id;
  const sansOf = (tree: MoveNode[], nodes: number[]) => nodes.slice(1).map((node) => tree[node].position.lastMove!.san);
  const percent = (share: number) => text.frequency(Math.round(100 * share));

  /** The Side asked for last, so a slow reply cannot replace a newer choice. */
  let requested: Side;

  async function show(chosen: Side) {
    requested = chosen;
    try {
      const answer = await openingTree(chosen);
      if (requested !== chosen) return;
      let place = 0;
      for (const san of places[chosen]) {
        const next = answer[place].children.find((child) => answer[child].position.lastMove?.san === san);
        if (next === undefined) break;
        place = next;
      }
      unfolded = new Set();
      pointed = null;
      side = chosen;
      current = place;
      tree = answer;
    } catch (error) {
      onfail(error);
    }
  }

  show(side);

  // The current move and the next two stay in view.
  $effect(() => {
    if (!layout || !area) return;
    const bottom = rowTop(path.length + 1) + NODE_HEIGHT + EDGE;
    area.scrollTo({ left: GUTTER + layout.x - area.clientWidth / 2, top: bottom - area.clientHeight });
  });

  onDestroy(() => clearTimeout(leaving));

  /** What stands under a move where the player chooses between Openings. */
  function leadsTo({ openings: ids }: MoveNode) {
    return ids.length === 1 ? text.shortOpeningName(nameOf(ids[0])) : text.openingCount(ids.length);
  }

  /** Whether too few games are counted to tell how often a move is played. The player's only move is not counted at all. */
  function isUnsure(tree: MoveNode[], node: number, step: number) {
    const { shares, parent } = tree[node];
    return shares[level] === undefined && (!isOwn(step) || tree[parent!].children.length > 1);
  }

  /** How big a part of the games gets to the end of a path, if the player plays these moves. `null` if it is not known. */
  function chance(tree: MoveNode[], nodes: number[]) {
    const shares = nodes.flatMap((node, step) => (step > 0 && !isOwn(step) ? [tree[node].shares[level]] : []));
    return shares.reduce<number | null>(
      (product, share) => (product === null || share === undefined ? null : product * share),
      1,
    );
  }

  function go(target: number | undefined | null) {
    if (!tree || target === undefined || target === null) return;
    point(null);
    if (target === current) return;
    current = target;
    places[side] = sansOf(tree, pathTo(tree, target));
    onsound(stepSound(tree[target].position, side));
  }

  function play({ from, to, promotion }: OwnMove) {
    go(tree?.[current].children.find((child) => {
      const move = tree![child].position.lastMove;
      return move?.from === from && move.to === to && (!promotion || move.san.includes(`=${promotion.toUpperCase()}`));
    }));
  }

  /** Goes to the move beside the last one that had others beside it. */
  function goBeside(change: number) {
    if (!tree) return;
    const index = path.findLastIndex((_, index) => index > 0 && tree![path[index - 1]].children.length > 1);
    if (index === -1) return;
    const row = besideEachOther(tree, path[index - 1], level);
    go(row[row.indexOf(path[index]) + change]);
  }

  async function unfold(parent: number, event: MouseEvent) {
    const hidden = layout!.placed.filter((move) => move.parent === parent).map(({ node }) => node);
    const button = event.currentTarget as HTMLElement;
    const canvas = button.parentElement!;
    unfolded = new Set([...unfolded, parent]);
    await tick();
    // The button is gone, so the keyboard goes on from the first move that was folded.
    const first = ranked(tree!, parent, level).find((move) => !hidden.includes(move));
    canvas.querySelector<HTMLElement>(`[data-node="${first}"]`)?.focus({ preventScroll: true });
  }

  function point(node: number | null) {
    clearTimeout(leaving);
    pointed = node === current || node === 0 ? null : node;
  }

  function leave() {
    clearTimeout(leaving);
    leaving = setTimeout(() => point(null), LEAVE_AFTER_MS);
  }

  function nodeAt(target: EventTarget | null) {
    const node = (target as Element).closest<HTMLElement>("[data-node]")?.dataset.node;
    return node === undefined ? null : Number(node);
  }

  function onpointermove({ clientX, clientY, pointerType, target }: PointerEvent) {
    // The moves slide when the tree changes. Only a pointer that really moves points at them.
    const place = `${clientX} ${clientY}`;
    if (pointerType === "touch" || place === pointer) return;
    pointer = place;
    const node = nodeAt(target);
    if (node === null) leave();
    else point(node);
  }

  /** Turns the wheel sideways when there is nothing to scroll up or down. */
  function onwheel(event: WheelEvent) {
    if (!area || event.deltaX !== 0 || event.ctrlKey || event.shiftKey) return;
    if (area.scrollHeight > area.clientHeight || area.scrollWidth <= area.clientWidth) return;
    event.preventDefault();
    const pixels = event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? 1 : 40;
    // At once: a smooth one would lose the turns of the wheel that come before it is done.
    area.scrollBy({ left: event.deltaY * pixels, behavior: "instant" });
  }

  function onkeydown(event: KeyboardEvent) {
    if (playingFrom) return;
    if (!tree || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (event.key === "ArrowUp") go(tree[current].parent);
    else if (event.key === "ArrowDown") go(ranked(tree, current, level)[0]);
    else if (event.key === "ArrowLeft") goBeside(-1);
    else if (event.key === "ArrowRight") goBeside(1);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

{#if playingFrom}
  <PlayFrom
    start={playingFrom}
    title={text.playOnFromHere}
    backLabel={text.backToTree}
    onback={() => (playingFrom = null)}
    {onfail}
    {onsound}
  />
{:else}
  <section>
    <h1 class="visually-hidden" tabindex="-1" {@attach takeLostFocus}>{text.openingTree}</h1>
    <header>
      <button class="link" onclick={onall}><span aria-hidden="true">‹</span> {text.allOpenings}</button>
      <div role="group" aria-label={text.side}>
        {#each ["white", "black"] as const as name (name)}
          <button aria-pressed={side === name} onclick={() => show(name)}>{text.sides[name]}</button>
        {/each}
      </div>
      <LevelPicker {level} {onlevelchange} />
    </header>
    <div
      class="tree"
      role="group"
      aria-label={text.moves}
      bind:this={area}
      bind:clientWidth={areaWidth}
      {onpointermove}
      onpointerleave={() => point(null)}
      {onwheel}
      onfocusin={({ target }) => (target as Element).matches(":focus-visible") && point(nodeAt(target))}
      onfocusout={() => point(null)}
    >
      {#if tree && layout}
        <!-- Moves do not slide from one Side to the other. -->
        {#key tree}
          <div class="canvas" style="width: {GUTTER + layout.width}px; height: {rowTop(layout.rows) - ROW + NODE_HEIGHT + EDGE}px">
            <svg aria-hidden="true">
              {#each layout.placed as { key, node, parent, x, parentX, step } (key)}
                {#if parent !== null}
                  {const share = $derived(node === null ? 0 : (tree[node].shares[level] ?? 0))}
                  {const top = $derived(rowTop(step - 1) + NODE_HEIGHT)}
                  {const middle = $derived((top + rowTop(step)) / 2)}
                  <path
                    class={{ chosen: node !== null && path.includes(node), unsure: node !== null && isUnsure(tree, node, step) }}
                    stroke-width={2 + 7 * share}
                    d="M{GUTTER + parentX} {top}C{GUTTER + parentX} {middle} {GUTTER + x} {middle} {GUTTER + x} {rowTop(step)}"
                  />
                {/if}
              {/each}
            </svg>
            {#each { length: layout.rows - 1 }, index}
              <span class="turn" aria-hidden="true" style:top="{rowTop(index + 1)}px">
                {index % 2 === 0 ? `${index / 2 + 1}.` : ""}
                <span>{isOwn(index + 1) ? text.you : text.sides[side === "white" ? "black" : "white"]}</span>
              </span>
            {/each}
            {#each layout.placed as { key, node, more, parent, x, parentX, step } (key)}
              {const style = $derived(`left: ${GUTTER + x - NODE_WIDTH / 2}px; top: ${rowTop(step)}px; width: ${NODE_WIDTH}px; height: ${NODE_HEIGHT}px`)}
              {#if node === null}
                <button class="node more" {style} in:fly={{ x: parentX - x, y: -ROW, duration: SLIDE_MS }} onclick={(event) => unfold(parent!, event)}>
                  {text.moreMoves(more)}
                </button>
              {:else}
                {const { position, shares } = $derived(tree[node])}
                {const share = $derived(shares[level])}
                {const isChoice = $derived(parent !== null && isOwn(step) && tree[parent].children.length > 1)}
                <button
                  class={[
                    "node",
                    step === 0 ? "start" : step % 2 === 1 ? "white" : "black",
                    { chosen: path.includes(node), current: node === current },
                  ]}
                  data-node={node}
                  aria-current={node === current ? "step" : undefined}
                  {style}
                  in:fly={{ x: parentX - x, y: parent === null ? 0 : -ROW, duration: SLIDE_MS }}
                  onclick={() => go(node)}
                >
                  <span class="move">
                    {position.lastMove?.san ?? text.treeStart}
                    {#if isChoice && share !== undefined}<span class="share">{percent(share)}</span>{/if}
                  </span>
                  {#if isChoice}
                    <span class="under" title={leadsTo(tree[node])}>{leadsTo(tree[node])}</span>
                  {:else if share !== undefined}
                    <span class="under">{percent(share)}</span>
                  {/if}
                </button>
              {/if}
            {/each}
          </div>
        {/key}
      {/if}
    </div>
    {#if tree}
      {const node = $derived(tree[shown])}
      {const step = $derived(shownPath.length - 1)}
      {const move = $derived(node.position.lastMove)}
      {const reached = $derived(chance(tree, shownPath))}
      <div class="beside">
        <!-- The position before the move that is pointed at, with the move as an arrow. -->
        <Board
          position={pointed === null ? node.position : tree[node.parent!].position}
          {side}
          turn={path.length % 2 === 1 ? "white" : "black"}
          arrows={pointed !== null && move ? [{ move, by: isOwn(step) ? "player" : "opponent" }] : []}
          legalMoves={pointed === null ? node.children.map((child) => tree![child].position.lastMove!) : []}
          onmove={pointed === null && node.children.length > 0 ? play : undefined}
        />
        <div class="details scrolls">
          <!-- Not read out for each move that is pointed at. -->
          <div aria-live={pointed === null ? "polite" : "off"}>
            <h2>{move ? numbered(move.san, step) : text.start}</h2>
            <p>{move?.explanation ?? text.treeStartHint}</p>
            {#if Object.keys(node.shares).length > 0}
              <table>
                <caption>{text.howOften(step % 2 === 1 ? "white" : "black")}</caption>
                <tbody>
                  {#each LEVELS as name (name)}
                    {const share = $derived(node.shares[name])}
                    <tr class={{ now: name === level }}>
                      <th scope="row">{text.countedRatings[name]}</th>
                      <td class="part"><span style:width="{100 * (share ?? 0)}%"></span></td>
                      <td>{share === undefined ? "–" : percent(share)}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            {/if}
            {#if step > (side === "white" ? 1 : 0)}
              <p class="muted">{reached === null ? text.chanceUnknown : text.chance(reached)}</p>
            {/if}
            {#if step > 0}
              <p class="muted">{text.leadsTo(node.openings.length > MOST_NAMES ? [text.openingCount(node.openings.length)] : node.openings.map(nameOf))}</p>
            {/if}
          </div>
          {#each openingsToOpen as id (id)}
            <button class="primary" onclick={() => onopen(id, sansOf(tree!, path))}>{text.goToOpening(nameOf(id))}</button>
          {/each}
          <button onclick={() => (playingFrom = fromOpening(path.map((at) => tree![at].position), side))}>
            {text.playOnFromHere}
          </button>
          <p class="muted keys">{text.treeKeysHint}</p>
        </div>
      </div>
    {/if}
  </section>
{/if}

<style>
  section {
    /* Keeps the hidden heading inside. */
    position: relative;
    grid-column: 2 / -1;
    display: grid;
    grid-template: auto minmax(0, 1fr) / minmax(0, 1fr) clamp(240px, 34%, 330px);
    gap: 14px 24px;
    min-height: 0;
  }

  header {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 24px;
  }

  header > div {
    display: flex;
    gap: 4px;
  }

  header > div button {
    padding: 8px 12px;
    font-size: 14px;
  }

  header [aria-pressed="true"] {
    box-shadow: inset 0 -3px var(--accent);
  }

  .tree {
    overflow: auto;
    /* As for .scrolls in app.css. */
    background: var(--background) local;
    /* A scrollbar that comes does not make the moves too wide for the room. */
    scrollbar-gutter: stable;
    scroll-behavior: smooth;
  }

  @media (prefers-reduced-motion: reduce) {
    .tree {
      scroll-behavior: auto;
    }
  }

  .canvas {
    position: relative;
  }

  svg {
    position: absolute;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }

  path {
    fill: none;
    stroke: color-mix(in srgb, var(--background), var(--text) 28%);
    stroke-linecap: round;
  }

  path.chosen {
    stroke: var(--accent);
  }

  path.unsure {
    stroke-dasharray: 1 6;
  }

  .turn {
    position: absolute;
    left: 0;
    display: grid;
    grid-template-columns: 17px auto;
    font-size: 13px;
    line-height: 44px;
    color: var(--faded);
  }

  .turn span {
    grid-column: 2;
  }

  .node {
    position: absolute;
    padding: 2px 3px;
    font-size: 13px;
    line-height: 1.15;
    transition:
      left 250ms,
      top 250ms;
  }

  @media (prefers-reduced-motion: reduce) {
    .node {
      transition: none;
    }
  }

  .node.white {
    color: #23262b;
    background: #f6f3ea;
    border: 1px solid #0003;
  }

  .node.black {
    color: #f1efe9;
    background: #111316;
    border: 1px solid #fff3;
  }

  .node.more {
    color: var(--muted);
    background: var(--background);
    text-decoration: underline;
  }

  .node.chosen {
    box-shadow: 0 0 0 2px var(--accent);
  }

  .node.current {
    box-shadow: 0 0 0 4px var(--accent);
  }

  .node:hover:not(.chosen) {
    box-shadow: 0 0 0 2px var(--faded);
  }

  .node:focus-visible {
    outline-offset: 5px;
  }

  .move {
    display: block;
    font-size: 16px;
    font-weight: 600;
  }

  .share {
    font-size: 13px;
    font-weight: 400;
  }

  .under {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .beside {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
  }

  .beside > :global(.board) {
    flex-shrink: 0;
  }

  /* The smallest window has no room for the taken pieces, and hardly any are taken yet. */
  .beside > :global(.taken) {
    display: none;
  }

  .details {
    flex: 1;
    font-size: 15px;
  }

  .details > * {
    flex-shrink: 0;
  }

  .muted {
    margin-top: 6px;
    font-size: 14px;
  }

  .keys {
    font-size: 13px;
  }

  .primary {
    align-self: flex-start;
    margin-top: 10px;
    padding: 8px 14px;
  }

  table {
    width: 100%;
    margin-top: 8px;
    border-spacing: 0;
    font-size: 13px;
    line-height: 1.5;
    color: var(--muted);
  }

  caption,
  th {
    font-weight: 400;
    text-align: left;
    white-space: nowrap;
  }

  td:last-child {
    width: 3em;
    text-align: right;
  }

  .part {
    width: 100%;
    padding-left: 10px;
  }

  .part span {
    display: block;
    height: 8px;
    border-radius: 4px;
    background: var(--faded);
  }

  .now {
    color: var(--text);
  }

  .now > * {
    font-weight: 600;
  }

  .now .part span {
    background: var(--accent);
  }
</style>
