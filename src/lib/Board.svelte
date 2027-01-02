<script lang="ts">
  import EndingBar, { type Ending } from "./EndingBar.svelte";
  import { arrowPath, matedKing, movedPieces } from "./geometry";
  import { BOARDS, look } from "./look.svelte";
  import { material } from "./material";
  import { text } from "./text";
  import type { OwnMove, Piece, Position, Promotion, Side, SquareMove } from "./trainer";

  interface Props {
    position: Position;
    side: Side;
    /** Whose pieces can be moved, where the player moves for both. Their own if it is left out. */
    turn?: Side;
    /** Moves to point out, and who is to play them. */
    arrows?: { move: SquareMove; by: "player" | "opponent" }[];
    /** The square of a piece to point out. */
    highlight?: string;
    /** Flashes the square the last move ended on, to show that it is a Wrong Move. */
    wrong?: boolean;
    legalMoves?: SquareMove[];
    /** Called when the player tries a move. Without it, the pieces cannot be moved. */
    onmove?: (move: OwnMove) => void;
    /** Told above the board. */
    ending?: Ending | null;
  }

  let { position, side, turn, arrows = [], highlight, wrong = false, legalMoves = [], onmove, ending }: Props = $props();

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
    if (!event.isPrimary || event.button !== 0 || !onmove) return;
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
    if (!drag || !event.isPrimary) return;
    const dx = event.clientX - drag.x;
    const dy = event.clientY - drag.y;
    drag = { ...drag, dx, dy, moved: drag.moved || Math.hypot(dx, dy) > DRAG_THRESHOLD };
  }

  function onpointerup(event: PointerEvent) {
    if (!drag || !event.isPrimary) return;
    const { moved } = drag;
    const square = squareAt(event);
    drag = null;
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
    }
    previous = position;
  });

  $effect(() => {
    if (!onmove) {
      selected = null;
      drag = null;
      promoting = null;
    }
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
  onpointercancel={() => (drag = null)}
>
  {#each squares as { name, rankLabel, fileLabel, dark, lastMove, piece } (name)}
    <div
      data-square={name}
      class={[
        "square",
        {
          dark,
          "last-move": lastMove,
          selected: name === selected,
          highlight: name === highlight,
          mated: name === mated,
          wrong: wrong && name === position.lastMove?.to,
          target: targets.has(name),
          capture: piece,
        },
      ]}
    >
      {#if rankLabel}<span class="rank" aria-hidden="true">{rankLabel}</span>{/if}
      {#if fileLabel}<span class="file" aria-hidden="true">{fileLabel}</span>{/if}
      {#if piece}
        <img
          src="/pieces/{look.pieces}/{piece}.svg"
          alt={text.piece(piece, name)}
          draggable="false"
          class={{ movable: isMovable(name), dragging: isDragged(name) }}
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

  img.dragging {
    z-index: 2;
    cursor: grabbing;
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

  path.opponent {
    fill: #3f7fbf;
  }
</style>
