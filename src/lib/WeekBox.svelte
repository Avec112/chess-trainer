<script lang="ts">
  import { tick } from "svelte";
  import { sessionsThisWeek } from "./days";
  import { inUse } from "./formats.svelte";
  import { text } from "./text";
  import type { PlannedDay, TrainedDay } from "./trainer";

  interface Props {
    /** Empty without a plan. */
    plannedDays: PlannedDay[];
    trainedDays: TrainedDay[];
    today: string;
    onsave: (days: PlannedDay[]) => void;
  }

  let { plannedDays, trainedDays, today, onsave }: Props = $props();

  const id = $props.id();
  /** Every half hour, as `18:30`. */
  const TIMES = Array.from(
    { length: 48 },
    (_, half) => `${String(Math.floor(half / 2)).padStart(2, "0")}:${half % 2 === 0 ? "00" : "30"}`,
  );

  let dialog = $state<HTMLDialogElement>();
  /** What the dialog shows, for every day of the week. */
  let rows = $state<{ weekday: number; isPlanned: boolean; time: string | null }[]>([]);

  const firstWeekday = $derived(inUse.formats.firstWeekday);
  /** With the plan for each day that has one, in the order of the region. */
  const week = $derived(
    Array.from({ length: 7 }, (_, at) => {
      const weekday = ((firstWeekday - 1 + at) % 7) + 1;
      return { weekday, planned: plannedDays.find((day) => day.weekday === weekday) };
    }),
  );

  async function open() {
    rows = week.map(({ weekday, planned }) => ({ weekday, isPlanned: !!planned, time: planned?.time ?? null }));
    // The first day gets the focus, so it must be there.
    await tick();
    // The player may have left the page, or pressed twice.
    if (dialog && !dialog.open) dialog.showModal();
  }

  function save() {
    dialog?.close();
    onsave(rows.filter(({ isPlanned }) => isPlanned).map(({ weekday, time }) => ({ weekday, time })));
  }
</script>

<section class="box" aria-labelledby="{id}-week">
  <h2 id="{id}-week">{text.yourWeek}</h2>
  {#if plannedDays.length > 0}
    <p class="sessions">
      {text.sessionsThisWeek(sessionsThisWeek(trainedDays, today, firstWeekday), plannedDays.length)}
    </p>
    <p>{text.planned(week.flatMap(({ planned }) => planned ?? []))}</p>
    <p class="hint">{text.whatIsASession}</p>
  {:else}
    <p>{text.noPlan}</p>
  {/if}
  <!-- The same with and without a plan, so it keeps the focus. -->
  <button onclick={open}>{plannedDays.length > 0 ? text.changePlan : text.makePlan}</button>
</section>

<!-- Outside the box, which changes the color of the buttons in it. -->
<dialog bind:this={dialog} aria-labelledby="{id}-plan">
  <h2 id="{id}-plan">{text.yourWeeklyPlan}</h2>
  <p>{text.planHint}</p>
  <ul>
    {#each rows as row (row.weekday)}
      <li>
        <label><input type="checkbox" bind:checked={row.isPlanned} />{text.weekday(row.weekday)}</label>
        <select aria-label={text.timeOn(row.weekday)} disabled={!row.isPlanned} bind:value={row.time}>
          <option value={null}>{text.noTime}</option>
          {#each TIMES as time (time)}<option value={time}>{inUse.formats.time(time)}</option>{/each}
        </select>
      </li>
    {/each}
  </ul>
  <p>{text.noDaysNoPlan}</p>
  <div class="controls">
    <button onclick={() => dialog?.close()}>{text.cancel}</button>
    <button class="primary" onclick={save}>{text.save}</button>
  </div>
</dialog>

<style>
  .box {
    margin-top: 32px;
  }

  .box h2 {
    margin: 0 0 12px;
    font-size: 24px;
    line-height: 1.25;
  }

  .box p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  .box .sessions {
    margin-bottom: 4px;
    font-size: 18px;
    color: var(--text);
  }

  .hint {
    font-size: 14px;
  }

  /* Tight, so that all seven days and the buttons fit in the smallest window. */
  dialog p {
    margin-bottom: 12px;
  }

  ul {
    margin: 0 0 12px;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 2px 0;
  }

  label {
    display: inline-flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    cursor: pointer;
  }

  input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  select {
    padding-block: 4px;
  }

  select:disabled {
    opacity: 0.45;
  }
</style>
