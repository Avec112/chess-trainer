<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import Accounts from "./Accounts.svelte";
  import PageLink from "./PageLink.svelte";
  import { text } from "./text";
  import type { Amount, Level } from "./trainer";

  interface Props {
    soundOn: boolean;
    onsoundchange: (on: boolean) => void;
    level: Level;
    onlevelchange: (level: Level) => void;
    amount: Amount;
    onamountchange: (amount: Amount) => void;
    updateChecksOn: boolean;
    onupdatecheckschange: (on: boolean) => void;
    /** Whether the player came to add an Account. */
    showAccounts: boolean;
    /** Called when the player has confirmed. */
    onreset: () => Promise<void>;
    onfail: (error: unknown) => void;
  }

  let {
    soundOn,
    onsoundchange,
    level,
    onlevelchange,
    amount,
    onamountchange,
    updateChecksOn,
    onupdatecheckschange,
    showAccounts,
    onreset,
    onfail,
  }: Props = $props();

  let confirmation: HTMLDialogElement;
  let wasReset = $state(false);
  let version = $state("");

  getVersion().then((current) => (version = current), console.error);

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

<section class="page">
  <h1>{text.settings}</h1>

  <label>
    <input type="checkbox" bind:checked={() => soundOn, onsoundchange} />
    {text.sound}
  </label>

  <h2 id="level">{text.level}</h2>
  <p id="level-hint">{text.levelHint}</p>
  <select aria-labelledby="level" aria-describedby="level-hint" bind:value={() => level, onlevelchange}>
    {#each Object.entries(text.levels) as [value, name] (value)}
      <option {value}>{name}</option>
    {/each}
  </select>

  <details class="rating" open={showAccounts}>
    <summary>{text.findLevel}</summary>
    <Accounts {level} hasFocus={showAccounts} {onlevelchange} {onfail} />
    <p>{text.ratingHint}</p>
    <table>
      <thead>
        <tr>{#each text.ratingTable.columns as column (column)}<th scope="col">{column}</th>{/each}</tr>
      </thead>
      <tbody>
        {#each text.ratingTable.rows as [name, ...ratings] (name)}
          <tr>
            <th scope="row">{name}</th>
            {#each ratings as rating, index (index)}<td>{rating}</td>{/each}
          </tr>
        {/each}
      </tbody>
    </table>
    <p>{text.ratingTableHint}</p>
    <PageLink address={text.ratingLink.url} label={text.ratingLink.label} />
  </details>

  <h2 id="amount">{text.amount}</h2>
  <p id="amount-hint">{text.amountHint}</p>
  <select aria-labelledby="amount" aria-describedby="amount-hint" bind:value={() => amount, onamountchange}>
    {#each Object.entries(text.amounts) as [value, name] (value)}
      <option {value}>{name}</option>
    {/each}
  </select>

  <h2>{text.updates}</h2>
  <p>{version && text.currentVersion(version)} {text.updateChecksHint}</p>
  <label>
    <input type="checkbox" bind:checked={() => updateChecksOn, onupdatecheckschange} />
    {text.updateChecks}
  </label>

  <h2>{text.progress}</h2>
  <p>{text.resetHint}</p>
  <button onclick={askToReset}>{text.reset}</button>
  <p role="status">{wasReset ? text.resetDone : ""}</p>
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
  /* The dialog has its own headings and paragraphs. */
  section > h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  section > p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  .rating {
    margin-top: 8px;
    font-size: 14px;
    color: var(--muted);
  }

  .rating p {
    margin: 4px 0 0;
  }

  summary {
    cursor: pointer;
  }

  table {
    margin: 8px 0;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 4px 20px 4px 0;
    text-align: left;
    white-space: nowrap;
    border-bottom: 1px solid var(--surface);
  }

  tbody {
    color: var(--text);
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

  select {
    padding: 8px 12px;
    font: inherit;
    color: inherit;
    background: var(--surface);
    border: 1px solid var(--muted);
    border-radius: 8px;
  }

  section > [role="status"] {
    min-height: 1.5em;
    margin: 8px 0 0;
    color: var(--success);
  }
</style>
