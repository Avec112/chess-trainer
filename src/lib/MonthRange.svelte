<script lang="ts">
  import RangeTrack from "./RangeTrack.svelte";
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
</script>

<div class="period">
  <RangeTrack
    {span}
    from={fromAt}
    to={toAt}
    {disabled}
    fromLabel={text.periodFrom}
    toLabel={text.periodTo}
    valueText={(at) => text.monthName(monthAt(at))}
    onfrom={(at) => (chosenFrom = at === 0 ? null : monthAt(at))}
    onto={(at) => (chosenTo = at === span ? null : monthAt(at))}
    onchange={() => onchange(chosenFrom, chosenTo)}
  />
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
</style>
