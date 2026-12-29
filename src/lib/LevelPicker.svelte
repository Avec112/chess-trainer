<!-- Changes the player's Level, in the same way everywhere. -->
<script lang="ts">
  import LevelName from "./LevelName.svelte";
  import { text } from "./text";
  import type { Level } from "./trainer";

  interface Props {
    level: Level;
    onlevelchange: (level: Level) => void;
    /** The id of a text that tells what the Level decides. */
    describedBy?: string;
  }

  let { level, onlevelchange, describedBy }: Props = $props();
</script>

<!-- Not radio buttons: the arrow keys move around in the Opening Tree. -->
<div role="group" aria-label={text.level} aria-describedby={describedBy}>
  {#each Object.keys(text.levelNames) as Level[] as name (name)}
    <button aria-pressed={level === name} onclick={() => onlevelchange(name)}><LevelName level={name} /></button>
  {/each}
</div>

<style>
  div {
    display: flex;
    gap: 4px;
  }

  button {
    padding: 8px 12px;
    font-size: 14px;
  }

  [aria-pressed="true"] {
    box-shadow: inset 0 -3px var(--accent);
  }
</style>
