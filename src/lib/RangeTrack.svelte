<script lang="ts">
  interface Props {
    /** The handles go from 0 to this. */
    span: number;
    from: number;
    to: number;
    disabled?: boolean;
    fromLabel: string;
    toLabel: string;
    valueText: (at: number) => string;
    /** While a handle moves. */
    onfrom: (at: number) => void;
    onto: (at: number) => void;
    /** When it is let go. */
    onchange?: () => void;
  }

  let { span, from, to, disabled = false, fromLabel, toLabel, valueText, onfrom, onto, onchange }: Props = $props();

  /** Where the handle is, once it is kept from passing the other one. */
  function held(input: HTMLInputElement, least: number, most: number) {
    const at = Math.min(Math.max(input.valueAsNumber, least), most);
    input.value = String(at);
    return at;
  }
</script>

<div class="track">
  <!-- On top when both handles are near the right end, where only this one can move. -->
  <input
    type="range"
    aria-label={fromLabel}
    aria-valuetext={valueText(from)}
    class={{ above: from > span / 2 }}
    max={span}
    value={from}
    {disabled}
    oninput={({ currentTarget }) => onfrom(held(currentTarget, 0, to))}
    {onchange}
  />
  <input
    type="range"
    aria-label={toLabel}
    aria-valuetext={valueText(to)}
    max={span}
    value={to}
    {disabled}
    oninput={({ currentTarget }) => onto(held(currentTarget, from, span))}
    {onchange}
  />
</div>

<style>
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
