<script lang="ts">
  import { text } from "./text";
  import { chooseFocus, forgetFocus, MOST_CHOSEN, type FocusChoices, type FocusItem, type TrainedIn } from "./trainer";

  interface Props {
    what: TrainedIn;
    choices: FocusChoices;
    /** Makes a change, and then asks for the Focus again. */
    onchange: (change: () => Promise<unknown>) => void;
  }

  let { what, choices, onchange }: Props = $props();

  const id = $props.id();
  const item = $derived<FocusItem>(what.kind === "opening" ? { kind: "opening", id: what.id } : what);

  const isChosen = $derived(
    choices.chosen.some((other) =>
      other.kind === "opening"
        ? what.kind === "opening" && other.id === what.id
        : what.kind === "motif" && other.motif === what.motif,
    ),
  );
  const isFull = $derived(!isChosen && choices.chosen.length >= MOST_CHOSEN);

  const label = $derived(isChosen ? text.removeFromFocus : text.addThisToFocus);

  function press() {
    if (isFull) return;
    // Refused if three were chosen elsewhere. The page then shows them as full when it has asked again.
    onchange(() => (isChosen ? forgetFocus(item) : chooseFocus(item)));
  }
</script>

<span class="focus">
  <!-- One button for both, and not disabled, so it keeps the focus. -->
  <button aria-label={text.focusButton(label, what)} aria-disabled={isFull} aria-describedby={id} onclick={press}>
    {label}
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
