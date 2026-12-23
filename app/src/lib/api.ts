import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { sampleArtColor } from "./art-color";
import type { PadAction } from "./input/gamepad-mapping";
import { hueOf } from "./format";
import { demo } from "./demo";
import { previewScreenshot } from "./preview-art";
import { previewAchievements, previewColor, previewControllers, previewLibrary, previewOwned, previewSessions } from "./preview-library";
import type { Downloads } from "./downloads";
import type { Controller, PhoneLink, ConversionNews, GameSetting, SwitchPath, SwitchSetup } from "./types";
import type { AchievementsResult, AudioOutput, AvailableUpdate, Battery, Friend, FriendsResult, Game, InstallWindowNews, OwnedResult, PlaySession, Preferences, SteamLibrary, Session, Toggle, Volume, GameDetails, Picture } from "./types";

const runsInTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const loadLibrary = async (): Promise<Game[]> => {
  if (!runsInTauri) {
    return demo?.scene === "nogames" ? [] : previewLibrary(demo?.scene === "installing");
  }
  return invoke<Game[]>("get_library");
};

export const launchGame = async (game: Game): Promise<void> => {
  if (!runsInTauri) {
    return;
  }
  await invoke("launch_game", { uri: game.launchUri });
};

export const setGameHidden = async (game: Game, hidden: boolean): Promise<void> => {
  if (!runsInTauri) {
    return;
  }
  await invoke("set_game_hidden", { gameId: game.id, hidden });
};

export const imageUrl =(source: string | null): string | null => {
  if (!source) {
    return null;
  }
  if (/^https?:\/\//.test(source) || !runsInTauri) {
    return source;
  }
  return convertFileSrc(source);
};

export const onGameSession = async (
  handleStarted: (gameId: string) => void,
  handleEnded: (gameId: string) => void,
): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  const stopStarted = await listen<string>("game-started", (event) => handleStarted(event.payload));
  const stopEnded = await listen<string>("game-ended", (event) => handleEnded(event.payload));
  return () => {
    stopStarted();
    stopEnded();
  };
};

export const getSession = async (): Promise<Session | null> => {
  if (!runsInTauri) {
    // Only the Quick Menu has a game running: it opens over one.
    if (!window.location.pathname.includes("quick-menu")) {
      return null;
    }
    const [game] = previewLibrary();
    return { gameId: game?.id ?? "preview", startedAt: (demo?.now?.getTime() ?? Date.now()) - 72 * 60 * 1000, game };
  }
  return invoke<Session | null>("get_session");
};

const previewFriend = (id: string, name: string, presence: Friend["presence"], game: string | null = null, joinUri: string | null = null): Friend => ({
  id: `steam:${id}`,
  network: "steam",
  name,
  avatar: null,
  presence,
  game,
  platform: null,
  joinUri,
});

const previewFriends: Friend[] = [
  previewFriend("1", "Kaori", "in-game", "Neon Drift", "steam://joinlobby/0/0/1"),
  previewFriend("2", "Mathis_R", "in-game", "The Depths"),
  previewFriend("3", "Nyx", "online"),
  previewFriend("5", "Lou", "offline"),
];

export const loadFriends = async (): Promise<FriendsResult> => {
  if (!runsInTauri) {
    return demo?.scene === "nogames" ? { status: "not-configured" } : { status: "ready", friends: previewFriends };
  }
  return invoke<FriendsResult>("get_friends");
};

export const loadPsnFriends = async (): Promise<FriendsResult> => {
  if (!runsInTauri) {
    return { status: "not-configured" };
  }
  return invoke<FriendsResult>("get_psn_friends");
};

export const connectPsn = async (token: string): Promise<void> => {
  if (runsInTauri) {
    await invoke("connect_psn", { token });
  }
};

export const disconnectPsn = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("disconnect_psn");
  }
};

export const openPsnPage = async (page: "sign-in" | "token"): Promise<void> => {
  if (runsInTauri) {
    await invoke("open_psn_page", { page });
  }
};

