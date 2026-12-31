<script lang="ts">
  import { tick } from "svelte";
  import ChooseFocus from "./ChooseFocus.svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    focus: trainer.Focus;
    openings: trainer.OpeningSummary[];
    /** Makes a change, and then asks for the Focus again. */
    onchange: (change: () => Promise<unknown>) => void;
    onstart: (request: SessionRequest) => void;
    onexercises: (request: ExerciseRequest) => void;
    onturningpoints: () => void;
    onfail: (error: unknown) => void;
  }

  let { focus, openings, onchange, onstart, onexercises, onturningpoints, onfail }: Props = $props();

  const id = $props.id();

  /** What was turned down since the page opened, at its place in the list. */
  let turnedDown = $state.raw<{ what: trainer.TrainedIn; place: number }[]>([]);
  /** Says what was turned down last, since the keyboard focus moves past its line. */
  let announcement = $state("");
  let chooseButton = $state<HTMLButtonElement>();
  let dialog = $state<ChooseFocus>();

  const isFull = $derived(focus.chosen.length >= trainer.MOST_CHOSEN);
  /** What is recommended, and a line with Undo where something was turned down. */
  const rows = $derived.by(() => {
    const gone = new Set(turnedDown.map(({ what }) => keyOf(what)));
    const rows: { what: trainer.TrainedIn; recommended: trainer.Recommended | null }[] = focus.recommended
      .filter(({ what }) => !gone.has(keyOf(what)))
      .map((recommended) => ({ what: recommended.what, recommended }));
    for (const { what, place } of [...turnedDown].sort((a, b) => a.place - b.place)) {
      rows.splice(place, 0, { what, recommended: null });
    }
    return rows;
  });

  const keyOf = (what: trainer.TrainedIn | trainer.FocusItem) => (what.kind === "opening" ? what.id : what.motif);

  const itemOf = (what: trainer.TrainedIn): trainer.FocusItem =>
    what.kind === "opening" ? { kind: "opening", id: what.id } : what;

  /**
   * For when the row with the keyboard focus is about to go. Returns what moves the
   * focus to the row that comes next, or `null` if no row has it.
   */
  export function holdFocus() {
    const row = document.activeElement?.closest<HTMLElement>("[data-focus-row]");
    const list = row?.parentElement;
    if (!list) return null;
    const rowsIn = () => [...list.querySelectorAll<HTMLElement>("[data-focus-row]")];
    // A line with Undo is passed over.
    const isNext = (it: HTMLElement) => it.dataset.focusRow !== "undo";
    const before = rowsIn();
    const index = before.slice(0, before.indexOf(row)).filter(isNext).length;
    return () => {
      const next = list.isConnected ? rowsIn().filter(isNext)[index] : undefined;
      (next?.querySelector("button") ?? chooseButton)?.focus();
    };
  }

  /** What is decided about something replaces what the page said about it. */
  function forgetLine(item: trainer.FocusItem) {
    turnedDown = turnedDown.filter(({ what }) => keyOf(what) !== keyOf(item));
    announcement = "";
  }

  function choose(item: trainer.FocusItem) {
    forgetLine(item);
    // If three were chosen elsewhere, the page shows them, and why there is no room, when it asks again.
    onchange(() => trainer.chooseFocus(item));
  }

  async function turnDown(what: trainer.TrainedIn, place: number) {
    const moveFocus = holdFocus();
    turnedDown = [...turnedDown, { what, place }];
    announcement = text.willNotBeRecommended(what);
    onchange(() => trainer.turnDown(itemOf(what)));
    await tick();
    moveFocus?.();
  }

  async function forget(item: trainer.FocusItem) {
    // Only the line with Undo goes at once. Another row goes when the page has asked again.
    const moveFocus = turnedDown.some(({ what }) => keyOf(what) === keyOf(item)) ? holdFocus() : null;
    forgetLine(item);
    onchange(() => trainer.forgetFocus(item));
    await tick();
    moveFocus?.();
  }
</script>

