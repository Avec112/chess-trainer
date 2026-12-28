<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import Accounts from "./Accounts.svelte";
  import Board from "./Board.svelte";
  import { engine, refreshEngine, removeEngine, run, setEngineCores } from "./engine.svelte";
  import EngineDownload from "./EngineDownload.svelte";
  import { takeLostFocus } from "./focus";
  import { BOARDS, look, PIECE_SETS, shownMode, THEMES } from "./look.svelte";
  import PageLink from "./PageLink.svelte";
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
    /** Leads back to the Turning Points. `null` unless the player came from there to choose the cores. */
    onturningpoints: (() => void) | null;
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
    onturningpoints,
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
  let wasReset = $state(false);
  let version = $state("");

  getVersion().then((current) => (version = current), console.error);
  refreshEngine((error) => onfail(error));

  function askToReset() {
    wasReset = false;
    confirmation.showModal();
  }

  async function reset() {
    confirmation.close();
    await onreset();
    wasReset = true;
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

<section class="page">
  <h1>{text.settings}</h1>

  <label>
    <input type="checkbox" bind:checked={() => soundOn, onsoundchange} />
    {text.sound}
  </label>

  <h2 id="level">{text.level}</h2>
  <p id="level-hint">{text.levelHint}</p>
  <select aria-labelledby="level" aria-describedby="level-hint" bind:value={() => level, onlevelchange}>
    {#each Object.entries(text.levels) as [value, name] (value)}
      <option {value}>{name}</option>
    {/each}
  </select>

  <details class="rating" open={showAccounts}>
    <summary>{text.findLevel}</summary>
    <Accounts {level} hasFocus={showAccounts} {onlevelchange} {onfail} />
    <p>{text.ratingHint}</p>
    <table>
      <thead>
        <tr>{#each text.ratingTable.columns as column (column)}<th scope="col">{column}</th>{/each}</tr>
      </thead>
      <tbody>
        {#each text.ratingTable.rows as [name, ...ratings] (name)}
          <tr>
            <th scope="row">{name}</th>
            {#each ratings as rating, index (index)}<td>{rating}</td>{/each}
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

  <div class="look">
    <div>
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
      <div class="choices" role="radiogroup" aria-labelledby="theme">
        {#each Object.entries(THEMES) as [theme, name] (theme)}
          <label class="choice">
            <input
              class="visually-hidden"
              type="radio"
              name="theme"
              value={theme}
              checked={look.theme === theme}
              onchange={() => onlookchange({ ...look, theme })}
            />
            <!-- Shows the theme's own colors, whichever theme the page has. -->
            <span class="swatch" data-theme="{theme}-{shownMode()}">
              <b aria-hidden="true">Aa</b>
              <span><i></i><i></i><i></i></span>
            </span>
            {name}
          </label>
        {/each}
      </div>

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

      <h2>{text.updates}</h2>
      <p>{version && text.currentVersion(version)} {text.updateChecksHint}</p>
      <label>
        <input type="checkbox" bind:checked={() => updateChecksOn, onupdatecheckschange} />
        {text.updateChecks}
      </label>

      <!-- Takes the focus when the player comes to change the cores. -->
      <h2 id="engine" tabindex="-1">{text.engine}</h2>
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
          {#if engine.state.steps.length > 1}
            <p id="cores">{text.engineCoresQuestion(engine.state.threads)}</p>
            <div class="cores" role="radiogroup" aria-labelledby="cores" aria-describedby="cores-hint">
              {#each engine.state.steps as step (step)}
                <label>
                  <input
                    type="radio"
                    name="cores"
                    value={step}
                    checked={engine.state.cores === step}
                    onchange={() => setEngineCores(step, onfail)}
                  />
                  <span class="step">{text.engineCores(step)}</span>
                  <span class="time">{text.engineCoresTime(step, engine.state.steps.at(-1)!)}</span>
                </label>
              {/each}
            </div>
            <p id="cores-hint">{text.engineCoresHeat} {run.progress ? text.engineCoresNextGame : ""}</p>
          {:else}
            <p>{text.engineOneCore(engine.state.threads)}</p>
          {/if}
          {#if onturningpoints}
            <p>
              <button class="link" onclick={onturningpoints}>
                <span aria-hidden="true">‹</span>
                {text.backToTurningPoints}
              </button>
            </p>
          {/if}
          <!-- Not disabled, so it keeps the focus. -->
          <button aria-disabled={run.progress !== null} onclick={() => removeEngine(onfail)}>{text.removeEngine}</button>
        {:else}
          <EngineDownload {onfail} />
        {/if}
      {/if}

      <h2>{text.progress}</h2>
      <p>{text.resetHint}</p>
      <button onclick={askToReset}>{text.reset}</button>
      <p role="status">{wasReset ? text.resetDone : ""}</p>
    </div>
    <div class="preview"><Board position={sample} side="white" /></div>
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

<style>
  /* The dialog has its own headings and paragraphs. */
  section h2 {
    margin: 32px 0 4px;
    font-size: 20px;
  }

  section p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  .rating {
    margin-top: 8px;
    font-size: 14px;
    color: var(--muted);
  }

  .rating p {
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
    padding: 4px 20px 4px 0;
    text-align: left;
    white-space: nowrap;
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

  .cores {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }

  .cores .step {
    white-space: nowrap;
  }

  .cores .time {
    color: var(--muted);
  }

  section {
    max-width: none;
  }

  section > :not(.look) {
    max-width: 40em;
  }

  .look {
    display: grid;
    /* The board is as large as in training, see App.svelte, if there is room. */
    grid-template-columns: minmax(200px, 1fr) minmax(0, calc(100vh - 48px - 56px));
    gap: 28px;
  }

  /* Stays in view while the player scrolls. */
  .preview {
    position: sticky;
    top: 0;
    align-self: start;
  }

  .choices {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(88px, 1fr));
    gap: 11px;
    margin-top: 8px;
    /* The page cuts off the outline of a choice at its edge. */
    padding-left: 5px;
  }

  .choice {
    /* Holds the hidden radio button, so focus does not scroll the page away. */
    position: relative;
    flex-direction: column;
    gap: 4px;
    font-size: 14px;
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
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }

  .choice :focus-visible + span {
    outline: 3px solid var(--text);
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
  .swatch {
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

  .swatch span {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .swatch i {
    height: 6px;
    border-radius: 3px;
    background: var(--muted);
  }

  .swatch i:nth-child(2) {
    background: var(--surface);
  }

  .swatch i:last-child {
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

  select {
    padding: 8px 12px;
    font: inherit;
    color: inherit;
    background: var(--surface);
    border: 1px solid var(--muted);
    border-radius: 8px;
  }

  section [role="status"] {
    min-height: 1.5em;
    margin: 8px 0 0;
    color: var(--success);
  }
</style>
