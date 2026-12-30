<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import Credits from "./Credits.svelte";
  import { news } from "./news";
  import PageLink from "./PageLink.svelte";
  import { text } from "./text";

  let version = $state("");

  getVersion().then((current) => (version = current), console.error);
</script>

<section class="page">
  <h1>{text.aboutTitle}</h1>
  <div class="columns">
    <div class="box">
      <h2>{text.whatIsNew}</h2>
      {#each news as { version, points } (version)}
        <h3>{version}</h3>
        <ul>
          {#each points as point (point)}<li>{point}</li>{/each}
        </ul>
      {/each}
    </div>
    <div class="beside">
      <div class="box">
        <h2>{text.versionAndLicense}</h2>
        <p>{version && text.currentVersion(version)} {text.madeBy}</p>
        <PageLink address={text.homePage} />
        <p class="license">{text.license.terms}</p>
        <PageLink address={text.license.url} />
      </div>
      <div class="box"><Credits /></div>
    </div>
  </div>
</section>

<style>
  .beside {
    display: grid;
    gap: 16px;
    align-content: start;
  }

  h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  h3 {
    margin: 12px 0 0;
    font-size: 16px;
  }

  p {
    margin: 0;
  }

  .license {
    margin-top: 12px;
  }

  p,
  ul {
    color: var(--muted);
  }

  ul {
    margin: 4px 0 0;
    padding-left: 20px;
  }
</style>
