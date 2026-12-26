<script lang="ts">
  import About from "./lib/About.svelte";
  import Browse from "./lib/Browse.svelte";
  import Credits from "./lib/Credits.svelte";
  import Exercise, { type ExerciseRequest } from "./lib/Exercise.svelte";
  import Exercises from "./lib/Exercises.svelte";
  import { news } from "./lib/news";
  import Register from "./lib/Register.svelte";
  import Session, { type SessionRequest } from "./lib/Session.svelte";
  import Settings from "./lib/Settings.svelte";
  import { playSound, type Sound } from "./lib/sound";
  import Start from "./lib/Start.svelte";
  import { text } from "./lib/text";
  import * as trainer from "./lib/trainer";
  import { checkForUpdate, type NewVersion } from "./lib/updates";
  import UpdateDialog from "./lib/UpdateDialog.svelte";
  import YourOpenings from "./lib/YourOpenings.svelte";

  const REFRESH_MS = 60_000;

  let openings = $state.raw<trainer.OpeningSummary[]>([]);
  let screen = $state.raw<trainer.StartScreen | null>(null);
  let soundOn = $state(true);
  let level = $state<trainer.Level>("beginner");
  let amount = $state<trainer.Amount>("follow-level");
  let updateChecksOn = $state(true);
  /** A newer version to tell the player about, when there is no session to interrupt. */
  let newVersion = $state.raw<NewVersion | null>(null);
  /** The version with news the player has not read, if any. */
  let unreadNews = $state<string | null>(null);
  /** A page in the list on the left. `accounts` is the place in Settings where they are added. */
  type Page = "start" | "exercises" | "yourOpenings" | "settings" | "accounts" | "about" | "credits";
  /** What is shown when there is no session. An Opening is being browsed. */
  let place = $state.raw<Page | trainer.Opening>("start");
  const opening = $derived(typeof place === "object" ? place : null);
  const leaveLabel = $derived(
    opening ? text.backToOpening : place === "yourOpenings" ? text.backToYourOpenings : text.backToStart,
  );
  /** The guide to the Opening being browsed. Follows the player's progress. */
  let guide = $state.raw<trainer.Guide | null>(null);
  let lineIndex = $state(0);
  /** The Side listed in the register. Follows the player, who can also choose it there. */
  let openSide = $state<trainer.Side | null>("white");
  /** The session asked for last. A new object starts a new session, also for the same Line. */
  let requestedSession = $state.raw<SessionRequest | null>(null);
  /** The session with Exercises, if there is one. */
  let requestedExercises = $state.raw<ExerciseRequest | null>(null);
  let failure = $state<trainer.Failure | null>(null);
  /** The Opening asked for last, so a slow reply cannot replace a newer choice. */
  let requestedOpening: string | null = null;

  async function refreshProgress() {
    try {
      const browsed = opening?.id;
      const [summaries, startScreen, refreshedGuide] = await Promise.all([
        trainer.openings(),
        trainer.startScreen(),
        browsed ? trainer.guide(browsed) : null,
      ]);
      openings = summaries;
      screen = startScreen;
      if (refreshedGuide && opening?.id === browsed) guide = refreshedGuide;
    } catch (error) {
      fail(error);
    }
  }

  /** The Line to learn next, or the first one when all are learned. */
  function lineToShow({ lines }: trainer.Opening, { learningOrder, lines: progress }: trainer.Guide) {
    const isLeft = (lineId: string) => progress.some(({ id, learned, hasRest }) => id === lineId && (!learned || hasRest));
    const shown = learningOrder.find(isLeft) ?? learningOrder[0];
    return lines.findIndex(({ id }) => id === shown);
  }

  /** Shows an Opening, at one of its Lines if the player searched for it. */
  async function openOpening(id: string, line?: number) {
    requestedOpening = id;
    try {
      const [chosen, chosenGuide] = await Promise.all([trainer.opening(id), trainer.guide(id)]);
      if (requestedOpening !== id) return;
      if (!chosen) throw new Error(`Unknown opening: ${id}`);
      place = chosen;
      guide = chosenGuide;
      openSide = chosen.side;
      lineIndex = line ?? lineToShow(chosen, chosenGuide);
      leaveSession();
    } catch (error) {
      fail(error);
    }
  }

  function open(screen: Page) {
    requestedOpening = null;
    place = screen;
    leaveSession();
    if (screen === "about") markNewsRead();
  }

  async function markNewsRead() {
    if (!unreadNews) return;
    try {
      await trainer.setNewsRead(unreadNews);
      unreadNews = null;
    } catch (error) {
      fail(error);
    }
  }

  async function changeSound(on: boolean) {
    try {
      await trainer.setSoundOn(on);
      soundOn = on;
    } catch (error) {
      fail(error);
    }
  }

  async function changeLevel(chosen: trainer.Level) {
    try {
      await trainer.setLevel(chosen);
      level = chosen;
    } catch (error) {
      fail(error);
    }
    await refreshProgress();
  }

  async function changeAmount(chosen: trainer.Amount) {
    try {
      await trainer.setAmount(chosen);
      amount = chosen;
    } catch (error) {
      fail(error);
    }
    await refreshProgress();
  }

  async function changeUpdateChecks(on: boolean) {
    try {
      await trainer.setUpdateChecksOn(on);
      updateChecksOn = on;
    } catch (error) {
      fail(error);
    }
  }

  async function lookForUpdate() {
    try {
      newVersion = (await checkForUpdate()) ?? newVersion;
    } catch (error) {
      // Training does not depend on updates.
      console.error(error);
    }
  }

  async function resetProgress() {
    try {
      await trainer.resetProgress();
    } catch (error) {
      fail(error);
    }
    await refreshProgress();
  }

  function play(sound: Sound) {
    if (soundOn) playSound(sound);
  }

  function startSession(request: SessionRequest) {
    if ("lineId" in request && request.openingId === opening?.id) {
      lineIndex = opening.lines.findIndex(({ id }) => id === request.lineId);
    }
    requestedSession = request;
  }

  function leaveSession() {
    requestedSession = null;
    requestedExercises = null;
    // A Wrong Move changes the schedule even if the Line was not completed.
    refreshProgress();
  }

  function fail(error: unknown) {
    console.error(error);
    failure = typeof error === "string" && error in text.failures ? (error as trainer.Failure) : "other";
  }

  refreshProgress();
  lookForUpdate();
  trainer.soundOn().then((on) => (soundOn = on), fail);
  trainer.level().then((current) => (level = current), fail);
  trainer.amount().then((current) => (amount = current), fail);
  trainer.newsRead().then((read) => (unreadNews = read === news[0].version ? null : news[0].version), fail);
  trainer.updateChecksOn().then((on) => (updateChecksOn = on), fail);

  // A new day may begin while the app is open, or while the computer sleeps.
  $effect(() => {
    const timer = setInterval(() => {
      refreshProgress();
      lookForUpdate();
    }, REFRESH_MS);
    return () => clearInterval(timer);
  });
