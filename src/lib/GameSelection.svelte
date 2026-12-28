<script lang="ts">
  import MonthRange from "./MonthRange.svelte";
  import { text } from "./text";
  import type { Account, Selection, Speed } from "./trainer";

  interface Props {
    /** All of them, also those that are not ticked. */
    accounts: Account[];
    selection: Selection;
    /** `null` until it is known, and then there is no period to choose. */
    firstMonth: string | null;
    thisMonth: string;
    disabled: boolean;
    onchange: (selection: Selection) => void;
  }

  let { accounts, selection, firstMonth, thisMonth, disabled, onchange }: Props = $props();

  const SPEEDS = Object.keys(text.speeds) as Speed[];

  /** A stored month counts in a run also when there is no slider to show it on. */
  const isStored = $derived(selection.fromMonth !== null || selection.toMonth !== null);

  const isTicked = ({ site, username }: Account) =>
    selection.accounts.some((ticked) => ticked.site === site && ticked.username === username);

  function tickAccount(account: Account, on: boolean) {
    onchange({ ...selection, accounts: accounts.filter((other) => (other === account ? on : isTicked(other))) });
  }

  function tickSpeed(speed: Speed, on: boolean) {
    const speeds = SPEEDS.filter((other) => (other === speed ? on : selection.speeds.includes(other)));
    onchange({ ...selection, speeds });
  }
</script>

<fieldset {disabled}>
  <legend>{text.whichGames}</legend>

  <div class="group" role="group" aria-labelledby="selection-accounts">
    <span id="selection-accounts">{text.selectionAccounts}</span>
    <div class="choices">
      {#each accounts as account (`${account.site} ${account.username}`)}
        <label>
          <input
            type="checkbox"
            checked={isTicked(account)}
            onchange={({ currentTarget }) => tickAccount(account, currentTarget.checked)}
          />
          {text.accountName(account)}
        </label>
      {/each}
    </div>
  </div>

  <div class="group" role="group" aria-labelledby="selection-speed">
    <span id="selection-speed">{text.selectionSpeed}</span>
    <div class="choices">
      {#each SPEEDS as speed (speed)}
        <label>
          <input
            type="checkbox"
            checked={selection.speeds.includes(speed)}
            onchange={({ currentTarget }) => tickSpeed(speed, currentTarget.checked)}
          />
          {text.speeds[speed]}
        </label>
      {/each}
    </div>
  </div>

  <!-- With no Account ticked and no month stored, there is nothing to say. -->
  {#if firstMonth || isStored || selection.accounts.length > 0}
    <div class="group" role="group" aria-labelledby="selection-period">
      <span id="selection-period">{text.selectionPeriod}</span>
      {#if firstMonth}
        <MonthRange
          first={firstMonth}
          last={thisMonth}
          from={selection.fromMonth}
          to={selection.toMonth}
          {disabled}
          onchange={(fromMonth, toMonth) => onchange({ ...selection, fromMonth, toMonth })}
        />
      {:else}
        <div class="choices">
          {#if isStored}
            <span>{text.period(selection.fromMonth, selection.toMonth)}</span>
          {/if}
          {#if selection.accounts.length > 0}
            <span class="later">{text.periodAfterFirstRun}</span>
          {/if}
        </div>
      {/if}
    </div>
  {/if}
</fieldset>

<style>
  fieldset {
    min-width: 0;
    max-width: 40em;
    margin: 0 0 16px;
    /* Room for the outlines, which the page cuts off at its edge. */
    padding: 0 4px;
    border: 0;
  }

  legend {
    padding: 0;
    font-weight: 600;
  }

  .group {
    display: grid;
    grid-template-columns: 6em minmax(0, 1fr);
    gap: 8px;
    margin-top: 8px;
    font-size: 14px;
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }

  input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  .later {
    color: var(--muted);
  }
</style>
