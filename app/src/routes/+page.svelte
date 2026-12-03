<script lang="ts">
  import { onMount } from "svelte";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import AchievementsView from "$lib/components/AchievementsView.svelte";
  import GameSettingsSheet from "$lib/components/GameSettingsSheet.svelte";
  import PlayersSheet from "$lib/components/PlayersSheet.svelte";
  import { settingsLines, stepValue } from "$lib/game-settings";
  import GameDetail from "$lib/components/GameDetail.svelte";
  import ScreenshotViewer from "$lib/components/ScreenshotViewer.svelte";
  import BatteryIndicator from "$lib/components/BatteryIndicator.svelte";
  import FriendsPanel from "$lib/components/FriendsPanel.svelte";
  import GameMenu, { type MenuItem } from "$lib/components/GameMenu.svelte";
  import Hints, { type Hint } from "$lib/components/Hints.svelte";
  import HomeHero from "$lib/components/HomeHero.svelte";
  import LaunchOverlay from "$lib/components/LaunchOverlay.svelte";
  import LibraryView from "$lib/components/LibraryView.svelte";
  import SearchKeyboard from "$lib/components/SearchKeyboard.svelte";
  import SettingsView from "$lib/components/SettingsView.svelte";
  import Shelf from "$lib/components/Shelf.svelte";
  import ConnectDialog from "$lib/components/ConnectDialog.svelte";
  import InstallDialog from "$lib/components/InstallDialog.svelte";
  import StatsView from "$lib/components/StatsView.svelte";
  import {
    backToGame,
    bringLoungeBack,
    checkForUpdate,
    connectPsn,
    disconnectPsn,
    forgetSteamApiKey,
    getAudioOutputs,
    getPreferences,
    getSession,
    imageUrl,
    installGame,
    installUpdate,
    joinFriend,
    launchGame,
    loadAchievements,
    loadFriends,
    loadGameDetails,
    loadPlayHistory,
    loadPsnFriends,
    loadSteamLibraries,
    loadLibrary,
    loadOwnedGames,
    onGameSession,
    onOpenSettings,
    onPowerButton,
    onSteamDownloads,
    onSwitchConversion,
    getSwitchGameSettings,
    getControllers,
    startPhonePads,
    switchGameTakesPhones,
    getPlaystationLayout,
    setPlaystationLayout,
    onControllersChanged,
    onControllerPressed,
    setSwitchGameSetting,
    resetSwitchGameSettings,
    getSwitchSetup,
    setSwitchPath,
    chooseSwitchPath,
    convertSwitchGame,
    cancelSwitchConversion,
    onSteamInstallWindow,
    onUpdateProgress,
    openGameBarSettings,
    openGameFolder,
    openPsnPage,
    openReleasesPage,
    openSteamApiKeyPage,
    pulseDualSense,
    quitLounge,
    runPower,
    releaseLightbar,
    saveSteamApiKey,
    setAudioOutput,
    setFriendPinned,
    setGameHidden,
    setLightbar,
    setQuickMenuShortcut,
    setStartWithWindows,
    setToggle,
    takeSettingsRequest,
    toggleFullscreen,
    watchDualSense,
  } from "$lib/api";
  import { clockLabel, greeting, placeholderArt } from "$lib/format";
  import { friendsProblems, homeFriends, nothingConnected, readyFriends, stillLoading } from "$lib/friends";
  import { mostPlayed, type StatsPeriod } from "$lib/stats";
  import { pulse, updateDualSense, watchGamepads } from "$lib/input/gamepad";
  import type { InputMode, PadAction } from "$lib/input/gamepad-mapping";
  import {
    availableFilters,
    DEFAULT_SORT,
    filterGames,
    moveInGrid,
    nextSort,
    sortGames,
    type LibraryFilter,
    type LibrarySort,
  } from "$lib/library";
  import { settingsRows, type SettingsRow, type SteamKeyState } from "$lib/settings";
  import { playSound, soundFor } from "$lib/sounds";
  import { FIRST_KEY, keyAt, matchesSearch, moveOnKeyboard, typeKey, type KeyPosition } from "$lib/search";
  import { applyConversion, applyDownloads } from "$lib/downloads";
  import { countLabel, isSecret, orderAchievements } from "$lib/achievements";
  import { POWER_CHOICES, confirmationOf, type PowerChoice } from "$lib/power";
  import { currentOutputLabel, markCurrent, outputTitle } from "$lib/audio";
  import { captureShortcut, shortcutLabel } from "$lib/shortcut";
  import type {
    Achievement,
    AchievementsResult,
    AudioOutput,
    DetailsResult,
    Friend,
    FriendNetwork,
    FriendsResult,
    Game,
    LibraryState,
    OwnedResult,
    SteamLibrary,
    PlaySession,
    Preferences,
    Toggle,
    UpdateStatus,
    SwitchSetup,
    SwitchPath,
    GameSetting,
    Controller,
    PhoneLink,
    ConversionNews,
  } from "$lib/types";
  import {
    FIRST_DETAIL_SPOT,
    detailActions,
    friendsPlaying,
    moveDetail,
    notInstalledOnly,
    picturesOf,
    type DetailAction,
    type DetailSpot,
  } from "$lib/game-detail";

  type View = "home" | "library" | "stats" | "settings" | "achievements" | "detail";
  type Tab = "home" | "library" | "stats";

  const TABS: Tab[] = ["home", "library", "stats"];
  const isTab = (candidate: View): candidate is Tab => (TABS as View[]).includes(candidate);

  const KEY_ACTIONS: Record<string, PadAction> = {
    ArrowLeft: "left",
    ArrowRight: "right",
    ArrowUp: "up",
    ArrowDown: "down",
    Enter: "confirm",
    Escape: "back",
    ContextMenu: "options",
    q: "previousTab",
    Q: "previousTab",
    e: "nextTab",
    E: "nextTab",
    Tab: "menu",
  };

  const LAUNCH_OVERLAY_TIMEOUT_MS = 20_000;
  const CLOCK_REFRESH_MS = 15_000;
  const FRIENDS_REFRESH_MS = 60_000;
  const VISIBLE_FRIENDS = 5;
  const UPDATE_CHECK_MS = 6 * 60 * 60 * 1000;
  const LIGHTBAR_DELAY_MS = 150;
  const ACHIEVEMENTS_DELAY_MS = 300;

  let library = $state<LibraryState>({ status: "loading" });
  let view = $state<View>("home");
  let now = $state(new Date());
  let inputMode = $state<InputMode>("keyboard");
  let launching = $state<Game | null>(null);
  let launchError = $state<string | null>(null);
  let runningGameId = $state<string | null>(null);
  let launchTimer: ReturnType<typeof setTimeout> | undefined;
  const brokenImages = new SvelteSet<string>();

  let selectedIndex = $state(0);
  let homeZone = $state<"shelf" | "friends">("shelf");
  let friendsResult = $state<FriendsResult>({ status: "loading" });
  let psnResult = $state<FriendsResult>({ status: "loading" });
  let friendIndex = $state(0);
  let connectDialog = $state<FriendNetwork | null>(null);
  const keyDialogOpen = $derived(connectDialog !== null);

  let libraryFilter = $state<LibraryFilter>("all");
  let librarySort = $state<LibrarySort>(DEFAULT_SORT);
  let libraryZone = $state<"grid" | "controls">("grid");
  let libraryIndex = $state(0);
  let controlIndex = $state(0);
  let libraryColumns = $state(6);

  let searchQuery = $state("");
  let searchOpen = $state(false);
  let searchWithKeys = $state(true);
  let keyPosition = $state<KeyPosition>(FIRST_KEY);

  const achievementsByGame = new SvelteMap<string, AchievementsResult>();
  let achievementsGame = $state<Game | null>(null);
  let achievementIndex = $state(0);
  const revealedAchievements = new SvelteSet<string>();
  let viewBeforeAchievements: Tab | "detail" = "home";

  const detailsByGame = new SvelteMap<string, DetailsResult>();
  let detailId = $state<string | null>(null);
  let detailSpot = $state<DetailSpot>(FIRST_DETAIL_SPOT);
  let viewerIndex = $state<number | null>(null);
  let viewBeforeDetail = $state<Tab>("home");

  let playHistory = $state<PlaySession[] | null>(null);
  let owned = $state<OwnedResult>({ status: "loading" });
  let installTarget = $state<Game | null>(null);
  let installIndex = $state(0);
  let steamLibraries = $state<SteamLibrary[] | null>(null);
  let waitingInstall = $state<Game | null>(null);
  let notice = $state<string | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  let installGiveUpTimer: ReturnType<typeof setTimeout> | undefined;
  let statsPeriod = $state<StatsPeriod>("recent");
  let statsIndex = $state(0);

  let powerOpen = $state(false);
  let powerIndex = $state(0);
  let powerConfirm = $state<PowerChoice | null>(null);
  let powerNote = $state<string | null>(null);
  let choosingOutput = $state(false);
  let outputs = $state<AudioOutput[] | null>(null);

  let menuGame = $state<Game | null>(null);
  let settingsGame = $state<Game | null>(null);
  let gameSettings = $state<GameSetting[] | null>(null);
  let gameSettingsAll = $state(false);
  let gameSettingsIndex = $state(0);
  let gameSettingsNote = $state<string | null>(null);
  const gameSettingLines = $derived(gameSettings ? settingsLines(gameSettings, gameSettingsAll) : null);
  let controllers = $state<Controller[]>([]);
  const pingedControllers = new SvelteSet<string>();
  let playersGame = $state<Game | null>(null);
  let playersJoin = $state<GameSetting | null>(null);
  let playersNote = $state<string | null>(null);
  let phoneLink = $state<PhoneLink | string | null | undefined>(undefined);
  let playersLayout = $state<number[] | null>(null);
  let playersRow = $state<"join" | "layout" | null>(null);
  let playersLayoutIndex = $state(0);
  const LAYOUT_PLAYER_COUNT = 4;
  const playersRows = $derived<("join" | "layout")[]>([
    ...(playersJoin ? (["join"] as const) : []),
    ...(playersLayout ? (["layout"] as const) : []),
  ]);
  const PRESS_TO_JOIN = "DM_PAD_PRESS_TO_JOIN";
  const PING_MS = 700;
  let menuIndex = $state(0);

  let preferences = $state<Preferences | null>(null);
  let switchSetup = $state<SwitchSetup | null>(null);
  let settingsIndex = $state(0);
  let settingsNote = $state<string | null>(null);
  let capturingShortcut = $state(false);
  let viewBeforeSettings: Tab = "home";
  let update = $state<UpdateStatus>({ state: "idle" });
  const showFriends = $derived(preferences?.showFriends ?? true);

  const installedGames = $derived(library.status === "ready" ? library.games : []);
  const allGames = $derived(
    owned.status === "ready" ? [...installedGames, ...notInstalledOnly(owned.games, installedGames)] : installedGames,
  );
  const homeGames = $derived(installedGames.filter((game) => !game.hidden));
  const selected = $derived<Game | null>(homeGames[selectedIndex] ?? null);
  const selectedIsRunning = $derived(selected !== null && selected.id === runningGameId);

  const filters = $derived(availableFilters(allGames));
  const libraryGames = $derived(
    sortGames(
      filterGames(allGames, libraryFilter).filter((game) => matchesSearch(game.name, searchQuery)),
      librarySort,
    ),
  );
  const focusedLibraryGame = $derived<Game | null>(libraryGames[libraryIndex] ?? null);

  const friendResults = $derived({ steam: friendsResult, psn: psnResult });
  const pinnedFriends = $derived(new Set(preferences?.pinnedFriends ?? []));
  const allFriends = $derived(readyFriends(friendsResult, psnResult));
  const visibleFriends = $derived(homeFriends(allFriends, pinnedFriends).slice(0, VISIBLE_FRIENDS));
  const friendProblems = $derived(friendsProblems(friendResults));
  const friendsLoading = $derived(stillLoading(friendResults));
  const friendsNotConnected = $derived(nothingConnected(friendResults));
  const friendsNeedSetup = $derived(friendsNotConnected || (visibleFriends.length === 0 && friendProblems.length > 0));
  const focusedFriend = $derived<Friend | null>(homeZone === "friends" ? (visibleFriends[friendIndex] ?? null) : null);

  const isBroken = (url: string) => brokenImages.has(url);
  const markBroken = (url: string) => brokenImages.add(url);

  const usableImage = (source: string | null): string | null => {
    const url = imageUrl(source);
    return url && !brokenImages.has(url) ? url : null;
  };

  const detailGame = $derived<Game | null>(detailId ? (allGames.find((game) => game.id === detailId) ?? null) : null);
  const shownDetails = $derived<DetailsResult>((detailId && detailsByGame.get(detailId)) || { status: "loading" });
  const detailFriends = $derived(
    detailGame ? friendsPlaying(allFriends, detailGame.name) : [],
  );
  const detailGallery = $derived(picturesOf(shownDetails.status === "ready" ? shownDetails : null));

  const statsRanking = $derived(mostPlayed(allGames, playHistory ?? [], now, statsPeriod));
  const focusedStatsGame = $derived<Game | null>(statsRanking[statsIndex]?.game ?? null);

  const lightbarGame = $derived<Game | null>(
    view === "library"
      ? focusedLibraryGame
      : view === "stats"
        ? focusedStatsGame
      : view === "home"
        ? selected
        : view === "achievements"
          ? achievementsGame
          : view === "detail"
            ? detailGame
            : null,
  );

  const achievementsOf = (game: Game | null): AchievementsResult | null =>
    game?.store === "steam" ? (achievementsByGame.get(game.id) ?? null) : null;

  const shownAchievements = $derived<AchievementsResult>(achievementsOf(achievementsGame) ?? { status: "loading" });
  const orderedAchievements = $derived<Achievement[]>(
    shownAchievements.status === "ready" ? orderAchievements(shownAchievements.achievements) : [],
  );

  const fetchAchievements = async (game: Game, refresh = false) => {
    const known = achievementsByGame.get(game.id);
    if (game.store !== "steam" || (known && known.status !== "failed" && !refresh)) {
      return;
    }
    if (!known || known.status !== "ready") {
      achievementsByGame.set(game.id, { status: "loading" });
    }
    try {
      achievementsByGame.set(game.id, await loadAchievements(game));
    } catch (error) {
      achievementsByGame.set(game.id, { status: "failed", message: `Couldn't load achievements: ${error}` });
    }
  };

  $effect(() => {
    const game = view === "home" ? selected : null;
    if (!game || game.store !== "steam") {
      return;
    }
    const timer = setTimeout(() => fetchAchievements(game), ACHIEVEMENTS_DELAY_MS);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const game = lightbarGame;
    if (!game || !preferences?.lightbar) {
      return;
    }
    const timer = setTimeout(() => setLightbar(game).catch(() => {}), LIGHTBAR_DELAY_MS);
    return () => clearTimeout(timer);
  });

  const heroUrl = $derived(selected ? usableImage(selected.images.hero) : null);

  const feedback = () => {
    if (inputMode === "keyboard" || preferences?.vibration === false) {
      return;
    }
    pulse();
    if (inputMode === "playstation") {
      pulseDualSense();
    }
  };

  const refreshLibrary = async () => {
    try {
      const selectedId = selected?.id;
      const loaded = await loadLibrary();
      library = { status: "ready", games: loaded };
      selectedIndex = Math.max(0, homeGames.findIndex((game) => game.id === selectedId));
      libraryIndex = Math.min(libraryIndex, Math.max(0, libraryGames.length - 1));
    } catch (error) {
      library = { status: "error", message: String(error) };
    }
  };

  const settle = (load: () => Promise<FriendsResult>): Promise<FriendsResult> =>
    load().catch((error) => ({ status: "failed", message: String(error) }));

  const refreshFriends = async () => {
    [friendsResult, psnResult] = await Promise.all([settle(loadFriends), settle(loadPsnFriends)]);
    friendIndex = Math.min(friendIndex, Math.max(0, visibleFriends.length - 1));
  };

  const saveKey = async (key: string) => {
    await saveSteamApiKey(key);
    connectDialog = null;
    friendsResult = { status: "loading" };
    refreshOwned();
    await refreshFriends();
  };

  const forgetKey = async () => {
    await forgetSteamApiKey();
    connectDialog = null;
    friendsResult = { status: "not-configured" };
  };

  const savePsn = async (token: string) => {
    await connectPsn(token);
    connectDialog = null;
    psnResult = { status: "loading" };
    await refreshFriends();
  };

  const forgetPsn = async () => {
    await disconnectPsn();
    connectDialog = null;
    psnResult = { status: "not-configured" };
  };

  const togglePin = async (friend: Friend) => {
    if (!preferences) {
      return;
    }
    const pinned = !pinnedFriends.has(friend.id);
    try {
      await setFriendPinned(friend.id, pinned);
      const others = preferences.pinnedFriends.filter((id) => id !== friend.id);
      preferences = { ...preferences, pinnedFriends: pinned ? [...others, friend.id] : others };
      friendIndex = Math.max(0, visibleFriends.findIndex((shown) => shown.id === friend.id));
      feedback();
    } catch (error) {
      launchError = `Couldn't ${pinned ? "pin" : "unpin"} ${friend.name}: ${error}`;
    }
  };

  const closeLaunchOverlay = () => {
    clearTimeout(launchTimer);
    launching = null;
  };

  const play = async (game: Game) => {
    launchError = null;
    launching = game;
    clearTimeout(launchTimer);
    launchTimer = setTimeout(closeLaunchOverlay, LAUNCH_OVERLAY_TIMEOUT_MS);
    try {
      await launchGame(game);
    } catch (error) {
      closeLaunchOverlay();
      launchError = `Couldn't launch ${game.name}: ${error}`;
    }
  };

  const returnToGame = async () => {
    launchError = null;
    try {
      await backToGame();
    } catch (error) {
      launchError = `Couldn't switch back to the game: ${error}`;
    }
  };

  const NOTICE_MS = 6000;
  const INSTALL_GRACE_MS = 6000;

  const showNotice = (message: string) => {
    notice = message;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = null), NOTICE_MS);
  };

  const openInstall = async (game: Game) => {
    launchError = null;
    installTarget = game;
    installIndex = 0;
    steamLibraries = null;
    try {
      steamLibraries = await loadSteamLibraries();
    } catch {
      steamLibraries = [];
    }
  };

  const closeInstall = () => {
    installTarget = null;
  };

  const continueInSteam = async () => {
    const game = installTarget;
    if (!game) {
      return;
    }
    installTarget = null;
    waitingInstall = game;
    clearTimeout(installGiveUpTimer);
    try {
      await installGame(game);
    } catch (error) {
      waitingInstall = null;
      launchError = `Couldn't open Steam to install ${game.name}: ${error}`;
    }
  };

  const stopWaitingForInstall = () => {
    waitingInstall = null;
    clearTimeout(installGiveUpTimer);
  };

  const installStarted = (game: Game) => {
    stopWaitingForInstall();
    showNotice(`Downloading ${game.name}. You can play something else meanwhile.`);
    bringLoungeBack().catch(() => {});
  };

  const runInstallAction = (action: PadAction) => {
    if (action === "left" || action === "right" || action === "up" || action === "down") {
      const next = action === "left" || action === "up" ? 0 : 1;
      if (next !== installIndex) {
        installIndex = next;
        feedback();
      }
    } else if (action === "confirm") {
      if (installIndex === 0) {
        continueInSteam();
      } else {
        closeInstall();
      }
    } else if (action === "back") {
      closeInstall();
    }
  };

  const refreshOwned = async () => {
    try {
      owned = await loadOwnedGames();
    } catch (error) {
      owned = { status: "failed", message: String(error) };
    }
  };

  const playOrReturn = (game: Game) => (game.id === runningGameId ? returnToGame() : play(game));

  const join = async (friend: Friend) => {
    launchError = null;
    try {
      await joinFriend(friend);
    } catch (error) {
      launchError = `Couldn't join ${friend.name}: ${error}`;
    }
  };

  const toggleHidden = async (game: Game) => {
    const hidden = !game.hidden;
    if (library.status === "ready") {
      library = { status: "ready", games: library.games.map((g) => (g.id === game.id ? { ...g, hidden } : g)) };
    }
    if (owned.status === "ready") {
      owned = { status: "ready", games: owned.games.map((g) => (g.id === game.id ? { ...g, hidden } : g)) };
    }
    selectedIndex = Math.max(0, Math.min(selectedIndex, homeGames.length - 1));
    libraryIndex = Math.max(0, Math.min(libraryIndex, libraryGames.length - 1));
    if (libraryGames.length === 0 && (libraryFilter === "hidden" || libraryFilter === "not-installed")) {
      libraryFilter = "all";
    }
    try {
      await setGameHidden(game, hidden);
    } catch (error) {
      launchError = `Couldn't save your choice for ${game.name}: ${error}`;
    }
  };

  const closeMenu = () => {
    menuGame = null;
  };

  const openGameSettings = async (game: Game) => {
    settingsGame = game;
    gameSettings = null;
    gameSettingsAll = false;
    gameSettingsIndex = 0;
    gameSettingsNote = null;
    try {
      const loaded = await getSwitchGameSettings(game);
      if (settingsGame?.id === game.id) {
        gameSettings = loaded;
      }
    } catch (error) {
      gameSettings = [];
      gameSettingsNote = `Couldn't read this game's settings: ${error}`;
    }
  };

  const openPlayers = async (game: Game) => {
    playersGame = game;
    playersJoin = null;
    playersNote = null;
    getControllers()
      .then((list) => (controllers = list))
      .catch(() => {});
    if (game.store !== "switch" || !game.installed) {
      phoneLink = undefined;
      return;
    }
    phoneLink = undefined;
    playersLayout = null;
    playersRow = null;
    playersLayoutIndex = 0;
    switchGameTakesPhones(game)
      .then((takes) => {
        if (!takes || playersGame?.id !== game.id) {
          return;
        }
        getPlaystationLayout()
          .then((players) => {
            if (playersGame?.id === game.id) {
              playersLayout = players;
              playersRow ??= playersRows[0] ?? null;
            }
          })
          .catch(() => {});
        phoneLink = null;
        return startPhonePads().then((link) => {
          if (playersGame?.id === game.id) {
            phoneLink = link;
          }
        });
      })
      .catch((error) => (phoneLink = String(error)));
    try {
      const settings = await getSwitchGameSettings(game);
      if (playersGame?.id === game.id) {
        playersJoin = settings.find((setting) => setting.env === PRESS_TO_JOIN) ?? null;
        playersRow ??= playersRows[0] ?? null;
      }
    } catch (error) {
      playersNote = `Couldn't read this game's settings: ${error}`;
    }
  };

  const closePlayers = () => {
    playersGame = null;
  };

  const togglePlayersJoin = async () => {
    const game = playersGame;
    const join = playersJoin;
    if (!game || !join) {
      return;
    }
    const value = stepValue(join, 1);
    playersJoin = { ...join, value };
    feedback();
    try {
      const settings = await setSwitchGameSetting(game, join.env, value);
      playersJoin = settings.find((setting) => setting.env === PRESS_TO_JOIN) ?? null;
      playersNote = null;
    } catch (error) {
      playersJoin = join;
      playersNote = `Couldn't save this setting: ${error}`;
    }
  };

  const pingController = (id: string) => {
    pingedControllers.add(id);
    setTimeout(() => pingedControllers.delete(id), PING_MS);
  };

  const togglePlayersLayout = async (player: number) => {
    const current = playersLayout;
    if (!current) {
      return;
    }
    const playstation = !current.includes(player);
    playersLayout = playstation ? [...current, player] : current.filter((p) => p !== player);
    feedback();
    try {
      playersLayout = await setPlaystationLayout(player, playstation);
      playersNote = null;
    } catch (error) {
      playersLayout = current;
      playersNote = `Couldn't save this layout: ${error}`;
    }
  };

  const runPlayersAction = (action: PadAction) => {
    const row = playersRow ?? playersRows[0] ?? null;
    if (action === "up" || action === "down") {
      const at = row ? playersRows.indexOf(row) : -1;
      const next = playersRows[Math.max(0, Math.min(playersRows.length - 1, at + (action === "down" ? 1 : -1)))] ?? null;
      if (next !== playersRow) {
        playersRow = next;
        feedback();
      }
    } else if ((action === "left" || action === "right") && row === "layout") {
      const next = Math.max(0, Math.min(LAYOUT_PLAYER_COUNT - 1, playersLayoutIndex + (action === "right" ? 1 : -1)));
      if (next !== playersLayoutIndex) {
        playersLayoutIndex = next;
        feedback();
      }
    } else if (action === "confirm") {
      if (row === "layout") {
        togglePlayersLayout(playersLayoutIndex + 1);
      } else if (row === "join") {
        togglePlayersJoin();
      }
    } else if (action === "back" || action === "options" || action === "menu") {
      closePlayers();
    }
  };

  const closeGameSettings = () => {
    settingsGame = null;
    gameSettings = null;
  };

  const saveGameSettings = async (save: () => Promise<GameSetting[]>) => {
    try {
      gameSettings = await save();
      gameSettingsNote = null;
      gameSettingsIndex = Math.min(gameSettingsIndex, Math.max(0, (gameSettingLines?.length ?? 1) - 1));
    } catch (error) {
      gameSettingsNote = `Couldn't save this setting: ${error}`;
    }
  };

  const stepGameSetting = (index: number, direction: -1 | 1) => {
    const game = settingsGame;
    const line = gameSettingLines?.[index];
    if (!game || line?.kind !== "setting") {
      return;
    }
    const value = stepValue(line.setting, direction);
    if (value === line.setting.value) {
      return;
    }
    feedback();
    gameSettings = (gameSettings ?? []).map((setting) => (setting.env === line.setting.env ? { ...setting, value } : setting));
    saveGameSettings(() => setSwitchGameSetting(game, line.setting.env, value));
  };

  const activateGameSettingLine = (index: number) => {
    const game = settingsGame;
    const line = gameSettingLines?.[index];
    gameSettingsIndex = index;
    if (!game || !line) {
      return;
    }
    if (line.kind === "setting") {
      stepGameSetting(index, 1);
    } else if (line.kind === "more") {
      gameSettingsAll = true;
    } else {
      saveGameSettings(() => resetSwitchGameSettings(game));
    }
  };

  const runGameSettingsAction = (action: PadAction) => {
    const count = gameSettingLines?.length ?? 0;
    if ((action === "up" || action === "down") && count > 0) {
      const next = Math.max(0, Math.min(count - 1, gameSettingsIndex + (action === "down" ? 1 : -1)));
      if (next !== gameSettingsIndex) {
        gameSettingsIndex = next;
        feedback();
      }
    } else if (action === "left" || action === "right") {
      stepGameSetting(gameSettingsIndex, action === "right" ? 1 : -1);
    } else if (action === "confirm") {
      activateGameSettingLine(gameSettingsIndex);
    } else if (action === "back" || action === "options" || action === "menu") {
      closeGameSettings();
    }
  };

  const openMenu = (game: Game | null) => {
    if (game) {
      menuIndex = 0;
      menuGame = game;
      fetchAchievements(game);
    }
  };

  const fetchDetails = async (game: Game) => {
    const known = detailsByGame.get(game.id);
    if (known && known.status !== "failed") {
      return;
    }
    detailsByGame.set(game.id, { status: "loading" });
    try {
      detailsByGame.set(game.id, { status: "ready", ...(await loadGameDetails(game)) });
    } catch (error) {
      detailsByGame.set(game.id, { status: "failed", message: String(error) });
    }
  };

  const openDetail = (game: Game | null) => {
    if (!game) {
      return;
    }
    if (isTab(view)) {
      viewBeforeDetail = view;
    }
    refreshHistory();
    detailId = game.id;
    detailSpot = FIRST_DETAIL_SPOT;
    viewerIndex = null;
    launchError = null;
    view = "detail";
    feedback();
    fetchDetails(game);
    fetchAchievements(game);
  };

  const closeDetail = () => {
    view = viewBeforeDetail;
    detailId = null;
    viewerIndex = null;
    homeZone = "shelf";
  };

  const currentTab = $derived<Tab | null>(view === "detail" ? viewBeforeDetail : isTab(view) ? view : null);

  const neighbourTab = (action: "previousTab" | "nextTab"): Tab => {
    const index = TABS.indexOf(currentTab ?? "home") + (action === "nextTab" ? 1 : -1);
    return TABS[Math.max(0, Math.min(TABS.length - 1, index))];
  };

  const goToTab = (target: Tab) => {
    if (view === "detail") {
      closeDetail();
    }
    switchView(target);
  };

  $effect(() => {
    if (view === "detail" && !detailGame && library.status === "ready") {
      closeDetail();
    }
  });

  const detailActionList = $derived<DetailAction[]>(
    detailGame
      ? detailActions({
          achievements: detailGame.store === "steam" && achievementsOf(detailGame)?.status !== "none",
          settings: detailGame.store === "switch" && detailGame.installed,
          players: detailGame.installed && (detailGame.store === "switch" || controllers.length > 1),
          folder: detailGame.installed && shownDetails.status === "ready" && shownDetails.installDir !== null,
        })
      : [],
  );

  const runDetailChoice = (action: DetailAction) => {
    const game = detailGame;
    if (!game) {
      return;
    }
    if (action === "play") {
      if (game.store === "switch" && !game.installed) {
        if (game.download?.kind === "convert") {
          showNotice(`${game.name} is converting. Open More to stop it.`);
        } else {
          startConversion(game);
        }
      } else if (!game.installed) {
        openInstall(game);
      } else if (game.download?.kind === "install") {
        showNotice(`${game.name} is still downloading in Steam.`);
      } else {
        playOrReturn(game);
      }
    } else if (action === "achievements") {
      openAchievements(game);
    } else if (action === "settings") {
      openGameSettings(game);
    } else if (action === "players") {
      openPlayers(game);
    } else if (action === "folder") {
      openGameFolder(game).catch((error) => (launchError = `Couldn't open the game's folder: ${error}`));
    } else {
      openMenu(game);
    }
  };

  const runViewerAction = (action: PadAction) => {
    const count = detailGallery?.pictures.length ?? 0;
    if (viewerIndex === null) {
      return;
    }
    if (action === "left" || action === "right") {
      const next = Math.max(0, Math.min(count - 1, viewerIndex + (action === "right" ? 1 : -1)));
      if (next !== viewerIndex) {
        viewerIndex = next;
        detailSpot = { row: "pictures", index: next };
        feedback();
      }
    } else if (action === "back" || action === "confirm") {
      viewerIndex = null;
    }
  };

  const runDetailAction = (action: PadAction) => {
    if (viewerIndex !== null) {
      runViewerAction(action);
      return;
    }
    if (action === "up" || action === "down" || action === "left" || action === "right") {
      const next = moveDetail(detailSpot, action, detailActionList.length, detailGallery?.pictures.length ?? 0);
      if (next === null) {
        closeDetail();
      } else if (next.row !== detailSpot.row || next.index !== detailSpot.index) {
        detailSpot = next;
        feedback();
      }
    } else if (action === "confirm") {
      if (detailSpot.row === "pictures") {
        viewerIndex = detailSpot.index;
      } else {
        const choice = detailActionList[detailSpot.index];
        if (choice) {
          runDetailChoice(choice);
        }
      }
    } else if (action === "options") {
      openMenu(detailGame);
    } else if (action === "back") {
      closeDetail();
    } else if (action === "previousTab" || action === "nextTab") {
      closeDetail();
      switchView(neighbourTab(action));
    } else if (action === "menu") {
      openSettings();
    } else if (action === "search") {
      closeDetail();
      openSearch();
    }
  };

  const openAchievements = (game: Game) => {
    if (isTab(view) || view === "detail") {
      viewBeforeAchievements = view;
    }
    achievementsGame = game;
    achievementIndex = 0;
    revealedAchievements.clear();
    view = "achievements";
    fetchAchievements(game, true);
  };

  const closeAchievements = () => {
    view = viewBeforeAchievements;
    achievementsGame = null;
  };

  const activateAchievement = (achievement: Achievement) => {
    if (isSecret(achievement)) {
      revealedAchievements.add(achievement.id);
    }
  };

  const runAchievementsAction = (action: PadAction) => {
    if (action === "up" || action === "down") {
      const next = Math.max(0, Math.min(orderedAchievements.length - 1, achievementIndex + (action === "down" ? 1 : -1)));
      if (next !== achievementIndex) {
        achievementIndex = next;
        feedback();
      }
    } else if (action === "confirm") {
      const focused = orderedAchievements[achievementIndex];
      if (focused) {
        activateAchievement(focused);
      } else if (shownAchievements.status === "failed" && achievementsGame) {
        fetchAchievements(achievementsGame, true);
      }
    } else if (action === "back" || action === "options") {
      closeAchievements();
    } else if (action === "previousTab" || action === "nextTab") {
      closeAchievements();
      switchView(neighbourTab(action));
    } else if (action === "menu") {
      openSettings();
    }
  };

  const loadPreferences = async () => {
    try {
      preferences = await getPreferences();
    } catch (error) {
      settingsNote = `Couldn't read your settings: ${error}`;
    }
    try {
      switchSetup = await getSwitchSetup();
    } catch {
      switchSetup = null;
    }
  };

  const changeSwitchPath = async (which: SwitchPath) => {
    const current = switchSetup?.[which] ?? undefined;
    try {
      const chosen = await chooseSwitchPath(which, current ?? undefined);
      if (chosen === null) {
        return;
      }
      switchSetup = await setSwitchPath(which, chosen);
      settingsNote = null;
      refreshLibrary();
    } catch (error) {
      settingsNote = `Couldn't change this folder: ${error}`;
    }
  };

  const startConversion = async (game: Game) => {
    launchError = null;
    try {
      await convertSwitchGame(game);
      showNotice(`Converting ${game.name}. The first time takes 30 to 60 minutes: play something else meanwhile.`);
    } catch (error) {
      launchError = `Couldn't convert ${game.name}: ${error}`;
    }
  };

  const stopConversion = async () => {
    try {
      await cancelSwitchConversion();
    } catch (error) {
      launchError = `Couldn't stop the conversion: ${error}`;
    }
  };

  const conversionNews = (news: ConversionNews) => {
    if (library.status !== "ready") {
      return;
    }
    if (news.state === "running") {
      library = { status: "ready", games: applyConversion(library.games, news) };
      return;
    }
    library = { status: "ready", games: applyConversion(library.games, null) };
    if (news.state === "done") {
      showNotice(`${news.name} is ready to play.`);
      if (detailGame?.id === news.dumpId) {
        closeDetail();
      }
    } else if (news.state === "cancelled") {
      showNotice(`Stopped converting ${news.name}.`);
    } else {
      launchError = `Couldn't convert ${news.name}: ${news.message ?? "nxnative stopped."}`;
    }
    refreshLibrary();
  };

  const lookForUpdate = async () => {
    if (!preferences?.canUpdate || update.state === "checking" || update.state === "installing") {
      return;
    }
    update = { state: "checking" };
    try {
      const found = await checkForUpdate();
      update = found ? { state: "available", version: found.version } : { state: "up-to-date" };
    } catch {
      update = { state: "failed", message: "Couldn't check for updates. Check your connection and try again." };
    }
  };

  const installAvailableUpdate = async () => {
    if (update.state !== "available") {
      return;
    }
    update = { state: "installing", version: update.version, percent: null };
    try {
      await installUpdate();
    } catch (error) {
      update = { state: "failed", message: `Couldn't install the update: ${error}` };
    }
  };

  const openSettings = () => {
    if (view === "achievements") {
      viewBeforeSettings = viewBeforeAchievements === "detail" ? viewBeforeDetail : viewBeforeAchievements;
      achievementsGame = null;
      detailId = null;
    } else if (view === "detail") {
      viewBeforeSettings = viewBeforeDetail;
      detailId = null;
      viewerIndex = null;
    } else if (view !== "settings") {
      viewBeforeSettings = view;
    }
    settingsIndex = 0;
    settingsNote = null;
    view = "settings";
    loadPreferences().then(() => {
      if (update.state === "up-to-date" || update.state === "failed") {
        lookForUpdate();
      }
    });
  };

  const closeSettings = () => {
    capturingShortcut = false;
    view = viewBeforeSettings;
    homeZone = "shelf";
  };

  const flipSetting = async (key: Toggle | "startWithWindows") => {
    if (!preferences) {
      return;
    }
    const enabled = !preferences[key];
    preferences = { ...preferences, [key]: enabled };
    settingsNote = key === "startFullscreen" ? "Lounge will open in this mode next time." : null;
    try {
      await (key === "startWithWindows" ? setStartWithWindows(enabled) : setToggle(key, enabled));
      if (key === "vibration" && enabled) {
        feedback();
      }
      if (key === "lightbar" && !enabled) {
        await releaseLightbar();
      }
    } catch (error) {
      preferences = { ...preferences, [key]: !enabled };
      settingsNote = `Couldn't save this setting: ${error}`;
    }
  };

  const connectionState = (result: FriendsResult): SteamKeyState =>
    result.status === "loading" ? "unknown" : result.status === "not-configured" ? "missing" : "connected";
  const steamKeyState = $derived(connectionState(friendsResult));
  const psnState = $derived(connectionState(psnResult));

  const rows = $derived<SettingsRow[]>(
    preferences ? settingsRows(preferences, steamKeyState, update, capturingShortcut, psnState, switchSetup) : [],
  );

  const saveShortcut = async (shortcut: string | null) => {
    if (!preferences) {
      return;
    }
    capturingShortcut = false;
    try {
      await setQuickMenuShortcut(shortcut);
      preferences = { ...preferences, quickMenuShortcut: shortcut };
      settingsNote = shortcut
        ? `Press ${shortcutLabel(shortcut)} during a game to open the Quick Menu.`
        : "The Quick Menu shortcut is off.";
    } catch (error) {
      settingsNote = `${error}`;
    }
  };

  const listenForShortcut = (event: KeyboardEvent) => {
    event.preventDefault();
    const result = captureShortcut(event);
    if (result.kind === "waiting") {
      return;
    }
    if (result.kind === "cancel") {
      capturingShortcut = false;
      settingsNote = null;
    } else if (result.kind === "clear") {
      saveShortcut(null);
    } else if (result.kind === "invalid") {
      settingsNote = result.message;
    } else {
      saveShortcut(result.shortcut);
    }
  };

  const activateSetting = (row: SettingsRow) => {
    const wasCapturing = capturingShortcut;
    capturingShortcut = false;
    if (row.kind === "path") {
      changeSwitchPath(row.path);
    } else if (row.kind === "action" && row.action === "quick-menu-shortcut") {
      capturingShortcut = !wasCapturing;
      settingsNote = null;
    } else if (row.kind === "toggle") {
      if (row.available) {
        flipSetting(row.toggle);
      }
    } else if (row.action === "steam-key") {
      connectDialog = "steam";
    } else if (row.action === "remove-key") {
      forgetKey();
      settingsIndex = Math.max(0, settingsIndex - 1);
    } else if (row.action === "game-bar") {
      openGameBarSettings().catch((error) => (settingsNote = `Couldn't open Windows settings: ${error}`));
    } else if (row.action === "psn-connect") {
      connectDialog = "psn";
    } else if (row.action === "psn-disconnect") {
      forgetPsn();
      settingsIndex = Math.max(0, settingsIndex - 1);
    } else if (row.action === "update") {
      if (row.inert) {
        return;
      }
      if (update.state === "available") {
        installAvailableUpdate();
      } else {
        lookForUpdate();
      }
    } else {
      openReleasesPage().catch((error) => (settingsNote = `Couldn't open the releases page: ${error}`));
    }
  };

  const gameMenuItems = $derived.by<MenuItem[]>(() => {
    const game = menuGame;
    if (!game) {
      return [];
    }
    const achievements = achievementsOf(game);
    return [
      ...(game.store === "steam" && achievements?.status !== "none"
        ? [
            {
              id: "achievements",
              label: "Achievements",
              value: achievements ? (countLabel(achievements) ?? undefined) : undefined,
              run: () => {
                closeMenu();
                openAchievements(game);
              },
            },
          ]
        : []),
      ...(game.download?.kind === "convert"
        ? [
            {
              id: "cancel-conversion",
              label: "Stop converting",
              run: () => {
                closeMenu();
                stopConversion();
              },
            },
          ]
        : []),
      {
        id: "players",
        label: "Players",
        value: controllers.length > 0 ? String(controllers.length) : undefined,
        run: () => {
          closeMenu();
          openPlayers(game);
        },
      },
      ...(game.store === "switch" && game.installed
        ? [
            {
              id: "game-settings",
              label: "Game settings",
              run: () => {
                closeMenu();
                openGameSettings(game);
              },
            },
          ]
        : []),
      {
        id: "hide",
        label: game.installed ? (game.hidden ? "Show on Home" : "Hide from Home") : game.hidden ? "Show in Not installed" : "Hide",
        run: () => {
          closeMenu();
          toggleHidden(game);
        },
      },
      { id: "close", label: "Close", run: closeMenu },
    ];
  });

  const menuItems = $derived(gameMenuItems);

  const loadOutputs = async () => {
    try {
      outputs = await getAudioOutputs();
    } catch (error) {
      outputs = [];
      powerNote = `Couldn't read the sound outputs: ${error}`;
    }
  };

  const openPower = () => {
    menuGame = null;
    powerConfirm = null;
    choosingOutput = false;
    powerNote = null;
    powerIndex = 0;
    powerOpen = true;
    loadOutputs();
  };

  const closePower = () => {
    powerOpen = false;
    powerConfirm = null;
    choosingOutput = false;
  };

  const openOutputs = () => {
    choosingOutput = true;
    powerNote = null;
    powerIndex = Math.max(0, outputs?.findIndex((output) => output.current) ?? 0);
  };

  const leaveOutputs = () => {
    choosingOutput = false;
    powerNote = null;
    powerIndex = 0;
  };

  const pickOutput = async (output: AudioOutput) => {
    if (output.current || !outputs) {
      return;
    }
    powerNote = null;
    try {
      await setAudioOutput(output);
      outputs = markCurrent(outputs, output.id);
      if (preferences?.sounds !== false) {
        playSound("select");
      }
    } catch (error) {
      powerNote = String(error);
    }
  };

  const carryOut = async (choice: PowerChoice) => {
    powerNote = null;
    try {
      if (choice === "quit") {
        await quitLounge();
      } else {
        closePower();
        await runPower(choice);
      }
    } catch (error) {
      powerOpen = true;
      powerConfirm = null;
      powerNote = String(error);
    }
  };

  const choosePower = (choice: PowerChoice) => {
    if (confirmationOf(choice)) {
      powerConfirm = choice;
      powerIndex = 0;
    } else {
      carryOut(choice);
    }
  };

  const cancelPowerConfirm = () => {
    powerIndex = Math.max(0, POWER_CHOICES.findIndex((choice) => choice.id === powerConfirm)) + 1;
    powerConfirm = null;
  };

  const powerConfirmation = $derived(powerConfirm ? confirmationOf(powerConfirm) : null);

  const powerItems = $derived.by<MenuItem[]>(() => {
    const choice = powerConfirm;
    if (choice && powerConfirmation) {
      return [
        { id: "confirm", label: powerConfirmation.action, run: () => carryOut(choice) },
        { id: "cancel", label: "Cancel", run: cancelPowerConfirm },
      ];
    }
    if (choosingOutput) {
      if (outputs?.length === 0) {
        return [{ id: "no-output", label: "No sound output found", run: leaveOutputs }];
      }
      return (outputs ?? []).map((output) => ({
        id: output.id,
        label: outputTitle(output),
        value: output.current ? "In use" : undefined,
        run: () => pickOutput(output),
      }));
    }
    return [
      { id: "sound", label: "Sound output", value: currentOutputLabel(outputs) ?? "…", run: openOutputs },
      ...POWER_CHOICES.map((entry) => ({ id: entry.id, label: entry.label, run: () => choosePower(entry.id) })),
    ];
  });

  const powerTitle = $derived(choosingOutput ? "Sound output" : (powerConfirmation?.title ?? "Control Center"));
  const outputsHint = $derived(
    choosingOutput && outputs?.length === 1 ? "Turn on your TV or plug in headphones to see more outputs here." : null,
  );

  const runPowerAction = (action: PadAction) => {
    if (action === "up" || action === "down") {
      const step = action === "down" ? 1 : -1;
      powerIndex = (powerIndex + step + powerItems.length) % powerItems.length;
      feedback();
    } else if (action === "confirm") {
      powerItems[powerIndex]?.run();
    } else if (action === "back") {
      if (powerConfirm) {
        cancelPowerConfirm();
      } else if (choosingOutput) {
        leaveOutputs();
      } else {
        closePower();
      }
    } else if (action === "power" || action === "menu") {
      closePower();
    }
  };

  const switchView = (target: Tab) => {
    if (view === target) {
      return;
    }
    view = target;
    homeZone = "shelf";
    libraryZone = "grid";
    if (target === "stats") {
      statsIndex = 0;
      refreshHistory();
    }
    feedback();
  };

  const refreshHistory = async () => {
    try {
      playHistory = await loadPlayHistory();
    } catch {
      playHistory = playHistory ?? [];
    }
  };

  const setStatsPeriod = (period: StatsPeriod) => {
    if (period !== statsPeriod) {
      statsPeriod = period;
      statsIndex = 0;
      feedback();
    }
  };

  const runStatsAction = (action: PadAction) => {
    if (action === "up" || action === "down") {
      const next = Math.max(0, Math.min(statsRanking.length - 1, statsIndex + (action === "down" ? 1 : -1)));
      if (next !== statsIndex) {
        statsIndex = next;
        feedback();
      }
    } else if (action === "left" || action === "right") {
      setStatsPeriod(action === "right" ? "all" : "recent");
    } else if (action === "confirm") {
      openDetail(focusedStatsGame);
    } else if (action === "options") {
      openMenu(focusedStatsGame);
    } else if (action === "back") {
      switchView("home");
    }
  };

  const selectFilter = (filter: LibraryFilter) => {
    libraryFilter = filter;
    libraryIndex = 0;
  };

  const cycleSort = () => {
    librarySort = nextSort(librarySort);
    libraryIndex = 0;
  };

  const setSearch = (query: string) => {
    searchQuery = query;
    libraryIndex = 0;
  };

  const openSearch = () => {
    if (view !== "library") {
      switchView("library");
    }
    searchWithKeys = inputMode !== "keyboard";
    keyPosition = FIRST_KEY;
    searchOpen = true;
  };

  const closeSearch = () => {
    searchOpen = false;
    libraryZone = "grid";
    libraryIndex = 0;
  };

  const pressSearchKey = (position: KeyPosition) => {
    keyPosition = position;
    const key = keyAt(position);
    if (key.kind === "done") {
      closeSearch();
    } else {
      setSearch(typeKey(searchQuery, key));
    }
  };

  const runSearchAction = (action: PadAction) => {
    if (action === "left" || action === "right" || action === "up" || action === "down") {
      const next = moveOnKeyboard(keyPosition, action);
      if (keyAt(next) !== keyAt(keyPosition)) {
        keyPosition = next;
        feedback();
      }
    } else if (action === "confirm") {
      if (searchWithKeys) {
        pressSearchKey(keyPosition);
      } else {
        closeSearch();
      }
    } else if (action === "search") {
      setSearch(searchQuery.slice(0, -1));
    } else if (action === "back" || action === "menu") {
      closeSearch();
    }
  };

  const moveSelection = (step: number) => {
    const next = Math.min(homeGames.length - 1, Math.max(0, selectedIndex + step));
    if (homeGames.length > 0 && next !== selectedIndex) {
      selectedIndex = next;
      feedback();
    }
  };

  const runMenuAction = (action: PadAction) => {
    if (action === "up" || action === "down") {
      const step = action === "down" ? 1 : -1;
      menuIndex = (menuIndex + step + menuItems.length) % menuItems.length;
      feedback();
    } else if (action === "confirm") {
      menuItems[menuIndex]?.run();
    } else if (action === "back" || action === "options" || action === "menu") {
      closeMenu();
    }
  };

  const runFriendsAction = (action: PadAction) => {
    if (action === "up") {
      friendIndex = Math.max(0, friendIndex - 1);
    } else if (action === "down") {
      if (friendIndex >= visibleFriends.length - 1) {
        homeZone = "shelf";
      } else {
        friendIndex += 1;
      }
    } else if (action === "left" || action === "back") {
      homeZone = "shelf";
    } else if (action === "confirm") {
      if (friendsNeedSetup) {
        connectDialog = friendProblems[0]?.network ?? "steam";
      } else if (focusedFriend?.joinUri) {
        join(focusedFriend);
      }
    } else if (action === "options" && focusedFriend) {
      togglePin(focusedFriend);
    }
  };

  const runHomeAction = (action: PadAction) => {
    if (homeZone === "friends") {
      runFriendsAction(action);
    } else if (action === "up" && showFriends && (visibleFriends.length > 0 || friendsNeedSetup)) {
      homeZone = "friends";
      friendIndex = 0;
    } else if (action === "left" || action === "right") {
      moveSelection(action === "right" ? 1 : -1);
    } else if (action === "down") {
      openDetail(selected);
    } else if (action === "confirm" && selected) {
      playOrReturn(selected);
    } else if (action === "options") {
      openMenu(selected);
    }
  };

  const runControlsAction = (action: PadAction) => {
    const lastControl = filters.length;
    if (action === "left" || action === "right") {
      controlIndex = Math.max(0, Math.min(lastControl, controlIndex + (action === "right" ? 1 : -1)));
    } else if (action === "down") {
      libraryZone = "grid";
    } else if (action === "confirm") {
      if (controlIndex === lastControl) {
        cycleSort();
      } else {
        selectFilter(filters[controlIndex].id);
      }
    } else if (action === "back") {
      leaveLibrary();
    }
  };

  const leaveLibrary = () => {
    if (searchQuery) {
      setSearch("");
    } else {
      switchView("home");
    }
  };

  const runLibraryAction = (action: PadAction) => {
    if (libraryZone === "controls") {
      runControlsAction(action);
      return;
    }
    if (action === "left" || action === "right" || action === "up" || action === "down") {
      const move = moveInGrid(libraryIndex, action, libraryColumns, libraryGames.length);
      if (move.leftTop || libraryGames.length === 0) {
        libraryZone = "controls";
        controlIndex = Math.max(0, filters.findIndex((filter) => filter.id === libraryFilter));
      } else if (move.index !== libraryIndex) {
        libraryIndex = move.index;
        feedback();
      }
    } else if (action === "confirm" && focusedLibraryGame) {
      openDetail(focusedLibraryGame);
    } else if (action === "options") {
      openMenu(focusedLibraryGame);
    } else if (action === "back") {
      leaveLibrary();
    }
  };

  const runSettingsAction = (action: PadAction) => {
    if (capturingShortcut && action !== "confirm") {
      capturingShortcut = false;
      settingsNote = null;
      if (action === "back" || action === "menu") {
        return;
      }
    }
    if (action === "up" || action === "down") {
      const next = Math.max(0, Math.min(rows.length - 1, settingsIndex + (action === "down" ? 1 : -1)));
      if (next !== settingsIndex) {
        settingsIndex = next;
        feedback();
      }
    } else if (action === "confirm" && rows[settingsIndex]) {
      activateSetting(rows[settingsIndex]);
    } else if (action === "back" || action === "menu") {
      closeSettings();
    }
  };

  const runAction = (action: PadAction) => {
    if (installTarget) {
      runInstallAction(action);
      return;
    }
    if (waitingInstall && action === "back") {
      stopWaitingForInstall();
      return;
    }
    if (keyDialogOpen) {
      if (action === "back") {
        connectDialog = null;
      }
      return;
    }
    if (powerOpen) {
      runPowerAction(action);
      return;
    }
    if (action === "power") {
      if (!runningGameId && !launching && !searchOpen) {
        openPower();
      }
      return;
    }
    if (playersGame) {
      runPlayersAction(action);
      return;
    }
    if (settingsGame) {
      runGameSettingsAction(action);
      return;
    }
    if (menuGame) {
      runMenuAction(action);
      return;
    }
    if (launching) {
      if (action === "back") {
        closeLaunchOverlay();
      }
      return;
    }
    if (searchOpen) {
      runSearchAction(action);
      return;
    }
    if (view === "achievements") {
      runAchievementsAction(action);
      return;
    }
    if (view === "detail") {
      runDetailAction(action);
      return;
    }
    if (action === "search" && view !== "settings") {
      openSearch();
      return;
    }
    if (action === "previousTab" || action === "nextTab") {
      switchView(neighbourTab(action));
    } else if (view === "settings") {
      runSettingsAction(action);
    } else if (action === "menu") {
      openSettings();
    } else if (view === "home") {
      runHomeAction(action);
    } else if (view === "stats") {
      runStatsAction(action);
    } else {
      runLibraryAction(action);
    }
  };

  const openLayers = () =>
    (view === "settings" || view === "achievements" ? 1 : 0) +
    (menuGame ? 1 : 0) +
    (settingsGame ? 1 : 0) +
    (playersGame ? 1 : 0) +
    (powerOpen ? 1 : 0) +
    (keyDialogOpen ? 1 : 0) +
    (searchOpen ? 1 : 0) +
    (installTarget ? 1 : 0);

  const focusKey = () =>
    [
      view,
      homeZone,
      selectedIndex,
      friendIndex,
      libraryZone,
      libraryIndex,
      controlIndex,
      libraryFilter,
      librarySort,
      settingsIndex,
      menuIndex,
      powerIndex,
      powerConfirm,
      choosingOutput,
      achievementIndex,
      revealedAchievements.size,
      statsIndex,
      statsPeriod,
      installIndex,
      searchQuery,
      keyPosition.row,
      keyPosition.column,
    ].join("|");

  const act = (action: PadAction) => {
    const layersBefore = openLayers();
    const focusBefore = focusKey();
    const launchingBefore = launching;
    runAction(action);
    if (preferences?.sounds === false) {
      return;
    }
    const sound = soundFor(action, {
      layersBefore,
      layersAfter: openLayers(),
      focusMoved: focusKey() !== focusBefore,
      launched: launching !== null && launching !== launchingBefore,
    });
    if (sound) {
      playSound(sound);
    }
  };

  const handleKeydown = (event: KeyboardEvent) => {
    inputMode = "keyboard";
    if (keyDialogOpen) {
      return;
    }
    if (capturingShortcut && view === "settings") {
      listenForShortcut(event);
      return;
    }
    if (searchOpen) {
      searchWithKeys = false;
      if (event.key === "Escape" || event.key === "Enter") {
        event.preventDefault();
        act(event.key === "Escape" ? "back" : "confirm");
      }
      return;
    }
    if (event.key === "/" || ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "f")) {
      event.preventDefault();
      act("search");
      return;
    }
    if (event.key === "F11") {
      event.preventDefault();
      toggleFullscreen();
      return;
    }
    const action = KEY_ACTIONS[event.key];
    if (action) {
      event.preventDefault();
      act(action);
    }
  };

  const hints = $derived.by<Hint[]>(() => {
    if (installTarget) {
      return [
        { action: "navigate", label: "Move" },
        { action: "confirm", label: installIndex === 0 ? "Continue in Steam" : "Cancel" },
        { action: "back", label: "Cancel" },
      ];
    }
    if (waitingInstall) {
      return [{ action: "back", label: "Stop waiting" }];
    }
    if (searchOpen) {
      return searchWithKeys
        ? [
            { action: "navigate", label: "Move" },
            { action: "confirm", label: "Type" },
            { action: "search", label: "Delete" },
            { action: "menu", label: "Done" },
            { action: "back", label: "Close" },
          ]
        : [
            { action: "confirm", label: "Show results" },
            { action: "back", label: "Close" },
          ];
    }
    if (view === "detail" && viewerIndex !== null) {
      return [
        { action: "navigate", label: "Browse" },
        { action: "back", label: "Close" },
      ];
    }
    if (view === "detail") {
      const choice = detailSpot.row === "actions" ? detailActionList[detailSpot.index] : null;
      const confirmLabel =
        detailSpot.row === "pictures"
          ? "View"
          : choice === "play"
            ? detailGame?.id === runningGameId
              ? "Back to game"
              : detailGame?.installed === false
                ? "Install"
                : "Play"
            : choice === "options"
              ? "More"
              : "Open";
      return [
        { action: "navigate", label: "Move" },
        { action: "confirm", label: confirmLabel },
        { action: "options", label: "Options" },
        { action: "back", label: "Back" },
      ];
    }
    if (view === "achievements") {
      const focused = orderedAchievements[achievementIndex];
      return [
        ...(orderedAchievements.length > 1 ? [{ action: "navigate" as const, label: "Scroll" }] : []),
        ...(focused && isSecret(focused) && !revealedAchievements.has(focused.id) ? [{ action: "confirm" as const, label: "Reveal" }] : []),
        ...(shownAchievements.status === "failed" ? [{ action: "confirm" as const, label: "Try again" }] : []),
        { action: "back", label: "Back" },
      ];
    }
    if (view === "settings" && capturingShortcut) {
      return [{ action: "back", label: "Cancel" }];
    }
    if (view === "settings") {
      const row = rows[settingsIndex];
      return [
        { action: "navigate", label: "Navigate" },
        ...(row && !(row.kind === "action" && row.inert)
          ? [{ action: "confirm" as const, label: row.kind === "toggle" ? "Turn on or off" : row.kind === "path" ? row.value : row.action === "update" ? (row.value ?? "Select") : "Select" }]
          : []),
        { action: "back", label: "Back" },
      ];
    }
    if (view === "stats") {
      return [
        { action: "navigate", label: "Move" },
        ...(focusedStatsGame ? [{ action: "confirm" as const, label: "Open game" }] : []),
        { action: "back", label: "Home" },
        { action: "menu", label: "Settings" },
      ];
    }
    if (view === "library") {
      return [
        { action: "navigate", label: "Navigate" },
        {
          action: "confirm",
          label: libraryZone === "controls" ? "Select" : "Details",
        },
        { action: "options", label: "Options" },
        { action: "search", label: "Search" },
        ...(searchQuery ? [{ action: "back" as const, label: "Clear search" }] : [{ action: "tabs" as const, label: "Home" }]),
        { action: "menu", label: "Settings" },
      ];
    }
    if (homeZone === "friends") {
      return [
        { action: "navigate", label: "Navigate" },
        ...(friendsNeedSetup ? [{ action: "confirm" as const, label: "Connect" }] : []),
        ...(focusedFriend?.joinUri ? [{ action: "confirm" as const, label: "Join" }] : []),
        ...(focusedFriend ? [{ action: "options" as const, label: pinnedFriends.has(focusedFriend.id) ? "Unpin" : "Pin" }] : []),
        { action: "back", label: "Back to games" },
      ];
    }
    return [
      { action: "navigate", label: "Navigate" },
      { action: "confirm", label: selectedIsRunning ? "Back to game" : "Play" },
      { action: "options", label: "Options" },
      { action: "tabs", label: "Library" },
      { action: "menu", label: "Settings" },
      ...(runningGameId ? [] : [{ action: "power" as const, label: "Control Center" }]),
      { action: "fullscreen", label: "Full screen" },
    ];
  });

  onMount(() => {
    refreshLibrary();
    refreshOwned();
    refreshFriends();
    refreshHistory();
    loadPreferences().then(lookForUpdate);

    const stopGamepads = watchGamepads((action, family) => {
      inputMode = family;
      act(action);
    });

    const clock = setInterval(() => {
      if (document.visibilityState === "visible") {
        now = new Date();
      }
    }, CLOCK_REFRESH_MS);

    const friendsTimer = setInterval(() => {
      if (document.visibilityState === "visible" && showFriends && (friendsResult.status === "ready" || psnResult.status === "ready")) {
        refreshFriends();
      }
    }, FRIENDS_REFRESH_MS);

    const updateTimer = setInterval(() => {
      if (update.state !== "available") {
        lookForUpdate();
      }
    }, UPDATE_CHECK_MS);

    const stopDualSense = watchDualSense(updateDualSense);

    const stopConversions = onSwitchConversion(conversionNews);
    getControllers()
      .then((list) => (controllers = list))
      .catch(() => {});
    const stopControllers = onControllersChanged((list) => (controllers = list));
    const stopPings = onControllerPressed(pingController);

    const stopDownloads = onSteamDownloads((downloads) => {
      if (waitingInstall && downloads[waitingInstall.id]) {
        installStarted(waitingInstall);
      }
      if (library.status !== "ready") {
        return;
      }
      const result = applyDownloads(library.games, downloads);
      library = { status: "ready", games: result.games };
      if (result.needsRescan) {
        refreshLibrary();
      }
    });

    const stopInstallWindow = onSteamInstallWindow((news) => {
      if (news.state !== "closed" || waitingInstall?.id !== news.gameId) {
        return;
      }
      const game = waitingInstall;
      clearTimeout(installGiveUpTimer);
      installGiveUpTimer = setTimeout(() => {
        if (waitingInstall?.id === game.id) {
          stopWaitingForInstall();
          showNotice(`Steam didn't start installing ${game.name}.`);
        }
      }, INSTALL_GRACE_MS);
    });

    const stopPowerButton = onPowerButton((family) => {
      inputMode = family === "xbox" ? "xbox" : "playstation";
      act("power");
    });

    const openSettingsIfAsked = () =>
      takeSettingsRequest()
        .then((asked) => {
          if (asked && view !== "settings") {
            openSettings();
          }
        })
        .catch(() => {});
    openSettingsIfAsked();
    const stopOpenSettings = onOpenSettings(openSettingsIfAsked);

    const stopUpdateProgress = onUpdateProgress((percent) => {
      if (update.state === "installing") {
        update = { ...update, percent };
      }
    });

    getSession()
      .then((session) => (runningGameId = session?.gameId ?? null))
      .catch(() => (runningGameId = null));

    const stopListening = onGameSession(
      (gameId) => {
        runningGameId = gameId;
        closeLaunchOverlay();
      },
      (gameId) => {
        runningGameId = null;
        refreshLibrary();
        refreshHistory();
        if (achievementsByGame.has(gameId)) {
          const played = allGames.find((game) => game.id === gameId);
          achievementsByGame.delete(gameId);
          if (played) {
            fetchAchievements(played);
          }
        }
      },
    );

    return () => {
      clearInterval(clock);
      clearInterval(friendsTimer);
      clearInterval(updateTimer);
      stopUpdateProgress.then((stop) => stop());
      stopPowerButton.then((stop) => stop());
      stopOpenSettings.then((stop) => stop());
      stopDownloads.then((stop) => stop());
      stopConversions.then((stop) => stop());
      stopControllers.then((stop) => stop());
      stopPings.then((stop) => stop());
      stopDualSense.then((stop) => stop());
      stopInstallWindow.then((stop) => stop());
      clearTimeout(launchTimer);
      stopGamepads();
      stopListening.then((stop) => stop());
    };
  });
