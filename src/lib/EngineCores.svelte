<script lang="ts">
  import { engine, run, setEngineCores } from "./engine.svelte";
  import { text } from "./text";

  interface Props {
    onfail: (error: unknown) => void;
  }

  let { onfail }: Props = $props();
</script>

<!-- How many cores the Engine may use in a run. Shown one place at a time, under Settings or beside the button that starts a run. -->
{#if engine.state && engine.state.steps.length > 1}
  <p id="cores">{text.engineCoresQuestion(engine.state.threads)}</p>
  <div class="cores" role="radiogroup" aria-labelledby="cores" aria-describedby="cores-hint">
    {#each engine.state.steps as step (step)}
      <label>
        <input
          type="radio"
          name="cores"
          value={step}
          checked={engine.state.cores === step}
          onchange={() => setEngineCores(step, onfail)}
        />
        <span class="step">{text.engineCores(step)}</span>
        <span class="time">{text.engineCoresTime(step, engine.state.steps.at(-1)!)}</span>
      </label>
    {/each}
  </div>
  <p id="cores-hint">{text.engineCoresHeat} {run.progress ? text.engineCoresNextGame : ""}</p>
{:else if engine.state}
  <p>{text.engineOneCore(engine.state.threads)}</p>
{/if}

<style>
  .cores {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
  }

  .step {
    white-space: nowrap;
  }

  .time {
    color: var(--muted);
  }
</style>