export const setFriendPinned = async (friendId: string, pinned: boolean): Promise<void> => {
  if (!runsInTauri) {
    previewPreferences.pinnedFriends = pinned
      ? [...previewPreferences.pinnedFriends, friendId]
      : previewPreferences.pinnedFriends.filter((id) => id !== friendId);
    return;
  }
  await invoke("set_friend_pinned", { friendId, pinned });
};

export const loadOwnedGames = async (): Promise<OwnedResult> => {
  if (!runsInTauri) {
    return demo?.scene === "nogames" ? { status: "not-configured" } : { status: "ready", games: previewOwned() };
  }
  return invoke<OwnedResult>("get_owned_games");
};

export const loadSteamLibraries = async (): Promise<SteamLibrary[]> => {
  if (!runsInTauri) {
    return [
      { path: "C:\\Program Files (x86)\\Steam", freeBytes: 248e9, totalBytes: 478e9 },
      { path: "D:\\SteamLibrary", freeBytes: 777e9, totalBytes: 1000e9 },
    ];
  }
  return invoke<SteamLibrary[]>("get_steam_libraries");
};

/** Opens Steam's install window in front of Lounge for a game you own but haven't installed. */
export const installGame = async (game: Game): Promise<void> => {
  const appId = Number(game.id.replace(/^steam:/, ""));
  if (runsInTauri && Number.isInteger(appId)) {
    await invoke("install_steam_game", { appId, name: game.name });
  }
};

export const bringLoungeBack = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("bring_lounge_back");
  }
};

export const onSteamInstallWindow = async (handle: (news: InstallWindowNews) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  return listen<InstallWindowNews>("steam-install-window", (event) => handle(event.payload));
};

export const loadPlayHistory = async (): Promise<PlaySession[]> => {
  if (!runsInTauri) {
    return previewSessions();
  }
  return invoke<PlaySession[]>("get_play_history");
};

export const loadAchievements = async (game: Game): Promise<AchievementsResult> => {
  if (!runsInTauri) {
    return previewAchievements(game);
  }
  const appId = Number(game.id.replace(/^steam:/, ""));
  return invoke<AchievementsResult>("get_achievements", { appId });
};

export const saveSteamApiKey = async (key: string): Promise<void> => {
  if (runsInTauri) {
    await invoke("save_steam_api_key", { key });
  }
};

export const forgetSteamApiKey = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("forget_steam_api_key");
  }
};

export const openSteamApiKeyPage = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("open_steam_api_key_page");
  }
};

export const joinFriend = async (friend: Friend): Promise<void> => {
  if (runsInTauri && friend.joinUri) {
    await invoke("launch_game", { uri: friend.joinUri });
  }
};

export const backToGame = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("back_to_game");
  }
};

export const resumeGame = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("quick_menu_resume");
  }
};

export const openLounge = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("quick_menu_open_lounge");
  }
};

export const quitGame = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("quick_menu_quit_game");
  }
};

export const onControllerAction = async (handle: (action: PadAction) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  return getCurrentWebviewWindow().listen<PadAction>("pad-action", (event) => handle(event.payload));
};

export type DualSenseUpdate = { readByLounge?: boolean; held?: { id: string; actions: PadAction[] } };

export const watchDualSense = async (handle: (update: DualSenseUpdate) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  const stopConnected = await listen<boolean>("dualsense-connected", (event) => handle({ readByLounge: event.payload }));
  const stopHeld = await getCurrentWebviewWindow().listen<{ id: string; actions: PadAction[] }>("dualsense-held", (event) =>
    handle({ held: event.payload }),
  );
  handle({ readByLounge: await invoke<boolean>("is_dualsense_read_by_lounge") });
  return () => {
    stopConnected();
    stopHeld();
  };
};

export const toggleFullscreen = async (): Promise<void> => {
  if (!runsInTauri) {
    return;
  }
  const appWindow = getCurrentWindow();
  await appWindow.setFullscreen(!(await appWindow.isFullscreen()));
};

