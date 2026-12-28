<script lang="ts">
  import { text } from "./text";

  interface Props {
    /** The months at the ends of the track, written `2024-03`. */
    first: string;
    last: string;
    /** `null` is no limit. A month may be outside the track. */
    from: string | null;
    to: string | null;
    disabled: boolean;
    onchange: (from: string | null, to: string | null) => void;
  }

  let { first, last, from, to, disabled, onchange }: Props = $props();

  /** Months since the year 0. */
  const count = (month: string) => Number(month.slice(0, 4)) * 12 + Number(month.slice(5)) - 1;
  const monthAt = (at: number) => {
    const months = count(first) + at;
    return `${Math.floor(months / 12)}-${String((months % 12) + 1).padStart(2, "0")}`;
  };

  /** What the words say. They follow the handle that is dragged. */
  let chosenFrom = $derived(from);
  let chosenTo = $derived(to);

  const span = $derived(count(last) - count(first));
  const positionOf = (month: string) => Math.min(Math.max(count(month) - count(first), 0), span);
  const fromAt = $derived(positionOf(chosenFrom ?? first));
  const toAt = $derived(positionOf(chosenTo ?? last));

  /** Where the handle is, once it is kept from passing the other one. */
  function held(input: HTMLInputElement, least: number, most: number) {
    const at = Math.min(Math.max(input.valueAsNumber, least), most);
    input.value = String(at);
    return at;
  }
</script>

<div class="period">
  <div class="track">
    <!-- On top when both handles are near the right end, where only this one can move. -->
    <input
      type="range"
      aria-label={text.periodFrom}
      aria-valuetext={text.monthName(monthAt(fromAt))}
      class={{ above: fromAt > span / 2 }}
      max={span}
      value={fromAt}
      {disabled}
      oninput={({ currentTarget }) => {
        const at = held(currentTarget, 0, toAt);
        chosenFrom = at === 0 ? null : monthAt(at);
      }}
      onchange={() => onchange(chosenFrom, chosenTo)}
    />
    <input
      type="range"
      aria-label={text.periodTo}
      aria-valuetext={text.monthName(monthAt(toAt))}
      max={span}
      value={toAt}
      {disabled}
      oninput={({ currentTarget }) => {
        const at = held(currentTarget, fromAt, span);
        chosenTo = at === span ? null : monthAt(at);
      }}
      onchange={() => onchange(chosenFrom, chosenTo)}
    />
  </div>
  <!-- A stored month before the first, or after the last, limits nothing on its own side. -->
  <span>
    {text.period(
      chosenFrom && chosenFrom < first ? null : chosenFrom,
      chosenTo && chosenTo > last ? null : chosenTo,
    )}
  </span>
</div>

<style>
  /* The words have a row of their own, so the track is as wide whatever they say. */
  .period {
    display: grid;
    gap: 4px;
  }

  /* The two inputs lie on top of each other, on one line. */
  .track {
    position: relative;
    height: 24px;
  }

  .track::before {
    content: "";
    position: absolute;
    inset: 10px 0;
    border-radius: 2px;
    background: var(--surface);
  }

  input {
    position: absolute;
    width: 100%;
    height: 100%;
    margin: 0;
    appearance: none;
    background: none;
    /* Only the handles take the pointer, or the upper input would take all of it. */
    pointer-events: none;
  }

  .above {
    z-index: 1;
  }

  input::-webkit-slider-thumb {
    width: 18px;
    height: 18px;
    appearance: none;
    border-radius: 50%;
    background: var(--accent);
    cursor: pointer;
    pointer-events: auto;
  }

  input:disabled::-webkit-slider-thumb {
    opacity: 0.45;
    cursor: default;
  }

  /* Around the handle that the keys move, not around the whole track. */
  input:focus-visible {
    outline: none;
  }

  input:focus-visible::-webkit-slider-thumb {
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }
</style>
