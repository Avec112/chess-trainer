<script lang="ts">
  import { text } from "./text";

  interface Props {
    soundOn: boolean;
    onsoundchange: (on: boolean) => void;
    updateChecksOn: boolean;
    onupdatecheckschange: (on: boolean) => void;
    /** Called when the player has confirmed. */
    onreset: () => Promise<void>;
  }

  let { soundOn, onsoundchange, updateChecksOn, onupdatecheckschange, onreset }: Props = $props();

  let confirmation: HTMLDialogElement;
  let wasReset = $state(false);

  function askToReset() {
    wasReset = false;
    confirmation.showModal();
  }

  async function reset() {
    confirmation.close();
    await onreset();
    wasReset = true;
  }
</script>

<section>
  <h1>{text.settings}</h1>

  <label>
    <input type="checkbox" bind:checked={() => soundOn, onsoundchange} />
    {text.sound}
  </label>

  <h2>{text.updates}</h2>
  <p>{text.updateChecksHint}</p>
  <label>
    <input type="checkbox" bind:checked={() => updateChecksOn, onupdatecheckschange} />
    {text.updateChecks}
  </label>

  <h2>{text.progress}</h2>
  <p>{text.resetHint}</p>
  <button onclick={askToReset}>{text.reset}</button>
  <p role="status">{wasReset ? text.resetDone : ""}</p>

  <h2>{text.credits}</h2>
  <dl>
    {#each text.creditList as { what, credit, url } (what)}
      <dt>{what}</dt>
      <dd>{credit}<br /><span class="url">{url}</span></dd>
    {/each}
  </dl>
</section>

<dialog bind:this={confirmation} aria-labelledby="reset-question">
  <h2 id="reset-question">{text.resetQuestion}</h2>
  <p>{text.resetWarning}</p>
  <div class="controls">
    <!-- The first button gets the focus, so Enter does not reset by accident. -->
    <button onclick={() => confirmation.close()}>{text.cancel}</button>
    <button class="primary" onclick={reset}>{text.resetConfirm}</button>
  </div>
</dialog>

<style>
  section {
    grid-column: 2 / -1;
    max-width: 40em;
    overflow-y: auto;
  }

  h1 {
    margin: 0 0 20px;
    font-size: 32px;
    line-height: 1.25;
  }

  /* The dialog has its own headings and paragraphs. */
  section > h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  section > p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
  }

  input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  section > [role="status"] {
    min-height: 1.5em;
    margin: 8px 0 0;
    color: var(--success);
  }

  dl {
    margin: 0;
  }

  dt {
    margin-top: 12px;
    font-weight: 600;
  }

  dd {
    margin: 0;
    color: var(--muted);
  }

  .url {
    font-size: 13px;
  }
</style>
