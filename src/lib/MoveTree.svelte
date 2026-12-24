<script lang="ts">
  import MoveTree from "./MoveTree.svelte";
  import { numbered } from "./notation";
  import { text } from "./text";
  import type { Guide, Line, Opening } from "./trainer";

  interface Props {
    opening: Opening;
    /** Decides the order of the opponent's replies and what is shown next to them. */
    guide: Guide;
    line: Line;
    current: number;
    onselect: (node: number) => void;
    /** The first move to show, and how many moves from the start it is. */
    firstNode?: number;
    step?: number;
  }

  let {
    opening,
    guide,
    line,
    current,
    onselect,
    firstNode = opening.tree[0].children[0],
    step = 1,
  }: Props = $props();

  /** The moves from `firstNode` until the tree splits or ends. */
  const run = $derived.by(() => {
    const nodes = [firstNode];
    let { children } = opening.tree[firstNode];
    while (children.length === 1) {
      nodes.push(children[0]);
      ({ children } = opening.tree[children[0]]);
    }
    return nodes;
  });
  const last = $derived(run[run.length - 1]);
  /** The tree only splits at the opponent's replies. */
  const replies = $derived(
    guide.replies.map(({ node }) => node).filter((node) => opening.tree[last].children.includes(node)),
  );
  /** The Line that ends here, if the tree does not split again. */
  const ending = $derived(opening.lines.find((l) => l.path[l.path.length - 1] === last));
  const progress = $derived(guide.lines.find(({ id }) => id === ending?.id));

  const san = (node: number) => opening.tree[node].position.lastMove!.san;

  /** Every White move is numbered, and so is a Black move that starts a run. */
  const label = (node: number, index: number) =>
    index === 0 || (step + index) % 2 === 1 ? numbered(san(node), step + index) : san(node);

  /** How common the opponent's reply is. Empty for the player's moves. */
  function frequency(node: number) {
    const reply = guide.replies.find((reply) => reply.node === node);
    if (reply?.mostCommon) return text.mostCommon;
    return reply && reply.percent !== null ? text.frequency(reply.percent) : "";
  }

  /** Scrolls only the tree. `scrollIntoView` would move the text above it out of sight. */
  function keepVisible(isCurrent: boolean) {
    return (button: HTMLElement) => {
      const tree = button.closest(".tree");
      if (!isCurrent || !tree) return;
      const { top, bottom } = button.getBoundingClientRect();
      const visible = tree.getBoundingClientRect();
      if (top < visible.top) tree.scrollTop -= visible.top - top;
      else if (bottom > visible.bottom) tree.scrollTop += bottom - visible.bottom;
    };
  }
</script>

{#if ending}
  <h3 class={{ active: ending.id === line.id }}>
    {ending.name}
    {#if progress?.learned}<span class="learned">✓ {text.learned}</span>{/if}
    {#if progress?.due}<span class="due">{text.due}</span>{/if}
  </h3>
{/if}
<div class="run">
  {#each run as node, index (node)}
    <button
      class={{ "in-line": line.path.includes(node), later: guide.laterMoves.includes(node) }}
      title={guide.laterMoves.includes(node) ? text.laterMove : undefined}
      aria-current={node === current ? "step" : undefined}
      onclick={() => onselect(node)}
      {@attach keepVisible(node === current)}
    >
      {label(node, index)}
      {#if frequency(node)}<span class="frequency">{frequency(node)}</span>{/if}
    </button>
  {/each}
</div>
{#if replies.length > 0}
  <ul>
    {#each replies as reply (reply)}
      <li>
        <MoveTree {opening} {guide} {line} {current} {onselect} firstNode={reply} step={step + run.length} />
      </li>
    {/each}
  </ul>
{/if}

<style>
  h3 {
    margin: 0 0 2px;
    padding: 0 6px;
    font-size: 14px;
    font-weight: 600;
    color: var(--muted);
  }

  h3.active {
    color: var(--accent);
  }

  .learned {
    margin-left: 6px;
    font-weight: 400;
    color: var(--success);
  }

  .due {
    margin-left: 6px;
    font-weight: 400;
    color: var(--accent);
  }

  .run {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
  }

  button {
    padding: 3px 6px;
    border-radius: 5px;
    background: none;
    color: var(--muted);
  }

  button.in-line {
    color: var(--text);
  }

  button.later,
  button.later .frequency {
    color: var(--faded);
  }

  button:hover {
    background: var(--surface);
  }

  button[aria-current="step"] {
    background: var(--accent);
    color: #23262b;
  }

  .frequency {
    font-size: 13px;
    color: var(--muted);
  }

  button[aria-current="step"] .frequency {
    color: inherit;
  }

  ul {
    margin: 8px 0 0 6px;
    padding: 0;
    list-style: none;
  }

  li {
    padding: 0 0 0 10px;
    border-left: 2px solid var(--surface);
  }

  li + li {
    padding-top: 12px;
  }
</style>
