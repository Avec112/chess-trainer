<script lang="ts">
  import { run } from "./engine.svelte";
  import { text } from "./text";

  type Page = "start" | "openings" | "exercises" | "settings" | "about";

  interface Props {
    /** How many Lines and Exercises are Due today. */
    totalDue: number;
    /** The part of the app that is shown. */
    selected: Page;
    /** The version with news the player has not read, if any. */
    unreadNews: string | null;
    onopen: (page: Page) => void;
  }

  let { totalDue, selected, unreadNews, onopen }: Props = $props();

  let rest: HTMLElement;

  /** How far a run through the player's games has come. */
  const going = $derived.by(() => {
    if (!run.progress) return "";
    const { game, games } = run.progress === "starting" ? { game: 0, games: 0 } : run.progress;
    return text.menuGoingThrough(game, games);
  });
  /** How the last run went, until the player has seen it on the page with Turning Points. Nothing after their own cancel. */
  const news = $derived.by(() => {
    const { result } = run;
    if (!result || run.progress || run.isSeen || run.wasCancelled) return "";
    const failed = result.engineFailed || result.lookups.some(({ failure }) => failure);
    return !failed && result.turningPoints > 0
      ? text.menuNewTurningPoints(result.turningPoints)
      : text.menuGamesGoneThrough;
  });

  function openNews() {
    // The button that had the focus is about to disappear.
    rest.querySelector<HTMLElement>("button:last-child")?.focus();
    onopen("about");
  }
</script>

{#snippet entry(page: Page, label: string)}
  <button aria-current={selected === page} onclick={() => onopen(page)}>
    {#if page === "exercises" && (going || news)}
      <span>
        {label}
        <span class={{ note: true, news }}>{going || news}</span>
      </span>
    {:else}
      {label}
    {/if}
    {#if page === "start" && totalDue > 0}<span class="due">{text.dueShort(totalDue)}</span>{/if}
  </button>
{/snippet}

<nav aria-label={text.menu}>
  <!-- Said once when a run ends, wherever the player is. The progress of a run is not said. -->
  <span class="visually-hidden" role="status">{news}</span>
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

  .note {
    display: block;
    font-size: 13px;
    font-weight: 400;
    color: var(--muted);
  }

  .note.news {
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
