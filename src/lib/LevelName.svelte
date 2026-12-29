<!-- The name of a Level, with the steps and the color it has everywhere. -->
<script lang="ts">
  import { text } from "./text";
  import type { Level } from "./trainer";

  let { level }: { level: Level } = $props();
</script>

<span class={["level", level]}><span class="steps" aria-hidden="true"><i></i><i></i><i></i></span>{text.levelNames[level]}</span>

<style>
  .level {
    white-space: nowrap;
  }

  .beginner {
    color: var(--success);
  }

  .improving {
    color: var(--improving);
  }

  .experienced {
    color: var(--experienced);
  }

  /* One, two or three filled steps, so the Level does not depend on the color. */
  .steps {
    display: inline-flex;
    align-items: flex-end;
    gap: 2px;
    margin-right: 0.45em;
  }

  .steps i {
    box-sizing: border-box;
    width: 5px;
    height: 5px;
    border: 1px solid;
    border-radius: 1px;
  }

  .steps i:nth-child(2) {
    height: 8px;
  }

  .steps i:nth-child(3) {
    height: 11px;
  }

  .steps i:first-child,
  .improving i:nth-child(2),
  .experienced i {
    background: currentColor;
  }
</style>
