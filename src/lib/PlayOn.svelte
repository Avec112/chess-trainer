<script lang="ts">
  import { untrack } from "svelte";
  import { engine, maia } from "./engine.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import { VIEWS, type Exploring } from "./exploring.svelte";
  import PlayOnSwitches from "./PlayOnSwitches.svelte";
  import { text } from "./text";

  interface Props {
    exploring: Exploring;
    /** Whether the page has the switches in another place. */
    hasSwitches?: boolean;
    /** Leads to the offer to download the Engine, where the page has one of its own. */
    onengineoffer?: () => void;
    onfail: (error: unknown) => void;
  }

  let { exploring, hasSwitches = true, onengineoffer, onfail }: Props = $props();

  const { start } = $derived(exploring);
  const help = $derived(start.help());
  /** At a Turning Point there is help also without the Engine, from the lines that are stored. */
  const isHelped = $derived(start.isJudged());
  const isAtStart = $derived(exploring.tried.length === 0);
  const canStartAgain = $derived(!isAtStart || exploring.isWaitedFor);
  const first = $derived.by(() => {
    if (!start.views) return isAtStart ? text.canPlayOn : "";
    if (isAtStart) return exploring.isOwnTurn || !exploring.explored ? text.whatWouldYouPlay(start.side) : "";
    return exploring.verdict ? text.verdicts[exploring.verdict] : "";
  });
  const status = $derived.by(() => {
    if (exploring.isJudging) return text.engineJudging;
    if (exploring.opponentMissing) return text.opponentMissing[exploring.opponentMissing];
    // Maia-3 does not need the Engine.
    const plays = help.opponent === "play" && help.strength === "level" && maia.state?.installed;
    if (exploring.unjudged === "busy" && plays) return text.busyButPlays;
    return exploring.unjudged ? text.notJudged[exploring.unjudged] : "";
  });
  /** Not where the rest says it, or it is not known yet. */
  const turn = $derived.by(() => {
    const { isOwnTurn, isWaiting, explored, follows, isWaitedFor } = exploring;
    if (isWaiting || !explored || explored.ended) return "";
    const isSaid = isOwnTurn ? start.views && isAtStart : follows || isWaitedFor;
    return isSaid ? "" : text.turn(isOwnTurn);
  });
  const isMissing = $derived((exploring.opponentMissing ?? exploring.unjudged) === "no-engine");
  /** Whether the Engine was offered here. Then the switches take over the focus from the button that fetched it. */
  let wasOffered = $state(false);

  // At first, and when what the opponent does is changed.
  $effect(() => {
    void [exploring, isHelped, help.opponent, help.strength];
    untrack(() => exploring.goOn());
  });

  $effect(() => {
    if (engine.state?.installed === false) wasOffered = true;
  });
</script>

<!-- What the player does with a board where they play on, and what the Trainer says about the moves tried. -->
<div class="play-on">
  {#if start.views}
    <div class="views" role="group" aria-label={text.boardShows}>
      {#each VIEWS as name (name)}
        <button
          aria-pressed={exploring.tried.join() === exploring.movesOf(name).join()}
          onclick={() => exploring.show(name)}
        >
          {text.turningPointViews[name]}
        </button>
      {/each}
    </div>
  {/if}
  <div class="steps">
    <!-- Not disabled, so they keep the focus when there is nothing more to step to. -->
    <button aria-disabled={isAtStart} onclick={exploring.takeBack}>{text.back}</button>
    {#if isHelped}
      <button aria-disabled={!exploring.engineMove} onclick={exploring.playEngineMove}>
        {exploring.playsForOpponent ? text.opponentMove : text.engineMove}
      </button>
    {/if}
    <button aria-disabled={!canStartAgain} onclick={() => canStartAgain && exploring.startAgain()}>{text.startAgain}</button>
  </div>
  <div class="says">
    {#if first}<p class="first" aria-live="polite">{first}</p>{/if}
    <p>
      <span aria-live="polite">
        {#if exploring.steps.length > 0}
          <span class="moves">
            {text.movesTried(
              exploring.steps.map(({ move }) => move.san),
              start.firstStep,
            )}
          </span>
        {/if}
        {turn}
        {exploring.follows}
        {exploring.isWaitedFor && !exploring.opponentMissing && !exploring.unjudged ? text.opponentWaits : ""}
      </span>
      <span role="status">{status}</span>
      {#if isMissing && onengineoffer}
        <button class="link" onclick={onengineoffer}>{text.toEngineOffer}</button>
      {/if}
    </p>
  </div>
  {#if hasSwitches}
    {#if isHelped}
      <PlayOnSwitches place={start.place} source={exploring.source} takesFocus={wasOffered} {onfail} />
    {:else if engine.state?.available && !engine.state.installed}
      <details>
        <summary>{text.playStockfish}</summary>
        <EngineDownload {onfail} />
      </details>
    {/if}
  {/if}
</div>

<style>
  .play-on {
    display: grid;
    flex-shrink: 0;
    gap: 6px;
    margin-block: 6px 14px;
    font-size: 14px;
  }

  .views {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }

  .steps {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .views button,
  .steps button {
    padding: 6px 4px;
    font-size: 14px;
  }

  .steps button {
    /* All three beside each other in the narrowest pane. */
    padding-inline: 7px;
  }

  .views button[aria-pressed="true"] {
    box-shadow: inset 0 -3px var(--accent);
  }

  /* As high with one line as with three, so that what is around it stays in place. */
  .says {
    min-height: 57px;
    font-size: 13px;
    line-height: 18px;
  }

  .says p {
    margin: 0;
    color: var(--muted);
  }

  .says .first {
    font-size: 14px;
    line-height: 21px;
    color: var(--text);
  }

  .moves {
    margin-right: 4px;
    color: var(--text);
  }

  summary {
    cursor: pointer;
  }

  details[open] summary {
    margin-bottom: 8px;
  }

  /* Inside the button, which may be at the edge of what scrolls. */
  :focus-visible {
    outline-offset: -2px;
  }
</style>
