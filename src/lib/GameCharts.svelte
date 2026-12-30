<script lang="ts">
  import { text } from "./text";
  import type { GameCharts, OpeningInGames, Results } from "./trainer";

  interface Props {
    /** `null` with too few games since the player began. */
    since: GameCharts | null;
    all: GameCharts;
  }

  let { since, all }: Props = $props();

  const id = $props.id();
  /** Fewer losses are a sentence. */
  const FEWEST_LOSSES = 10;
  const RESULTS = ["won", "drawn", "lost"] as const;

  let showsAll = $state(false);

  const charts = $derived(showsAll ? all : (since ?? all));
  const lost = $derived(charts.losses.reduce((sum, { games }) => sum + games, 0));
</script>

{#snippet row(name: string, group: OpeningInGames["group"] | null, results: Results, score: string)}
  <tr>
    <th scope="row">
      {name}
      <!-- Not only the Side, since the same name can be there against different first moves. -->
      {#if group}<span class="group">{text.groups[group]}</span>{/if}
    </th>
    <td class="chart">
      <div class="parts" aria-hidden="true">
        {#each RESULTS.filter((result) => results[result] > 0) as result (result)}
          <span style:flex-grow={results[result]} style:background="var(--{result})"></span>
        {/each}
      </div>
    </td>
    <td class="results">{results.won}–{results.drawn}–{results.lost}</td>
    <td>{score}</td>
  </tr>
{/snippet}

{#if since}
  <div class="controls switch" role="group" aria-label={text.whichGames}>
    <button aria-pressed={!showsAll} onclick={() => (showsAll = false)}>{text.sinceYouBeganShort}</button>
    <button aria-pressed={showsAll} onclick={() => (showsAll = true)}>{text.allGames}</button>
  </div>
{/if}
<div class="columns">
  <section class="box" aria-labelledby="{id}-openings">
    <h2 id="{id}-openings">{since ? text.yourOpenings : text.ofAllGames(text.yourOpenings)}</h2>
    <div class="legend" aria-hidden="true">
      {#each RESULTS as result (result)}
        <span><span class="swatch" style:background="var(--{result})"></span>{text.resultNames[result]}</span>
      {/each}
    </div>
    <table>
      <thead>
        <tr>
          <th scope="col">{text.opening}</th>
          <td class="chart"></td>
          <th scope="col">{text.results}</th>
          <th scope="col">{text.score}</th>
        </tr>
      </thead>
      <tbody>
        {#each charts.openings as { id, name, group, results, scorePercent } (`${id} ${group} ${name}`)}
          {@render row(name, group, results, scorePercent === null ? "–" : `${scorePercent}%`)}
        {/each}
        {#if charts.other}{@render row(text.otherOpenings, null, charts.other, "")}{/if}
      </tbody>
    </table>
    <p>{text.scoreHint}</p>
  </section>
  <section class="box" aria-labelledby="{id}-losses">
    <h2 id="{id}-losses">{since ? text.howYouLose : text.ofAllGames(text.howYouLose)}</h2>
    {#if lost < FEWEST_LOSSES}
      <p>{text.fewLosses(charts.losses)}</p>
    {:else}
      <ul>
        {#each charts.losses as { ending, games } (ending)}
          <li>
            <span>{text.endings[ending]}</span>
            <span class="track" aria-hidden="true">
              <span style:width="{(100 * games) / charts.losses[0].games}%"></span>
            </span>
            <span class="games">{games}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .switch {
    margin-top: 32px;
  }

  .columns {
    margin-top: 16px;
  }

  h2 {
    margin: 0 0 8px;
    font-size: 20px;
  }

  p {
    margin: 12px 0 0;
    font-size: 14px;
    color: var(--muted);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 6px 0 6px 16px;
    font-weight: 400;
    text-align: right;
    white-space: nowrap;
  }

  th:first-child {
    padding-left: 0;
    text-align: left;
    white-space: normal;
  }

  thead > tr > * {
    font-size: 13px;
    color: var(--muted);
  }

  .group {
    display: block;
    font-size: 13px;
    color: var(--muted);
  }

  .chart {
    width: 30%;
  }

  ul {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 10px 16px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
  }

  .track > span {
    display: block;
    height: 14px;
    border-radius: 3px;
    background: var(--lost);
  }

  .games {
    text-align: right;
  }
</style>
