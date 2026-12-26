<script lang="ts" module>
  import { search, type OpeningSummary, type RegisterGroup, type SearchResult } from "./trainer";

  // Kept when the player leaves the page, so they come back to the same place.
  let query = $state("");
  /** What the search finds. `null` when the player is not searching. */
  let results = $state.raw<SearchResult[] | null>(null);
  let scrollTop = 0;
  /** The card or button that led away from the page. */
  let left = $state("");
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { takeLostFocus } from "./focus";
  import { text } from "./text";

  interface Props {
    openings: OpeningSummary[];
    /** The Line is the index of the one the player searched for. */
    onselect: (id: string, line?: number) => void;
    onyourgames: () => void;
    onfail: (error: unknown) => void;
  }

  let { openings, onselect, onyourgames, onfail }: Props = $props();

  let page: HTMLElement;

  const course = $derived(
    openings.filter(({ courseNumber }) => courseNumber !== null).sort((a, b) => a.courseNumber! - b.courseNumber!),
  );
  const groups = $derived(
    (Object.keys(text.groups) as RegisterGroup[]).map((group) => ({
      group,
      members: openings.filter((opening) => opening.group === group),
    })),
  );
  const found = $derived(
    results?.flatMap(({ opening: id, line }) => {
      const opening = openings.find((opening) => opening.id === id);
      return opening ? [{ opening, line: line ?? undefined }] : [];
    }),
  );

  onMount(() => {
    page.scrollTop = scrollTop;
  });

  async function find() {
    const asked = query;
    try {
      const answer = asked.trim() ? await search(asked) : null;
      // The player may have typed more in the meantime.
      if (asked === query) results = answer;
    } catch (error) {
      onfail(error);
    }
  }

  /** An Opening in the Course has a card in its group too. */
  const cardOf = (list: string, id: string) => `${list} ${id}`;

  function open(list: string, id: string, line?: number) {
    left = cardOf(list, id);
    onselect(id, line);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      query = "";
      find();
    } else if (event.key === "Enter" && found?.length) {
      open("found", found[0].opening.id, found[0].line);
    }
  }
</script>

{#snippet card(
  list: string,
  { id, name, learnedLines, lines, dueLines, learningCurve }: OpeningSummary,
  number?: number | null,
  line?: number,
)}
  <button
    class="card"
    {@attach left === cardOf(list, id) && takeLostFocus}
    onclick={() => open(list, id, line)}
  >
    <span class="name">{number ? `${number}. ${name}` : name}</span>
    <span class="bar"><span style:width="{(100 * learnedLines) / lines}%"></span></span>
    <span class="row">
      <span>{text.learnedCount(learnedLines, lines)}</span>
      {#if dueLines > 0}
        <span class="due">{text.dueShort(dueLines)}</span>
      {:else if learningCurve}
        <span title={text.learningCurve}>
          <span class="visually-hidden">{text.learningCurve}:</span>
          {text.learningCurvesShort[learningCurve]}
        </span>
      {/if}
    </span>
  </button>
{/snippet}

<section class="openings scrolls" bind:this={page} onscroll={() => (scrollTop = page.scrollTop)}>
  <header>
    <h1>{text.openings}</h1>
    <input
      type="search"
      aria-label={text.search}
      placeholder={text.search}
      title={text.searchHint}
      autocomplete="off"
      spellcheck="false"
      bind:value={query}
      oninput={find}
      {onkeydown}
    />
    <button
      {@attach left === "games" && takeLostFocus}
      onclick={() => {
        left = "games";
        onyourgames();
      }}
    >
      {text.yourGames}
    </button>
  </header>
  <p class="visually-hidden" role="status">{found?.length ? text.searchCount(found.length) : ""}</p>
  {#if found}
    <div class="cards">
      {#each found as { opening, line } (opening.id)}
        {@render card("found", opening, null, line)}
      {:else}
        <p role="status">{text.nothingFound}</p>
      {/each}
    </div>
  {:else}
    <h2>{text.course}</h2>
    <div class="cards">
      {#each course as opening (opening.id)}{@render card("course", opening, opening.courseNumber)}{/each}
    </div>
    {#each groups as { group, members } (group)}
      <h2>{text.groups[group]}</h2>
      <div class="cards">
        {#each members as opening (opening.id)}{@render card("group", opening)}{/each}
      </div>
    {/each}
  {/if}
</section>

<style>
  .openings {
    /* Keeps hidden labels inside, so they do not make the page taller than the window. */
    position: relative;
    grid-column: 2 / -1;
  }

  /* The search and the button are in the middle, whatever the width of the heading. */
  header {
    /* Nine cards must still fit in the smallest window. */
    --air: min(10vh - 8px, 80px);
    display: grid;
    grid-template-columns: 1fr auto auto 1fr;
    align-items: start;
    gap: 12px;
    margin-bottom: var(--air);
  }

  /* Lower than the heading, with room above and below. */
  header :not(h1) {
    margin-top: var(--air);
  }

  h1 {
    margin: 0;
    font-size: 32px;
    line-height: 1.25;
  }

  h2 {
    margin: 20px 0 8px;
    font-size: 16px;
  }

  input {
    box-sizing: border-box;
    width: 220px;
    height: 44px;
    padding: 9px 12px;
    font: inherit;
    font-size: 15px;
    color: var(--text);
    background: none;
    border: 1px solid var(--faded);
    border-radius: 8px;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(215px, 1fr));
    gap: 8px;
  }

  .card {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 5px;
    padding: 9px 12px;
    text-align: left;
  }

  .card:hover {
    background: color-mix(in srgb, var(--surface), var(--text) 10%);
  }

  /* The page cuts off what is outside it. */
  .openings :focus-visible {
    outline-offset: -2px;
  }

  .name {
    font-size: 15px;
    font-weight: 600;
    line-height: 1.3;
  }

  .bar {
    height: 3px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--surface), var(--text) 15%);
  }

  .bar span {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: var(--success);
  }

  .row {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
    color: var(--muted);
  }

  .due {
    color: var(--accent);
  }

  p {
    margin: 0;
    color: var(--muted);
  }
</style>