const previewPreferences: Preferences = {
  startWithWindows: false,
  startWithWindowsAvailable: true,
  startFullscreen: false,
  vibration: true,
  showFriends: true,
  sounds: true,
  lightbar: true,
  quickMenuShortcut: null,
  pinnedFriends: [],
  version: "0.2.7",
  canUpdate: true,
};

export const getPreferences = async (): Promise<Preferences> => {
  if (!runsInTauri) {
    return { ...previewPreferences };
  }
  return invoke<Preferences>("get_preferences");
};

export const setStartWithWindows = async (enabled: boolean): Promise<void> => {
  if (!runsInTauri) {
    previewPreferences.startWithWindows = enabled;
    return;
  }
  await invoke("set_start_with_windows", { enabled });
};

export const setToggle = async (toggle: Toggle, enabled: boolean): Promise<void> => {
  if (!runsInTauri) {
    previewPreferences[toggle] = enabled;
    return;
  }
  await invoke("set_toggle", { toggle, enabled });
};

export const setQuickMenuShortcut = async (shortcut: string | null): Promise<void> => {
  if (!runsInTauri) {
    previewPreferences.quickMenuShortcut = shortcut;
    return;
  }
  await invoke("set_quick_menu_shortcut", { shortcut });
};

export const openReleasesPage = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("open_releases_page");
  }
};

export const checkForUpdate = async (): Promise<AvailableUpdate | null> => {
  if (!runsInTauri) {
    return null;
  }
  return invoke<AvailableUpdate | null>("check_for_update");
};

export const installUpdate = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("install_update");
  }
};

export const onUpdateProgress = async (handle: (percent: number | null) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  return listen<{ percent: number | null }>("update-progress", (event) => handle(event.payload.percent));
};

export const watchControllerBattery = async (handle: (battery: Battery | null) => void): Promise<() => void> => {
  if (!runsInTauri) {
    handle({ percent: 65, charging: false });
    return () => {};
  }
  const stop = await listen<Battery | null>("controller-battery", (event) => handle(event.payload));
  handle(await invoke<Battery | null>("get_controller_battery"));
  return stop;
};

export const onSteamDownloads = async (handle: (downloads: Downloads) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  return listen<Downloads>("steam-downloads", (event) => handle(event.payload));
};

export const setLightbar = async (game: Game): Promise<void> => {
  if (runsInTauri) {
    await invoke("set_lightbar", { image: game.images.header ?? game.images.hero, fallbackHue: hueOf(game.name) });
  }
};

export type ArtColor = [number, number, number];

/** The formats `lightbar.rs` reads from disk. */
const READ_BY_LIGHT_BAR = /^(?!https?:).*\.(jpe?g|png)$/i;

/** The color of the artwork a game is shown with, to light what is around it.
 *  Local JPEG and PNG files are read like for the light bar; the rest is read
 *  from the image on screen. The name's own hue stands in when neither works. */
export const getArtColor = async (game: Game, image: string | null = game.images.header ?? game.images.hero): Promise<ArtColor> => {
  if (!runsInTauri) {
    return previewColor(game);
  }
  const url = image && !READ_BY_LIGHT_BAR.test(image) ? imageUrl(image) : null;
  const sampled = url ? await sampleArtColor(url) : null;
  return sampled ?? invoke<ArtColor>("get_art_color", { image, fallbackHue: hueOf(game.name) });
};

export type Stores = { steam: boolean; epic: boolean };

export const getStores = async (): Promise<Stores> => (runsInTauri ? invoke<Stores>("get_stores") : { steam: true, epic: false });

export const releaseLightbar = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("release_lightbar");
  }
};

export type ControllerFamilyName = "playstation" | "xbox" | "keyboard";

export const onPowerButton = async (handle: (family: ControllerFamilyName) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  return getCurrentWebviewWindow().listen<ControllerFamilyName>("power-button", (event) => handle(event.payload ?? "playstation"));
};

