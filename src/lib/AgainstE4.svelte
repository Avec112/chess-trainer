<!-- Helps the player choose between the two Openings against 1. e4. -->
<script lang="ts">
  import { text } from "./text";
  import type { AgainstE4 } from "./trainer";

  let dialog: HTMLDialogElement;
</script>

<button class="link" onclick={() => dialog.showModal()}>{text.againstE4Help}</button>

<dialog bind:this={dialog} aria-labelledby="against-e4">
  <h2 id="against-e4">{text.againstE4}</h2>
  <p>{text.againstE4Why}</p>
  {#each Object.entries(text.againstE4Openings) as [value, name] (value)}
    <p><strong>{name}:</strong> {text.againstE4Differences[value as AgainstE4]}</p>
  {/each}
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

  strong {
    color: var(--text);
  }
</style>
