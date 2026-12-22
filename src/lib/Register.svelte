<script lang="ts">
  import { text } from "./text";
  import type { OpeningSummary, RegisterGroup } from "./trainer";

  interface Props {
    openings: OpeningSummary[];
    selected: string;
    onselect: (id: string) => void;
  }

  let { openings, selected, onselect }: Props = $props();

  const groups = Object.keys(text.groups) as RegisterGroup[];
  const inGroup = (group: RegisterGroup) => openings.filter((opening) => opening.group === group);
</script>

<nav aria-label={text.register}>
  {#each groups as group (group)}
    <h2>{text.groups[group]}</h2>
    {#each inGroup(group) as { id, name, eco, lines, learnedLines } (id)}
      <button aria-current={id === selected} onclick={() => onselect(id)}>
        <span class="name">{name}<span class="muted">{eco}</span></span>
        <span class="muted">{text.learnedCount(learnedLines, lines)}</span>
      </button>
    {:else}
      <p>{text.emptyGroup}</p>
    {/each}
  {/each}
</nav>

<style>
  h2 {
    margin: 0 0 8px;
    font-size: 14px;
    font-weight: 600;
    color: var(--muted);
  }

  button {
    display: block;
    width: 100%;
    margin-bottom: 4px;
    padding: 8px 12px;
    text-align: left;
    background: none;
  }

  button:hover {
    background: var(--surface);
  }

  button[aria-current="true"] {
    background: var(--surface);
    box-shadow: inset 3px 0 var(--accent);
  }

  .name {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
  }

  .muted {
    font-size: 13px;
    color: var(--muted);
  }

  p {
    margin: 0;
    padding: 0 12px;
    color: var(--muted);
  }

  h2:not(:first-child) {
    margin-top: 24px;
  }
</style>
