<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import Accounts from "./Accounts.svelte";
  import Board from "./Board.svelte";
  import { engine, maia, refreshEngine, refreshMaia, removeEngine, removeMaia, run } from "./engine.svelte";
  import EngineCores from "./EngineCores.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import { takeLostFocus } from "./focus";
  import LevelHelp from "./LevelHelp.svelte";
  import LevelName from "./LevelName.svelte";
  import LevelPicker from "./LevelPicker.svelte";
  import { BOARDS, look, PIECE_SETS, shownMode, THEMES } from "./look.svelte";
  import PageLink from "./PageLink.svelte";
  import RegionPicker from "./RegionPicker.svelte";
  import { text } from "./text";
  import type { Amount, Level, Look, Piece, Position } from "./trainer";

  interface Props {
    soundOn: boolean;
    onsoundchange: (on: boolean) => void;
    onlookchange: (look: Look) => void;
    level: Level;
    onlevelchange: (level: Level) => void;
    amount: Amount;
    onamountchange: (amount: Amount) => void;
    updateChecksOn: boolean;
    onupdatecheckschange: (on: boolean) => void;
    /** Whether the player came to add an Account. */
    showAccounts: boolean;
    /** Called when the player has confirmed. */
    onreset: () => Promise<void>;
    onfail: (error: unknown) => void;
  }

  let {
    soundOn,
    onsoundchange,
    onlookchange,
    level,
    onlevelchange,
    amount,
    onamountchange,
    updateChecksOn,
    onupdatecheckschange,
    showAccounts,
    onreset,
    onfail,
  }: Props = $props();

  /** Shows the chosen look: the Italian Game, from a8 to h1, with White's pieces in capitals. */
  const SAMPLE = "r.bqkbnr" + "pppp.ppp" + "..n....." + "....p..." + "..B.P..." + ".....N.." + "PPPP.PPP" + "RNBQK..R";
  const sample: Position = {
    pieces: [...SAMPLE].flatMap((letter, index) =>
      letter === "."
        ? []
        : {
            piece: ((letter < "a" ? "w" : "b") + letter.toUpperCase()) as Piece,
            square: "abcdefgh"[index % 8] + (8 - Math.floor(index / 8)),
          },
    ),
    lastMove: { san: "Bc4", from: "f1", to: "c4", explanation: "" },
  };

  let confirmation: HTMLDialogElement;
  let engineConfirmation: HTMLDialogElement;
  let maiaConfirmation: HTMLDialogElement;
  let wasReset = $state(false);
  let version = $state("");

  getVersion().then((current) => (version = current), console.error);
  refreshEngine((error) => onfail(error));
  refreshMaia((error) => onfail(error));

  function askToReset() {
    wasReset = false;
    confirmation.showModal();
  }

  async function reset() {
    confirmation.close();
    await onreset();
    wasReset = true;
  }

  function confirmRemoveEngine() {
    engineConfirmation.close();
    removeEngine(onfail);
  }

  /** The wait is shorter than when the page was opened. */
  async function askToRemoveEngine() {
    await refreshEngine(onfail);
    engineConfirmation.showModal();
  }

  async function askToRemoveMaia() {
    await refreshMaia(onfail);
    maiaConfirmation.showModal();
  }

  function confirmRemoveMaia() {
    maiaConfirmation.close();
    removeMaia(onfail);
  }
</script>