/** Which controller opened or drove the Quick Menu last, and its changes. */
export const watchControllerFamily = async (handle: (family: ControllerFamilyName) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  const stop = await getCurrentWebviewWindow().listen<ControllerFamilyName>("controller-family", (event) => handle(event.payload));
  handle(await invoke<ControllerFamilyName>("get_controller_family"));
  return stop;
};

export const openGameBarSettings = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("open_game_bar_settings");
  }
};

let previewOutputs: AudioOutput[] = [
  { id: "tv", name: "Living Room TV", detail: "NVIDIA High Definition Audio", kind: "display", current: true },
  { id: "speakers", name: "Speakers", detail: "Scarlett 2i2 USB", kind: "speakers", current: false },
  { id: "pad", name: "Headset", detail: "DualSense Wireless Controller", kind: "controller", current: false },
];

export const getAudioOutputs = async (): Promise<AudioOutput[]> => {
  if (!runsInTauri) {
    return previewOutputs.map((output) => ({ ...output }));
  }
  return invoke<AudioOutput[]>("get_audio_outputs");
};

export const setAudioOutput = async (output: AudioOutput): Promise<void> => {
  if (!runsInTauri) {
    previewOutputs = previewOutputs.map((entry) => ({ ...entry, current: entry.id === output.id }));
    return;
  }
  await invoke("set_audio_output", { id: output.id });
};

export const loadGameDetails = async (game: Game): Promise<GameDetails> => {
  if (!runsInTauri) {
    const glass = game.name === "Glass City";
    const screenshots = Array.from({ length: 6 }, (_, index) => {
      const url = previewScreenshot(game.name, index);
      return { thumbnail: url, full: url };
    });
    return {
      store:
        game.store === "steam"
          ? {
              description: glass
                ? "Follow the thread of a floating city where every window hides a puzzle, and bring the light back to its darkened districts."
                : "Pilot a two-seat submersible through a drowned world, chart its trenches, and follow the song of something very large.",
              genres: glass ? ["Puzzle", "Exploration"] : ["Adventure", "Exploration"],
              developers: [glass ? "Paper Lantern Games" : "Lanternfish Works"],
              releaseDate: glass ? null : "Mar 14, 2025",
              screenshots: [],
            }
          : null,
      installDir: game.store === "steam" ? `D:\\SteamLibrary\\steamapps\\common\\${game.name}` : null,
      screenshots,
    };
  }
  return invoke<GameDetails>("get_game_details", { gameId: game.id });
};

export const openGameFolder = async (game: Game): Promise<void> => {
  if (runsInTauri) {
    await invoke("open_game_folder", { gameId: game.id });
  }
};

let previewVolume: Volume = { level: 70, muted: false };

export const getVolume = async (): Promise<Volume> => {
  if (!runsInTauri) {
    return { ...previewVolume };
  }
  return invoke<Volume>("get_volume");
};

export const setVolume = async (level: number): Promise<Volume> => {
  if (!runsInTauri) {
    previewVolume = { level, muted: level > 0 ? false : previewVolume.muted };
    return { ...previewVolume };
  }
  return invoke<Volume>("set_volume", { level });
};

export const setMuted = async (muted: boolean): Promise<Volume> => {
  if (!runsInTauri) {
    previewVolume = { ...previewVolume, muted };
    return { ...previewVolume };
  }
  return invoke<Volume>("set_muted", { muted });
};

export const openLoungeSettings = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("quick_menu_open_settings");
  }
};

export const takeSettingsRequest = async (): Promise<boolean> => {
  if (!runsInTauri) {
    return false;
  }
  return invoke<boolean>("take_settings_request");
};

export const onOpenSettings = async (handle: () => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  return getCurrentWebviewWindow().listen("open-settings", () => handle());
};

export const runPower = async (action: "sleep" | "restart" | "shut-down"): Promise<void> => {
  if (runsInTauri) {
    await invoke("power", { action });
  }
};

export const quitLounge = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("quit_lounge");
  }
};

export const pulseDualSense = (): void => {
  if (runsInTauri) {
    invoke("pulse_controller").catch(() => {});
  }
};