</script>

<svelte:window
  onkeydown={handleKeydown}
  onpointerdown={() => (inputMode = "keyboard")}
  oncontextmenu={(event) => event.preventDefault()}
/>

<div class="screen">
  {#if view === "library" || view === "settings" || view === "stats"}
    <div class="ambient" aria-hidden="true"></div>
  {/if}
  {#if view === "achievements" && achievementsGame}
    {@const art = usableImage(achievementsGame.images.hero)}
    <div class="hero-art faded" style:background={placeholderArt(achievementsGame.name)}>
      {#if art}
        <img src={art} alt="" decoding="async" onerror={() => markBroken(art)} />
      {/if}
    </div>
    <div class="scrim deep"></div>
  {/if}
  {#if view === "detail" && detailGame}
    {@const art = usableImage(detailGame.images.hero)}
    <div class="hero-art tall" style:background={placeholderArt(detailGame.name)}>
      {#if art}
        <img src={art} alt="" decoding="async" onerror={() => markBroken(art)} />
      {/if}
    </div>
    <div class="scrim detail"></div>
  {/if}
  {#if view === "home" && selected}
    {#key selected.id}
      <div class="hero-art" style:background={placeholderArt(selected.name)}>
        {#if heroUrl}
          <img src={heroUrl} alt="" decoding="async" onerror={() => markBroken(heroUrl)} />
        {/if}
      </div>
    {/key}
    <div class="scrim"></div>
  {/if}

  <div class="layout">
    <header class="top-bar">
      <span class="greeting">{greeting(now)}</span>
      <nav aria-label="Main navigation">
        <button type="button" class="tab" class:active={currentTab === "home"} aria-current={currentTab === "home" ? "page" : undefined} onclick={() => goToTab("home")}>
          Home
        </button>
        <button
          type="button"
          class="tab"
          class:active={currentTab === "library"}
          aria-current={currentTab === "library" ? "page" : undefined}
          onclick={() => goToTab("library")}
        >
          Library
        </button>
        <button
          type="button"
          class="tab"
          class:active={currentTab === "stats"}
          aria-current={currentTab === "stats" ? "page" : undefined}
          onclick={() => goToTab("stats")}
        >
          Stats
        </button>
      </nav>
      <div class="top-right">
        <BatteryIndicator />
        <span class="clock">{clockLabel(now)}</span>
        <button type="button" class="settings-button" class:active={powerOpen} aria-label="Control Center" onclick={openPower}>
          <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v9" /><path d="M6.4 6.4a8 8 0 1 0 11.2 0" /></svg>
        </button>
        <button
          type="button"
          class="settings-button"
          class:active={view === "settings"}
          class:has-update={update.state === "available"}
          aria-label={update.state === "available" ? "Settings, update available" : "Settings"}
          aria-current={view === "settings" ? "page" : undefined}
          onclick={() => (view === "settings" ? closeSettings() : openSettings())}
        >
          <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
          </svg>
        </button>
      </div>
    </header>

    {#if view === "settings"}
      <SettingsView
        {rows}
        focusedIndex={settingsIndex}
        note={settingsNote}
        onFocus={(index) => (settingsIndex = index)}
        onActivate={activateSetting}
      />
    {:else if view === "detail" && detailGame}
      <GameDetail
        game={detailGame}
        details={shownDetails}
        achievements={achievementsOf(detailGame)}
        friends={detailFriends}
        sessions={playHistory}
        running={detailGame.id === runningGameId}
        {now}
        error={launchError}
        actions={detailActionList}
        spot={viewerIndex === null ? detailSpot : null}
        {isBroken}
        onBroken={markBroken}
        onFocus={(spot) => (detailSpot = spot)}
        onAction={runDetailChoice}
        onOpenPicture={(index) => {
          detailSpot = { row: "pictures", index };
          viewerIndex = index;
        }}
      />
    {:else if view === "achievements" && achievementsGame}
      <AchievementsView
        game={achievementsGame}
        result={shownAchievements}
        achievements={orderedAchievements}
        focusedIndex={achievementIndex}
        revealed={revealedAchievements}
        onFocus={(index) => (achievementIndex = index)}
        onActivate={activateAchievement}
        onRetry={() => achievementsGame && fetchAchievements(achievementsGame, true)}
      />
    {:else if library.status === "loading"}
      <section class="message" aria-live="polite">
        <p class="message-title">Loading your library…</p>
      </section>
    {:else if library.status === "error"}
      <section class="message" role="alert">
        <p class="message-title">Couldn't read your library</p>
        <p class="message-body">{library.message}</p>
        <button type="button" class="secondary" onclick={refreshLibrary}>Try again</button>
      </section>
    {:else if view === "stats"}
      <StatsView
        games={allGames}
        sessions={playHistory}
        {now}
        period={statsPeriod}
        focusedIndex={statsIndex}
        {isBroken}
        onBroken={markBroken}
        onFocus={(index) => (statsIndex = index)}
        onOpen={openDetail}
        onPeriod={setStatsPeriod}
      />
    {:else if view === "library"}
      <LibraryView
        games={libraryGames}
        {filters}
        activeFilter={libraryFilter}
        sort={librarySort}
        focusedIndex={libraryZone === "grid" ? libraryIndex : null}
        focusedControl={libraryZone === "controls" ? controlIndex : null}
        {runningGameId}
        search={searchQuery}
        {now}
        {isBroken}
        onBroken={markBroken}
        onFilter={selectFilter}
        onCycleSort={cycleSort}
        onSearch={openSearch}
        onClearSearch={() => setSearch("")}
        onFocusGame={(index) => {
          libraryZone = "grid";
          libraryIndex = index;
        }}
        onActivate={openDetail}
        onOptions={openMenu}
        onColumns={(columns) => (libraryColumns = columns)}
      />
    {:else if !selected && allGames.length > 0}
      <section class="message">
        <p class="message-title">All your games are hidden</p>
        <p class="message-body">Open the Library to bring some back to Home.</p>
        <button type="button" class="secondary" onclick={() => switchView("library")}>Open Library</button>
      </section>
    {:else if !selected}
      <section class="message">
        <p class="message-title">No installed games found</p>
        <p class="message-body">Install a game on Steam or Epic Games, then refresh.</p>
        <button type="button" class="secondary" onclick={refreshLibrary}>Refresh</button>
      </section>
    {:else}
      <div class="main-row">
        <HomeHero
          game={selected}
          running={selectedIsRunning}
          {now}
          error={launchError}
          achievements={achievementsOf(selected)}
          onAchievements={() => selected && openAchievements(selected)}
          {isBroken}
          onBroken={markBroken}
          onPrimary={() => selected && playOrReturn(selected)}
        />
        {#if showFriends}
          <FriendsPanel
            friends={visibleFriends}
            pinned={pinnedFriends}
            loading={friendsLoading}
            needsSetup={friendsNotConnected}
            problems={friendProblems}
            focusedIndex={homeZone === "friends" && !friendsNeedSetup ? friendIndex : null}
            panelFocused={homeZone === "friends" && friendsNeedSetup}
            onConnect={(network) => (connectDialog = network)}
            onRetry={refreshFriends}
            onJoin={join}
            onTogglePin={togglePin}
          />
        {/if}
      </div>

      <section class="shelf" aria-label="Recently played">
        <h2>Recently played</h2>
        <Shelf
          games={homeGames}
          {selectedIndex}
          {runningGameId}
          {isBroken}
          onBroken={markBroken}
          onSelect={(index) => (selectedIndex = index)}
          onLaunch={playOrReturn}
          onOptions={(index) => {
            selectedIndex = index;
            openMenu(homeGames[index] ?? null);
          }}
        />
      </section>
    {/if}

    {#if view === "library" && launchError}
      <p class="error" role="alert">{launchError}</p>
    {/if}

    <Hints mode={inputMode} {hints} />
  </div>

  {#if searchOpen}
    <SearchKeyboard
      query={searchQuery}
      position={keyPosition}
      showKeys={searchWithKeys}
      resultCount={libraryGames.length}
      onInput={setSearch}
      onPressKey={pressSearchKey}
    />
  {/if}

  {#if view === "detail" && viewerIndex !== null && detailGallery}
    <ScreenshotViewer
      title={detailGallery.title}
      pictures={detailGallery.pictures}
      index={viewerIndex}
      onStep={(step) => runViewerAction(step === 1 ? "right" : "left")}
      onClose={() => (viewerIndex = null)}
    />
  {/if}

  {#if installTarget}
    <InstallDialog
      game={installTarget}
      libraries={steamLibraries}
      focusedIndex={installIndex}
      {isBroken}
      onBroken={markBroken}
      onFocus={(index) => (installIndex = index)}
      onContinue={continueInSteam}
      onCancel={closeInstall}
    />
  {/if}

  {#if waitingInstall}
    <section class="waiting" aria-live="polite">
      <span class="spinner" aria-hidden="true"></span>
      <span class="waiting-text">
        <strong>Waiting for Steam</strong>
        <span>Pick a drive and confirm in Steam's window, with ✕ in Steam's controller mode or a click. Lounge comes back once the download starts.</span>
      </span>
      <button type="button" class="waiting-stop" onclick={stopWaitingForInstall}>Stop waiting</button>
    </section>
  {/if}

  {#if notice}
    <p class="notice" role="status">{notice}</p>
  {/if}

  {#if connectDialog}
    {@const network = connectDialog}
    <ConnectDialog
      {network}
      connected={(network === "steam" ? friendsResult : psnResult).status !== "not-configured"}
      onSave={network === "steam" ? saveKey : savePsn}
      onForget={network === "steam" ? forgetKey : forgetPsn}
      onOpenPage={(page) => (page === "key" ? openSteamApiKeyPage() : openPsnPage(page))}
      onClose={() => (connectDialog = null)}
    />
  {/if}

  {#if playersGame}
    <PlayersSheet
      title={playersGame.name}
      {controllers}
      pinged={pingedControllers}
      join={playersJoin}
      focused={playersRow ?? playersRows[0] ?? null}
      layout={playersLayout}
      layoutIndex={playersLayoutIndex}
      onToggleLayout={togglePlayersLayout}
      phones={phoneLink}
      mode={inputMode}
      note={playersNote}
      onToggleJoin={togglePlayersJoin}
      onClose={closePlayers}
    />
  {/if}

  {#if settingsGame}
    <GameSettingsSheet
      title={settingsGame.name}
      lines={gameSettingLines}
      focusedIndex={gameSettingsIndex}
      mode={inputMode}
      note={gameSettingsNote}
      onFocus={(index) => (gameSettingsIndex = index)}
      onActivate={activateGameSettingLine}
      onStep={stepGameSetting}
      onClose={closeGameSettings}
    />
  {/if}

  {#if menuGame}
    <GameMenu
      title={menuGame.name}
      items={menuItems}
      focusedIndex={menuIndex}
      mode={inputMode}
      onFocus={(index) => (menuIndex = index)}
      onClose={closeMenu}
    />
  {/if}

  {#if powerOpen}
    <GameMenu
      title={powerTitle}
      items={powerItems}
      focusedIndex={powerIndex}
      mode={inputMode}
      note={powerNote ?? powerConfirmation?.note ?? outputsHint}
      onFocus={(index) => (powerIndex = index)}
      onClose={closePower}
    />
  {/if}

  {#if launching}
    <LaunchOverlay
      game={launching}
      heroUrl={usableImage(launching.images.hero)}
      logoUrl={usableImage(launching.images.logo)}
      background={placeholderArt(launching.name)}
      mode={inputMode}
    />
  {/if}
</div>

<style>
  .screen {
    position: relative;
    height: 100vh;
    overflow: hidden;
  }

  .ambient {
    position: absolute;
    inset: 0 0 auto 0;
    height: 70vh;
    background:
      radial-gradient(40% 70% at 10% 0%, rgba(94, 92, 230, 0.4) 0%, transparent 100%),
      radial-gradient(36% 60% at 48% 0%, rgba(255, 55, 95, 0.2) 0%, transparent 100%),
      radial-gradient(40% 70% at 90% 0%, rgba(100, 210, 255, 0.26) 0%, transparent 100%),
      radial-gradient(30% 50% at 70% 20%, rgba(191, 90, 242, 0.22) 0%, transparent 100%);
    mask-image: linear-gradient(180deg, #000 0%, rgba(0, 0, 0, 0.5) 50%, transparent 100%);
    animation: fade-in 0.5s var(--ease);
  }

  .hero-art {
    position: absolute;
    inset: 0 0 auto 0;
    height: 78vh;
    animation: fade-in 0.5s var(--ease);
  }

  .hero-art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center top;
  }

  .hero-art.faded {
    height: 100vh;
    filter: blur(28px) saturate(1.2);
    transform: scale(1.08);
    opacity: 0.55;
  }

  .hero-art.tall {
    height: 100vh;
  }

  .scrim.detail {
    background:
      linear-gradient(90deg, rgba(10, 10, 12, 0.94) 0%, rgba(10, 10, 12, 0.7) 40%, rgba(10, 10, 12, 0.1) 75%),
      linear-gradient(0deg, var(--bg) 0%, rgba(10, 10, 12, 0.92) 38%, rgba(10, 10, 12, 0) 65%);
  }

  .scrim.deep {
    background: linear-gradient(180deg, rgba(10, 10, 12, 0.55) 0%, rgba(10, 10, 12, 0.85) 45%, var(--bg) 100%);
  }

  .scrim {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(10, 10, 12, 0.92) 0%, rgba(10, 10, 12, 0.6) 38%, rgba(10, 10, 12, 0) 70%),
      linear-gradient(0deg, var(--bg) 0%, var(--bg) 22%, rgba(10, 10, 12, 0.7) 40%, rgba(10, 10, 12, 0) 65%);
  }

  .layout {
    --page-gutter: 64px;
    position: relative;
    height: 100%;
    padding: 36px var(--page-gutter) 32px;
    display: flex;
    flex-direction: column;
  }

  .top-bar {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    align-items: center;
  }

  .greeting,
  .clock {
    font-size: 17px;
    font-weight: 600;
  }

  .top-right {
    justify-self: end;
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .clock {
    font-variant-numeric: tabular-nums;
  }

  .settings-button {
    width: 40px;
    height: 40px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    display: grid;
    place-items: center;
    color: var(--text-secondary);
    cursor: pointer;
    position: relative;
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  .settings-button.has-update::after {
    content: "";
    position: absolute;
    top: 7px;
    right: 7px;
    width: 9px;
    height: 9px;
    border-radius: 999px;
    background: var(--live);
    box-shadow: 0 0 0 2px var(--bg);
  }

  .settings-button:hover {
    background: var(--glass);
    color: var(--text);
  }

  .settings-button.active {
    background: var(--text);
    color: var(--bg);
  }

  nav {
    display: flex;
    gap: 4px;
    padding: 5px;
    border-radius: 999px;
    background: rgba(28, 28, 32, 0.7);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }

  .tab {
    padding: 10px 22px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    font-size: 15px;
    font-weight: 500;
    cursor: pointer;
    transition:
      background 0.2s ease,
      color 0.2s ease;
  }

  .tab.active {
    background: var(--text);
    color: var(--bg);
    font-weight: 600;
  }

  .main-row {
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 48px;
  }

  .shelf {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  h2 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
  }

  .secondary {
    height: 58px;
    padding: 0 34px;
    border-radius: 999px;
    background: var(--glass);
    border: 1px solid var(--glass-border);
    font-size: 18px;
    font-weight: 600;
    cursor: pointer;
  }

  .message {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    text-align: center;
  }

  .message-title {
    margin: 0;
    font-size: 24px;
    font-weight: 600;
  }

  .message-body {
    margin: 0 0 12px;
    max-width: 480px;
    font-size: 16px;
    color: var(--text-tertiary);
  }

  .error {
    margin: 0 0 12px;
    font-size: 15px;
    color: #ff8a80;
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }

  .waiting {
    position: fixed;
    z-index: 25;
    left: 50%;
    bottom: 72px;
    width: min(760px, calc(100vw - 48px));
    box-sizing: border-box;
    padding: 18px 22px;
    border-radius: 20px;
    background: rgba(28, 28, 32, 0.94);
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .spinner {
    flex-shrink: 0;
    width: 32px;
    height: 32px;
    box-sizing: border-box;
    border-radius: 999px;
    border: 3px solid rgba(255, 255, 255, 0.15);
    border-top-color: var(--text);
    animation: spin 0.9s linear infinite;
  }

  .waiting-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 14px;
    color: var(--text-secondary);
  }

  .waiting-text strong {
    font-size: 16px;
    color: var(--text);
  }

  .waiting-stop {
    flex-shrink: 0;
    height: 40px;
    padding: 0 16px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(255, 255, 255, 0.08);
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
  }

  .notice {
    position: fixed;
    z-index: 26;
    top: 96px;
    right: 64px;
    max-width: 420px;
    margin: 0;
    padding: 14px 18px;
    border-radius: 16px;
    background: rgba(28, 28, 32, 0.94);
    border: 1px solid rgba(48, 209, 88, 0.35);
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.45);
    font-size: 15px;
    font-weight: 600;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
