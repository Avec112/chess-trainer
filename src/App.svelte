<script lang="ts">
  import { tick } from "svelte";
  import About from "./lib/About.svelte";
  import Browse from "./lib/Browse.svelte";
  import Exercise, { type ExerciseRequest } from "./lib/Exercise.svelte";
  import Exercises from "./lib/Exercises.svelte";
  import { look, shownMode, useLook } from "./lib/look.svelte";
  import Menu from "./lib/Menu.svelte";
  import { news } from "./lib/news";
  import Openings from "./lib/Openings.svelte";
  import Session, { type SessionRequest } from "./lib/Session.svelte";
  import Settings from "./lib/Settings.svelte";
  import { playSound, type Sound } from "./lib/sound";
  import Start from "./lib/Start.svelte";
  import { text } from "./lib/text";
  import * as trainer from "./lib/trainer";
  import TurningPoints from "./lib/TurningPoints.svelte";
  import { checkForUpdate, type NewVersion } from "./lib/updates";
  import UpdateDialog from "./lib/UpdateDialog.svelte";
  import YourGames from "./lib/YourGames.svelte";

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
  /** A page without a session. `accounts` is the place in Settings where they are added. */
  type Page = "start" | "openings" | "yourGames" | "exercises" | "turningPoints" | "settings" | "accounts" | "about";
  /** The Motif whose page is open under Exercises. */
  let motif = $state<trainer.Motif | null>(null);
  /** What is shown when there is no session. An Opening is being browsed. */
  let place = $state.raw<Page | trainer.Opening>("start");
  /** The page that led to the Turning Points, and that they lead back to. */
  let turningPointsFrom = $state<"yourGames" | "exercises">("exercises");
  /** Whether the player came to Settings from the Turning Points to choose the cores. Then Settings leads back. */
  let cameForCores = $state(false);
  const opening = $derived(typeof place === "object" ? place : null);
  const leaveLabel = $derived(
    opening ? text.backToOpening : place === "yourGames" ? text.backToYourGames : text.backToStart,
  );
  /** The guide to the Opening being browsed. Follows the player's progress. */
  let guide = $state.raw<trainer.Guide | null>(null);
  let lineIndex = $state(0);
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
      lineIndex = line ?? lineToShow(chosen, chosenGuide);
      leaveSession();
    } catch (error) {
      fail(error);
    }
  }

  function open(screen: Page) {
    requestedOpening = null;
    place = screen;
    motif = null;
    cameForCores = false;
    leaveSession();
    if (screen === "about") markNewsRead();
  }

  /** Settings, at the Engine. */
  async function openEngineSettings() {
    open("settings");
    cameForCores = true;
    await tick();
    const heading = document.getElementById("engine");
    heading?.focus();
    // To the top, so that the choice and the way back are in view.
    heading?.scrollIntoView();
  }

  function openTurningPoints(from: typeof turningPointsFrom) {
    turningPointsFrom = from;
    open("turningPoints");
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

  async function changeLook(chosen: trainer.Look) {
    try {
      await trainer.setLook(chosen);
      useLook(chosen);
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
  trainer.look().then(useLook, fail);
  // The name of the theme in app.css.
  $effect(() => {
    document.documentElement.dataset.theme = `${look.theme}-${shownMode()}`;
  });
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
    <Menu
      totalDue={screen.dueLines + screen.dueExercises}
      selected={typeof place === "object" || place === "yourGames"
        ? "openings"
        : place === "turningPoints"
          ? "exercises"
          : place === "accounts"
            ? "settings"
            : place}
      {unreadNews}
      onopen={open}
    />
    {#if requestedSession}
      {#key requestedSession}
        <Session
          request={requestedSession}
          {leaveLabel}
          oncompleted={refreshProgress}
          onstart={startSession}
          onleave={leaveSession}
          onfail={fail}
          onsound={play}
        />
      {/key}
    {:else if requestedExercises}
      <Exercise
        request={requestedExercises}
        leaveLabel={place === "start"
          ? text.backToStart
          : place === "turningPoints"
            ? text.backToTurningPoints
            : motif
              ? text.backToMotif(text.motifNames[motif])
              : text.backToExercises}
        onsolved={refreshProgress}
        onleave={leaveSession}
        onfail={fail}
        onsound={play}
      />
    {:else if opening && guide}
      {#key opening}
        <Browse {opening} {guide} bind:lineIndex onstart={startSession} onall={() => open("openings")} />
      {/key}
    {:else if place === "openings"}
      <Openings {openings} onselect={openOpening} onyourgames={() => open("yourGames")} onfail={fail} />
    {:else if place === "exercises"}
      <Exercises
        bind:motif
        onstart={(request) => (requestedExercises = request)}
        onturningpoints={() => openTurningPoints("exercises")}
        onfail={fail}
      />
    {:else if place === "turningPoints"}
      <TurningPoints
        backLabel={turningPointsFrom === "yourGames" ? text.yourGames : text.allExercises}
        onback={() => open(turningPointsFrom)}
        onstart={(request) => (requestedExercises = request)}
        onaccounts={() => open("accounts")}
        onenginesettings={openEngineSettings}
        onfail={fail}
      />
    {:else if place === "yourGames"}
      <YourGames
        onstart={startSession}
        onopen={(id) => openOpening(id)}
        onall={() => open("openings")}
        onturningpoints={() => openTurningPoints("yourGames")}
        onaccounts={() => open("accounts")}
        onlookedup={refreshProgress}
        onfail={fail}
      />
    {:else if place === "settings" || place === "accounts"}
      <Settings
        onturningpoints={cameForCores ? () => openTurningPoints(turningPointsFrom) : null}
        {soundOn}
        onsoundchange={changeSound}
        onlookchange={changeLook}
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
    {:else}
      <Start {screen} onstart={startSession} onexercises={(request) => (requestedExercises = request)} />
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

  .failed {
    padding: 28px;
  }
</style>
