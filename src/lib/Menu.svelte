<script lang="ts">
  import { run } from "./engine.svelte";
  import LevelName from "./LevelName.svelte";
  import { text } from "./text";
  import type { Level } from "./trainer";

  type Page = "start" | "openings" | "exercises" | "basics" | "settings" | "about";

  /** The pages under a part of the app. They are only shown when the player is in that part. */
  const UNDER = {
    openings: ["yourGames", "openingTree"],
    exercises: ["turningPoints", "mate", "tactics"],
  } as const;
  type Part = keyof typeof UNDER;
  type Subpage = (typeof UNDER)[Part][number];

  interface Props {
    /** How many Lines and Exercises are Due today. */
    totalDue: number;
    /** The page that is shown, or the one it was opened from. */
    selected: Page | Subpage;
    level: Level;
    /** The version with news the player has not read, if any. */
    unreadNews: string | null;
    onopen: (page: Page | Subpage) => void;
  }

  let { totalDue, selected, level, unreadNews, onopen }: Props = $props();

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

{#snippet part(page: Part)}
  {@render entry(page, text[page])}
  {#if selected === page || UNDER[page].some((under) => under === selected)}
    <div class="under" role="group" aria-label={text[page]}>
      {#each UNDER[page] as under (under)}
        <button aria-current={selected === under} onclick={() => onopen(under)}>{text[under]}</button>
      {/each}
    </div>
  {/if}
{/snippet}

<nav aria-label={text.menu}>
  <!-- Said once when a run ends, wherever the player is. The progress of a run is not said. -->
  <span class="visually-hidden" role="status">{news}</span>
  {@render entry("start", text.startScreen)}
  {@render part("openings")}
  {@render part("exercises")}
  {@render entry("basics", text.basics)}
  <div class="rest" bind:this={rest}>
    <!-- Always in sight, and leads to where it is changed. -->
    <button title={text.levelOption(text.levelNames[level], text.levelRatings[level])} onclick={() => onopen("settings")}>
      <span>{text.level}</span>
      <LevelName {level} />
    </button>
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
    gap: 8px;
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

  .under {
    display: flex;
    flex-direction: column;
    margin: 0 0 8px 16px;
  }

  .under button {
    margin-bottom: 2px;
    padding: 6px 12px;
    font-size: 15px;
    font-weight: 400;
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