{#snippet choice(group: "board" | "pieces", value: string, name: string, shown: Pick<Look, "pieces" | "board"> & { light: string; dark: string })}
  <label class="choice" style:--light={shown.light} style:--dark={shown.dark}>
    <input
      class="visually-hidden"
      type="radio"
      name={group}
      {value}
      checked={look[group] === value}
      onchange={() => onlookchange({ ...look, [group]: value })}
    />
    <span class="squares">
      <img src="/pieces/{shown.pieces}/wK.svg" alt="" />
      <img src="/pieces/{shown.pieces}/bN.svg" alt="" />
    </span>
    {name}
  </label>
{/snippet}

<!-- Dark and light each have a theme of their own. -->
{#snippet themes(mode: "dark" | "light")}
  <h3 id="{mode}-theme">{text.themeWhen[mode]}</h3>
  <div class="choices themes" role="radiogroup" aria-labelledby="{mode}-theme">
    {#each Object.entries(THEMES) as [theme, name] (theme)}
      <label class="choice">
        <input
          class="visually-hidden"
          type="radio"
          name="{mode}-theme"
          value={theme}
          checked={look[`${mode}Theme`] === theme}
          onchange={() => onlookchange({ ...look, [`${mode}Theme`]: theme })}
        />
        <!-- Shows the theme's own colors, whichever theme the page has. -->
        <span class="sample" data-theme="{theme}-{mode}">
          <b aria-hidden="true">Aa</b>
          <span><i></i><i></i><i></i></span>
        </span>
        {name}
      </label>
    {/each}
  </div>
{/snippet}

<section class="page">
  <h1>{text.settings}</h1>

  <label>
    <input type="checkbox" bind:checked={() => soundOn, onsoundchange} />
    {text.sound}
  </label>

  <div class="columns">
    <div class="box">
      <h2>{text.level}</h2>
      <p id="level-hint">{text.levelHint}</p>
      <LevelPicker {level} {onlevelchange} describedBy="level-hint" />
      <p class="levels">{text.levelOption(text.levelNames[level], text.levelRatings[level])}</p>
      <p class="levels"><LevelHelp /></p>

      <details class="help" open={showAccounts}>
        <summary>{text.findLevel}</summary>
        <Accounts {level} hasFocus={showAccounts} {onlevelchange} {onfail} />
        <p>{text.ratingHint}</p>
        <table>
          <thead>
            <tr>{#each text.ratingTable.columns as column (column)}<th scope="col">{column}</th>{/each}</tr>
          </thead>
          <tbody>
            {#each (Object.keys(text.levelNames) as Level[]) as row (row)}
              <tr>
                <th scope="row"><LevelName level={row} /></th>
                {#each [text.levelRatings[row], ...text.ratingTable.rows[row]] as rating, index (index)}<td>{rating}</td>{/each}
              </tr>
            {/each}
          </tbody>
        </table>
        <p>{text.ratingTableHint}</p>
        <PageLink address={text.ratingLink.url} label={text.ratingLink.label} />
      </details>

      <h2 id="amount">{text.amount}</h2>
      <p id="amount-hint">{text.amountHint}</p>
      <select aria-labelledby="amount" aria-describedby="amount-hint" bind:value={() => amount, onamountchange}>
        {#each Object.entries(text.amounts) as [value, name] (value)}
          <option {value}>{name}</option>
        {/each}
      </select>
    </div>

    <div class="box">
      <h2 id="theme">{text.theme}</h2>
      <p>{text.themeHint}</p>
      <div class="modes" role="radiogroup" aria-label={text.mode}>
        {#each Object.entries(text.modes) as [mode, name] (mode)}
          <label>
            <input
              class="visually-hidden"
              type="radio"
              name="mode"
              value={mode}
              checked={look.mode === mode}
              onchange={() => onlookchange({ ...look, mode })}
            />
            {name}
          </label>
        {/each}
      </div>
      <p class="system" aria-live="polite">{look.mode === "system" ? text.followsSystem(shownMode()) : ""}</p>
      {@render themes("dark")}
      {@render themes("light")}
    </div>

    <div class="box look">
      <div>
        <h2 id="board">{text.boardColors}</h2>
        <div class="choices" role="radiogroup" aria-labelledby="board">
          {#each Object.entries(BOARDS) as [board, { name, light, dark }] (board)}
            {@render choice("board", board, name, { pieces: look.pieces, board, light, dark })}
          {/each}
        </div>

        <h2 id="pieces">{text.pieceSet}</h2>
        <div class="choices" role="radiogroup" aria-labelledby="pieces">
          {#each Object.entries(PIECE_SETS) as [pieces, name] (pieces)}
            {@render choice("pieces", pieces, name, { ...BOARDS[look.board], pieces, board: look.board })}
          {/each}
        </div>
      </div>
      <div class="preview"><Board position={sample} side="white" /></div>
    </div>

    <div class="columns rest">
      <div class="box engine">
        <h2>{text.engine}</h2>
        <p>{text.engineHint}</p>
        {#if engine.state && !engine.state.available}
          <p>{text.engineUnavailable}</p>
        {:else if engine.state}
          <!-- Takes over the focus from the button that is gone when the Engine is fetched or removed. -->
          {#key engine.state.installed}
            <p tabindex="-1" {@attach takeLostFocus}>
              {engine.state.installed ? text.engineInstalled : text.engineNotInstalled}
              {engine.state.installed && run.progress ? text.engineBusy : ""}
            </p>
          {/key}
          {#if engine.state.installed}
            <EngineCores {onfail} />
            <!-- Not disabled, so it keeps the focus. -->
            <button aria-disabled={run.progress !== null} onclick={() => run.progress || askToRemoveEngine()}>{text.removeEngine}</button>
          {:else}
            <EngineDownload {onfail} />
          {/if}
        {/if}
      </div>
      <div class="box">
        <h2>{text.maia}</h2>
        <p>{text.maiaHint}</p>
        {#if maia.state}
          {#key maia.state.installed}
            <p tabindex="-1" {@attach takeLostFocus}>{maia.state.installed ? text.maiaInstalled : text.maiaNotInstalled}</p>
          {/key}
          {#if maia.state.installed}
            <button onclick={askToRemoveMaia}>{text.removeMaia}</button>
          {:else}
            <EngineDownload program="maia" {onfail} />
          {/if}
        {/if}
      </div>
      <div class="box">
        <h2>{text.updates}</h2>
        <p>{version && text.currentVersion(version)} {text.updateChecksHint()}</p>
        <label>
          <input type="checkbox" bind:checked={() => updateChecksOn, onupdatecheckschange} />
          {text.updateChecks}
        </label>
      </div>
      <RegionPicker {onfail} />
      <div class="box">
        <h2>{text.progress}</h2>
        <p>{text.resetHint}</p>
        <button onclick={askToReset}>{text.reset}</button>
        <p role="status">{wasReset ? text.resetDone : ""}</p>
      </div>
    </div>
  </div>
</section>

<dialog bind:this={confirmation} aria-labelledby="reset-question">
  <h2 id="reset-question">{text.resetQuestion}</h2>
  <p>{text.resetWarning}</p>
  <div class="controls">
    <!-- The first button gets the focus, so Enter does not reset by accident. -->
    <button onclick={() => confirmation.close()}>{text.cancel}</button>
    <button class="primary" onclick={reset}>{text.resetConfirm}</button>
  </div>
</dialog>

<dialog bind:this={engineConfirmation} aria-labelledby="remove-engine-question">
  <h2 id="remove-engine-question">{text.removeEngineQuestion}</h2>
  <p>
    {engine.state && text.removeEngineWarning(engine.state.megabytes)}
    {engine.state?.opensInMinutes ? text.cannotDownloadYet(engine.state.opensInMinutes) : ""}
  </p>
  <div class="controls">
    <!-- The first button gets the focus, so Enter does not remove it by accident. -->
    <button onclick={() => engineConfirmation.close()}>{text.cancel}</button>
    <button class="primary" onclick={confirmRemoveEngine}>{text.removeEngineConfirm}</button>
  </div>
</dialog>

<dialog bind:this={maiaConfirmation} aria-labelledby="remove-maia-question">
  <h2 id="remove-maia-question">{text.removeMaiaQuestion}</h2>
  <p>
    {maia.state && text.removeMaiaWarning(maia.state.megabytes)}
    {maia.state?.opensInMinutes ? text.cannotDownloadYet(maia.state.opensInMinutes) : ""}
  </p>
  <div class="controls">
    <button onclick={() => maiaConfirmation.close()}>{text.cancel}</button>
    <button class="primary" onclick={confirmRemoveMaia}>{text.removeMaiaConfirm}</button>
  </div>
</dialog>

<style>
  /* The dialog has its own headings and paragraphs. */
  section h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  section h3 {
    margin: 12px 0 0;
    font-size: 16px;
  }

  section p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  section .levels {
    margin: 8px 0 0;
  }

  .help {
    margin-top: 8px;
    font-size: 14px;
    color: var(--muted);
  }

  .help p {
    margin: 4px 0 0;
  }

  summary {
    cursor: pointer;
  }

  table {
    margin: 8px 0;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 4px 16px 4px 0;
    text-align: left;
    vertical-align: top;
    border-bottom: 1px solid var(--surface);
  }

  tbody {
    color: var(--text);
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
  }

  .columns {
    margin-top: 16px;
  }

  .rest {
    margin: 0;
  }

  /* The board shows what is chosen beside it, and is never higher than that. */
  .look {
    display: grid;
    grid-template-columns: minmax(0, 1fr) min(54%, 504px);
    gap: 16px;
    align-items: start;
  }

  /* Stays in view while the player scrolls through the choices, but never leaves the box. */
  .preview {
    position: sticky;
    top: 0;
  }

  section .look h2:first-child {
    margin-top: 0;
  }

  @media (min-width: 1200px) {
    .look,
    .rest {
      grid-column: 1 / -1;
    }

    .engine {
      grid-row: span 3;
    }
  }

  @media (min-width: 2200px) {
    .look,
    .rest {
      grid-column: auto;
    }

    .rest {
      grid-template-columns: minmax(0, 1fr);
      align-content: start;
    }

    .engine {
      grid-row: auto;
    }
  }

  .choices {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(88px, 1fr));
    gap: 11px;
    margin-top: 8px;
    /* The page cuts off the outline of a choice at its edge. */
    padding-left: 5px;
  }

  /* At most eight beside each other, so that the choices are not lower than the board. */
  .look .choices {
    grid-template-columns: repeat(auto-fill, minmax(max(88px, (100% - 7 * 11px) / 8), 1fr));
  }

  /* All five beside each other. */
  .themes {
    grid-template-columns: repeat(5, minmax(0, 110px));
  }

  .choice {
    /* Holds the hidden radio button, so focus does not scroll the page away. */
    position: relative;
    flex-direction: column;
    gap: 4px;
    font-size: 14px;
    /* The page's colors, also around a sample that shows another theme. */
    --chosen: var(--accent);
    --focused: var(--text);
  }

  .squares {
    display: flex;
    border-radius: 6px;
    overflow: hidden;
    background: linear-gradient(90deg, var(--dark) 50%, var(--light) 50%);
  }

  .squares img {
    box-sizing: border-box;
    width: 44px;
    height: 44px;
    padding: 2px;
  }

  .choice:has(:checked) {
    font-weight: 600;
  }

  .choice :checked + span {
    outline: 3px solid var(--chosen);
    outline-offset: 2px;
  }

  .choice :focus-visible + span {
    outline: 3px solid var(--focused);
    outline-offset: 2px;
  }

  .modes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .modes label {
    /* Holds the hidden radio button, as a choice does. */
    position: relative;
    padding: 10px 16px;
    border-radius: 8px;
    background: var(--surface);
  }

  .modes label:has(:checked) {
    font-weight: 600;
    box-shadow: inset 0 0 0 2px var(--accent);
  }

  .modes label:has(:focus-visible) {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }

  section .system {
    min-height: 1.5em;
    margin: 8px 0 0;
    font-size: 14px;
  }

  /* A small page in the theme: text, a muted line, a surface and the accent. */
  .sample {
    align-self: stretch;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 60px;
    padding: 0 8px;
    border: 1px solid var(--faded);
    border-radius: 6px;
    font-size: 20px;
    color: var(--text);
    background: var(--background);
  }

  .sample span {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .sample i {
    height: 6px;
    border-radius: 3px;
    background: var(--muted);
  }

  .sample i:nth-child(2) {
    background: var(--surface);
  }

  .sample i:last-child {
    width: 60%;
    height: 10px;
    border-radius: 5px;
    background: var(--accent);
  }

  input[type="checkbox"] {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  section [role="status"] {
    min-height: 1.5em;
    margin: 8px 0 0;
    color: var(--success);
  }
</style>