</script>

<svelte:window onfocus={refreshProgress} />

{#if failure}
  <p class="failed" role="alert">{text.failures[failure]}</p>
{:else if screen}
  <main>
    <div class="register scrolls">
      <Register
        {openings}
        totalDue={screen.dueLines}
        selected={typeof place === "object" ? { opening: place.id } : place === "accounts" ? "settings" : place}
        {unreadNews}
        bind:openSide
        onselect={openOpening}
        onfail={fail}
        onstartscreen={() => open("start")}
        onexercises={() => open("exercises")}
        onyouropenings={() => open("yourOpenings")}
        onsettings={() => open("settings")}
        onabout={() => open("about")}
        oncredits={() => open("credits")}
      />
    </div>
    {#if requestedSession}
      {#key requestedSession}
        <Session
          request={requestedSession}
          {leaveLabel}
          oncompleted={refreshProgress}
          onstart={startSession}
          onleave={leaveSession}
          onfail={fail}
          onbegun={(side) => (openSide = side)}
          onsound={play}
        />
      {/key}
    {:else if requestedExercises}
      <Exercise request={requestedExercises} onleave={leaveSession} onfail={fail} onsound={play} />
    {:else if opening && guide}
      {#key opening}
        <Browse {opening} {guide} bind:lineIndex onstart={startSession} />
      {/key}
    {:else if place === "exercises"}
      <Exercises onstart={(request) => (requestedExercises = request)} onfail={fail} />
    {:else if place === "yourOpenings"}
      <YourOpenings
        onstart={startSession}
        onopen={(id) => openOpening(id)}
        onaccounts={() => open("accounts")}
        onlookedup={refreshProgress}
        onfail={fail}
      />
    {:else if place === "settings" || place === "accounts"}
      <Settings
        {soundOn}
        onsoundchange={changeSound}
        {level}
        onlevelchange={changeLevel}
        {amount}
        onamountchange={changeAmount}
        {updateChecksOn}
        onupdatecheckschange={changeUpdateChecks}
        showAccounts={place === "accounts"}
        onreset={resetProgress}
        onfail={fail}
      />
    {:else if place === "about"}
      <About />
    {:else if place === "credits"}
      <Credits />
    {:else}
      <Start {screen} onstart={startSession} />
    {/if}
  </main>
  {#if newVersion && !requestedSession && !requestedExercises}
    <UpdateDialog {...newVersion} onclose={() => (newVersion = null)} />
  {/if}
{/if}

<style>
  main {
    box-sizing: border-box;
    display: grid;
    /* The board is as wide as it is high, with 28px above and below it. */
    grid-template-columns: 210px minmax(0, calc(100vh - 48px - 56px)) minmax(280px, 1fr);
    gap: 28px;
    height: 100vh;
    padding: 24px;
  }

  .register {
    /* Keeps hidden labels inside, so they do not make the page taller than the window. */
    position: relative;
  }

  .failed {
    padding: 28px;
  }
</style>
