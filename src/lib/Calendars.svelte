<script lang="ts">
  import { DAY, dayAt, timeOf, weekStart } from "./days";
  import { inUse } from "./formats.svelte";
  import { text } from "./text";
  import type { Played, TrainedDay } from "./trainer";

  interface Props {
    /** The oldest first. */
    trainedDays: TrainedDay[];
    played: Played | null;
    today: string;
  }

  let { trainedDays, played, today }: Props = $props();

  const id = $props.id();
  const WEEKS = 26;
  const PERIOD = WEEKS * 7 * DAY;

  /** How many times 26 weeks back. */
  let back = $state(0);

  const now = $derived(timeOf(today));
  const start = $derived(weekStart(now, inUse.formats.firstWeekday) + 7 * DAY - (back + 1) * PERIOD);
  const end = $derived(Math.min(start + PERIOD - DAY, now));
  const days = $derived(Array.from({ length: (end - start) / DAY + 1 }, (_, at) => dayAt(start + at * DAY)));
  const firstDay = $derived([trainedDays[0]?.day, played?.days[0]?.day].filter((day) => day !== undefined).sort()[0]);
  const hasEarlier = $derived(firstDay !== undefined && timeOf(firstDay) < start);

  const isShown = ({ day }: { day: string }) => timeOf(day) >= start && timeOf(day) <= end;
  const trainedNow = $derived(trainedDays.filter(isShown));
  const playedNow = $derived(played?.days.filter(isShown) ?? []);
  const trainedOn = $derived(new Map(trainedNow.map((trained) => [trained.day, trained])));
  const gamesOn = $derived(new Map(playedNow.map(({ day, games }) => [day, games])));
  /** Also the first day and, once it is past, the last: they are only partly fetched. */
  const isUnfetched = (day: string) =>
    played !== null && !gamesOn.has(day) && (day <= played.from || (day >= played.to && played.to < today));
</script>

<div class="controls">
  <!-- Not disabled, so they keep the focus. -->
  <button aria-disabled={!hasEarlier} aria-label={text.earlierWeeks} title={text.earlierWeeks} onclick={() => hasEarlier && back++}>
    <span aria-hidden="true">‹</span>
  </button>
  <button aria-disabled={back === 0} aria-label={text.laterWeeks} title={text.laterWeeks} onclick={() => back > 0 && back--}>
    <span aria-hidden="true">›</span>
  </button>
  <span class="period" role="status">{text.daysFromTo(dayAt(start), dayAt(end))}</span>
</div>
<div class="columns">
  {#if trainedDays.length > 0}
    <section class="box" aria-labelledby="{id}-trained">
      <h2 id="{id}-trained">{text.daysTrained}</h2>
      <p>{text.trainedOnDays(trainedNow.length)}</p>
      <div class="days" aria-hidden="true">
        {#each days as day (day)}
          <span class={{ trained: trainedOn.has(day) }} title={text.trainedOnDay(day, trainedOn.get(day))}></span>
        {/each}
      </div>
      <div class="legend" aria-hidden="true">
        <span><span class="swatch trained"></span>{text.trained}</span>
        <span><span class="swatch"></span>{text.notTrained}</span>
      </div>
      <!-- Hidden and not removed, so that it stays open. -->
      <details hidden={trainedNow.length === 0}>
        <summary>{text.asTable}</summary>
        <table class="numbers">
          <thead>
            <tr>
              <th scope="col">{text.day}</th>
              <th scope="col">{text.lines}</th>
              <th scope="col">{text.snapshots}</th>
              <th scope="col">{text.exercises}</th>
            </tr>
          </thead>
          <tbody>
            {#each trainedNow as { day, lines, snapshots, exercises } (day)}
              <tr>
                <th scope="row">{text.dayName(day)}</th>
                <td>{text.count(lines)}</td>
                <td>{text.count(snapshots)}</td>
                <td>{text.count(exercises)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </details>
    </section>
  {/if}
  {#if played}
    <section class="box" aria-labelledby="{id}-played">
      <h2 id="{id}-played">{text.daysPlayed}</h2>
      <p>{text.playedOnDays(playedNow.length)}</p>
      <div class="days" aria-hidden="true">
        {#each days as day (day)}
          <span
            class={{ played: gamesOn.has(day), unfetched: isUnfetched(day) }}
            title={text.playedOnDay(day, isUnfetched(day) ? null : (gamesOn.get(day) ?? 0))}
          ></span>
        {/each}
      </div>
      <div class="legend">
        <span aria-hidden="true"><span class="swatch played"></span>{text.played}</span>
        <span aria-hidden="true"><span class="swatch"></span>{text.notPlayed}</span>
        {#if days.some(isUnfetched)}<span><span class="swatch unfetched"></span>{text.gamesNotFetched}</span>{/if}
      </div>
      <!-- Hidden and not removed, so that it stays open. -->
      <details hidden={playedNow.length === 0}>
        <summary>{text.asTable}</summary>
        <table class="numbers">
          <thead>
            <tr>
              <th scope="col">{text.day}</th>
              <th scope="col">{text.games}</th>
            </tr>
          </thead>
          <tbody>
            {#each playedNow as { day, games } (day)}
              <tr>
                <th scope="row">{text.dayName(day)}</th>
                <td>{text.count(games)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </details>
    </section>
  {/if}
</div>

<style>
  .controls {
    align-items: center;
    margin: 32px 0 12px;
  }

  button {
    padding: 4px 14px;
  }

  .period,
  p {
    color: var(--muted);
  }

  h2 {
    margin: 0 0 4px;
    font-size: 20px;
  }

  p {
    margin: 0 0 12px;
  }

  .days {
    display: grid;
    grid-template-rows: repeat(7, auto);
    /* As many as WEEKS. */
    grid-template-columns: repeat(26, minmax(0, 1fr));
    grid-auto-flow: column;
    gap: 3px;
    max-width: 520px;
    margin-bottom: 10px;
  }

  details {
    margin-top: 8px;
  }

  summary {
    cursor: pointer;
  }

  .days span {
    aspect-ratio: 1;
    border-radius: 3px;
  }

  .days span,
  .swatch {
    box-sizing: border-box;
    background: var(--empty);
  }

  .days .trained,
  .swatch.trained {
    background: var(--accent);
  }

  .days .played,
  .swatch.played {
    background: var(--won);
  }

  .days .unfetched,
  .swatch.unfetched {
    background: none;
    border: 1px dotted var(--muted);
  }
</style>
