<script lang="ts">
  import PageLink from "./PageLink.svelte";
  import { text } from "./text";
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
</style>
