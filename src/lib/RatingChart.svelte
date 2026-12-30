<script lang="ts">
  import { text } from "./text";
  import type { RatingPoint } from "./trainer";

  interface Props {
    /** The oldest first, and at least one. */
    ratings: RatingPoint[];
    /** The day the chart starts until the player asks for all. */
    from: string;
    beganOn: string;
  }

  let { ratings, from, beganOn }: Props = $props();

  const HEIGHT = 180;
  /** Room for the ratings, the days and "You began" around the lines. */
  const LEFT = 40;
  const RIGHT = 8;
  const TOP = 22;
  const BOTTOM = 22;
  /** Between two of the lines. */
  const STEPS = [10, 20, 50, 100, 200, 500, 1000, 2000];

  let width = $state(0);
  let showsAll = $state(false);
  /** The day the player points at. */
  let pointed = $state<string | null>(null);

  const recent = $derived(ratings.filter(({ day }) => day >= from));
  /** Without games in the last months, there is only one chart to show. */
  const hasChoice = $derived(recent.length > 0 && recent.length < ratings.length);
  const points = $derived(hasChoice && !showsAll ? recent : ratings);
  const last = $derived(points.length - 1);
  const pointedAt = $derived(points.findIndex(({ day }) => day === pointed));
  /** The latest, until the player points at another. */
  const index = $derived(pointedAt < 0 ? last : pointedAt);

  /** By UTC, so that summer time moves nothing. */
  const timeOf = (day: string) => Date.UTC(Number(day.slice(0, 4)), Number(day.slice(5, 7)) - 1, Number(day.slice(8)));

  const firstDay = $derived(points[0].day < beganOn ? points[0].day : beganOn);
  const lastDay = $derived(points[last].day > beganOn ? points[last].day : beganOn);
  const x = $derived.by(() => {
    const start = timeOf(firstDay);
    const span = timeOf(lastDay) - start;
    const room = width - LEFT - RIGHT;
    return (day: string) => LEFT + (span === 0 ? room / 2 : ((timeOf(day) - start) / span) * room);
  });

  /** Three or four round ratings around all the points. */
  const lines = $derived.by(() => {
    const lowest = Math.min(...points.map(({ rating }) => rating));
    const highest = Math.max(...points.map(({ rating }) => rating));
    const step = STEPS.find((step) => Math.ceil(highest / step) - Math.floor(lowest / step) <= 3)!;
    let first = Math.floor(lowest / step);
    let end = Math.ceil(highest / step);
    if (first === end) first--;
    if (end - first === 1) end++;
    return Array.from({ length: end - first + 1 }, (_, at) => (first + at) * step);
  });
  const y = $derived.by(() => {
    const [bottom, top] = [lines[0], lines[lines.length - 1]];
    return (rating: number) => TOP + ((top - rating) / (top - bottom)) * (HEIGHT - TOP - BOTTOM);
  });
  const beganLabelFits = $derived(x(beganOn) < width - 80);

  function point(event: PointerEvent & { currentTarget: HTMLElement }) {
    const at = event.clientX - event.currentTarget.getBoundingClientRect().left;
    const distance = ({ day }: RatingPoint) => Math.abs(x(day) - at);
    pointed = points.reduce((nearest, other) => (distance(other) < distance(nearest) ? other : nearest)).day;
  }

  function step(event: KeyboardEvent) {
    const to = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: last }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    pointed = points[Math.min(Math.max(to, 0), last)].day;
  }
</script>

{#if hasChoice}
  <div class="controls" role="group" aria-label={text.ratingPeriod}>
    <button aria-pressed={!showsAll} onclick={() => (showsAll = false)}>{text.ratingsFromBefore}</button>
    <button aria-pressed={showsAll} onclick={() => (showsAll = true)}>{text.allRatings}</button>
  </div>
{/if}
<p aria-hidden="true">{text.ratingOnDay(points[index])}</p>
<div
  class="chart"
  role="slider"
  tabindex="0"
  aria-label={text.rating}
  aria-valuemin={0}
  aria-valuemax={last}
  aria-valuenow={index}
  aria-valuetext={text.ratingOnDay(points[index])}
  bind:clientWidth={width}
  onpointermove={point}
  onpointerleave={({ currentTarget }) => {
    // A day chosen with the keys stays.
    if (document.activeElement !== currentTarget) pointed = null;
  }}
  onkeydown={step}
  onblur={() => (pointed = null)}
>
  {#if width > 0}
    <svg {width} height={HEIGHT} aria-hidden="true">
      {#each lines as rating (rating)}
        <line class="round" x1={LEFT} x2={width - RIGHT} y1={y(rating)} y2={y(rating)} />
        <text x={LEFT - 8} y={y(rating)} dy="0.35em" text-anchor="end">{rating}</text>
      {/each}
      {#if firstDay !== lastDay}
        <text x={LEFT} y={HEIGHT - 4}>{text.dayName(firstDay)}</text>
        <text x={width - RIGHT} y={HEIGHT - 4} text-anchor="end">{text.dayName(lastDay)}</text>
      {/if}
      <line class="began" x1={x(beganOn)} x2={x(beganOn)} y1={4} y2={HEIGHT - BOTTOM} />
      <text x={x(beganOn) + (beganLabelFits ? 6 : -6)} y={14} text-anchor={beganLabelFits ? "start" : "end"}>
        {text.youBegan}
      </text>
      <polyline points={points.map(({ day, rating }) => `${x(day)},${y(rating)}`).join(" ")} />
      {#if pointedAt >= 0}
        <line class="pointed" x1={x(points[index].day)} x2={x(points[index].day)} y1={TOP} y2={HEIGHT - BOTTOM} />
      {/if}
      <circle cx={x(points[last].day)} cy={y(points[last].rating)} r="4" />
    </svg>
  {/if}
</div>
<details>
  <summary>{text.asTable}</summary>
  <table>
    <thead>
      <tr>
        <th scope="col">{text.day}</th>
        <th scope="col">{text.rating}</th>
      </tr>
    </thead>
    <tbody>
      {#each points as { day, rating } (day)}
        <tr>
          <th scope="row">{text.dayName(day)}</th>
          <td>{rating}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</details>

<style>
  .controls {
    margin-bottom: 8px;
  }

  button {
    padding: 6px 12px;
    font-size: 14px;
  }

  button[aria-pressed="true"] {
    background: var(--accent);
    color: var(--background);
  }

  p {
    /* Room for the outline of the chart. */
    margin: 0 0 4px;
    font-size: 14px;
    color: var(--muted);
  }

  .chart {
    height: 180px;
  }

  svg {
    display: block;
  }

  text {
    font-size: 12px;
    fill: var(--muted);
  }

  polyline {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linejoin: round;
  }

  circle {
    fill: var(--accent);
  }

  .round {
    stroke: var(--raised);
  }

  .began {
    stroke: var(--muted);
    stroke-dasharray: 4 4;
  }

  .pointed {
    stroke: var(--text);
  }

  details {
    margin-top: 8px;
  }

  summary {
    cursor: pointer;
  }

  table {
    margin-top: 8px;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 2px 24px 2px 0;
    font-weight: 400;
    text-align: left;
  }

  thead th {
    font-size: 13px;
    color: var(--muted);
  }
</style>
