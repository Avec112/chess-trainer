<script lang="ts">
  import { DAY, dayAt } from "./days";
  import RangeTrack from "./RangeTrack.svelte";
  import { changeIn, clockTime, drawn, marks, periodsOf, withChanges, type Period, type Rated } from "./ratingPeriods";
  import { text } from "./text";
  import type { RatingPoint } from "./trainer";

  interface Props {
    /** The oldest first, and at least one. */
    ratings: RatingPoint[];
    beganOn: string;
  }

  let { ratings, beganOn }: Props = $props();

  interface Game extends Rated {
    change: number | null;
  }

  const HEIGHT = 220;
  /** Room for a dot at the left, the ratings at the right, and "You began" and the days around the line. */
  const LEFT = 6;
  const RIGHT = 44;
  const TOP = 22;
  const BOTTOM = 24;
  /** How high the strip below is. */
  const STRIP = 28;
  /** Between two of the horizontal lines. */
  const STEPS = [10, 20, 50, 100, 200, 500, 1000, 2000];

  const dayOf = (time: number) => Math.floor(time / DAY);

  let width = $state(0);
  /** `null` until the player chooses. */
  let chosenPeriod = $state<Period | null>(null);
  /** The first and the last day of a period of the player's own, counted from 1970. */
  let own = $state.raw<{ first: number; last: number } | null>(null);
  /** The game the pointer is at. */
  let hovered = $state.raw<Game | null>(null);
  /** The game chosen with the keys, which is back when the pointer leaves. */
  let chosen = $state.raw<Game | null>(null);

  const games = $derived(
    withChanges(ratings.map(({ at, rating }) => ({ time: clockTime(at), rating }))),
  );
  /** By the clock when the games came, and never before the last of them. */
  const now = $derived.by(() => {
    const last = games[games.length - 1].time;
    const clock = new Date();
    return Math.max(clock.getTime() - clock.getTimezoneOffset() * 60_000, last);
  });
  const periods = $derived(periodsOf(games, now));
  const shown = $derived(
    periods.find(({ period }) => period === (chosenPeriod ?? "month")) ?? periods[periods.length - 1],
  );
  const from = $derived(own ? own.first * DAY : shown.from);
  const to = $derived(own ? Math.min((own.last + 1) * DAY - 1, now) : now);

  /** The strip goes from the day of the first game to today. */
  const stripStart = $derived(dayOf(games[0].time));
  const stripSpan = $derived(dayOf(now) - stripStart);
  const firstAt = $derived(Math.max(dayOf(from) - stripStart, 0));
  const lastAt = $derived(dayOf(to) - stripStart);

  const plot = $derived(Math.max(width - LEFT - RIGHT, 1));
  const chart = $derived(drawn(games, from, to, Math.max(Math.floor(plot / 2), 1)));
  const points = $derived(chart.points);
  let showsTable = $state(false);
  /** Every game in the period, the latest first. Only while they show, since they can be thousands. */
  const listed = $derived(showsTable ? games.filter(({ time }) => time >= from && time <= to).reverse() : []);
  const last = $derived(points.length - 1);
  const hasDots = $derived(points.length * 12 <= plot);
  const pointed = $derived([hovered, chosen].find((game) => game && points.includes(game)) ?? null);
  /** The latest, until the player points at another. */
  const index = $derived(pointed ? points.indexOf(pointed) : last);

  const x = $derived((time: number) => LEFT + (to === from ? plot / 2 : ((time - from) / (to - from)) * plot));

  const onStrip = $derived((time: number) => ((time - stripStart * DAY) / (now - stripStart * DAY)) * plot);
  /** This year may begin before the first game. */
  const shownStart = $derived(onStrip(Math.max(from, stripStart * DAY)));
  /** All the games, as high as the strip whatever they are. */
  const strip = $derived.by(() => {
    const { line } = drawn(games, stripStart * DAY, now, Math.max(Math.floor(plot / 2), 1));
    const ratings = line.map(({ rating }) => rating);
    const [lowest, highest] = [Math.min(...ratings), Math.max(...ratings)];
    const height = (rating: number) => (highest === lowest ? 0.5 : (highest - rating) / (highest - lowest));
    return line
      .map(({ time, rating }) => `${onStrip(time)},${2 + height(rating) * (STRIP - 4)}`)
      .join(" ");
  });

  /** Three to five round ratings around the whole line. */
  const lines = $derived.by(() => {
    const lowest = Math.min(...chart.line.map(({ rating }) => rating));
    const highest = Math.max(...chart.line.map(({ rating }) => rating));
    const step = STEPS.find((step) => Math.ceil(highest / step) - Math.floor(lowest / step) <= 4)!;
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
  const began = $derived(clockTime(`${beganOn}T00:00`));
  const beganLabelFits = $derived(x(began) < width - RIGHT - 70);

  const atOf = (time: number) => new Date(time).toISOString().slice(0, 16);
  const pointName = ({ time, rating, change }: Game) => text.ratingAt(atOf(time), rating, change);

  /** Keeps a text below the chart inside it. */
  const anchorAt = (at: number) => (at < LEFT + 24 ? "start" : at > LEFT + plot - 10 ? "end" : "middle");

  function point(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (points.length === 0) return;
    const at = event.clientX - event.currentTarget.getBoundingClientRect().left;
    const distance = ({ time }: Rated) => Math.abs(x(time) - at);
    hovered = points.reduce((nearest, other) => (distance(other) < distance(nearest) ? other : nearest));
  }

  function step(event: KeyboardEvent) {
    const to = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: last }[event.key];
    if (to === undefined || points.length === 0) return;
    event.preventDefault();
    hovered = null;
    chosen = points[Math.min(Math.max(to, 0), last)];
  }
</script>

{#snippet changeOf({ change }: Game)}
  {#if change !== null}<span class={["change", { up: change > 0, down: change < 0 }]}>{text.signed(change)}</span>{/if}
{/snippet}

<div
  class="chart"
  role="slider"
  tabindex="0"
  aria-label={text.rating}
  aria-valuemin={0}
  aria-valuemax={Math.max(last, 0)}
  aria-valuenow={Math.max(index, 0)}
  aria-valuetext={points.length > 0 ? pointName(points[index]) : text.noRatingsInPeriod}
  bind:clientWidth={width}
  onpointermove={point}
  onpointerleave={() => (hovered = null)}
  onkeydown={step}
  onblur={() => (chosen = null)}
>
  {#if width > 0}
    <svg {width} height={HEIGHT} aria-hidden="true">
      {#each lines as rating (rating)}
        <line class="round" x1={LEFT} x2={LEFT + plot} y1={y(rating)} y2={y(rating)} />
        <text x={LEFT + plot + 10} y={y(rating)} dy="0.35em">{rating}</text>
      {/each}
      {#each marks(from, to, Math.min(Math.floor(plot / 80), 8)) as { time, unit } (time)}
        <text x={x(time)} y={HEIGHT - 4} text-anchor={anchorAt(x(time))}>{text.markName(atOf(time), unit)}</text>
      {/each}
      {#if began >= from && began <= to}
        <line class="began" x1={x(began)} x2={x(began)} y1={4} y2={HEIGHT - BOTTOM} />
        <text x={x(began) + (beganLabelFits ? 6 : -6)} y={14} text-anchor={beganLabelFits ? "start" : "end"}>
          {text.youBegan}
        </text>
      {/if}
      <polyline points={chart.line.map(({ time, rating }) => `${x(time)},${y(rating)}`).join(" ")} />
      {#each hasDots ? points : points.slice(-1) as game (game)}
        <circle cx={x(game.time)} cy={y(game.rating)} r="3" />
      {/each}
      {#if pointed}
        <line class="pointed" x1={x(pointed.time)} x2={x(pointed.time)} y1={TOP} y2={HEIGHT - BOTTOM} />
        <line class="pointed" x1={LEFT} x2={LEFT + plot} y1={y(pointed.rating)} y2={y(pointed.rating)} />
        <circle class="at" cx={x(pointed.time)} cy={y(pointed.rating)} r="5" />
      {/if}
    </svg>
    {#if pointed}
      <div class={["label", { right: x(pointed.time) < LEFT + plot / 2 }]} style:--room="{RIGHT}px" aria-hidden="true">
        {text.clockName(atOf(pointed.time))}
        <div>
          <strong>{pointed.rating}</strong>
          {@render changeOf(pointed)}
        </div>
      </div>
    {/if}
  {/if}
</div>
{#if stripSpan > 0 && width > 0}
  <div class="strip" role="group" aria-label={text.chooseOwnPeriod} style:width="{plot}px" style:margin-left="{LEFT}px">
    <svg width={plot} height={STRIP} aria-hidden="true">
      <rect x={shownStart} width={onStrip(to) - shownStart} height={STRIP} />
      <polyline points={strip} />
    </svg>
    <!-- As much wider as the handles need to stand right below the ends of the line. -->
    <div class="handles">
      <RangeTrack
        span={stripSpan}
        from={firstAt}
        to={lastAt}
        fromLabel={text.firstDay}
        toLabel={text.lastDay}
        valueText={(at) => text.dayName(dayAt((stripStart + at) * DAY))}
        onfrom={(at) => (own = { first: stripStart + at, last: stripStart + lastAt })}
        onto={(at) => (own = { first: stripStart + firstAt, last: stripStart + at })}
      />
    </div>
    <p aria-live="polite">
      {own ? text.ownPeriod(dayAt(from), dayAt(to), changeIn(games, from, to)) : text.chooseOwnPeriod}
    </p>
  </div>
{/if}
<div class="periods" role="group" aria-label={text.ratingPeriod}>
  {#each periods as { period, change } (period)}
    <button
      aria-pressed={!own && period === shown.period}
      aria-label={text.periodChange(period, change)}
      onclick={() => {
        chosenPeriod = period;
        own = null;
      }}
    >
      {text.shortPeriod(period)}
      <span>{text.signed(change)}</span>
    </button>
  {/each}
</div>
<details bind:open={showsTable}>
  <summary>{text.asTable}</summary>
  <table class="numbers">
    <thead>
      <tr>
        <th scope="col">{text.day}</th>
        <th scope="col">{text.time}</th>
        <th scope="col">{text.rating}</th>
      </tr>
    </thead>
    <tbody>
      {#each listed as game (game)}
        <tr>
          <th scope="row">
            <span class="weekday">{text.shortWeekday(atOf(game.time).slice(0, 10))}</span>
            <span class="date">{text.shortDate(atOf(game.time).slice(0, 10))}</span>
          </th>
          <td>{text.timeName(atOf(game.time).slice(11))}</td>
          <td>{game.rating} {@render changeOf(game)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</details>

<style>
  .chart {
    position: relative;
    height: 220px;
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

  .at {
    fill: var(--background);
    stroke: var(--accent);
    stroke-width: 2;
  }

  .round {
    stroke: color-mix(in srgb, var(--surface), var(--text) 15%);
  }

  .began {
    stroke: var(--muted);
    stroke-dasharray: 4 4;
  }

  .pointed {
    stroke: var(--text);
    stroke-dasharray: 3 3;
  }

  /* On the side away from the pointer, which it must not take. */
  .label {
    position: absolute;
    top: 0;
    left: 0;
    padding: 4px 8px;
    border: 1px solid var(--faded);
    border-radius: 6px;
    background: var(--background);
    font-size: 13px;
    color: var(--muted);
    pointer-events: none;
  }

  .label.right {
    right: var(--room);
    left: auto;
  }

  strong {
    margin-right: 6px;
    color: var(--text);
  }

  .change {
    margin-left: 4px;
    color: var(--muted);
  }

  .up {
    color: var(--success);
  }

  .down {
    color: var(--failure);
  }

  /* Every digit is as wide, and the parts of the day stand below each other. */
  table {
    font-variant-numeric: tabular-nums;
  }

  .weekday,
  .date {
    display: inline-block;
  }

  .weekday {
    width: 2.5em;
  }

  .date {
    width: 6.5em;
    text-align: right;
  }

  .strip {
    margin-top: 8px;
  }

  .strip rect {
    fill: color-mix(in srgb, var(--accent) 22%, transparent);
  }

  .strip polyline {
    stroke: var(--muted);
    stroke-width: 1;
  }

  .handles {
    margin: -4px -9px 0;
  }

  p {
    margin: 0;
    font-size: 14px;
    color: var(--muted);
  }

  .periods {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 8px;
  }

  .periods button {
    display: grid;
    flex: 1 0 auto;
    justify-items: center;
    padding: 4px 8px;
    background: none;
    font-size: 14px;
    color: var(--muted);
  }

  .periods button[aria-pressed="true"] {
    background: var(--background);
    color: var(--text);
  }

  .periods span {
    font-size: 12px;
  }

  details {
    margin-top: 8px;
  }

  summary {
    cursor: pointer;
  }
</style>
