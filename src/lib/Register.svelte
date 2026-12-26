<script lang="ts">
  import { text } from "./text";
  import { search, type OpeningSummary, type RegisterGroup, type SearchResult, type Side } from "./trainer";

  interface Props {
    openings: OpeningSummary[];
    /** How many Lines are Due today in all Openings. */
    totalDue: number;
    /** The id of an Opening, or the other screen that is shown. */
    selected: { opening: string } | "start" | "exercises" | "yourOpenings" | "settings" | "about" | "credits";
    /** The version with news the player has not read, if any. */
    unreadNews: string | null;
    /** The Side whose Openings are listed. The others are folded away. */
    openSide: Side | null;
    /** The Line is the index of the one the player searched for. */
    onselect: (id: string, line?: number) => void;
    onfail: (error: unknown) => void;
    onstartscreen: () => void;
    onexercises: () => void;
    onyouropenings: () => void;
    onsettings: () => void;
    onabout: () => void;
    oncredits: () => void;
  }

  let {
    openings,
    totalDue,
    selected,
    unreadNews,
    openSide = $bindable(),
    onselect,
    onfail,
    onstartscreen,
    onexercises,
    onyouropenings,
    onsettings,
    onabout,
    oncredits,
  }: Props = $props();

  /** Openings that share a place stand together, and only the first one shows the number. */
  const course = $derived(
    openings
      .filter(({ courseNumber }) => courseNumber !== null)
      .sort((a, b) => a.courseNumber! - b.courseNumber!)
      .map((opening, index, all) => {
        const isShared = opening.courseNumber === all[index - 1]?.courseNumber;
        return { opening, number: isShared ? null : opening.courseNumber };
      }),
  );
  let query = $state("");
  /** What the search finds. `null` when the player is not searching. */
  let results = $state.raw<SearchResult[] | null>(null);
  const found = $derived(
    results?.flatMap(({ opening: id, line }) => {
      const opening = openings.find((opening) => opening.id === id);
      return opening ? [{ opening, line: line ?? undefined }] : [];
    }),
  );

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

  function onkeydown(event: KeyboardEvent) {
    // The arrow keys move the cursor here, not the pieces on the board.
    event.stopPropagation();
    if (event.key === "Escape") {
      query = "";
      find();
    } else if (event.key === "Enter" && found?.length) {
      onselect(found[0].opening.id, found[0].line);
    }
  }

  const selectedOpening = $derived(typeof selected === "object" ? selected.opening : null);
  const groups = $derived(
    (Object.keys(text.groups) as RegisterGroup[]).map((group) => {
      const members = openings.filter((opening) => opening.group === group);
      return {
        group,
        side: group === "white" ? "white" : "black",
        members,
        due: members.reduce((sum, { dueLines }) => sum + dueLines, 0),
      } as const;
    }),
  );
</script>

{#snippet entry(
  { id, name, eco, learningCurve, lines, learnedLines, dueLines }: OpeningSummary,
  number?: number | null,
  line?: number,
)}
  <button class="opening" aria-current={id === selectedOpening} onclick={() => onselect(id, line)}>
    <span class="row">{number ? `${number}. ${name}` : name}<span class="muted">{eco}</span></span>
    <span class="row">
      <span class="muted">{text.learnedCount(learnedLines, lines)}</span>
      {#if dueLines > 0}<span class="due">{text.dueShort(dueLines)}</span>{/if}
    </span>
    {#if learningCurve}
      <span class="muted curve" title={text.learningCurve}>
        <span class="visually-hidden">{text.learningCurve}:</span>
        {text.learningCurvesShort[learningCurve]}
      </span>
    {/if}
  </button>
{/snippet}

<nav aria-label={text.register}>
  <button aria-current={selected === "start"} onclick={onstartscreen}>
    <span class="row">
      {text.startScreen}
      {#if totalDue > 0}<span class="due">{text.dueShort(totalDue)}</span>{/if}
    </span>
  </button>
  <button aria-current={selected === "exercises"} onclick={onexercises}>{text.exercises}</button>
  <button aria-current={selected === "yourOpenings"} onclick={onyouropenings}>{text.yourOpenings}</button>
  <button aria-current={selected === "settings"} onclick={onsettings}>{text.settings}</button>
  {#if unreadNews}<button class="news" onclick={onabout}>{text.newIn(unreadNews)}</button>{/if}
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
  <p class="visually-hidden" role="status">{found?.length ? text.searchCount(found.length) : ""}</p>
  {#if found}
    {#each found as { opening, line } (opening.id)}
      {@render entry(opening, null, line)}
    {:else}
      <p role="status">{text.nothingFound}</p>
    {/each}
  {:else}
    {#if course.length > 0}
      <h2 class="course">{text.course}</h2>
      {#each course as { opening, number } (opening.id)}
        <div class={{ shared: number === null }}>{@render entry(opening, number)}</div>
      {/each}
    {/if}
    {#each groups as { group, side, members, due } (group)}
      <h2>
        <button aria-expanded={side === openSide} onclick={() => (openSide = side === openSide ? null : side)}>
          <span class="row">
            {text.groups[group]}
            {#if side !== openSide && due > 0}<span class="due">{text.dueShort(due)}</span>{/if}
          </span>
        </button>
      </h2>
      {#if side === openSide}
        {#each members as opening (opening.id)}
          {@render entry(opening)}
        {:else}
          <p>{text.emptyGroup}</p>
        {/each}
      {/if}
    {/each}
  {/if}
  <button class="about" aria-current={selected === "about"} onclick={onabout}>{text.about}</button>
  <button aria-current={selected === "credits"} onclick={oncredits}>{text.credits}</button>
</nav>

<style>
  h2 {
    margin: 16px 0 0;
  }

  input {
    box-sizing: border-box;
    width: 100%;
    margin: 8px 0;
    padding: 8px 12px;
    font: inherit;
    font-size: 14px;
    color: var(--text);
    background: none;
    border: 1px solid var(--faded);
    border-radius: 8px;
  }

  .shared {
    margin-left: 14px;
  }

  .course {
    margin-bottom: 4px;
    padding: 8px 12px;
  }

  h2 .row {
    justify-content: start;
  }

  h2 .due {
    margin-left: auto;
  }

  h2 .row::before {
    content: "▸";
    width: 14px;
    font-size: 20px;
    line-height: 1;
  }

  h2 [aria-expanded="true"] .row::before {
    content: "▾";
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

  /* Each kind has its own shape: buttons are filled, headings are underlined, the search
     field is outlined, and the openings are plain. */
  .course,
  button:not(.opening) {
    font-size: 15px;
    font-weight: 600;
  }

  nav > button:not(.opening) {
    background: var(--surface);
  }

  nav > button:not(.opening):is(:hover, [aria-current="true"]) {
    background: color-mix(in srgb, var(--surface), var(--text) 10%);
  }

  .course,
  h2 button {
    border-bottom: 1px solid var(--faded);
    border-radius: 0;
  }

  .about {
    margin-top: 16px;
  }

  .news {
    color: var(--accent);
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

  .curve {
    display: block;
  }

  .due {
    font-size: 13px;
    font-weight: 400;
    color: var(--accent);
  }

  p {
    margin: 0;
    padding: 0 12px;
    color: var(--muted);
  }
</style>
