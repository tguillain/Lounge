<script lang="ts">
  import { onMount } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import PanelControllers from "$lib/components/PanelControllers.svelte";
  import PanelGame from "$lib/components/PanelGame.svelte";
  import PanelList, { type MenuItem } from "$lib/components/PanelList.svelte";
  import PanelPower from "$lib/components/PanelPower.svelte";
  import PanelSound from "$lib/components/PanelSound.svelte";
  import SessionAchievements from "$lib/components/SessionAchievements.svelte";
  import SidePanel from "$lib/components/SidePanel.svelte";
  import type { Hint } from "$lib/components/Hints.svelte";
  import {
    getAudioOutputs,
    getControllers,
    getPreferences,
    getSession,
    getVolume,
    loadAchievements,
    onControllerAction,
    onControllerPressed,
    onControllersChanged,
    openLounge,
    openLoungeSettings,
    quitGame,
    resumeGame,
    runPower,
    setAudioOutput,
    setMuted,
    setVolume,
    watchControllerFamily,
    type ControllerFamilyName,
  } from "$lib/api";
  import { markCurrent, outputTitle } from "$lib/audio";
  import { demo } from "$lib/demo";
  import { playTimeLabel, playTimeValue } from "$lib/format";
  import type { PadAction } from "$lib/input/gamepad-mapping";
  import { confirmationOf } from "$lib/power";
  import { FIRST_SPOT, QUICK_ROWS, itemAt, moveSpot, spotOf, stepVolume, type QuickItem, type Spot } from "$lib/quick-menu";
  import { playSound, type Sound } from "$lib/sounds";
  import type { AchievementsResult, AudioOutput, Controller, Session, Volume } from "$lib/types";

  type Sheet =
    | { kind: "outputs" }
    | { kind: "confirm"; title: string; note: string; action: string; back: QuickItem; run: () => Promise<void> };

  const CLOCK_REFRESH_MS = 15_000;
  const PING_MS = 600;
  const KEY_ACTIONS: Record<string, PadAction> = {
    ArrowUp: "up",
    ArrowDown: "down",
    ArrowLeft: "left",
    ArrowRight: "right",
    Enter: "confirm",
    Escape: "back",
  };
  const SOUNDS: Partial<Record<PadAction, Sound>> = { up: "move", down: "move", left: "move", right: "move", confirm: "select", back: "back" };

  let session = $state<Session | null>(null);
  let controllerFamily = $state<ControllerFamilyName>(demo?.pad ?? "playstation");
  let now = $state(demo?.now ?? new Date());
  let spot = $state<Spot>(FIRST_SPOT);
  let sheet = $state<Sheet | null>(null);
  let sheetIndex = $state(0);
  let outputs = $state<AudioOutput[] | null>(null);
  let volume = $state<Volume | null>(null);
  let achievements = $state<AchievementsResult | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let controllers = $state<Controller[]>([]);
  const pinged = new SvelteSet<string>();
  let soundsOn = true;

  const focused = $derived(sheet ? null : itemAt(QUICK_ROWS, spot));
  const gameName = $derived(session?.game?.name ?? "your game");
  const playingFor = $derived(session ? playTimeLabel(session.startedAt, now.getTime()) : null);
  const total = $derived(session?.game?.playTime ? `${playTimeValue(session.game.playTime)} in total` : null);
  const gameLines = $derived([[playingFor, total].filter(Boolean).join(" · ")].filter(Boolean));
  const demoGame = $derived(demo?.scene === "quickmenu" ? (session?.game?.images.hero ?? null) : null);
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
      spot = spotOf(QUICK_ROWS, sheet.back);
    } else if (sheet?.kind === "outputs") {
      spot = spotOf(QUICK_ROWS, "output");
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
      case "sound":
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

  const sheetEntries = $derived.by<MenuItem[]>(() => {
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
      spot = moveSpot(QUICK_ROWS, spot, action);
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
      spot = spotOf(QUICK_ROWS, item);
    }
  };

  onMount(() => {
    getSession()
      .then((loaded) => {
        session = loaded;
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

    getControllers()
      .then((list) => (controllers = list))
      .catch(() => {});

    const clock = setInterval(() => (now = demo?.now ?? new Date()), CLOCK_REFRESH_MS);
    const stopListening = onControllerAction(handleAction);
    const stopControllers = onControllersChanged((list) => (controllers = list));
    const stopPings = onControllerPressed((id) => {
      pinged.add(id);
      setTimeout(() => pinged.delete(id), PING_MS);
    });
    const stopFamily = watchControllerFamily((family) => (controllerFamily = family));

    return () => {
      clearInterval(clock);
      stopListening.then((stop) => stop());
      stopControllers.then((stop) => stop());
      stopPings.then((stop) => stop());
      stopFamily.then((stop) => stop());
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} oncontextmenu={(event) => event.preventDefault()} />

{#if demoGame}
  <img class="demo-game" src={demoGame} alt="" />
{/if}
<SidePanel
  label="Quick Menu"
  {now}
  mode={controllerFamily}
  {hints}
  overGame
  showBattery={controllers.length < 2}
  onClose={() => run(resumeGame)}
  onHint={(action) => action !== "navigate" && action !== "tabs" && action !== "fullscreen" && handleAction(action)}
>
  {#if sheet}
    <PanelList
      title={sheet.kind === "outputs" ? "Sound output" : sheet.title}
      note={sheet.kind === "confirm"
        ? sheet.note
        : outputs?.length === 1
          ? "Turn on your TV or plug in headphones to see more outputs here."
          : null}
      items={sheetEntries}
      focusedIndex={sheetIndex}
      {busy}
      onFocus={(index) => (sheetIndex = index)}
    />
  {:else}
    <PanelGame game={session?.game ?? null} fallbackName="Game in progress" playing lines={gameLines}>
      <div class="two">
        <button
          type="button"
          class="main on"
          class:focused={focused === "lounge"}
          disabled={busy}
          onpointerenter={() => focusOn("lounge")}
          onclick={() => activate("lounge")}>Back to Lounge</button
        >
        <button
          type="button"
          class="main danger"
          class:focused={focused === "quit"}
          disabled={busy}
          onpointerenter={() => focusOn("quit")}
          onclick={() => activate("quit")}>Quit game</button
        >
      </div>
    </PanelGame>
    <PanelSound {outputs} {volume} {focused} {busy} onFocus={focusOn} onActivate={activate} onVolume={changeVolume} />
    {#if achievements?.status === "ready" && session}
      <SessionAchievements
        unlocked={achievements.unlocked}
        total={achievements.total}
        achievements={achievements.achievements}
        startedAt={session.startedAt}
      />
    {/if}
    {#if controllers.length > 1}
      <PanelControllers {controllers} {pinged} />
    {/if}
  {/if}
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
  {#if !sheet}
    <PanelPower items={QUICK_ROWS[QUICK_ROWS.length - 1]} {focused} {busy} onFocus={focusOn} onActivate={activate} />
  {/if}
</SidePanel>

<style>
  :global(html),
  :global(body) {
    background: transparent;
  }

  /* The window covers one edge of the screen: 1080 pixels of a 1920×1080
     design, with the 440-pixel panel on the right. */
  :global(html) {
    font-size: min(100vw / 10.8, 100vh / 10.8);
  }

  .demo-game {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    pointer-events: none;
  }

  .main {
    height: 0.52rem;
  }
</style>
