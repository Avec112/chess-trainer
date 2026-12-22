<script lang="ts">
  import { text } from "./text";
  import type { OpeningSummary, RegisterGroup } from "./trainer";

  interface Props {
    openings: OpeningSummary[];
    /** How many Lines are Due today in all Openings. */
    totalDue: number;
    /** The id of an Opening, or the other screen that is shown. */
    selected: { opening: string } | "start" | "settings";
    onselect: (id: string) => void;
    onstartscreen: () => void;
    onsettings: () => void;
  }

  let { openings, totalDue, selected, onselect, onstartscreen, onsettings }: Props = $props();

  const groups = Object.keys(text.groups) as RegisterGroup[];
  const selectedOpening = $derived(typeof selected === "object" ? selected.opening : null);
  const inGroup = (group: RegisterGroup) => openings.filter((opening) => opening.group === group);
</script>

<nav aria-label={text.register}>
  <button aria-current={selected === "start"} onclick={onstartscreen}>
    <span class="row">
      {text.startScreen}
      {#if totalDue > 0}<span class="due">{text.dueShort(totalDue)}</span>{/if}
    </span>
  </button>
  <button aria-current={selected === "settings"} onclick={onsettings}>{text.settings}</button>
  {#each groups as group (group)}
    <h2>{text.groups[group]}</h2>
    {#each inGroup(group) as { id, name, eco, lines, learnedLines, dueLines } (id)}
      <button aria-current={id === selectedOpening} onclick={() => onselect(id)}>
        <span class="row">{name}<span class="muted">{eco}</span></span>
        <span class="row">
          <span class="muted">{text.learnedCount(learnedLines, lines)}</span>
          {#if dueLines > 0}<span class="due">{text.dueShort(dueLines)}</span>{/if}
        </span>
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

  .row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
  }

  .muted {
    font-size: 13px;
    color: var(--muted);
  }

  .due {
    font-size: 13px;
    color: var(--accent);
  }

  p {
    margin: 0;
    padding: 0 12px;
    color: var(--muted);
  }

  h2 {
    margin-top: 24px;
  }
</style>