{#snippet about(what: trainer.TrainedIn, reason: trainer.Reason | null)}
  <strong>{text.focusName(what)}</strong>
  <!-- The other names say what is trained. -->
  {#if what.kind === "motif" && what.motif === "your-games"}
    <span class="muted">{text.motifHintsShort[what.motif]}.</span>
  {/if}
  {#if reason}<span class="muted">{text.focusReason(what, reason)}</span>{/if}
{/snippet}

{#snippet train(what: trainer.TrainedIn, next: trainer.TrainNext)}
  {#if what.kind === "opening"}
    {#if next.kind === "learn"}
      <button
        aria-label={text.focusButton(text.continueLearning, what)}
        onclick={() => onstart({ kind: "learn", openingId: what.id, lineId: next.lineId })}
      >
        {text.continueLearning}
      </button>
    {:else if next.kind === "practice"}
      <button
        aria-label={text.focusButton(text.practiceShort, what)}
        onclick={() => onstart({ kind: "practiceOpening", openingId: what.id })}
      >
        {text.practiceShort}
      </button>
    {/if}
  {:else if next.kind === "exercises"}
    <!-- The player's own games have no examples. -->
    <button
      aria-label={text.focusButton(text.trainExercises, what)}
      onclick={() =>
        onexercises({
          motif: what.motif,
          showsExamples: what.motif !== "your-games" && !next.isStarted,
          canTrain: true,
        })}
    >
      {text.trainExercises}
    </button>
  {:else if next.kind === "returns"}
    <span class="muted">{text.exercisesReturn(next.inDays)}</span>
  {:else if what.motif === "your-games"}
    <button class="link" onclick={onturningpoints}>{text.findTurningPoints}</button>
  {:else}
    <span class="muted">{text.noExercises}</span>
  {/if}
{/snippet}

<section class="box" aria-labelledby="{id}-focus">
  <h2 id="{id}-focus">{text.focusOnNow}</h2>
  <div class="visually-hidden" role="status">{announcement}</div>
  <h3>{text.chosenByYou}</h3>
  {#if focus.chosen.length > 0}
    <ul>
      {#each focus.chosen as { what, done, of, next, reason } (keyOf(what))}
        <li data-focus-row="chosen">
          <div class="what">
            {@render about(what, reason)}
            <span class="numbers-done">
              {text.focusDone(what.kind, done, of)}
              {#if of > 0}<progress aria-hidden="true" max={of} value={done}></progress>{/if}
            </span>
          </div>
          <div class="controls">
            {@render train(what, next)}
            <button aria-label={text.focusButton(text.removeFromFocus, what)} onclick={() => forget(itemOf(what))}>
              {text.removeFromFocus}
            </button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="choose">
    <!-- Not disabled, so it keeps the focus. -->
    <button
      aria-disabled={isFull}
      aria-describedby="{id}-full"
      bind:this={chooseButton}
      onclick={() => isFull || dialog?.open()}
    >
      {text.chooseYourself}
    </button>
    <span id="{id}-full" class="muted" role="status">{isFull ? text.focusFull : ""}</span>
  </div>

  {#if rows.length > 0}
    <h3>{text.recommended}</h3>
    <ul>
      {#each rows as { what, recommended }, place (`${keyOf(what)} ${recommended !== null}`)}
        {#if recommended}
          <li data-focus-row="recommended">
            <div class="what">
              {@render about(what, recommended.reason)}
            </div>
            <div class="controls">
              {@render train(what, recommended.next)}
              <button
                aria-label={text.focusButton(text.addToFocus, what)}
                aria-disabled={isFull}
                aria-describedby="{id}-full"
                onclick={() => isFull || choose(itemOf(what))}
              >
                {text.addToFocus}
              </button>
              <button aria-label={text.focusButton(text.notForMe, what)} onclick={() => turnDown(what, place)}>
                {text.notForMe}
              </button>
            </div>
          </li>
        {:else}
          <li data-focus-row="undo">
            <span class="what muted">{text.willNotBeRecommended(what)}</span>
            <button aria-label={text.focusButton(text.undo, what)} onclick={() => forget(itemOf(what))}>
              {text.undo}
            </button>
          </li>
        {/if}
      {/each}
    </ul>
  {/if}
  {#if focus.gamesNeeded}<p>{text.focusGamesNeeded(focus.gamesNeeded)}</p>{/if}
</section>

<!-- Outside the box, which changes the color of the buttons in it. -->
<ChooseFocus {openings} onchoose={choose} onrecommend={forget} {onfail} bind:this={dialog} />

<style>
  .box {
    /* Keeps the hidden status inside, so it does not make the page taller than the window. */
    position: relative;
    margin-top: 32px;
  }

  h2 {
    margin: 0 0 12px;
    font-size: 24px;
    line-height: 1.25;
  }

  h3 {
    margin: 0 0 4px;
    font-size: 16px;
  }

  .choose + h3 {
    margin-top: 24px;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 16px;
    padding: 10px 0;
    border-bottom: 1px solid var(--surface);
  }

  .what {
    flex: 1 1 20em;
  }

  .what > .muted {
    display: block;
  }

  strong {
    display: block;
    font-weight: 600;
  }

  .muted,
  .numbers-done,
  p {
    color: var(--muted);
  }

  .numbers-done {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
  }

  progress {
    accent-color: var(--accent);
  }

  .controls,
  .choose {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 10px;
  }

  .choose {
    margin-top: 12px;
  }

  li button:not(.link) {
    padding: 6px 12px;
    font-size: 14px;
  }

  p {
    margin: 12px 0 0;
    font-size: 14px;
  }
</style>
