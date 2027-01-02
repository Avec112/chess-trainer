<!-- Tells what the Levels mean, for the player and for an Opening. -->
<script lang="ts">
  import LevelName from "./LevelName.svelte";
  import PageLink from "./PageLink.svelte";
  import { text } from "./text";
  import type { Level } from "./trainer";

  interface Props {
    /** Shows only a question mark, where there is little room. */
    isShort?: boolean;
  }

  let { isShort = false }: Props = $props();

  let dialog: HTMLDialogElement;
  let heading: HTMLHeadingElement;

  function open() {
    dialog.showModal();
    // Otherwise the link at the bottom gets the focus, and the dialog opens scrolled down to it.
    heading.focus();
  }
</script>

{#if isShort}
  <button class="short" aria-label={text.levelsHelp} title={text.levelsHelp} onclick={open}>?</button>
{:else}
  <button class="link" onclick={open}>{text.levelsHelp}</button>
{/if}

<dialog bind:this={dialog} aria-label={text.levelsHelp}>
  <h2 bind:this={heading} tabindex="-1">{text.levelsHelp}</h2>
  <p>{text.levelsIntro}</p>
  <table>
    <thead>
      <tr>{#each text.levelsColumns as column (column)}<th scope="col">{column}</th>{/each}</tr>
    </thead>
    <tbody>
      {#each Object.keys(text.levelNames) as Level[] as level (level)}
        <tr>
          <th scope="row"><LevelName {level} /></th>
          <td>{text.levelRatings[level]}</td>
          <!-- Without FIDE, which has no numbers below Experienced. -->
          {#each text.ratingTable.rows[level].slice(0, 2) as rating, index (index)}<td>{rating}</td>{/each}
          <td>{text.levelMaiaRatings[level]}</td>
          <td>{text.levelLines[level]}</td>
          <td>{text.levelOpenings[level]}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <p>{text.levelsRatingsNote}</p>
  <div class="source"><PageLink address={text.ratingLink.url} label={text.ratingLink.label} /></div>
  <p>{text.levelsNote}</p>
  <p>{text.levelsMaiaNote}</p>
  <div class="source"><PageLink address={text.levelsMaiaLink.url} label={text.levelsMaiaLink.label} /></div>
  <button onclick={() => dialog.close()}>{text.close}</button>
</dialog>

<style>
  .short {
    width: 28px;
    height: 28px;
    padding: 0;
    border-radius: 50%;
    font-weight: 600;
  }

  dialog {
    max-width: 56em;
  }

  /* Gets the focus when the dialog opens, but is nothing to press. */
  h2:focus {
    outline: none;
  }

  .source {
    margin-bottom: 20px;
  }

  table {
    margin-bottom: 20px;
    border-collapse: collapse;
    font-size: 15px;
  }

  th,
  td {
    padding: 8px 16px 8px 0;
    text-align: left;
    vertical-align: top;
    border-bottom: 1px solid var(--surface);
  }

  thead th {
    color: var(--muted);
  }
</style>
