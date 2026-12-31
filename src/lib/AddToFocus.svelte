<script lang="ts">
  import { text } from "./text";
  import { chooseFocus, forgetFocus, type FocusChoices, type FocusItem } from "./trainer";

  interface Props {
    item: FocusItem;
    choices: FocusChoices;
    /** Makes a change, and then asks for the Focus again. */
    onchange: (change: () => Promise<unknown>) => void;
  }

  let { item, choices, onchange }: Props = $props();

  const id = $props.id();
  const MOST_CHOSEN = 3;

  const isChosen = $derived(
    choices.chosen.some((what) =>
      what.kind === "opening"
        ? item.kind === "opening" && what.id === item.id
        : item.kind === "motif" && what.motif === item.motif,
    ),
  );
  const isFull = $derived(!isChosen && choices.chosen.length >= MOST_CHOSEN);

  function press() {
    if (isFull) return;
    // Refused if three were chosen elsewhere. The page then shows them as full when it has asked again.
    onchange(() => (isChosen ? forgetFocus(item) : chooseFocus(item)));
  }
</script>

<span class="focus">
  <!-- One button for both, and not disabled, so it keeps the focus. -->
  <button aria-disabled={isFull} aria-describedby={id} onclick={press}>
    {isChosen ? text.removeFromFocus : text.addThisToFocus}
  </button>
  <span {id} class={["state", { first: isChosen }]} role="status">
    {isChosen ? text.inFocus : isFull ? text.noRoomInFocus : ""}
  </span>
</span>

<style>
  .focus {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
  }

  .state {
    font-size: 14px;
    color: var(--muted);
  }

  .first {
    order: -1;
  }
</style>
