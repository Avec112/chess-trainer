<script lang="ts">
  import { VIEWS, type Exploring } from "./exploring.svelte";
  import { text } from "./text";

  interface Props {
    exploring: Exploring;
    /** Leads to the offer to download the Engine, where the page has one. */
    onengineoffer?: () => void;
    /** Before an Exercise is solved: the rest would give the answer away. */
    boxOnly?: boolean;
  }

  let { exploring, onengineoffer, boxOnly = false }: Props = $props();
</script>

<!-- What the player does with the board of a Turning Point, and what the Trainer says about the moves tried. -->
{#if !boxOnly}
  <div class="views" role="group" aria-label={text.boardShows}>
    {#each VIEWS as name (name)}
      <button
        aria-pressed={exploring.tried.join() === exploring.movesOf(name).join()}
        onclick={() => exploring.explore(exploring.movesOf(name))}
      >
        {text.turningPointViews[name]}
      </button>
    {/each}
  </div>
{/if}
<div class="steps">
  {#if !boxOnly}
    <!-- Not disabled, so they keep the focus when there is nothing more to step to. -->
    <button aria-disabled={exploring.tried.length === 0} onclick={exploring.takeBack}>{text.back}</button>
    <button aria-disabled={exploring.isJudging || !exploring.explored?.next} onclick={exploring.playEngineMove}>
      {text.engineMove}
    </button>
  {/if}
  <label><input type="checkbox" bind:checked={exploring.showsEngineMove} />{text.showEngineMove}</label>
</div>
{#if !boxOnly}
  <div class="says">
    <p aria-live="polite">
      {exploring.tried.length === 0
        ? text.whatWouldYouPlay(exploring.start.side)
        : exploring.verdict
          ? text.verdicts[exploring.verdict]
          : ""}
    </p>
    <p class="line">
      <span aria-live="polite">
        <span class="moves">
          {text.movesTried(
            exploring.steps.map(({ move }) => move.san),
            exploring.start.firstStep,
          )}
        </span>
        {exploring.follows}
      </span>
      <span role="status">
        {exploring.isJudging ? text.engineJudging : exploring.unjudged ? text.notJudged[exploring.unjudged] : ""}
      </span>
      {#if exploring.unjudged === "no-engine" && onengineoffer}
        <button class="link" onclick={onengineoffer}>{text.toEngineOffer}</button>
      {/if}
    </p>
  </div>
{/if}

<style>
  .views,
  .steps {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
    margin-top: 6px;
  }

  /* Each as wide as its text, which the three above have no room for in a small window. The box goes under them where there is no room beside them. */
  .steps {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
  }

  .views button,
  .steps button {
    padding: 6px 4px;
    font-size: 14px;
  }

  .steps button {
    padding-inline: 12px;
  }

  .views button[aria-pressed="true"] {
    box-shadow: inset 0 -3px var(--accent);
  }

  /* At the end of the row, where it has the buttons before it. */
  button ~ label {
    margin-left: auto;
  }

  label {
    display: flex;
    align-items: center;
    white-space: nowrap;
    gap: 6px;
    font-size: 13px;
    line-height: 1.15;
    cursor: pointer;
  }

  input {
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--accent);
  }

  /* As high with one line as with three, so the board stays in place. */
  .says {
    min-height: 57px;
    margin-top: 6px;
    font-size: 13px;
    line-height: 18px;
  }

  .says p {
    margin: 0;
    color: var(--muted);
  }

  /* Inside the button, which may be at the edge of what scrolls. */
  :focus-visible {
    outline-offset: -2px;
  }

  .says p:first-child {
    font-size: 14px;
    line-height: 21px;
    color: var(--text);
  }

  .moves {
    margin-right: 4px;
    color: var(--text);
  }
</style>