const noSwitch: SwitchSetup = { available: false, engineFound: false, keysFound: false, converting: null };

export const getSwitchSetup = async (): Promise<SwitchSetup> => (runsInTauri ? invoke<SwitchSetup>("get_switch_setup") : noSwitch);

export const setSwitchPath = async (which: SwitchPath, value: string | null): Promise<SwitchSetup> =>
  invoke<SwitchSetup>("set_switch_path", { which, value });

/** Asks for a folder (or prod.keys) with the system's own picker. Null when the
 *  person cancels. */
export const chooseSwitchPath = async (which: SwitchPath, current: string | undefined): Promise<string | null> => {
  if (!runsInTauri) {
    return null;
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const file = which === "keysFile";
  const chosen = await open({
    directory: !file,
    multiple: false,
    defaultPath: current,
    title: file ? "Choose your prod.keys" : which === "engineDir" ? "Choose the nxnative folder" : "Choose a folder",
    filters: file ? [{ name: "Keys", extensions: ["keys", "txt"] }] : undefined,
  });
  return typeof chosen === "string" ? chosen : null;
};

export const openSwitchFolder = async (which: SwitchPath): Promise<void> => {
  if (runsInTauri) {
    await invoke("open_switch_folder", { which });
  }
};

export const convertSwitchGame = async (game: Game): Promise<void> => {
  if (runsInTauri) {
    await invoke("convert_switch_game", { dumpId: game.id });
  }
};

export const cancelSwitchConversion = async (): Promise<void> => {
  if (runsInTauri) {
    await invoke("cancel_switch_conversion");
  }
};

export const onSwitchConversion = async (handle: (news: ConversionNews) => void): Promise<() => void> => {
  if (!runsInTauri) {
    return () => {};
  }
  return listen<ConversionNews>("switch-conversion", (event) => handle(event.payload));
};

export const getSwitchGameSettings = async (game: Game): Promise<GameSetting[]> =>
  runsInTauri ? invoke<GameSetting[]>("get_switch_game_settings", { gameId: game.id }) : [];

export const setSwitchGameSetting = async (game: Game, env: string, value: string): Promise<GameSetting[]> =>
  invoke<GameSetting[]>("set_switch_game_setting", { gameId: game.id, env, value });

export const resetSwitchGameSettings = async (game: Game): Promise<GameSetting[]> =>
  invoke<GameSetting[]>("reset_switch_game_settings", { gameId: game.id });

export const getControllers = async (): Promise<Controller[]> =>
  runsInTauri ? invoke<Controller[]>("get_controllers") : previewControllers(demo?.controllers ?? 0);

/** The controllers connected, whenever one comes or goes or its battery changes. */
export const onControllersChanged = async (handle: (controllers: Controller[]) => void): Promise<() => void> =>
  runsInTauri ? listen<Controller[]>("controllers-changed", (event) => handle(event.payload)) : () => {};

/** A button pressed on a controller, so its card can light up. */
export const onControllerPressed = async (handle: (id: string) => void): Promise<() => void> =>
  runsInTauri ? listen<string>("controller-pressed", (event) => handle(event.payload)) : () => {};

/** Starts the page phones open as controllers, and gives its address and QR code. */
export const startPhonePads = async (): Promise<PhoneLink> => invoke<PhoneLink>("start_phone_pads");

/** Whether this Switch game's engine takes phones as controllers (a game converted with an nxnative that has remote controllers). */
export const switchGameTakesPhones = async (game: Game): Promise<boolean> =>
  runsInTauri ? invoke<boolean>("switch_game_takes_phones", { gameId: game.id }) : false;

/** The players (from 1) who play Switch games in the PlayStation layout: ✕ is A. */
export const getPlaystationLayout = async (): Promise<number[]> => (runsInTauri ? invoke<number[]>("get_playstation_layout") : []);

export const setPlaystationLayout = async (player: number, playstation: boolean): Promise<number[]> =>
  invoke<number[]>("set_playstation_layout", { player, playstation });
