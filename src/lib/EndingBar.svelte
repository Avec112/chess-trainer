<script module lang="ts">
  export interface Action {
    label: string;
    act: () => void;
  }

  /** That a Line or a game is over, and what the player can do next. */
  export interface Ending {
    title: string;
    /** Whether the player has done well. */
    isGood: boolean;
    /** The main one last. Those between it and the first are left out when there is little room. */
    actions: Action[];
  }
</script>

<script lang="ts">
  import { takeLostFocus } from "./focus";

  let { title, isGood, actions }: Ending = $props();
</script>

<!-- In the row above the board, so that it neither hides the position nor moves the board. -->
<div class={["ending", { good: isGood }]} role="group" aria-label={title}>
  <strong>{title}</strong>
  {#each actions as { label, act }, index (label)}
    {#if index === actions.length - 1}
      <!-- The moves on the board leave the focus nowhere, so Enter goes on. -->
      <button class="main" onclick={act} {@attach takeLostFocus}>{label}</button>
    {:else}
      <button class={{ between: index > 0 }} onclick={act}>{label}</button>
    {/if}
  {/each}
</div>

<style>
  .ending {
    flex: 1 0 auto;
    display: flex;
    align-items: center;
    gap: 6px;
    box-sizing: border-box;
    height: 36px;
    /* Up into the empty space above the row, and a little above the board. */
    margin-top: -12px;
    padding: 0 5px 0 12px;
    border-radius: 8px;
    font-size: 14px;
    white-space: nowrap;
    background: var(--accent);
    color: var(--background);
    animation: arrive 250ms ease-out;
  }

  .good {
    background: var(--success);
  }

  strong {
    flex: 1;
    margin-right: 6px;
    font-size: 15px;
  }

  button {
    padding: 2px 10px;
    border-radius: 6px;
    line-height: 22px;
    color: var(--text);
    background: var(--background);
  }

  .main {
    font-weight: 600;
  }

  button:focus-visible {
    outline-color: var(--background);
  }

  @container taken (max-width: 520px) {
    .between {
      display: none;
    }
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .ending {
      animation: none;
    }
  }
</style>
