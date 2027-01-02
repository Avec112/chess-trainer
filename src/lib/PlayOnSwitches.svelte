<script lang="ts">
  import { hasEngine, maia, refreshMaia } from "./engine.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import type { Exploring } from "./exploring.svelte";
  import { takeLostFocus } from "./focus";
  import { changeHelp, help } from "./help.svelte";
  import { text } from "./text";
  import type { Help, PlayOnHelp } from "./trainer";

  interface Props {
    /** The choices are remembered for each. */
    place: keyof PlayOnHelp;
    /** Who chose the opponent's last moves at the player's Level. */
    source: Exploring["source"];
    /** Whether it takes over the focus from the button that fetched the Engine. */
    takesFocus?: boolean;
    onfail: (error: unknown) => void;
  }

  let { place, source, takesFocus = false, onfail }: Props = $props();

  // svelte-ignore state_referenced_locally
  refreshMaia(onfail);

  /** Whether Maia-3 was offered here. Then its switch takes over the focus from the button that fetched it. */
  let wasOffered = $state(false);
  $effect(() => {
    if (maia.state?.installed === false) wasOffered = true;
  });

  const chosen = $derived(help.chosen[place]);
  const change = (part: Partial<Help>) => changeHelp(place, part, onfail);
  /** Until the opponent has chosen a move, the one that will, if it is there. */
  const opponent = $derived.by(() => {
    if (chosen.strength === "best") return hasEngine() ? text.opponentIsBest : "";
    if (source) return text.opponentSource(source.rating);
    if (maia.state?.installed) return text.maiaName;
    return hasEngine() ? text.opponentSource(null) : "";
  });
  const entries = <T extends string>(names: Record<T, string>) => Object.entries(names) as [T, string][];
</script>

<!-- What the player wants help with when they play on. The same wherever they can. -->
<div class="switches">
  <span id="opponent-help">{text.opponent}</span>
  <div
    class="switch"
    role="group"
    aria-labelledby="opponent-help"
    tabindex="-1"
    {@attach (group) => {
      if (takesFocus) takeLostFocus(group);
    }}
  >
    {#each entries(text.opponentHelp) as [opponent, name] (opponent)}
      <button aria-pressed={chosen.opponent === opponent} onclick={() => change({ opponent })}>{name}</button>
    {/each}
  </div>
  <span id="strength">{text.strength}</span>
  <div
    class="switch"
    role="group"
    aria-labelledby="strength"
    tabindex="-1"
    {@attach (group) => {
      if (wasOffered && maia.state?.installed) takeLostFocus(group);
    }}
  >
    {#each entries(text.strengths) as [strength, name] (strength)}
      <!-- Not disabled, so it keeps the focus. It says nothing when the player moves for both. -->
      <button
        aria-pressed={chosen.strength === strength}
        aria-disabled={chosen.opponent === "player"}
        onclick={() => chosen.opponent === "player" || change({ strength })}
      >
        {name}
      </button>
    {/each}
  </div>
  {#if chosen.opponent !== "player"}
    <p class="source">{opponent}</p>
  {/if}
  <label>
    <input type="checkbox" bind:checked={() => chosen.showsOwn, (showsOwn) => change({ showsOwn })} />
    {text.showOwnMove}
  </label>
  {#if maia.state?.installed === false && chosen.strength === "level" && chosen.opponent !== "player"}
    <details>
      <summary>{text.playLikePeople}</summary>
      <EngineDownload program="maia" {onfail} />
    </details>
  {/if}
</div>

<style>
  .switches {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 6px 10px;
    font-size: 13px;
    line-height: 18px;
  }

  span {
    color: var(--muted);
  }

  /* As high before it is known, so that what is below stays in place. */
  .source {
    grid-column: 2;
    margin: 0;
    color: var(--muted);
    min-height: 18px;
  }

  .switch {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .switch:focus {
    outline: none;
  }

  .switch button {
    padding: 4px 8px;
    font-size: 13px;
    line-height: 18px;
  }

  details {
    grid-column: 1 / -1;
  }

  summary {
    cursor: pointer;
  }

  details[open] summary {
    margin-bottom: 8px;
  }

  label {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 24px;
    cursor: pointer;
  }

  input {
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--accent);
  }
</style>
