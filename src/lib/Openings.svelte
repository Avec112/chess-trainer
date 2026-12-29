<script lang="ts" module>
  import {
    opening as wholeOpening,
    search,
    type AgainstE4,
    type Level,
    type Opening,
    type OpeningSummary,
    type RegisterGroup,
    type SearchResult,
  } from "./trainer";

  // Kept when the player leaves the page, so they come back to the same place.
  let query = $state("");
  /** What the search finds. `null` when the player is not searching. */
  let results = $state.raw<SearchResult[] | null>(null);
  /** Whether the Openings for later are unfolded. */
  let showsFolded = $state(false);
  let scrollTop = 0;
  /** The card or button that led away from the page. */
  let left = $state("");
</script>

<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import AgainstE4Help from "./AgainstE4.svelte";
  import { takeLostFocus } from "./focus";
  import LevelHelp from "./LevelHelp.svelte";
  import LevelName from "./LevelName.svelte";
  import OpeningPreview from "./OpeningPreview.svelte";
  import { text } from "./text";

  interface Props {
    /** In the order to show them. */
    openings: OpeningSummary[];
    level: Level;
    onlevelchange: (level: Level) => void;
    againstE4: AgainstE4;
    onagainste4change: (opening: AgainstE4) => void;
    /** The Line is the index of the one the player searched for. */
    onselect: (id: string, line?: number) => void;
    onyourgames: () => void;
    ontree: () => void;
    onfail: (error: unknown) => void;
  }

  let {
    openings,
    level,
    onlevelchange,
    againstE4,
    onagainste4change,
    onselect,
    onyourgames,
    ontree,
    onfail,
  }: Props = $props();

  /** So that nothing flickers while the pointer only passes by. */
  const PREVIEW_AFTER_MS = 250;

  let page: HTMLElement;
  /** The Opening whose board is shown beside its card. */
  let preview = $state.raw<{ opening: Opening; line?: number; card: DOMRect } | null>(null);
  let previewTimer: ReturnType<typeof setTimeout> | undefined;

  /** The Openings the player chooses between in the Course, always in the same order. */
  const choices = $derived(openings.filter(({ id }) => isChoice(id)).sort((a, b) => b.id.localeCompare(a.id)));
  /** The Openings in each step of the Course. */
  const course = $derived.by(() => {
    const steps: OpeningSummary[][] = [];
    for (const opening of openings) {
      if (opening.courseNumber !== null) (steps[opening.courseNumber - 1] ??= []).push(opening);
    }
    return steps;
  });
  /** Whether there are Lines that the app does not suggest. */
  const hasMore = $derived(course.flat().some(({ suggestedLines, lines }) => suggestedLines < lines));
  const others = $derived(openings.filter(({ id, courseNumber }) => courseNumber === null && !isChoice(id)));
  const shown = $derived(others.filter(({ isFolded }) => !isFolded));
  const folded = $derived(others.filter(({ isFolded }) => isFolded));
  const found = $derived(
    results?.flatMap(({ opening: id, line }) => {
      const opening = openings.find((opening) => opening.id === id);
      return opening ? [{ opening, line: line ?? undefined }] : [];
    }),
  );

  const isChoice = (id: string) => id in text.againstE4Openings;

  /** Whether a card is the one in the Course that is not chosen. */
  const isOff = (list: string, id: string) => list === "course" && isChoice(id) && id !== againstE4;

  onMount(() => {
    page.scrollTop = scrollTop;
  });

  function hidePreview() {
    clearTimeout(previewTimer);
    previewTimer = undefined;
    preview = null;
  }

  function showPreview(card: HTMLElement, id: string, line?: number) {
    hidePreview();
    const timer = setTimeout(async () => {
      try {
        const opening = await wholeOpening(id);
        // The player may have left the card in the meantime.
        if (opening && previewTimer === timer) preview = { opening, line, card: card.getBoundingClientRect() };
      } catch (error) {
        // The card works without it.
        console.error(error);
      }
    }, PREVIEW_AFTER_MS);
    previewTimer = timer;
  }

  onDestroy(hidePreview);

  async function find() {
    // Its card may go away without the pointer leaving it.
    hidePreview();
    const asked = query;
    try {
      const answer = asked.trim() ? await search(asked) : null;
      // The player may have typed more in the meantime.
      if (asked === query) results = answer;
    } catch (error) {
      onfail(error);
    }
  }

  const inGroups = (listed: OpeningSummary[]) =>
    (Object.keys(text.groups) as RegisterGroup[])
      .map((group) => ({ group, members: listed.filter((opening) => opening.group === group) }))
      .filter(({ members }) => members.length > 0);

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
  { id, name, suits, answers, learnedLines, learnedSuggested, suggestedLines, dueLines }: OpeningSummary,
  line?: number,
)}
  <!-- The first click on the one that is not chosen chooses it. The next one opens it. -->
  <button
    class="card"
    {@attach left === cardOf(list, id) && takeLostFocus}
    onclick={() => (isOff(list, id) ? onagainste4change(id as AgainstE4) : open(list, id, line))}
    onmouseenter={({ currentTarget }) => showPreview(currentTarget, id, line)}
    onmouseleave={hidePreview}
    onfocus={({ currentTarget }) => currentTarget.matches(":focus-visible") && showPreview(currentTarget, id, line)}
    onblur={hidePreview}
  >
    <span class="name">{name}</span>
    {#if suits}
      <span class="hint"><LevelName level={suits} /></span>
    {:else if answers}
      <span class="hint">{text.answers(answers)}</span>
    {/if}
    <span class="bar"><span style:width="{suggestedLines && (100 * learnedSuggested) / suggestedLines}%"></span></span>
    <span class="row">
      <span>{text.learnedCount(learnedSuggested, suggestedLines, learnedLines - learnedSuggested)}</span>
      {#if dueLines > 0}
        <span class="due">{text.dueShort(dueLines)}</span>
      {/if}
    </span>
  </button>
{/snippet}

{#snippet grouped(listed: OpeningSummary[])}
  {#each inGroups(listed) as { group, members } (group)}
    <h3>{text.groups[group]}</h3>
    <p>{text.groupHints[group]}</p>
    <div class="cards">
      {#each members as opening (opening.id)}{@render card("group", opening)}{/each}
    </div>
  {/each}
{/snippet}

<section class="openings scrolls" bind:this={page} onscroll={() => {
    scrollTop = page.scrollTop;
    hidePreview();
  }}
>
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
    <button
      {@attach left === "tree" && takeLostFocus}
      onclick={() => {
        left = "tree";
        ontree();
      }}
    >
      {text.openingTree}
    </button>
    <div class="level">
      <label>
        {text.level}
        <select bind:value={() => level, onlevelchange}>
          {#each Object.entries(text.levelNames) as [value, name] (value)}
            <option {value}>{name}</option>
          {/each}
        </select>
      </label>
      <LevelHelp isShort />
    </div>
  </header>
  <p class="visually-hidden" role="status">{found?.length ? text.searchCount(found.length) : ""}</p>
  {#if found}
    <div class="cards">
      {#each found as { opening, line } (opening.id)}
        {@render card("found", opening, line)}
      {:else}
        <p role="status">{text.nothingFound}</p>
      {/each}
    </div>
  {:else}
    <h2>{text.course}</h2>
    <p>{text.courseHint} {hasMore ? text.courseMoreHint : ""}</p>
    <ol class="cards">
      {#each course as members, index (index)}
        <li>
          <h3>{text.courseStep(index + 1, text.situations[members[0].group])}</h3>
          {#if members.some(({ id }) => isChoice(id))}
            {#each choices as opening (opening.id)}
              <div class={["choice", { off: opening.id !== againstE4 }]}>
                {@render card("course", opening)}
                <label title={text.useInCourse(opening.name)}>
                  <input
                    type="radio"
                    name="against-e4"
                    aria-label={text.useInCourse(opening.name)}
                    checked={opening.id === againstE4}
                    onchange={() => onagainste4change(opening.id as AgainstE4)}
                  />
                </label>
              </div>
            {/each}
            <AgainstE4Help />
          {:else}
            {#each members as opening (opening.id)}{@render card("course", opening)}{/each}
          {/if}
        </li>
      {/each}
    </ol>
    {#if shown.length > 0}
      <h2>{text.moreForLevel}</h2>
      <p>{text.orderHint} {text.selectionHint}</p>
      {@render grouped(shown)}
    {/if}
    {#if folded.length > 0}
      <details bind:open={showsFolded}>
        <summary>{text.foldedOpenings(folded.length)}</summary>
        {@render grouped(folded)}
      </details>
    {/if}
  {/if}
</section>
{#if preview}
  <!-- A new one for each card, so that pieces do not slide from one Opening to the next. -->
  {#key preview}<OpeningPreview {...preview} />{/key}
{/if}
<svelte:window onkeydown={({ key }) => key === "Escape" && hidePreview()} />

<style>
  .openings {
    /* Keeps hidden labels inside, so they do not make the page taller than the window. */
    position: relative;
    grid-column: 2 / -1;
  }

  /* The search and the buttons are in the middle, whatever the width of the heading. */
  header {
    /* The course must still fit in the smallest window. */
    --air: min(10vh - 8px, 80px);
    display: grid;
    grid-template-columns: 1fr minmax(0, 220px) auto auto 1fr;
    align-items: start;
    gap: 12px;
    margin-bottom: var(--air);
  }

  /* Above the others, so that they have the whole width in the smallest window. */
  header h1 {
    grid-area: 1 / 1 / 2 / -1;
  }

  /* Named, since the heading already has every column. */
  header > input {
    grid-column: 2;
  }

  header > button {
    grid-column: 3;
  }

  header > button + button {
    grid-column: 4;
  }

  header > .level {
    grid-column: 5;
  }

  /* Lower than the heading, with room above and below. */
  header > :not(h1) {
    grid-row: 1;
    margin-top: var(--air);
  }

  header button {
    white-space: nowrap;
  }

  header select {
    height: 44px;
    padding-block: 0;
  }

  h1 {
    margin: 0;
    font-size: 32px;
    line-height: 1.25;
  }

  h2 {
    margin: 28px 0 4px;
    font-size: 20px;
  }

  h3 {
    margin: 16px 0 0;
    font-size: 16px;
  }

  h3 + p {
    margin-bottom: 8px;
    font-size: 14px;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .level {
    justify-self: end;
  }

  .level,
  .level label {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  /* The longest name fits on one line, so that all cards have the same height. */
  .cards {
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  }

  .card .name {
    font-size: 14px;
  }

  .hint {
    font-size: 13px;
    color: var(--muted);
  }

  .choice {
    position: relative;
    display: grid;
  }

  .choice label {
    position: absolute;
    top: 0;
    right: 0;
    padding: 10px 12px;
    line-height: 0;
    cursor: pointer;
  }

  .choice input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  .choice .card {
    box-shadow: inset 0 0 0 2px var(--accent);
  }

  .off .card {
    background: none;
    box-shadow: inset 0 0 0 1px var(--faded);
  }

  .off .name {
    font-weight: 400;
    color: var(--muted);
  }

  details {
    margin: 24px 0 8px;
  }

  summary {
    padding: 8px 0;
    font-weight: 600;
    cursor: pointer;
  }

  input[type="search"] {
    box-sizing: border-box;
    width: 100%;
    height: 44px;
    padding: 9px 12px;
    font: inherit;
    font-size: 15px;
    color: var(--text);
    background: none;
    border: 1px solid var(--faded);
    border-radius: 8px;
  }

  /* The page cuts off what is outside it. */
  .openings :focus-visible {
    outline-offset: -2px;
  }

  p {
    margin: 0;
    color: var(--muted);
  }
</style>
