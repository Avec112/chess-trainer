<script lang="ts">
  import { tick } from "svelte";
  import { text } from "./text";
  import * as trainer from "./trainer";

  interface Props {
    openings: trainer.OpeningSummary[];
    onchoose: (item: trainer.FocusItem) => void;
    /** Called when the player wants something recommended again. */
    onrecommend: (item: trainer.FocusItem) => void;
    onfail: (error: unknown) => void;
  }

  let { openings, onchoose, onrecommend, onfail }: Props = $props();

  const id = $props.id();

  let dialog = $state<HTMLDialogElement>();
  let select = $state<HTMLSelectElement>();
  let list = $state<HTMLElement>();
  let choices = $state.raw<trainer.FocusChoices>({ chosen: [], turnedDown: [] });

  /** What can be chosen, in the order of the select. */
  const groups = $derived.by((): { label: string; items: { name: string; item: trainer.FocusItem }[] }[] => {
    const chosen = new Set(choices.chosen.map((what) => (what.kind === "opening" ? what.id : what.motif)));
    return [
      ...(Object.keys(text.groups) as trainer.RegisterGroup[]).map((group) => ({
        label: text.groups[group],
        items: openings
          .filter((opening) => opening.group === group && !chosen.has(opening.id))
          .map(({ id, name }) => ({ name, item: { kind: "opening" as const, id } })),
      })),
      {
        label: text.exercises,
        items: (Object.keys(text.motifNames) as trainer.Motif[])
          .filter((motif) => !chosen.has(motif))
          .map((motif) => ({ name: text.motifNames[motif], item: { kind: "motif" as const, motif } })),
      },
    ].filter(({ items }) => items.length > 0);
  });

  export async function open() {
    try {
      choices = await trainer.focus();
    } catch (error) {
      return onfail(error);
    }
    await tick();
    // The player may have left the page, or pressed twice.
    if (dialog && !dialog.open) dialog.showModal();
  }

  function add() {
    const { item } = groups.flatMap(({ items }) => items)[select!.selectedIndex];
    dialog?.close();
    onchoose(item);
  }

  async function recommend(what: trainer.TrainedIn, index: number) {
    choices = { ...choices, turnedDown: choices.turnedDown.filter((it) => it !== what) };
    onrecommend(what.kind === "opening" ? { kind: "opening", id: what.id } : what);
    // The button that had the focus is gone.
    await tick();
    (list?.querySelectorAll("button")[index] ?? select)?.focus();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="{id}-choose">
  <h2 id="{id}-choose">{text.chooseYourself}</h2>
  <select bind:this={select} aria-labelledby="{id}-choose">
    {#each groups as { label, items } (label)}
      <optgroup {label}>
        {#each items as { name, item } (item.kind === "opening" ? item.id : item.motif)}<option>{name}</option>{/each}
      </optgroup>
    {/each}
  </select>
  <div class="controls">
    <button onclick={() => dialog?.close()}>{text.close}</button>
    <button class="primary" onclick={add}>{text.addToFocus}</button>
  </div>
  {#if choices.turnedDown.length > 0}
    <h3>{text.notRecommended}</h3>
    <ul bind:this={list}>
      {#each choices.turnedDown as what, index (what)}
        <li>
          {text.focusName(what)}
          <button aria-label={text.focusButton(text.recommendAgain, what)} onclick={() => recommend(what, index)}>
            {text.recommendAgain}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</dialog>

<style>
  select {
    width: 100%;
    margin: 12px 0 20px;
  }

  h3 {
    margin: 24px 0 4px;
    font-size: 16px;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 6px 0;
  }

  li button {
    flex-shrink: 0;
    padding: 6px 12px;
    font-size: 14px;
  }
</style>
