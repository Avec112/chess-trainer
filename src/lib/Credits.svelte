<script lang="ts">
  import { text } from "./text";
  import { openCreditPage } from "./trainer";

  /** The address that could not be opened. */
  let failedAddress = $state<string | null>(null);

  async function open(address: string) {
    failedAddress = null;
    try {
      await openCreditPage(address);
    } catch (error) {
      // Training does not depend on the browser, so only say it here.
      console.error(error);
      failedAddress = address;
    }
  }
</script>

<section class="page">
  <h1>{text.credits}</h1>
  <dl>
    {#each text.creditList as { what, credit, url } (what)}
      <dt>{what}</dt>
      <dd>
        {credit}
        <button class="link" onclick={() => open(url)}>{url}</button>
        {#if failedAddress === url}<p role="alert">{text.browserFailed(url)}</p>{/if}
      </dd>
    {/each}
  </dl>
</section>

<style>
  dl,
  p {
    margin: 0;
  }

  dt {
    margin-top: 20px;
    font-weight: 600;
  }

  dd {
    margin: 0;
    color: var(--muted);
  }

  .link {
    display: block;
  }
</style>
