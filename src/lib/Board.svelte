<script lang="ts">
  import EndingBar, { type Ending } from "./EndingBar.svelte";
  import { arrowPath, matedKing, movedPieces } from "./geometry";
  import { BOARDS, look } from "./look.svelte";
  import { material, valueOf } from "./material";
  import RelationSign from "./RelationSign.svelte";
  import { text } from "./text";
  import type { OwnMove, Piece, Position, Promotion, Relation, Side, SquareMove } from "./trainer";

  interface Props {
    position: Position;
    side: Side;
    /** Whose pieces can be moved, where the player moves for both. Their own if it is left out. */
    turn?: Side;
    /** Moves to point out, and who is to play them. */
    arrows?: { move: SquareMove; by: "player" | "opponent" | "attacker" | "defender" }[];
    /** The square of a piece to point out. */
    highlight?: string;
    /** What the player does with the piece pointed out: red with a sword, or blue with a shield. */
    task?: "attack" | "defend";
    /** Flashes the square the last move ended on, to show that it is a Wrong Move. */
    wrong?: boolean;
    legalMoves?: SquareMove[];
    /** Called when the player tries a move. Without it, the pieces cannot be moved. */
    onmove?: (move: OwnMove) => void;
    /** Told above the board. */
    ending?: Ending | null;
    /** What attacks and defends each piece, to show on the board. Without it, nothing of it is shown. */
    relations?: Relation[];
    /** Which of the symbols for `relations` are shown. */
    showsSwords?: boolean;
    showsShields?: boolean;
    /** The one of `relations` the player points at. */
    pointed?: Relation | null;
    /** Whether the pieces show what they are worth. */
    showsValues?: boolean;
    /** Pieces the player has picked out, or should have, and when each of them takes. */
    marks?: { square: string; kind: "sword" | "shield"; missed: boolean; number: number }[];
    /** Called when the player clicks a piece. The pieces are then there to pick, not to move. */
    onpick?: (square: string) => void;
    /** Called with the move the player would make by letting go of the piece, and with `null` when there is none. */
    onpreview?: (move: SquareMove | null) => void;
  }

  let { position, side, turn, arrows = [], highlight, task, wrong = false, legalMoves = [], onmove, ending, relations, pointed = $bindable(null), showsValues = false, showsSwords = true, showsShields = true, marks = [], onpick, onpreview }: Props = $props();

  const FILES = [..."abcdefgh"];
  const RANKS = [..."87654321"];
  const DRAG_THRESHOLD = 4;
  /** The most used first, nearest the square. */
  const PROMOTIONS: Promotion[] = ["q", "n", "r", "b"];
  const SLIDE_MS = 180;

  let board: HTMLElement;
  let selected = $state<string | null>(null);
  let drag = $state<{ x: number; y: number; dx: number; dy: number; moved: boolean } | null>(null);
  /** Where the player dropped a piece, which is then already in place. */
  let dropped: string | null = null;
  let previous: Position | null = null;
  /** The move of a pawn that waits for the player to choose what it becomes. */
  let promoting = $state<SquareMove | null>(null);

  /** The square under the pointer. */
  let hovered = $state<string | null>(null);
  /** The piece the player clicked, or went to with the keyboard. */
  let kept = $state<string | null>(null);
  /** Where the dragged piece can be dropped now. */
  let previewed = $state<string | null>(null);

  const relationOn = (square: string | null) => relations?.find((it) => it.square === square);
  const shownRelation = $derived(relationOn(previewed ?? (drag?.moved ? selected : kept)) ?? relationOn(hovered) ?? null);

  const opponent = $derived<Side>(side === "white" ? "black" : "white");
  const files = $derived(side === "white" ? FILES : [...FILES].reverse());
  const ranks = $derived(side === "white" ? RANKS : [...RANKS].reverse());
  const pieces = $derived(new Map(position.pieces.map((p) => [p.square, p.piece])));
  const mated = $derived(matedKing(position));
  const targets = $derived(
    new Set(legalMoves.filter((move) => move.from === selected).map((move) => move.to)),
  );
  const squares = $derived(
    ranks.flatMap((rank, row) =>
      files.map((file, column) => ({
        name: file + rank,
        rankLabel: column === 0 ? rank : null,
        fileLabel: row === 7 ? file : null,
        dark: isDark(file, rank),
        lastMove: isLastMove(file + rank),
        piece: pieces.get(file + rank),
      })),
    ),
  );

  const isDark = (file: string, rank: string) => (FILES.indexOf(file) + Number(rank)) % 2 === 1;
  const isLastMove = (square: string) =>
    square === position.lastMove?.from || square === position.lastMove?.to;
  const isMovable = (square: string) =>
    onmove !== undefined && pieces.get(square)?.[0] === (turn ?? side)[0];

  const isDragged = (square: string) => drag?.moved === true && square === selected;
  const dragOffset = $derived(drag ? `translate(${drag.dx}px, ${drag.dy}px)` : undefined);

  /** The column and row of a square as shown, counted from the top left. */
  const place = (square: string) => ({
    x: files.indexOf(square[0]),
    y: ranks.indexOf(square[1]),
  });

  /** What the pawn can become, and where the choice is shown. */
  const choice = $derived(
    promoting && {
      ...place(promoting.to),
      pieces: PROMOTIONS.map((promotion) => ({
        promotion,
        piece: `${promoting!.to[1] === "8" ? "w" : "b"}${promotion.toUpperCase()}` as Piece,
      })),
    },
  );

  function squareAt(event: PointerEvent) {
    const { left, top, width } = board.getBoundingClientRect();
    const file = files[Math.floor(((event.clientX - left) / width) * 8)];
    const rank = ranks[Math.floor(((event.clientY - top) / width) * 8)];
    return file && rank ? file + rank : null;
  }

  function onpointerdown(event: PointerEvent) {
    // Ignore a second finger while the first one moves a piece.
    if (!event.isPrimary || event.button !== 0) return;
    if (onpick) {
      const square = squareAt(event);
      if (square && pieces.has(square)) onpick(square);
      return;
    }
    if (relations && !promoting) {
      const square = squareAt(event);
      kept = square === kept || !relationOn(square) ? null : square;
    }
    if (!onmove) return;
    // Beside the choice, which has the pieces.
    if (promoting) return keepPawn();
    const square = squareAt(event);
    if (!square) return;
    if (isMovable(square)) {
      selected = square;
      drag = { x: event.clientX, y: event.clientY, dx: 0, dy: 0, moved: false };
      board.setPointerCapture(event.pointerId);
    } else if (selected) {
      tryMove(selected, square);
    }
  }

  function onpointermove(event: PointerEvent) {
    if (relations && event.isPrimary) hovered = squareAt(event);
    if (!drag || !event.isPrimary) return;
    const dx = event.clientX - drag.x;
    const dy = event.clientY - drag.y;
    drag = { ...drag, dx, dy, moved: drag.moved || Math.hypot(dx, dy) > DRAG_THRESHOLD };
    const square = drag.moved ? squareAt(event) : null;
    preview(square && targets.has(square) ? square : null);
  }

  function preview(square: string | null) {
    if (square === previewed) return;
    previewed = square;
    onpreview?.(square && selected ? { from: selected, to: square } : null);
  }

  function endDrag() {
    drag = null;
    preview(null);
  }

  function onpointerup(event: PointerEvent) {
    if (!drag || !event.isPrimary) return;
    const { moved } = drag;
    const square = squareAt(event);
    endDrag();
    // Only a click keeps a piece.
    if (moved) kept = null;
    if (!moved || !selected) return;
    if (square && square !== selected) {
      dropped = square;
      tryMove(selected, square);
    } else {
      selected = null;
    }
  }

  function tryMove(from: string, to: string) {
    selected = null;
    const isPromotion =
      pieces.get(from)?.[1] === "P" && legalMoves.some((move) => move.from === from && move.to === to) && /[18]$/.test(to);
    if (isPromotion) promoting = { from, to };
    else onmove?.({ from, to });
  }

  function promote(promotion: Promotion) {
    if (!promoting) return;
    const move = { ...promoting, promotion };
    promoting = null;
    onmove?.(move);
  }

  /** The player does not make the move after all. */
  function keepPawn() {
    promoting = null;
    dropped = null;
  }

  function onpromotionkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    // The page would take it as going back.
    event.stopPropagation();
    event.preventDefault();
    keepPawn();
  }

  /** Slides pieces from where they stood in the position shown before. */
  function slide(from: Position, to: Position) {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    for (const move of movedPieces(from, to)) {
      if (move.to === dropped) continue;
      const image = board.querySelector(`[data-square="${move.to}"] img`);
      const start = place(move.from);
      const end = place(move.to);
      // An image fills 94% of its square, and translate counts in image sizes.
      const offset = (squares: number) => `${(squares * 100) / 0.94}%`;
      image?.animate(
        [
          { transform: `translate(${offset(start.x - end.x)}, ${offset(start.y - end.y)})`, zIndex: 2 },
          { transform: "none", zIndex: 2 },
        ],
        { duration: SLIDE_MS, easing: "ease-out" },
      );
    }
  }

  $effect(() => {
    if (previous && previous !== position) {
      slide(previous, position);
      dropped = null;
      promoting = null;
      kept = null;
    }
    previous = position;
  });

  $effect(() => {
    if (!onmove) {
      selected = null;
      endDrag();
      promoting = null;
    }
  });

  $effect(() => {
    pointed = shownRelation;
  });
