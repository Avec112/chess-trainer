<!-- Advice for beginners. Each part leads to the page where it can be trained. -->
<script lang="ts">
  import { takeLostFocus } from "./focus";
  import { look } from "./look.svelte";
  import PageLink from "./PageLink.svelte";
  import { text } from "./text";

  interface Props {
    onopen: (page: "openings" | "tactics" | "mate" | "turningPoints") => void;
  }

  let { onopen }: Props = $props();
</script>

<section class="page">
  <h1 tabindex="-1" {@attach takeLostFocus}>{text.basics}</h1>
  <p class="golden">{text.basicsGolden}</p>
  <p>{text.basicsHint}</p>

  <div class="first">
    <div class="box">
      <h2>{text.beforeEveryMove}</h2>
      <ol>
        {#each text.beforeEveryMoveList as question (question)}<li>{question}</li>{/each}
      </ol>
    </div>
    <div class="box">
      <h2>{text.pieceValues}</h2>
      <ul class="values">
        {#each text.pieceValueList as { piece, value } (piece)}
          <li>
            <img src="/pieces/{look.pieces}/{piece}.svg" alt="" />
            <span>{text.pieceKind(piece)}</span>
            <strong>{value}</strong>
          </li>
        {/each}
      </ul>
      <p>{text.kingValue}</p>
    </div>
  </div>
  <div class="parts">
    {#each text.basicsParts as { name, page, points } (name)}
      <div class="box">
        <header>
          <h2>{name}</h2>
          <button class="link" onclick={() => onopen(page)}>{text[page]} <span aria-hidden="true">›</span></button>
        </header>
        <ul>
          {#each points as point (point)}<li>{point}</li>{/each}
        </ul>
      </div>
    {/each}
  </div>

  <h2 class="sources">{text.sources}</h2>
  {#each text.basicsSources as { label, url } (url)}<PageLink address={url} {label} />{/each}
</section>

<style>
  h2 {
    margin: 0;
    font-size: 20px;
  }

  p {
    margin: 0;
    color: var(--muted);
  }

  .golden {
    margin-bottom: 8px;
    font-size: 18px;
    font-weight: 600;
    color: var(--text);
  }

  .first,
  .parts {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
    margin-top: 16px;
  }

  /* Never three beside each other, which would leave the fourth alone. */
  @media (min-width: 1800px) {
    .parts {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }

  ol,
  ul {
    margin: 8px 0 0;
    padding-left: 24px;
  }

  li {
    margin-bottom: 4px;
  }

  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 16px;
  }

  .values {
    display: flex;
    justify-content: space-between;
    max-width: 30em;
    margin: 12px 0;
    padding: 0;
    list-style: none;
  }

  .values li {
    display: flex;
    flex-direction: column;
    align-items: center;
    margin: 0;
  }

  .values img {
    width: 48px;
    height: 48px;
  }

  .values span {
    font-size: 14px;
    color: var(--muted);
  }

  .sources {
    margin-top: 24px;
  }
</style>
