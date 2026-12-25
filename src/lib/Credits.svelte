<script lang="ts">
  import PageLink from "./PageLink.svelte";
  import { text } from "./text";

  let licenses = $state("");

  async function loadLicenses() {
    if (licenses) return;
    try {
      const response = await fetch("/third-party-licenses.txt");
      if (!response.ok) throw new Error(`${response.status}`);
      licenses = await response.text();
    } catch (error) {
      console.error(error);
      licenses = text.licensesFailed;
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
        <PageLink address={url} />
      </dd>
    {/each}
  </dl>
  <details ontoggle={loadLicenses}>
    <summary>{text.thirdPartyLicenses}</summary>
    <pre>{licenses}</pre>
  </details>
</section>

<style>
  dl {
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

  details {
    margin-top: 20px;
  }

  summary {
    font-weight: 600;
    cursor: pointer;
  }

  pre {
    font-size: 13px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    color: var(--muted);
  }
</style>
