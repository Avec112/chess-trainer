<script lang="ts">
  import { onMount } from "svelte";
  import { engine, fetchEngine, fetchMaia, maia, refreshEngine, refreshMaia } from "./engine.svelte";
  import { takeLostFocus } from "./focus";
  import { text } from "./text";

  interface Props {
    program?: "stockfish" | "maia";
    onfail: (error: unknown) => void;
  }

  const REFRESH_MS = 60_000;

  let { program = "stockfish", onfail }: Props = $props();

  // svelte-ignore state_referenced_locally
  const [download, fetchIt, refreshIt] =
    program === "maia" ? ([maia, fetchMaia, refreshMaia] as const) : ([engine, fetchEngine, refreshEngine] as const);
  // svelte-ignore state_referenced_locally
  const texts = text.downloads[program];

  const isFetching = $derived(download.percent !== null);
  /** The file is fetched, and the app has not said that it is unpacked. */
  const isUnpacking = $derived(download.percent === 100);
  const wait = $derived(download.state?.opensInMinutes ?? null);
  const isClosed = $derived(isFetching || wait !== null);
  const outcome = $derived(
    [download.failure && texts.failures[download.failure], wait !== null && text.engineOpens(wait)].filter(Boolean),
  );

  const refresh = () => refreshIt(onfail);

  // The wait gets shorter while the page is open.
  onMount(() => {
    const timer = setInterval(refresh, REFRESH_MS);
    return () => clearInterval(timer);
  });
</script>

<svelte:window onfocus={refresh} />

{#if download.state}
  <!-- Not disabled, so it keeps the focus. It takes it over from the button that went through the games, if the Engine is gone. -->
  <button aria-disabled={isClosed} {@attach takeLostFocus} onclick={() => isClosed || fetchIt(onfail)}>
    {texts.download(download.state.megabytes)}
  </button>
  <p>{texts.privacy}</p>
  {#if isFetching}
    <div class="working">
      <progress
        aria-label={isUnpacking ? texts.unpacking : texts.downloading}
        max="100"
        value={download.percent}
      ></progress>
      <span aria-hidden="true">{isUnpacking ? texts.unpacking : `${download.percent}%`}</span>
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
