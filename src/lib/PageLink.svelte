<script lang="ts">
  import { text } from "./text";
  import { openTextPage } from "./trainer";

  interface Props {
    /** One of the addresses in our texts. */
    address: string;
    label?: string;
  }

  let { address, label = address }: Props = $props();

  let failed = $state(false);

  async function open() {
    failed = false;
    try {
      await openTextPage(address);
    } catch (error) {
      // Training does not depend on the browser, so only say it here.
      console.error(error);
      failed = true;
    }
  }
</script>

<button class="link" onclick={open}>{label}</button>
{#if failed}<p role="alert">{text.browserFailed(address)}</p>{/if}

<style>
  button {
    display: block;
  }

  p {
    margin: 0;
    color: var(--muted);
  }
</style>
