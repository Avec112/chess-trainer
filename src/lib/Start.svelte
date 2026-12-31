<script lang="ts">
  import { tick } from "svelte";
  import CheckQuestion from "./CheckQuestion.svelte";
  import Dashboard from "./Dashboard.svelte";
  import type { ExerciseRequest } from "./Exercise.svelte";
  import { takeLostFocus } from "./focus";
  import type { SessionRequest } from "./Session.svelte";
  import { text } from "./text";
  import { checkQuestion, type AskedAccount, type OpeningSummary, type StartScreen } from "./trainer";

  interface Props {
    screen: StartScreen;
    openings: OpeningSummary[];
    onstart: (request: SessionRequest) => void;
    onexercises: (request: ExerciseRequest) => void;
    /** Opens the Basics. Only for beginners. */
    onbasics?: () => void;
    onturningpoints: () => void;
    /** Called when the Focus has changed, which can change the Line to learn. */
    onfocuschange: () => void;
    /** Called when the player wants to add an Account. */
    onaccounts: () => void;
    onfail: (error: unknown) => void;
  }

  let {
    screen,
    openings,
    onstart,
    onexercises,
    onbasics,
    onturningpoints,
    onfocuschange,
    onaccounts,
    onfail,
  }: Props = $props();

  let question = $state.raw<AskedAccount[] | null>(null);
  let heading = $state<HTMLElement>();

  checkQuestion().then((asked) => (question = asked), (error) => onfail(error));

  async function removeQuestion() {
    question = null;
    // The button that had the focus is gone.
    await tick();
    heading?.focus();
  }

  const suggestion = $derived(screen.lineToLearn);
  const isDue = $derived(screen.dueLines + screen.dueExercises > 0);
</script>

<section class="page">
  {#if question}<CheckQuestion {question} onanswered={removeQuestion} {onfail} />{/if}
  {#if isDue}
    <h1
      tabindex="-1"
      bind:this={heading}
      {@attach takeLostFocus}
    >
      {text.dueCount(screen.dueLines, screen.dueExercises)}
    </h1>
    <p>{text.dueHint(screen.dueLines, screen.dueExercises)}</p>
  {:else if screen.learnedLines === 0}
    <h1 tabindex="-1" bind:this={heading} {@attach takeLostFocus}>{text.welcome}</h1>
    <p>{text.welcomeHint}</p>
  {:else}
    <h1 tabindex="-1" bind:this={heading} {@attach takeLostFocus}>{text.nothingDue}</h1>
    <p>
      {#if screen.nextDueInDays !== null}{text.nextDue(screen.nextDueInDays)}{/if}
      {suggestion ? text.nothingDueHint : text.allLearnedHint}
    </p>
  {/if}
  <div class="controls">
    {#if screen.dueLines > 0}
      <button class="primary" onclick={() => onstart({ kind: "due" })}>{text.practiceDue}</button>
    {/if}
    {#if screen.dueExercises > 0}
      <button
        class={{ primary: screen.dueLines === 0 }}
        onclick={() => onexercises({ motif: null, onlyDue: true, showsExamples: false, canTrain: true })}
      >
        {text.repeatExercises}
      </button>
    {/if}
    {#if suggestion}
      <button
        class={{ primary: !isDue }}
        onclick={() => onstart({ kind: "learn", openingId: suggestion.opening, lineId: suggestion.line })}
      >
        {text.learnNext(suggestion)}
      </button>
    {/if}
    {#if screen.mixedSnapshots}
      <button onclick={() => onstart({ kind: "snapshots", openingId: null })}>{text.mixedSnapshots}</button>
    {/if}
  </div>
  {#if suggestion}<p class="from">{text.suggestedFrom(suggestion.openingName)}</p>{/if}
  {#if onbasics}<button class="link basics" onclick={onbasics}>{text.readBasics}</button>{/if}
  <Dashboard
    {screen}
    {openings}
    {onstart}
    {onexercises}
    {onturningpoints}
    {onfocuschange}
    {onaccounts}
    onkept={() => (question = null)}
    {onfail}
  />
</section>

<style>
  section {
    /* Room for the outlines, which would be cut off at the edge. */
    padding-left: 4px;
  }

  .page h1 {
    margin-bottom: 8px;
  }

  p {
    margin: 0 0 24px;
    font-size: 18px;
    color: var(--muted);
  }

  .from {
    margin: 8px 0 0;
    font-size: 14px;
  }

  .basics {
    margin-top: 24px;
  }
</style>
