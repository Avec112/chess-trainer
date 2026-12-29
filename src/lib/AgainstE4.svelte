<script lang="ts">
  import { text } from "./text";
  import type { AgainstE4 } from "./trainer";

  interface Props {
    againstE4: AgainstE4;
    onchange: (opening: AgainstE4) => void;
  }

  let { againstE4, onchange }: Props = $props();

  let dialog: HTMLDialogElement;
</script>

<button class="link" aria-label={text.changeAgainstE4} onclick={() => dialog.showModal()}>{text.change}</button>

<dialog bind:this={dialog} aria-labelledby="against-e4">
  <h2 id="against-e4">{text.againstE4}</h2>
  <p>{text.againstE4Why}</p>
  <div role="radiogroup" aria-labelledby="against-e4">
    {#each Object.entries(text.againstE4Openings) as [value, name] (value)}
      <label>
        <input
          type="radio"
          name="against-e4"
          {value}
          checked={againstE4 === value}
          onchange={() => onchange(value as AgainstE4)}
        />
        <span><strong>{name}</strong><br />{text.againstE4Differences[value as AgainstE4]}</span>
      </label>
    {/each}
  </div>
  <p>{text.againstE4Advice}</p>
  <button onclick={() => dialog.close()}>{text.close}</button>
</dialog>

<style>
  .link {
    align-self: start;
  }

  dialog {
    max-width: 34em;
  }

  label {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin-bottom: 16px;
    cursor: pointer;
  }

  input {
    accent-color: var(--accent);
  }
</style>
