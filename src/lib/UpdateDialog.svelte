<script lang="ts">
  import { onMount } from "svelte";
  import { points } from "./news";
  import { text } from "./text";
  import { installUpdate, openDownloadPage } from "./updates";

  interface Props {
    version: string;
    /** What is new, as a Markdown list. */
    notes: string | null;
    /** Called when the player does not want the update now, or it failed. */
    onclose: () => void;
  }

  let { version, notes, onclose }: Props = $props();

  let dialog: HTMLDialogElement;
  let step = $state<"offer" | "installing" | "failed">("offer");
  /** The version being installed, even if a newer one is found meanwhile. */
  let installing = $state("");
  /** `null` until the size of the download is known. */
  let percent = $state<number | null>(null);
  let browserFailed = $state(false);

  async function install() {
    step = "installing";
    installing = version;
    try {
      // The app restarts when this succeeds.
      await installUpdate((downloaded) => (percent = downloaded));
    } catch (error) {
      console.error(error);
      step = "failed";
    }
  }

  async function download() {
    browserFailed = false;
    try {
      await openDownloadPage();
    } catch (error) {
      console.error(error);
      browserFailed = true;
    }
  }

  /**
   * Escape must not hide an update that ends with a restart. Nor may a key that
   * is still held down from leaving a session close the offer unseen.
   */
  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && (step === "installing" || event.repeat)) event.preventDefault();
  }

  onMount(() => dialog.showModal());
</script>

<svelte:window {onkeydown} />

<dialog bind:this={dialog} {onclose} aria-labelledby="update-title">
  {#if step === "offer"}
    <h2 id="update-title">{text.updateFound(version)}</h2>
    {#if notes}
      <ul>
        {#each points(notes) as point (point)}<li>{point}</li>{/each}
      </ul>
    {/if}
    <p>{text.updateHint}</p>
    <div class="controls">
      <!-- The first button gets the focus, so Enter does not update by accident. -->
      <button onclick={() => dialog.close()}>{text.updateLater}</button>
      <button class="primary" onclick={install}>{text.updateNow}</button>
    </div>
  {:else if step === "installing"}
    <h2 id="update-title">{text.updating(installing)}</h2>
    <p role="status">{percent === 100 ? text.updateInstalling : text.updateDownloading}</p>
    <progress max="100" value={percent === 100 ? undefined : percent} aria-labelledby="update-title"></progress>
  {:else}
    <h2 id="update-title">{text.updateFailed}</h2>
    <p role="alert">{text.updateFailedHint}</p>
    {#if browserFailed}<p role="alert">{text.downloadPageFailed}</p>{/if}
    <div class="controls">
      <button onclick={() => dialog.close()}>{text.close}</button>
      <button class="primary" onclick={download}>{text.openDownloadPage}</button>
    </div>
  {/if}
</dialog>

<style>
  /* The same size in every step. */
  dialog {
    box-sizing: border-box;
    width: 26em;
  }

  ul {
    margin: 8px 0 16px;
    padding-left: 20px;
  }

  progress {
    width: 100%;
    accent-color: var(--accent);
  }
</style>
