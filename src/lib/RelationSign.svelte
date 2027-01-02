<!-- Our own sword and shield. A broken shield means that nothing defends. -->
<script lang="ts">
  interface Props {
    kind: "sword" | "shield" | "broken";
  }

  let { kind }: Props = $props();
</script>

<svg viewBox="0 0 24 24" class={kind} aria-hidden="true">
  {#if kind === "sword"}
    <path d="M21.5 2.5 20.5 8.5 11 18 6 13 15.5 3.5Z" />
    <path d="M3.5 12.5 5.5 10.5 13.5 18.5 11.5 20.5 8.8 17.8 5 21.6 2.4 19 6.2 15.2Z" />
  {:else}
    <path d="M12 1.8 20.5 5V11.5C20.5 16.8 17 20.6 12 22.4 7 20.6 3.5 16.8 3.5 11.5V5Z" />
    {#if kind === "broken"}<path class="crack" d="M12.5 1.5 9.5 8 14.5 11.5 10 16 12.5 22.5" />{/if}
  {/if}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  path {
    stroke: #fff;
    stroke-width: 1.2;
    stroke-linejoin: round;
  }

  .sword path,
  .broken path {
    fill: #c22f22;
  }

  .shield path {
    fill: #2265b5;
  }

  .broken .crack {
    fill: none;
    stroke-width: 3;
  }
</style>