</script>

{#snippet takenBy(taker: Side, { taken, lead }: ReturnType<typeof material>)}
  <div class="taken" role="group" aria-label={text.takenBy(taker)}>
    {#each taken as piece, index (index)}
      <img
        src="/pieces/{look.pieces}/{piece}.svg"
        alt={text.pieceKind(piece)}
        class={{ same: piece === taken[index - 1], black: piece[0] === "b" }}
      />
    {/each}
    {#if lead > 0}<span>+{lead}</span>{/if}
  </div>
{/snippet}

<div class="above">
  {@render takenBy(opponent, material(position, opponent))}
  {#if ending}<EndingBar {...ending} />{/if}
</div>
<div
  class="board"
  role="group"
  aria-label={text.board(side)}
  style:--light={BOARDS[look.board].light}
  style:--dark={BOARDS[look.board].dark}
  bind:this={board}
  {onpointerdown}
  {onpointermove}
  {onpointerup}
  onpointercancel={endDrag}
  onpointerleave={() => (hovered = null)}
>
  {#each squares as { name, rankLabel, fileLabel, dark, lastMove, piece } (name)}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex: it has a role whenever it can be focused -->
    <div
      data-square={name}
      class={[
        "square",
        {
          dark,
          "last-move": lastMove,
          selected: name === selected,
          highlight: name === highlight,
          attacked: task === "attack" && name === highlight,
          defended: task === "defend" && name === highlight,
          mated: name === mated,
          wrong: wrong && name === position.lastMove?.to,
          target: targets.has(name),
          capture: piece,
        },
      ]}
      role={(relations || onpick) && piece ? "button" : undefined}
      tabindex={(relations || onpick) && piece ? 0 : undefined}
      aria-label={(relations || onpick) && piece ? text.piece(piece, name) : undefined}
      aria-pressed={onpick && piece ? marks.some(({ square }) => square === name) : undefined}
      onkeydown={(event) => {
        if (!onpick || !piece || (event.key !== "Enter" && event.key !== " ")) return;
        event.preventDefault();
        onpick(name);
      }}
      onfocus={({ currentTarget }) => {
        // A click keeps the piece by itself.
        if (relations && currentTarget.matches(":focus-visible")) kept = name;
      }}
    >
      {#if rankLabel}<span class="rank" aria-hidden="true">{rankLabel}</span>{/if}
      {#if fileLabel}<span class="file" aria-hidden="true">{fileLabel}</span>{/if}
      {#if piece}
        <img
          src="/pieces/{look.pieces}/{piece}.svg"
          alt={text.piece(piece, name)}
          draggable="false"
          class={{ movable: isMovable(name), pickable: onpick, dragging: isDragged(name) }}
          style:transform={isDragged(name) ? dragOffset : undefined}
        />
      {/if}
    </div>
  {/each}
  {#if arrows.length > 0}
    <svg viewBox="0 0 8 8" aria-hidden="true">
      {#each arrows as { move, by } (move.from + move.to)}
        <path class={by} d={arrowPath(place(move.from), place(move.to))} />
      {/each}
    </svg>
  {/if}
  {#if relations || showsValues || marks.length > 0}
    <div class="relations" aria-hidden="true">
      <!-- The counts take its corner when they come. -->
      {#if highlight && task && !relations}
        <div style:left="{place(highlight).x * 12.5}%" style:top="{place(highlight).y * 12.5}%">
          <span class="task"><RelationSign kind={task === "attack" ? "sword" : "shield"} /></span>
        </div>
      {/if}
      {#if showsValues}
        <!-- With a move that is tried, the pieces as they would be. -->
        {#each relations ?? position.pieces as { square, piece } (square)}
          {#if valueOf(piece)}
            <div style:left="{place(square).x * 12.5}%" style:top="{place(square).y * 12.5}%">
              <span class="value">{valueOf(piece)}</span>
            </div>
          {/if}
        {/each}
      {/if}
      {#each marks as { square, kind, missed, number } (square)}
        <div style:left="{place(square).x * 12.5}%" style:top="{place(square).y * 12.5}%">
          <span class={["large", "mark", { missed }]}><RelationSign {kind} /></span>
          <span class="number">{number}</span>
        </div>
      {/each}
      {#each relations ?? [] as { square, piece, attackedBy, defendedBy } (square)}
        <div style:left="{place(square).x * 12.5}%" style:top="{place(square).y * 12.5}%">
          {#if showsSwords && shownRelation?.attacks.includes(square)}
            <span class="large"><RelationSign kind="sword" /></span>
          {:else if showsShields && shownRelation?.defends.includes(square)}
            <span class="large"><RelationSign kind="shield" /></span>
          {/if}
          {#if showsSwords && attackedBy > 0}<span class="count attackers"><RelationSign kind="sword" />{attackedBy}</span>{/if}
          {#if showsShields && defendedBy > 0}
            <span class="count defenders"><RelationSign kind="shield" />{defendedBy}</span>
          {:else if showsShields && attackedBy > 0 && piece[1] !== "K"}
            <span class="count defenders none"><RelationSign kind="broken" /></span>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
  {#if choice}
    <!-- From the square and towards the middle of the board. -->
    <div
      class={["promotions", { up: choice.y > 3 }]}
      role="group"
      aria-label={text.promotion}
      style:left="{choice.x * 12.5}%"
      onpointerdown={(event) => event.stopPropagation()}
    >
      {#each choice.pieces as { promotion, piece }, index (promotion)}
        <button
          aria-label={text.pieceKind(piece)}
          title={text.pieceKind(piece)}
          onclick={() => promote(promotion)}
          onkeydown={onpromotionkeydown}
          {@attach (button) => {
            // Not at once: the press that opened the choice takes the focus away after this.
            if (index === 0) setTimeout(() => button.focus({ preventScroll: true }));
          }}
        >
          <img src="/pieces/{look.pieces}/{piece}.svg" alt="" draggable="false" />
        </button>
      {/each}
    </div>
  {/if}
</div>
{@render takenBy(side, material(position, side))}

<style>
  /* As high when it is empty, so the board stays in place. App.svelte leaves room for two. */
  .taken {
    /* Above the shadow of the board. */
    position: relative;
    display: flex;
    align-items: center;
    height: 28px;
    font-size: 14px;
    color: var(--muted);
  }

  .above {
    display: flex;
    gap: 10px;
    height: 28px;
    container: taken / inline-size;
  }

  /* Gives way to what is told beside it. */
  .above .taken {
    min-width: 0;
    overflow: clip;
  }

  .taken img {
    flex-shrink: 0;
    width: 20px;
    height: 20px;
  }

  /* A thin edge, since the black pieces are nearly as dark as the page. WebKitGTK
     draws none if it is thinner than a whole pixel. */
  .taken .black {
    --edge: 0 var(--faded);
    filter: drop-shadow(1px 0 var(--edge)) drop-shadow(-1px 0 var(--edge)) drop-shadow(0 1px var(--edge))
      drop-shadow(0 -1px var(--edge));
  }

  .taken .same {
    margin-left: -10px;
  }

  .taken span {
    margin-left: 6px;
  }

  .board {
    --light-last-move: color-mix(in srgb, var(--light), #fff824);
    --dark-last-move: color-mix(in srgb, var(--dark), #fff824);
    --hint: #e8912d;
    position: relative;
    container-type: inline-size;
    touch-action: none;
    display: grid;
    grid-template: repeat(8, 1fr) / repeat(8, 1fr);
    aspect-ratio: 1;
    /* A layer of its own. WebKitGTK places the squares up to two pixels wrong when they are drawn far to the right in a wide window. */
    will-change: transform;
    border-radius: 6px;
    overflow: hidden;
    box-shadow: 0 10px 30px #0007;
    user-select: none;
  }

  .square {
    position: relative;
    min-width: 0;
    min-height: 0;
    background: var(--light);
    color: var(--dark);
  }

  .square.last-move {
    background: var(--light-last-move);
  }

  .square.dark {
    background: var(--dark);
    color: var(--light);
  }

  .square.dark.last-move {
    background: var(--dark-last-move);
  }

  .square.highlight {
    box-shadow: inset 0 0 0 5px var(--hint);
  }

  .square.attacked {
    box-shadow: inset 0 0 0 5px #c22f22;
  }

  .square.defended {
    box-shadow: inset 0 0 0 5px #2265b5;
  }

  .square.mated {
    background: #d9483b;
  }

  /* After the highlight, so a highlighted piece still shows that it is selected. */
  .square.selected {
    box-shadow: inset 0 0 0 4px var(--accent);
  }

  .square.wrong {
    animation: wrong 600ms ease-out both;
  }

  @keyframes wrong {
    15%,
    60% {
      background: #d9483b;
    }
  }

  .square.target::after {
    content: "";
    position: absolute;
    inset: 36%;
    border-radius: 50%;
    background: #0004;
  }

  .square.target.capture::after {
    inset: 5%;
    background: none;
    border: 5px solid #0004;
  }

  .rank,
  .file {
    position: absolute;
    font-size: clamp(8px, 2cqi, 13px);
    font-weight: 600;
    line-height: 1;
  }

  .rank {
    top: 5px;
    left: 4px;
  }

  .file {
    right: 5px;
    bottom: 4px;
  }

  .square img {
    position: absolute;
    inset: 3%;
    width: 94%;
    height: 94%;
  }

  img.movable {
    cursor: grab;
  }

  img.pickable {
    cursor: pointer;
  }

  img.dragging {
    z-index: 2;
    cursor: grabbing;
  }

  .square:focus-visible {
    z-index: 1;
    outline-offset: -3px;
  }

  /* Above a piece that is dragged. */
  .relations {
    position: absolute;
    inset: 0;
    z-index: 3;
    pointer-events: none;
  }

  .relations > div {
    position: absolute;
    width: 12.5%;
    height: 12.5%;
  }

  .large {
    position: absolute;
    inset: 14%;
    opacity: 0.6;
  }

  /* In the corner that is free before the player answers. */
  .task {
    position: absolute;
    top: 8%;
    right: 8%;
    width: 34%;
    height: 34%;
  }

  .large.mark {
    opacity: 0.75;
  }

  .mark.missed {
    inset: 4%;
    padding: 8%;
    border: 3px dashed #c22f22;
    border-radius: 8px;
  }

  .number {
    position: absolute;
    right: 2%;
    bottom: 2%;
    min-width: 1.35em;
    border-radius: 4px;
    font-size: clamp(11px, 2.6cqi, 17px);
    font-weight: 700;
    line-height: 1.35;
    text-align: center;
    color: #1b1b1b;
    background: #ffd84d;
  }

  /* Over the name of the rank, which a piece there does without. */
  .value {
    position: absolute;
    top: 2%;
    left: 2%;
    min-width: 1.35em;
    border-radius: 50%;
    font-size: clamp(10px, 2.3cqi, 15px);
    font-weight: 700;
    line-height: 1.35;
    text-align: center;
    color: #fff;
    background: #3b3b3bdd;
  }

  /* In the corners that have no name of a rank or a file. */
  .count {
    position: absolute;
    display: grid;
    grid-template-columns: 1.1em auto;
    align-items: center;
    gap: 1px;
    padding: 0 3px 0 2px;
    border-radius: 4px;
    font-size: clamp(10px, 2.3cqi, 15px);
    font-weight: 700;
    line-height: 1.25;
    color: #1b1b1b;
    background: #fffffff0;
  }

  .attackers {
    top: 2%;
    right: 2%;
  }

  .defenders {
    bottom: 2%;
    left: 2%;
  }

  .count.none {
    grid-template-columns: 1.5em;
    padding: 1px 2px;
    background: #ffd84d;
  }

  svg {
    position: absolute;
    inset: 0;
    z-index: 1;
    pointer-events: none;
  }

  .promotions {
    position: absolute;
    top: 0;
    z-index: 3;
    display: flex;
    flex-direction: column;
    width: 12.5%;
    border-radius: 6px;
    background: #f4f4f2;
    box-shadow:
      0 0 0 100cqi #0006,
      0 4px 16px #000a;
  }

  .promotions.up {
    top: auto;
    bottom: 0;
    flex-direction: column-reverse;
  }

  .promotions button {
    aspect-ratio: 1;
    padding: 3%;
    border: none;
    border-radius: 6px;
    background: none;
  }

  .promotions button:hover {
    background: #e2b340;
  }

  .promotions button:focus-visible {
    outline: 3px solid #b07a00;
    outline-offset: -3px;
  }

  .promotions img {
    display: block;
    width: 100%;
    height: 100%;
  }

  path {
    fill: var(--hint);
    fill-opacity: 0.85;
  }

  path.attacker {
    fill: #c22f22;
  }

  path.defender {
    fill: #2265b5;
  }

  path.opponent {
    fill: #3f7fbf;
  }
</style>
