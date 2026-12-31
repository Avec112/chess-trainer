<!-- Lets the player use the formats of another region than the computer's. -->
<script lang="ts">
  import { inUse, useRegion } from "./formats.svelte";
  import { regionName, regions } from "./locale";
  import { text } from "./text";
  import { setChosenRegion } from "./trainer";

  interface Props {
    onfail: (error: unknown) => void;
  }

  let { onfail }: Props = $props();

  const id = $props.id();

  async function choose(region: string) {
    try {
      await setChosenRegion(region);
      useRegion(inUse.system, region);
    } catch (error) {
      onfail(error);
    }
  }
</script>

<div class="box">
  <h2 id="{id}-region">{text.region}</h2>
  <p id="{id}-hint">{text.regionHint}</p>
  <select aria-labelledby="{id}-region" aria-describedby="{id}-hint" bind:value={() => inUse.chosen, choose}>
    <option value="">{text.regionOfComputer(inUse.system ? regionName(inUse.system) : undefined)}</option>
    {#each regions() as { code, name } (code)}
      <option value={code}>{name}</option>
    {/each}
  </select>
  <p role="status">{text.regionGives()}</p>
</div>

<style>
  /* As the other boxes in Settings. */
  h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  select {
    max-width: 100%;
  }

  [role="status"] {
    margin: 8px 0 0;
  }
</style>
