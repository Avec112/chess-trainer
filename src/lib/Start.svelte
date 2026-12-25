<script lang="ts">
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";
  import type { StartScreen } from "./trainer";

  interface Props {
    screen: StartScreen;
    onstart: (request: SessionRequest) => void;
  }

  let { screen, onstart }: Props = $props();

  const suggestion = $derived(screen.lineToLearn);
</script>

<section>
  {#if screen.dueLines > 0}
    <h1>{text.dueCount(screen.dueLines)}</h1>
    <p>{text.dueHint}</p>
  {:else if screen.learnedLines === 0}
    <h1>{text.welcome}</h1>
    <p>{text.welcomeHint}</p>
  {:else}
    <h1>{text.nothingDue}</h1>
    <p>
      {#if screen.nextDueInDays !== null}{text.nextDue(screen.nextDueInDays)}{/if}
      {suggestion ? text.nothingDueHint : text.allLearnedHint}
    </p>
  {/if}
  <div class="controls">
    {#if screen.dueLines > 0}
      <button class="primary" onclick={() => onstart({ kind: "due" })}>{text.practiceDue}</button>
    {/if}
    {#if suggestion}
      <button
        class={{ primary: screen.dueLines === 0 }}
        onclick={() => onstart({ kind: "learn", openingId: suggestion.opening, lineId: suggestion.line })}
      >
        {text.learnNext(suggestion)}
      </button>
    {/if}
    {#if screen.mixedSnapshots}
      <button onclick={() => onstart({ kind: "snapshots", openingId: null })}>{text.mixedSnapshots}</button>
    {/if}
  </div>
  {#if suggestion}<p class="from">{text.suggestedFrom(suggestion.openingName)}</p>{/if}
</section>

<style>
  section {
    grid-column: 2 / -1;
    align-self: center;
    justify-self: center;
    max-width: 30em;
    padding-bottom: 10vh;
  }

  h1 {
    margin: 0 0 8px;
    font-size: 32px;
    line-height: 1.25;
  }

  p {
    margin: 0 0 24px;
    font-size: 18px;
    color: var(--muted);
  }
  .from {
    margin: 8px 0 0;
    font-size: 14px;
  }
</style>
