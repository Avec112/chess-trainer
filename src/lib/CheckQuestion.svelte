<script lang="ts">
  import { untrack } from "svelte";
  import { checkByItself } from "./games.svelte";
  import { text } from "./text";
  import { answerCheckQuestion, type AskedAccount } from "./trainer";

  interface Props {
    question: AskedAccount[];
    /** Called when the answer is stored. */
    onanswered: () => void;
    onfail: (error: unknown) => void;
  }

  let { question, onanswered, onfail }: Props = $props();

  /** The places of the ticked ones. */
  let ticked = $state(untrack(() => question.flatMap(({ isTicked }, index) => (isTicked ? index : []))));

  async function save() {
    try {
      await answerCheckQuestion(ticked.map((index) => question[index].account));
    } catch (error) {
      return onfail(error);
    }
    checkByItself();
    onanswered();
  }
</script>

<div class="box" role="group" aria-labelledby="check-question" aria-describedby="check-question-text">
  <h2 id="check-question">{text.checkQuestion}</h2>
  <p id="check-question-text">{text.checkQuestionText}</p>
  {#each question as { account }, index (index)}
    <label>
      <input type="checkbox" value={index} bind:group={ticked} />
      {text.accountName(account)}
    </label>
  {/each}
  <button onclick={save}>{text.save}</button>
</div>

<style>
  .box {
    margin-bottom: 32px;
  }

  h2 {
    margin: 0 0 4px;
    font-size: 20px;
  }

  p {
    margin: 0 0 12px;
    color: var(--muted);
  }

  label {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 8px;
    cursor: pointer;
    overflow-wrap: anywhere;
  }

  input {
    flex-shrink: 0;
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  button {
    margin-top: 16px;
  }
</style>
