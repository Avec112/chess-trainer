<script lang="ts">
  import { text } from "./text";

  type Page = "start" | "openings" | "exercises" | "settings" | "about";

  interface Props {
    /** How many Lines are Due today in all Openings. */
    totalDue: number;
    /** The part of the app that is shown. */
    selected: Page;
    /** The version with news the player has not read, if any. */
    unreadNews: string | null;
    onopen: (page: Page) => void;
  }

  let { totalDue, selected, unreadNews, onopen }: Props = $props();

  let rest: HTMLElement;

  function openNews() {
    // The button that had the focus is about to disappear.
    rest.querySelector<HTMLElement>("button:last-child")?.focus();
    onopen("about");
  }
</script>

{#snippet entry(page: Page, label: string)}
  <button aria-current={selected === page} onclick={() => onopen(page)}>
    {label}
    {#if page === "start" && totalDue > 0}<span class="due">{text.dueShort(totalDue)}</span>{/if}
  </button>
{/snippet}

<nav aria-label={text.menu}>
  {@render entry("start", text.startScreen)}
  {@render entry("openings", text.openings)}
  {@render entry("exercises", text.exercises)}
  <div class="rest" bind:this={rest}>
    {#if unreadNews}<button class="news" onclick={openNews}>{text.newIn(unreadNews)}</button>{/if}
    {@render entry("settings", text.settings)}
    {@render entry("about", text.about)}
  </div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
  }

  button {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 4px;
    padding: 10px 12px;
    font-weight: 600;
    text-align: left;
    background: none;
  }

  button:hover,
  button[aria-current="true"] {
    background: var(--surface);
  }

  button[aria-current="true"] {
    box-shadow: inset 3px 0 var(--accent);
  }

  .due {
    font-size: 13px;
    font-weight: 400;
    color: var(--accent);
  }

  /* Not training, so it looks different and stays at the bottom. */
  .rest {
    margin-top: auto;
  }

  .rest button {
    margin: 0;
    padding: 5px 12px;
    font-size: 14px;
    font-weight: 400;
    color: var(--muted);
    background: none;
    box-shadow: none;
  }

  .rest button:hover,
  .rest button[aria-current="true"] {
    color: var(--text);
  }

  .rest .news {
    color: var(--accent);
  }
</style>
