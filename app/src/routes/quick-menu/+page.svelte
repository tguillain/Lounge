<script lang="ts">
  import { onMount } from "svelte";
  import Icon, { type IconName } from "$lib/components/Icon.svelte";
  import BatteryIndicator from "$lib/components/BatteryIndicator.svelte";
  import SessionAchievements from "$lib/components/SessionAchievements.svelte";
  import Hints, { type Hint } from "$lib/components/Hints.svelte";
  import {
    getArtColor,
    getAudioOutputs,
    getPreferences,
    getSession,
    getVolume,
    imageUrl,
    loadAchievements,
    onControllerAction,
    openLounge,
    openLoungeSettings,
    quitGame,
    resumeGame,
    runPower,
    setAudioOutput,
    setMuted,
    setVolume,
    watchControllerFamily,
    type ArtColor,
    type ControllerFamilyName,
  } from "$lib/api";
  import { currentOutputLabel, markCurrent, outputTitle } from "$lib/audio";
  import { demo } from "$lib/demo";
  import { clockLabel, dateLabel, placeholderArt, playTimeLabel, playTimeValue } from "$lib/format";
  import type { PadAction } from "$lib/input/gamepad-mapping";
  import { confirmationOf } from "$lib/power";
  import { FIRST_SPOT, QUICK_ROWS, itemAt, moveSpot, spotOf, stepVolume, type QuickItem, type Spot } from "$lib/quick-menu";
  import { playSound, type Sound } from "$lib/sounds";
  import type { AchievementsResult, AudioOutput, Session, Volume } from "$lib/types";

  type SheetEntry = { id: string; label: string; value?: string; run: () => void };
  type Sheet =
    | { kind: "outputs" }
    | { kind: "confirm"; title: string; note: string; action: string; back: QuickItem; run: () => Promise<void> };

  const CLOCK_REFRESH_MS = 15_000;
  const KEY_ACTIONS: Record<string, PadAction> = {
    ArrowUp: "up",
    ArrowDown: "down",
    ArrowLeft: "left",
    ArrowRight: "right",
    Enter: "confirm",
    Escape: "back",
  };
  const POWER_BUTTONS: Partial<Record<QuickItem, { label: string; icon: IconName }>> = {
    settings: { label: "Settings", icon: "settings" },
    sleep: { label: "Sleep", icon: "moon" },
    restart: { label: "Restart", icon: "restart" },
    "shut-down": { label: "Shut Down", icon: "power" },
  };
  const SOUNDS: Partial<Record<PadAction, Sound>> = { up: "move", down: "move", left: "move", right: "move", confirm: "select", back: "back" };

  let session = $state<Session | null>(null);
  let controllerFamily = $state<ControllerFamilyName>(demo?.pad ?? "playstation");
  let now = $state(demo?.now ?? new Date());
  let glow = $state<ArtColor>([255, 255, 255]);
  let spot = $state<Spot>(FIRST_SPOT);
  let sheet = $state<Sheet | null>(null);
  let sheetIndex = $state(0);
  let sheetList = $state<HTMLElement>();

  $effect(() => {
    sheetList?.children[sheetIndex]?.scrollIntoView({ block: "nearest" });
  });
  let outputs = $state<AudioOutput[] | null>(null);
  let volume = $state<Volume | null>(null);
  let achievements = $state<AchievementsResult | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let artBroken = $state(false);
  let soundsOn = true;

  const focused = $derived(sheet ? null : itemAt(spot));
  const gameName = $derived(session?.game?.name ?? "your game");
  const playingFor = $derived(session ? playTimeLabel(session.startedAt, now.getTime()) : null);
  const total = $derived(session?.game?.playTime ? playTimeValue(session.game.playTime) : null);
  const artUrl = $derived(artBroken ? null : imageUrl(session?.game?.images.header ?? session?.game?.images.hero ?? null));
  const demoGame = $derived(demo?.scene === "quickmenu" ? (session?.game?.images.hero ?? null) : null);
  const outputLabel = $derived(currentOutputLabel(outputs) ?? "…");
  const currentOutput = $derived(outputs?.find((output) => output.current) ?? null);
  const outputIcon = $derived<IconName>(
    currentOutput?.kind === "headphones" || currentOutput?.kind === "headset" || currentOutput?.kind === "controller"
      ? "headphones"
      : currentOutput?.kind === "display"
        ? "display"
        : "speakers",
  );
  const soundOn = $derived(volume ? !volume.muted : true);

  const run = async (task: () => Promise<void>) => {
    if (busy) {
      return;
    }
    busy = true;
    error = null;
    try {
      await task();
    } catch (failure) {
      error = String(failure);
    } finally {
      busy = false;
    }
  };

  const openSheet = (next: Sheet, index = 0) => {
    sheet = next;
    sheetIndex = index;
    error = null;
  };

  const closeSheet = () => {
    if (sheet?.kind === "confirm") {
      spot = spotOf(sheet.back);
    } else if (sheet?.kind === "outputs") {
      spot = spotOf("output");
    }
    sheet = null;
  };

  const confirmPower = (choice: "restart" | "shut-down") => {
    const confirmation = confirmationOf(choice);
    if (confirmation) {
      openSheet({ kind: "confirm", ...confirmation, back: choice, run: () => runPower(choice) }, 1);
    }
  };

  const pickOutput = (output: AudioOutput) =>
    run(async () => {
      if (output.current || !outputs) {
        return;
      }
      await setAudioOutput(output);
      outputs = markCurrent(outputs, output.id);
      volume = await getVolume().catch(() => volume);
      if (soundsOn) {
        playSound("select");
      }
    });

  const changeVolume = (level: number) =>
    run(async () => {
      if (volume) {
        volume = { ...volume, level };
      }
      volume = await setVolume(level);
    });

  const toggleSound = () =>
    run(async () => {
      volume = await setMuted(soundOn);
    });

  const activate = (item: QuickItem) => {
    switch (item) {
      case "settings":
        run(openLoungeSettings);
        break;
      case "lounge":
        run(openLounge);
        break;
      case "quit":
        openSheet(
          { kind: "confirm", title: `Quit ${gameName}?`, note: "Any unsaved progress will be lost.", action: "Quit game", back: "quit", run: quitGame },
          1,
        );
        break;
      case "output":
        openSheet({ kind: "outputs" }, Math.max(0, outputs?.findIndex((output) => output.current) ?? 0));
        break;
      case "volume":
        toggleSound();
        break;
      case "sleep":
        run(() => runPower("sleep"));
        break;
      case "restart":
      case "shut-down":
        confirmPower(item);
        break;
    }
  };

  const sheetEntries = $derived.by<SheetEntry[]>(() => {
    if (sheet?.kind === "confirm") {
      const confirm = sheet;
      return [
        { id: "confirm", label: confirm.action, run: () => run(confirm.run) },
        { id: "cancel", label: "Cancel", run: closeSheet },
      ];
    }
    if (sheet?.kind === "outputs") {
      if (outputs?.length === 0) {
        return [{ id: "none", label: "No sound output found", run: closeSheet }];
      }
      return (outputs ?? []).map((output) => ({
        id: output.id,
        label: outputTitle(output),
        value: output.current ? "In use" : undefined,
        run: () => pickOutput(output),
      }));
    }
    return [];
  });

  const handleAction = (action: PadAction) => {
    const sound = SOUNDS[action];
    if (soundsOn && sound && !busy) {
      playSound(sound);
    }
    if (sheet) {
      if (action === "up" || action === "down") {
        const step = action === "down" ? 1 : -1;
        sheetIndex = (sheetIndex + step + sheetEntries.length) % sheetEntries.length;
      } else if (action === "confirm") {
        sheetEntries[sheetIndex]?.run();
      } else if (action === "back") {
        closeSheet();
      }
      return;
    }
    if ((action === "left" || action === "right") && focused === "volume" && volume) {
      changeVolume(stepVolume(volume.level, action));
    } else if (action === "up" || action === "down" || action === "left" || action === "right") {
      spot = moveSpot(spot, action);
    } else if (action === "confirm" && focused) {
      activate(focused);
    } else if (action === "back") {
      run(resumeGame);
    }
  };

  const handleKeydown = (event: KeyboardEvent) => {
    const action = KEY_ACTIONS[event.key];
    if (action) {
      event.preventDefault();
      controllerFamily = "keyboard";
      handleAction(action);
    }
  };

  const hints = $derived<Hint[]>(
    sheet
      ? [
          { action: "confirm", label: "Select" },
          { action: "back", label: "Back" },
        ]
      : [
          ...(focused === "volume" ? [{ action: "navigate" as const, label: "Volume" }] : []),
          { action: "confirm", label: focused === "volume" ? (soundOn ? "Mute" : "Unmute") : "Select" },
          { action: "back", label: "Resume" },
        ],
  );

  const focusOn = (item: QuickItem) => {
    if (!sheet) {
      spot = spotOf(item);
    }
  };

  onMount(() => {
    getSession()
      .then((loaded) => {
        session = loaded;
        if (loaded?.game) {
          getArtColor(loaded.game)
            .then((color) => (glow = color))
            .catch(() => {});
        }
        if (loaded?.game?.store === "steam") {
          loadAchievements(loaded.game)
            .then((result) => (achievements = result))
            .catch(() => (achievements = null));
        }
      })
      .catch((failure) => (error = String(failure)));
    getPreferences()
      .then((preferences) => (soundsOn = preferences.sounds))
      .catch(() => {});
    getAudioOutputs()
      .then((loaded) => (outputs = loaded))
      .catch(() => (outputs = []));
    getVolume()
      .then((loaded) => (volume = loaded))
      .catch(() => (volume = null));

    const clock = setInterval(() => (now = demo?.now ?? new Date()), CLOCK_REFRESH_MS);
    const stopListening = onControllerAction(handleAction);
    const stopFamily = watchControllerFamily((family) => (controllerFamily = family));

    return () => {
      clearInterval(clock);
      stopListening.then((stop) => stop());
      stopFamily.then((stop) => stop());
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} oncontextmenu={(event) => event.preventDefault()} />

{#if demoGame}
  <img class="demo-game" src={demoGame} alt="" />
{/if}
<!-- A click beside the panel resumes, as it would have reached the game. -->
<button type="button" class="shade" aria-label="Resume" tabindex="-1" onclick={() => run(resumeGame)}></button>

<aside class="panel" aria-label="Quick Menu" style:--glow={glow.join(", ")}>
  <header>
    <span class="when">
      <span class="clock">{clockLabel(now)}</span>
      <span class="date">{dateLabel(now)}</span>
    </span>
    <BatteryIndicator />
  </header>

  {#if sheet}
    <section class="module sheet" aria-label={sheet.kind === "outputs" ? "Sound output" : sheet.title}>
      <p class="sheet-title">{sheet.kind === "outputs" ? "Sound output" : sheet.title}</p>
      {#if sheet.kind === "confirm"}
        <p class="note">{sheet.note}</p>
      {:else if outputs?.length === 1}
        <p class="note">Turn on your TV or plug in headphones to see more outputs here.</p>
      {/if}
      <div class="sheet-list" role="menu" bind:this={sheetList}>
        {#each sheetEntries as entry, index (entry.id)}
          <button
            type="button"
            role="menuitem"
            class="btn entry"
            class:focused={index === sheetIndex}
            disabled={busy}
            onpointerenter={() => (sheetIndex = index)}
            onclick={entry.run}
          >
            <span class="ellipsis">{entry.label}</span>
            {#if entry.value}
              <span class="value">{entry.value}</span>
            {/if}
          </button>
        {/each}
      </div>
    </section>
  {:else}
    <section class="module" aria-label="Now playing">
      <div class="game-head">
        <span class="art" style:background={placeholderArt(gameName)}>
          {#if artUrl}
            <img src={artUrl} alt="" onerror={() => (artBroken = true)} />
          {/if}
        </span>
        <span class="details">
          <span class="name ellipsis">{session?.game?.name ?? "Game in progress"}</span>
          {#if playingFor}
            <span class="time">{playingFor}</span>
          {/if}
          {#if total}
            <span class="time">{total} in total</span>
          {/if}
        </span>
      </div>
      <div class="pair">
        <button
          type="button"
          class="btn"
          class:focused={focused === "lounge"}
          disabled={busy}
          onpointerenter={() => focusOn("lounge")}
          onclick={() => activate("lounge")}>Back to Lounge</button
        >
        <button
          type="button"
          class="btn"
          class:focused={focused === "quit"}
          disabled={busy}
          onpointerenter={() => focusOn("quit")}
          onclick={() => activate("quit")}>Quit Game</button
        >
      </div>
    </section>

    <section class="module" aria-label="Sound" data-module="sound">
      <div class="volume-line">
        <button
          type="button"
          class="btn mute"
          aria-label={soundOn ? "Mute" : "Unmute"}
          aria-pressed={!soundOn}
          disabled={busy || !volume}
          onpointerenter={() => focusOn("volume")}
          onclick={toggleSound}
        >
          <Icon name={soundOn ? "speaker" : "muted"} size={32} />
        </button>
        <div class="volume" class:focused={focused === "volume"} class:muted={!soundOn} role="presentation" onpointerenter={() => focusOn("volume")}>
          <input
            type="range"
            min="0"
            max="100"
            step="1"
            aria-label="Volume"
            value={volume?.level ?? 0}
            disabled={!volume}
            style:--level="{volume?.level ?? 0}%"
            onchange={(event) => changeVolume(Number(event.currentTarget.value))}
          />
          <span class="level">{volume ? (soundOn ? `${volume.level}%` : "Muted") : "…"}</span>
        </div>
      </div>
      <button
        type="button"
        class="btn output"
        class:focused={focused === "output"}
        aria-label="Sound output: {outputLabel}"
        disabled={busy}
        onpointerenter={() => focusOn("output")}
        onclick={() => activate("output")}
      >
        <Icon name={outputIcon} size={32} />
        <span class="ellipsis">{outputLabel}</span>
        <Icon name="chevron" size={28} />
      </button>
    </section>

    {#if achievements?.status === "ready" && session}
      <div class="module achievements">
        <SessionAchievements
          unlocked={achievements.unlocked}
          total={achievements.total}
          achievements={achievements.achievements}
          startedAt={session.startedAt}
        />
      </div>
    {/if}

    <div class="module power">
      {#each QUICK_ROWS[QUICK_ROWS.length - 1] as item (item)}
        {@const power = POWER_BUTTONS[item]}
        {#if power}
          <button
            type="button"
            class="btn"
            class:focused={focused === item}
            disabled={busy}
            onpointerenter={() => focusOn(item)}
            onclick={() => activate(item)}
          >
            <Icon name={power.icon} size={36} />
            {power.label}
          </button>
        {/if}
      {/each}
    </div>
  {/if}

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  <footer>
    <Hints mode={controllerFamily} {hints} onPress={(action) => action !== "navigate" && action !== "tabs" && action !== "fullscreen" && handleAction(action)} />
  </footer>
</aside>

<style>
  :global(html),
  :global(body) {
    background: transparent;
  }

  /* The window covers one edge of the screen: 1080 pixels of a 1920×1080
     design, with the 600-pixel panel on the right. */
  :global(html) {
    font-size: min(100vw / 10.8, 100vh / 10.8);
  }

  .demo-game,
  .shade {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .demo-game {
    object-fit: cover;
    pointer-events: none;
  }

  .shade {
    padding: 0;
    border: 0;
    /* Dark enough under the clock and the hints for 4.5:1 over a white game. */
    background: linear-gradient(270deg, rgba(11, 11, 13, 0.8) 0, rgba(11, 11, 13, 0.74) 6.8rem, rgba(11, 11, 13, 0) 10.8rem);
  }

  .panel {
    position: fixed;
    top: 0;
    bottom: 0;
    right: 0.8rem;
    width: 6rem;
    padding: 0.65rem 0 0.6rem;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    animation: slide-in 0.25s var(--ease);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 0.09rem;
  }

  .when {
    display: flex;
    align-items: baseline;
    gap: 0.2rem;
  }

  .clock {
    font-size: 0.57rem;
    line-height: 0.56rem;
    font-weight: 600;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }

  .date {
    font-size: 0.25rem;
    font-weight: 500;
    color: var(--text-strong);
  }

  /* The window is transparent over another app, so CSS can't blur what's behind:
     the modules are nearly opaque to read over any game. */
  .module {
    border-radius: 0.36rem;
    padding: 0.24rem;
    background: rgba(30, 30, 34, 0.94);
    box-shadow:
      inset 0 0 0 0.01rem rgba(255, 255, 255, 0.14),
      0 0.24rem 0.6rem rgba(0, 0, 0, 0.35);
    display: flex;
    flex-direction: column;
    gap: 0.24rem;
  }

  .module[data-module="sound"] {
    gap: 0.16rem;
  }

  .ellipsis {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .game-head {
    display: flex;
    align-items: center;
    gap: 0.2rem;
  }

  .art {
    position: relative;
    flex: none;
    width: 1.78rem;
    height: 1rem;
    border-radius: 0.16rem;
    overflow: hidden;
  }

  .art img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .details {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .name {
    font-size: 0.31rem;
    line-height: 0.38rem;
    font-weight: 600;
  }

  .time {
    font-size: 0.25rem;
    line-height: 0.32rem;
    font-weight: 500;
    color: var(--text-strong);
    font-variant-numeric: tabular-nums;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.2rem;
  }

  .pair :global(.btn) {
    justify-content: center;
    padding: 0;
  }

  .volume-line {
    display: flex;
    gap: 0.16rem;
  }

  .mute {
    flex: none;
    width: 0.72rem;
    height: 0.72rem;
    padding: 0;
    justify-content: center;
  }

  .volume {
    flex: 1;
    min-width: 0;
    height: 0.72rem;
    padding: 0 0.28rem;
    border-radius: 0.36rem;
    background: var(--fill);
    display: flex;
    align-items: center;
    gap: 0.24rem;
    transition: box-shadow 0.2s ease;
  }

  .volume.focused {
    background: #fff;
    color: var(--bg);
    box-shadow:
      0 0 0.9rem 0.14rem rgba(var(--glow), 0.3),
      0 0.16rem 0.4rem rgba(0, 0, 0, 0.35);
  }

  .level {
    min-width: 0.66rem;
    text-align: right;
    font-size: 0.25rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  input[type="range"] {
    flex: 1;
    min-width: 0;
    height: 0.4rem;
    margin: 0;
    appearance: none;
    background: transparent;
    cursor: pointer;
    --fill-color: #fff;
    --track-color: rgba(255, 255, 255, 0.26);
  }

  .focused input[type="range"] {
    --fill-color: var(--bg);
    --track-color: rgba(11, 11, 13, 0.2);
  }

  .muted input[type="range"] {
    --fill-color: #8e8e93;
  }

  input[type="range"]::-webkit-slider-runnable-track {
    height: 0.12rem;
    border-radius: 0.06rem;
    background: linear-gradient(to right, var(--fill-color) var(--level), var(--track-color) var(--level));
  }

  input[type="range"]::-webkit-slider-thumb {
    appearance: none;
    width: 0.12rem;
    height: 0.12rem;
    border-radius: 50%;
    background: var(--fill-color);
  }

  /* Forced colours drop the track's gradient unless it keeps its own system colours. */
  @media (forced-colors: active) {
    .volume input[type="range"] {
      forced-color-adjust: none;
      --fill-color: CanvasText;
      --track-color: GrayText;
    }
  }

  .output {
    height: 0.72rem;
    padding: 0 0.24rem 0 0.28rem;
    gap: 0.18rem;
    font-size: 0.27rem;
  }

  /* The panel's buttons grow a little less than the app's, and the wide sound rows not at all. */
  .panel :global(.btn.focused),
  .panel :global(.btn:focus-visible) {
    transform: scale(1.03);
  }

  .panel .output.focused,
  .panel .output:focus-visible {
    transform: none;
  }

  .output .ellipsis {
    flex: 1;
    text-align: left;
  }

  .achievements {
    min-height: 0;
    overflow: hidden;
  }

  .power {
    flex-direction: row;
    gap: 0.04rem;
    padding: 0.08rem;
  }

  .power .btn {
    flex: 1;
    height: 0.98rem;
    padding: 0;
    flex-direction: column;
    justify-content: center;
    gap: 0.1rem;
    border-radius: 0.28rem;
    font-size: 0.23rem;
    font-weight: 500;
  }

  .power .btn:not(.focused) {
    background: transparent;
  }

  .sheet {
    min-height: 0;
  }

  .sheet-title {
    margin: 0;
    font-size: 0.31rem;
    font-weight: 600;
  }

  .note {
    margin: 0;
    font-size: 0.25rem;
    line-height: 0.34rem;
    color: var(--text-strong);
  }

  .sheet-list {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.16rem;
    /* Room inside the scrolling box for the focused button and its light. */
    margin: -0.12rem -0.24rem -0.24rem;
    padding: 0.24rem;
  }

  .sheet-list .btn.focused {
    box-shadow:
      0 0 0.2rem 0.02rem rgba(var(--glow), 0.34),
      0 0.08rem 0.16rem rgba(0, 0, 0, 0.35);
  }

  .entry {
    flex: none;
    justify-content: space-between;
  }

  .value {
    flex: none;
    font-size: 0.23rem;
    opacity: 0.75;
  }

  .error {
    margin: 0;
    padding: 0.16rem 0.24rem;
    border-radius: 0.24rem;
    background: rgba(30, 30, 34, 0.94);
    font-size: 0.25rem;
    color: var(--danger);
  }

  footer {
    margin-top: auto;
  }

  @keyframes slide-in {
    from {
      opacity: 0;
      transform: translateX(0.4rem);
    }
  }
</style>
