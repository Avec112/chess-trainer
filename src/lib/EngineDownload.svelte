<script lang="ts">
  import { onMount } from "svelte";
  import { engine, fetchEngine, refreshEngine } from "./engine.svelte";
  import { takeLostFocus } from "./focus";
  import { text } from "./text";

  interface Props {
    onfail: (error: unknown) => void;
  }

  const REFRESH_MS = 60_000;

  let { onfail }: Props = $props();

  const isFetching = $derived(engine.percent !== null);
  /** The file is fetched, and the app has not said that it is unpacked. */
  const isUnpacking = $derived(engine.percent === 100);
  const wait = $derived(engine.state?.opensInMinutes ?? null);
  const isClosed = $derived(isFetching || wait !== null);
  const outcome = $derived(
    [engine.failure && text.engineFailures[engine.failure], wait !== null && text.engineOpens(wait)].filter(Boolean),
  );

  const refresh = () => refreshEngine(onfail);

  // The wait gets shorter while the page is open.
  onMount(() => {
    const timer = setInterval(refresh, REFRESH_MS);
    return () => clearInterval(timer);
  });
</script>

<svelte:window onfocus={refresh} />

{#if engine.state}
  <!-- Not disabled, so it keeps the focus. It takes it over from the button that went through the games, if the Engine is gone. -->
  <button aria-disabled={isClosed} {@attach takeLostFocus} onclick={() => isClosed || fetchEngine(onfail)}>
    {text.downloadEngine(engine.state.megabytes)}
  </button>
  <p>{text.enginePrivacy}</p>
  {#if isFetching}
    <div class="working">
      <progress
        aria-label={isUnpacking ? text.unpackingEngine : text.downloadingEngine}
        max="100"
        value={engine.percent}
      ></progress>
      <span aria-hidden="true">{isUnpacking ? text.unpackingEngine : `${engine.percent}%`}</span>
    </div>
  {/if}
  <p role="status">{isFetching ? "" : outcome.join(" ")}</p>
{/if}

<style>
  p {
    margin: 8px 0 0;
    color: var(--muted);
  }

  [role="status"] {
    min-height: 1.5em;
    color: var(--accent);
  }
</style>
