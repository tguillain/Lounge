<script lang="ts">
  import { onMount } from "svelte";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import AchievementsView from "$lib/components/AchievementsView.svelte";
  import GameSettingsSheet from "$lib/components/GameSettingsSheet.svelte";
  import PlayersSheet from "$lib/components/PlayersSheet.svelte";
  import { settingsLines, stepValue } from "$lib/game-settings";
  import GameDetail from "$lib/components/GameDetail.svelte";
  import ScreenshotViewer from "$lib/components/ScreenshotViewer.svelte";
  import TopBar from "$lib/components/TopBar.svelte";
  import EmptyHome, { type EmptyAction } from "$lib/components/EmptyHome.svelte";
  import FriendsPanel from "$lib/components/FriendsPanel.svelte";
  import SidePanel from "$lib/components/SidePanel.svelte";
  import PanelControllers from "$lib/components/PanelControllers.svelte";
  import PanelGame from "$lib/components/PanelGame.svelte";
  import PanelList, { type MenuItem } from "$lib/components/PanelList.svelte";
  import PanelPower from "$lib/components/PanelPower.svelte";
  import PanelSound from "$lib/components/PanelSound.svelte";
  import Hints, { type Hint, type HintAction } from "$lib/components/Hints.svelte";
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
    getArtColor,
    getStores,
    type ArtColor,
    type Stores,
    bringLoungeBack,
    checkForUpdate,
    connectPsn,
    disconnectPsn,
    forgetSteamApiKey,
    getAudioOutputs,
    getPreferences,
    getSession,
    getVolume,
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
    setMuted,
    setToggle,
    setVolume,
    takeSettingsRequest,
    toggleFullscreen,
    watchDualSense,
  } from "$lib/api";
  import { clockLabel, lastPlayedLabel, placeholderArt, playTimeValue, sizeLabel } from "$lib/format";
  import { demo } from "$lib/demo";
  import {
    friendsItems,
    friendsProblems,
    homeFriends,
    isOnline,
    nothingConnected,
    readyFriends,
    stillLoading,
    type FriendsItem,
  } from "$lib/friends";
  import { mostPlayed, type StatsPeriod } from "$lib/stats";
  import { pulse, updateDualSense, watchGamepads } from "$lib/input/gamepad";
  import { waitingTakesBack } from "$lib/waiting";
  import { previewPlayersExtras } from "$lib/preview-library";
  import type { InputMode, PadAction } from "$lib/input/gamepad-mapping";
  import {
    availableFilters,
    DEFAULT_SORT,
    filterGames,
    moveInGrid,
    sidebarItems,
    sortGames,
    type LibraryFilter,
    type LibrarySort,
    type SidebarItem,
  } from "$lib/library";
  import { settingsRows, type SettingsRow, type SteamKeyState } from "$lib/settings";
  import { playSound, soundFor } from "$lib/sounds";
  import { FIRST_KEY, keyAt, matchesSearch, moveOnKeyboard, typeKey, type KeyPosition } from "$lib/search";
  import { applyConversion, applyDownloads } from "$lib/downloads";
  import { countLabel, isSecret, orderAchievements } from "$lib/achievements";
  import { confirmationOf, type PowerChoice } from "$lib/power";
  import { CENTER_ROWS, FIRST_SPOT, itemAt, moveSpot, spotOf, stepVolume, type QuickItem, type Spot } from "$lib/quick-menu";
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
    Volume,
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
  const REFRESH_SHOWN_MS = 600;
  /** Long enough for a list to finish scrolling to the focus. */
  const FOCUS_SETTLE_MS = 350;
  const LIGHTBAR_DELAY_MS = 150;
  const ACHIEVEMENTS_DELAY_MS = 300;

  let library = $state<LibraryState>({ status: "loading" });
  let view = $state<View>("home");
  let now = $state(demo?.now ?? new Date());
  let inputMode = $state<InputMode>(demo?.pad ?? "keyboard");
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
  let emptyIndex = $state(0);
  let refreshing = $state(false);
  let stores = $state<Stores | null>(null);
  const artColors = new SvelteMap<string, ArtColor>();
  let connectDialog = $state<FriendNetwork | null>(null);
  let connectDialogElement = $state<ReturnType<typeof ConnectDialog>>();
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
  /** In the list that replaces the blocks: the outputs, or a confirmation. */
  let powerIndex = $state(0);
  let powerSpot = $state<Spot>(FIRST_SPOT);
  let volume = $state<Volume | null>(null);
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
  const friendItems = $derived(friendsItems(visibleFriends, friendsNotConnected, friendProblems));
  const onlineCount = $derived(allFriends.filter(isOnline).length);
  const focusedItem = $derived<FriendsItem | null>(homeZone === "friends" ? (friendItems[friendIndex] ?? null) : null);
  const focusedFriend = $derived<Friend | null>(focusedItem?.kind === "friend" ? focusedItem.friend : null);
  const sidebar = $derived(sidebarItems(filters));
  /** With no game to show, the filters are the only place to be. */
  const libraryOnSidebar = $derived(libraryZone === "controls" || libraryGames.length === 0);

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

  /** The image the focused card shows and projects: covers in the library, wide art elsewhere. */
  const glowArt = $derived(
    lightbarGame
      ? ((view === "library" ? lightbarGame.images.cover : null) ?? lightbarGame.images.header ?? lightbarGame.images.hero)
      : null,
  );
  const glowKey = $derived(lightbarGame ? `${lightbarGame.id} ${glowArt}` : "");

  $effect(() => {
    const game = lightbarGame;
    const art = glowArt;
    const key = glowKey;
    if (game && !artColors.has(key)) {
      getArtColor(game, art)
        .then((color) => artColors.set(key, color))
        .catch(() => {});
    }
  });

  const glow = $derived(artColors.get(glowKey) ?? [255, 255, 255]);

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
    friendIndex = Math.min(friendIndex, Math.max(0, friendItems.length - 1));
    if (friendItems.length === 0) {
      homeZone = "shelf";
    }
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
      friendIndex = Math.max(0, friendItems.findIndex((item) => item.kind === "friend" && item.friend.id === friend.id));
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

  const refreshEmpty = async () => {
    if (refreshing) {
      return;
    }
    refreshing = true;
    const seen = new Promise((done) => setTimeout(done, REFRESH_SHOWN_MS));
    const found = getStores()
      .then((next) => (stores = next))
      .catch(() => {});
    await Promise.all([refreshLibrary(), refreshOwned(), found, seen]);
    refreshing = false;
    if (!allGames.some((game) => game.installed)) {
      showNotice("Checked again: no installed game yet.");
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
          installing: detailGame.download !== null && detailGame.download.kind !== "update",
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
        startConversion(game);
      } else if (!game.installed) {
        openInstall(game);
      } else {
        playOrReturn(game);
      }
    } else if (action === "else") {
      goToTab("home");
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
              icon: "trophy" as const,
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
              icon: "close" as const,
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
        icon: "players" as const,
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
              icon: "sliders" as const,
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
        icon: game.hidden ? ("show" as const) : ("hide" as const),
        label: game.installed ? (game.hidden ? "Show on Home" : "Hide from Home") : game.hidden ? "Show in Not installed" : "Hide",
        run: () => {
          closeMenu();
          toggleHidden(game);
        },
      },
    ];
  });

  const menuItems = $derived(gameMenuItems);
  const menuLines = $derived.by<string[]>(() => {
    if (!menuGame) {
      return [];
    }
    const lastPlayed = lastPlayedLabel(menuGame.lastPlayed, now.getTime() / 1000);
    const total = menuGame.playTime ? `${playTimeValue(menuGame.playTime)} in total` : null;
    return [
      lastPlayed ? `Last played ${lastPlayed}` : "Never played",
      [total, sizeLabel(menuGame.sizeOnDisk)].filter(Boolean).join(" · "),
    ].filter(Boolean);
  });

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
    powerSpot = FIRST_SPOT;
    powerOpen = true;
    loadOutputs();
    getVolume()
      .then((loaded) => (volume = loaded))
      .catch(() => (volume = null));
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
  };

  const pickOutput = async (output: AudioOutput) => {
    if (output.current || !outputs) {
      return;
    }
    powerNote = null;
    try {
      await setAudioOutput(output);
      outputs = markCurrent(outputs, output.id);
      volume = await getVolume().catch(() => volume);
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
      // On Cancel, as in the quick menu.
      powerIndex = 1;
    } else {
      carryOut(choice);
    }
  };

  const cancelPowerConfirm = () => {
    powerConfirm = null;
  };

  const powerConfirmation = $derived(powerConfirm ? confirmationOf(powerConfirm) : null);

  const changeVolume = async (level: number) => {
    powerNote = null;
    try {
      if (volume) {
        volume = { ...volume, level };
      }
      volume = await setVolume(level);
    } catch (error) {
      powerNote = String(error);
    }
  };

  const toggleSound = async () => {
    powerNote = null;
    try {
      volume = await setMuted(volume ? !volume.muted : true);
    } catch (error) {
      powerNote = String(error);
    }
  };

  const activatePower = (item: QuickItem) => {
    if (item === "sound" || item === "volume") {
      toggleSound();
    } else if (item === "output") {
      openOutputs();
    } else if (item === "settings") {
      closePower();
      openSettings();
    } else if (item === "quit-lounge") {
      choosePower("quit");
    } else if (item === "sleep" || item === "restart" || item === "shut-down") {
      choosePower(item);
    }
  };

  const focusPower = (item: QuickItem) => (powerSpot = spotOf(CENTER_ROWS, item));

  /** What takes the place of the blocks: a confirmation, or the outputs. */
  const powerItems = $derived.by<MenuItem[]>(() => {
    const choice = powerConfirm;
    if (choice && powerConfirmation) {
      return [
        { id: "confirm", label: powerConfirmation.action, run: () => carryOut(choice) },
        { id: "cancel", label: "Cancel", run: cancelPowerConfirm },
      ];
    }
    if (outputs?.length === 0) {
      return [{ id: "no-output", label: "No sound output found", run: leaveOutputs }];
    }
    return (outputs ?? []).map((output) => ({
      id: output.id,
      label: outputTitle(output),
      value: output.current ? "In use" : undefined,
      run: () => pickOutput(output),
    }));
  });

  const powerListed = $derived(choosingOutput || powerConfirmation !== null);
  const powerTitle = $derived(powerConfirmation?.title ?? "Sound output");
  const powerFocused = $derived(powerListed ? null : itemAt(CENTER_ROWS, powerSpot));
  const outputsHint = $derived(
    choosingOutput && outputs?.length === 1 ? "Turn on your TV or plug in headphones to see more outputs here." : null,
  );

  const runPowerAction = (action: PadAction) => {
    if (!powerListed && (action === "up" || action === "down" || action === "left" || action === "right")) {
      if (powerFocused === "volume" && volume && (action === "left" || action === "right")) {
        changeVolume(stepVolume(volume.level, action));
      } else {
        powerSpot = moveSpot(CENTER_ROWS, powerSpot, action);
      }
      feedback();
    } else if (!powerListed && action === "confirm" && powerFocused) {
      activatePower(powerFocused);
    } else if (action === "up" || action === "down") {
      const step = action === "down" ? 1 : -1;
      powerIndex = powerItems.length > 0 ? (powerIndex + step + powerItems.length) % powerItems.length : 0;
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

  const useControl = (item: SidebarItem) => {
    if (item.kind === "search") {
      openSearch();
    } else if (item.kind === "filter") {
      selectFilter(item.filter.id);
    } else {
      librarySort = item.sort;
      libraryIndex = 0;
    }
    controlIndex = Math.max(0, sidebar.findIndex((entry) => sameControl(entry, item)));
  };

  const sameControl = (a: SidebarItem, b: SidebarItem) =>
    a.kind === b.kind &&
    (a.kind !== "filter" || (b.kind === "filter" && a.filter.id === b.filter.id)) &&
    (a.kind !== "sort" || (b.kind === "sort" && a.sort === b.sort));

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

  const activateFriendsItem = (item: FriendsItem) => {
    if (item.kind === "friend") {
      if (item.friend.joinUri) {
        join(item.friend);
      }
    } else if (item.kind === "connect") {
      connectDialog = item.network;
    } else {
      refreshFriends();
    }
  };

  const runFriendsAction = (action: PadAction) => {
    if (action === "up" || action === "down") {
      if (action === "down" && friendIndex >= friendItems.length - 1) {
        homeZone = "shelf";
        feedback();
        return;
      }
      const next = Math.max(0, friendIndex + (action === "down" ? 1 : -1));
      if (next !== friendIndex) {
        friendIndex = next;
        feedback();
      }
    } else if (action === "left" || action === "back") {
      homeZone = "shelf";
    } else if (action === "confirm" && focusedItem) {
      activateFriendsItem(focusedItem);
    } else if (action === "options" && focusedFriend) {
      togglePin(focusedFriend);
    }
  };

  const sheetOpen = $derived(
    Boolean(menuGame || powerOpen || playersGame || settingsGame || installTarget || connectDialog || launching || searchOpen),
  );
  /** A sheet or a dialog holds the controller: nothing behind it is lit. */
  const covered = $derived(sheetOpen && (!searchOpen || searchWithKeys));
  const waitingBack = $derived(waitingTakesBack({ waiting: waitingInstall !== null, sheetOpen, view }));

  const emptyHome = $derived.by<{ title: string; body: string; actions: EmptyAction[] } | null>(() => {
    if (library.status === "loading") {
      return { title: "Loading your library…", body: "", actions: [] };
    }
    if (library.status === "error") {
      return { title: "Couldn't read your library", body: library.message, actions: [{ label: "Try Again", run: refreshLibrary }] };
    }
    if (selected) {
      return null;
    }
    if (allGames.some((game) => game.installed)) {
      return {
        title: "All your games are hidden",
        body: "Open the Library to bring some back to Home.",
        actions: [{ label: "Open Library", run: () => switchView("library") }],
      };
    }
    const onMac = switchSetup?.available ?? false;
    const actions: EmptyAction[] = [{ label: refreshing ? "Refreshing…" : "Refresh", run: refreshEmpty }];
    if (allGames.length > 0) {
      actions.push({ label: "Open Library", run: () => switchView("library") });
    } else if (!onMac && steamKeyState === "missing") {
      actions.push({ label: "Connect Steam", run: () => (connectDialog = "steam") });
    } else if (onMac) {
      actions.push({ label: "Choose Folders", run: openSettings });
    }
    return {
      title: "No games installed yet",
      body: onMac
        ? "Add a Switch game to your games folder, or a dump to convert, and it lights up here."
        : allGames.length === 0 && steamKeyState === "missing"
          ? "Install a game from Steam or Epic Games and it lights up here, or connect Steam to see the games you already own."
          : "Install a game from Steam or Epic Games and it lights up here.",
      actions,
    };
  });

  const storeLines = $derived.by(() => {
    if (library.status !== "ready" || allGames.some((game) => game.installed)) {
      return [];
    }
    if (switchSetup?.available) {
      return [{ name: "Switch", status: "No games in your folder" }];
    }
    if (!stores) {
      return [];
    }
    const status = (found: boolean) => (found ? "No games installed" : "Not found");
    return [
      { name: "Steam", status: status(stores.steam) },
      { name: "Epic Games", status: status(stores.epic) },
    ];
  });

  const runEmptyAction = (action: PadAction) => {
    const actions = emptyHome?.actions ?? [];
    if (action === "left" || action === "right") {
      const next = Math.max(0, Math.min(actions.length - 1, emptyIndex + (action === "right" ? 1 : -1)));
      if (next !== emptyIndex) {
        emptyIndex = next;
        feedback();
      }
    } else if (action === "confirm") {
      actions[Math.min(emptyIndex, actions.length - 1)]?.run();
    }
  };

  const runHomeAction = (action: PadAction) => {
    if (emptyHome) {
      runEmptyAction(action);
    } else if (homeZone === "friends") {
      runFriendsAction(action);
    } else if (action === "up" && showFriends && friendItems.length > 0) {
      homeZone = "friends";
      friendIndex = 0;
      feedback();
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
    if (action === "up" || action === "down") {
      const next = Math.max(0, Math.min(sidebar.length - 1, controlIndex + (action === "down" ? 1 : -1)));
      if (next !== controlIndex) {
        controlIndex = next;
        feedback();
      }
    } else if (action === "right" && libraryGames.length > 0) {
      libraryZone = "grid";
      feedback();
    } else if (action === "confirm" && sidebar[controlIndex]) {
      libraryZone = "controls";
      useControl(sidebar[controlIndex]);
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

  const toSidebar = () => {
    libraryZone = "controls";
    controlIndex = Math.max(
      0,
      sidebar.findIndex((item) => item.kind === "filter" && item.filter.id === libraryFilter),
    );
    feedback();
  };

  const runLibraryAction = (action: PadAction) => {
    if (libraryOnSidebar) {
      runControlsAction(action);
      return;
    }
    if (action === "left" || action === "right" || action === "up" || action === "down") {
      const move = moveInGrid(libraryIndex, action, libraryColumns, libraryGames.length);
      if (move.leftEdge) {
        toSidebar();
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
    if (keyDialogOpen) {
      if (action === "back") {
        connectDialog = null;
      } else {
        connectDialogElement?.act(action);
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
    if (action === "back" && waitingBack) {
      stopWaitingForInstall();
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
    } else if (library.status !== "ready") {
      runEmptyAction(action);
    } else if (view === "stats") {
      runStatsAction(action);
    } else {
      runLibraryAction(action);
    }
  };

  let banner = $state<HTMLElement>();
  let bannerTop = $state(false);

  $effect(() => {
    if (!waitingInstall) {
      return;
    }
    focusKey();
    detailSpot;
    const settled = setTimeout(() => {
      const focused = document.querySelector(".screen .focused");
      if (focused && banner) {
        const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
        bannerTop = focused.getBoundingClientRect().bottom > window.innerHeight - 1.4 * rem - banner.offsetHeight;
      }
    }, FOCUS_SETTLE_MS);
    return () => clearTimeout(settled);
  });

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
      emptyIndex,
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
      powerSpot.row,
      powerSpot.column,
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

  /** A page scrolling under a still pointer also raises the event: only real moves count. */
  const notePointer = (event: PointerEvent) => {
    if (event.movementX !== 0 || event.movementY !== 0) {
      pointerUsed = true;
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

  const settingsHint = $derived<Hint>({ action: "menu", label: "Settings", side: "end", dot: update.state === "available" });
  const powerHint = $derived<Hint[]>(runningGameId ? [] : [{ action: "power", label: "Control Center", side: "end" }]);

  /** The last thing used: with the pad, the hints are the design's own. */
  let pointerUsed = $state(false);
  const atDesk = $derived(inputMode === "keyboard" || pointerUsed);

  const screenHints = $derived.by<Hint[]>(() => {
    // These sheets carry their own reminders.
    if (playersGame || settingsGame || launching) {
      return [];
    }
    if (powerOpen) {
      const onVolume = powerFocused === "volume";
      return [
        ...(onVolume ? [{ action: "navigate" as const, label: "Volume" }] : []),
        { action: "confirm", label: onVolume ? (volume?.muted ? "Unmute" : "Mute") : "Select" },
        { action: "back", label: powerListed ? "Back" : "Close" },
      ];
    }
    if (menuGame) {
      return [
        { action: "confirm", label: "Select" },
        { action: "back", label: "Close" },
      ];
    }
    if (connectDialog) {
      return [
        { action: "confirm", label: "Select" },
        { action: "back", label: "Close" },
      ];
    }
    if (installTarget) {
      return [
        { action: "confirm", label: installIndex === 0 ? "Continue in Steam" : "Cancel" },
        { action: "back", label: "Cancel" },
      ];
    }
    if (searchOpen) {
      return searchWithKeys
        ? [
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
      const installing = detailActionList[0] === "else";
      const confirmLabel =
        detailSpot.row === "pictures"
          ? "View"
          : installing
            ? "Select"
            : choice === "play"
              ? detailGame?.id === runningGameId
                ? "Back to game"
                : detailGame?.installed === false
                  ? detailGame.store === "switch"
                    ? "Convert"
                    : "Install"
                  : "Play"
              : "Open";
      return [
        { action: "confirm", label: confirmLabel },
        { action: "options", label: "Options" },
        { action: "back", label: "Back" },
        ...(atDesk ? [settingsHint, ...powerHint] : []),
      ];
    }
    if (view === "achievements") {
      const focused = orderedAchievements[achievementIndex];
      return [
        ...(orderedAchievements.length > 1 ? [{ action: "navigate" as const, label: "Scroll" }] : []),
        ...(focused && isSecret(focused) && !revealedAchievements.has(focused.id) ? [{ action: "confirm" as const, label: "Reveal" }] : []),
        ...(shownAchievements.status === "failed" ? [{ action: "confirm" as const, label: "Try again" }] : []),
        { action: "back", label: "Back" },
        ...(atDesk ? [settingsHint, ...powerHint] : []),
      ];
    }
    if (view === "settings" && capturingShortcut) {
      return [{ action: "back", label: "Cancel" }];
    }
    if (view === "settings") {
      const row = rows[settingsIndex];
      return [
        ...(row && !(row.kind === "action" && row.inert)
          ? [{ action: "confirm" as const, label: row.kind === "toggle" ? "Turn on or off" : row.kind === "path" ? "Choose" : row.action === "update" ? (row.value ?? "Select") : "Select" }]
          : []),
        { action: "back", label: "Back" },
        ...(atDesk ? powerHint : []),
      ];
    }
    if (view === "stats") {
      return [
        ...(focusedStatsGame ? [{ action: "confirm" as const, label: "Open" }] : []),
        { action: "back", label: "Home" },
        settingsHint,
        ...(atDesk ? powerHint : []),
      ];
    }
    if (view === "library") {
      return [
        { action: "confirm", label: libraryOnSidebar ? "Select" : "Open" },
        ...(libraryOnSidebar ? [] : [{ action: "options" as const, label: "Options" }]),
        { action: "back", label: searchQuery ? "Clear search" : "Home" },
        settingsHint,
        ...(atDesk ? powerHint : []),
        { action: "fullscreen", label: "Full screen", side: "end" },
      ];
    }
    const tail: Hint[] = [settingsHint, ...powerHint, { action: "fullscreen", label: "Full screen", side: "end" }];
    if (emptyHome) {
      const action = emptyHome.actions[Math.min(emptyIndex, emptyHome.actions.length - 1)];
      return [...(action ? [{ action: "confirm" as const, label: action.label }] : []), ...tail];
    }
    if (homeZone === "friends") {
      return [
        ...(focusedItem && focusedItem.kind !== "friend" ? [{ action: "confirm" as const, label: "Select" }] : []),
        ...(focusedFriend?.joinUri ? [{ action: "confirm" as const, label: "Join" }] : []),
        ...(focusedFriend ? [{ action: "options" as const, label: pinnedFriends.has(focusedFriend.id) ? "Unpin" : "Pin" }] : []),
        { action: "back", label: "Back to games" },
        ...tail,
      ];
    }
    return [
      { action: "confirm", label: selectedIsRunning ? "Back to game" : "Play" },
      { action: "down", label: "Game Page" },
      ...(showFriends && friendItems.length > 0 ? [{ action: "up" as const, label: "Friends" }] : []),
      { action: "options", label: "Options" },
      ...tail,
    ];
  });

  /** The focused button shows the key that presses it: the hint would say it twice. */
  const keyInButton = $derived(
    inputMode !== "keyboard" &&
      !covered &&
      ((view === "home" && homeZone === "shelf") ||
        (view === "detail" && viewerIndex === null && detailSpot.row === "actions" && ["play", "else"].includes(detailActionList[detailSpot.index] ?? ""))),
  );

  /** The banner carries ○ while it means "Stop waiting". */
  const hints = $derived(
    screenHints.filter((hint) => !(waitingBack && hint.action === "back") && !(keyInButton && hint.action === "confirm")),
  );

  /** The hints are buttons too, for the mouse: Settings and Control Center live there. */
  const pressHint = (action: HintAction) => {
    if (action === "fullscreen") {
      toggleFullscreen();
    } else if (action !== "navigate" && action !== "tabs") {
      act(action);
    }
  };

  /** Puts the browser preview on one screen of the design. */
  const stage = async () => {
    const scene = demo?.scene;
    if (!scene) {
      return;
    }
    await Promise.all([refreshLibrary(), refreshOwned(), refreshFriends(), refreshHistory()]);
    if (scene === "library") {
      view = "library";
      libraryIndex = Math.max(0, libraryGames.findIndex((game) => game.name === "The Depths"));
    } else if (scene === "game" || scene === "installing") {
      view = "library";
      openDetail(installedGames.find((game) => game.name === (scene === "game" ? "The Depths" : "Glass City") || (scene === "game" && game.id === "preview:The Depths")) ?? null);
    } else if (scene === "stats") {
      goToTab("stats");
    } else if (scene === "settings") {
      openSettings();
    } else if (scene === "achievements") {
      if (selected) {
        openAchievements(selected);
      }
    } else if (scene === "friends") {
      homeZone = "friends";
    } else if (scene === "search") {
      openSearch();
    } else if (scene === "menu") {
      openMenu(selected);
    } else if (scene === "connect") {
      connectDialog = "steam";
    } else if (scene === "viewer") {
      openDetail(selected);
      await new Promise((done) => setTimeout(done, 500));
      detailSpot = { row: "pictures", index: 0 };
      viewerIndex = 0;
    } else if (scene === "players" && selected) {
      await openPlayers(selected);
      if (demo?.controllers) {
        playersJoin = previewPlayersExtras.join;
        playersLayout = [1];
        playersRow = "join";
        phoneLink = previewPlayersExtras.phones;
      }
    } else if (scene === "install") {
      const owned = allGames.find((game) => !game.installed);
      if (owned) {
        openInstall(owned);
      }
    } else if (scene === "power") {
      openPower();
    } else if (scene === "emptysearch") {
      switchView("library");
      setSearch("zzz");
    }
  };

  onMount(() => {
    getStores()
      .then((found) => (stores = found))
      .catch(() => {});
    stage();
    refreshLibrary();
    refreshOwned();
    refreshFriends();
    refreshHistory();
    loadPreferences().then(lookForUpdate);

    const stopGamepads = watchGamepads((action, family) => {
      inputMode = family;
      pointerUsed = false;
      act(action);
    });

    const clock = setInterval(() => {
      if (document.visibilityState === "visible" && !demo?.now) {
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
      pointerUsed = false;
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
  onpointermove={notePointer}
  onpointerdown={() => (inputMode = "keyboard")}
  oncontextmenu={(event) => event.preventDefault()}
/>

<div class="screen" style:--glow={glow.join(", ")}>
  {#if view === "library" || view === "settings" || view === "stats" || (view === "home" && !selected)}
    <div class="ambient" aria-hidden="true"></div>
  {/if}
  {#if view === "home" && selected}
    {#key selected.id}
      <div class="hero-art" style:background={heroUrl ? undefined : placeholderArt(selected.name)}>
        {#if heroUrl}
          <img src={heroUrl} alt="" decoding="async" onerror={() => markBroken(heroUrl)} />
        {/if}
      </div>
    {/key}
    <div class="scrim home"></div>
  {:else if view === "home"}
    <div class="scrim nothing"></div>
  {:else if view === "detail" && detailGame}
    {@const art = usableImage(detailGame.images.hero)}
    <div class="hero-art" style:background={art ? undefined : placeholderArt(detailGame.name)}>
      {#if art}
        <img src={art} alt="" decoding="async" onerror={() => markBroken(art)} />
      {/if}
    </div>
    <div class="scrim detail"></div>
  {:else if view === "achievements" && achievementsGame}
    {@const art = usableImage(achievementsGame.images.hero)}
    <div class="hero-art faded" style:background={art ? undefined : placeholderArt(achievementsGame.name)}>
      {#if art}
        <img src={art} alt="" decoding="async" onerror={() => markBroken(art)} />
      {/if}
    </div>
    <div class="scrim deep"></div>
  {/if}

  {#if view === "settings"}
    <div class="layout">
      <SettingsView
        {rows}
        focusedIndex={covered ? -1 : settingsIndex}
        note={settingsNote}
        onFocus={(index) => (settingsIndex = index)}
        onActivate={activateSetting}
      />
    </div>
  {:else if view === "detail" && detailGame}
    <div class="layout">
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
        mode={inputMode}
        spot={viewerIndex === null && !covered ? detailSpot : null}
        {isBroken}
        onBroken={markBroken}
        onFocus={(spot) => (detailSpot = spot)}
        onAction={runDetailChoice}
        onOpenPicture={(index) => {
          detailSpot = { row: "pictures", index };
          viewerIndex = index;
        }}
      />
    </div>
  {:else if view === "achievements" && achievementsGame}
    <div class="layout">
      <AchievementsView
        game={achievementsGame}
        result={shownAchievements}
        achievements={orderedAchievements}
        focusedIndex={covered ? -1 : achievementIndex}
        revealed={revealedAchievements}
        onFocus={(index) => (achievementIndex = index)}
        onActivate={activateAchievement}
        onRetry={() => achievementsGame && fetchAchievements(achievementsGame, true)}
      />
    </div>
  {:else if view === "stats" && library.status === "ready"}
    <div class="layout">
      <StatsView
        games={allGames}
        sessions={playHistory}
        {now}
        period={statsPeriod}
        focusedIndex={covered ? null : statsIndex}
        {isBroken}
        onBroken={markBroken}
        onFocus={(index) => (statsIndex = index)}
        onOpen={openDetail}
        onPeriod={setStatsPeriod}
      />
    </div>
  {:else if view === "library" && library.status === "ready"}
    <LibraryView
      games={libraryGames}
      {sidebar}
      activeFilter={libraryFilter}
      sort={librarySort}
      focusedIndex={covered || libraryOnSidebar ? null : libraryIndex}
      focusedControl={!covered && libraryOnSidebar ? controlIndex : null}
      {runningGameId}
      search={searchQuery}
      {now}
      mode={inputMode}
      {isBroken}
      onBroken={markBroken}
      onControl={useControl}
      onClearSearch={() => setSearch("")}
      onFocusGame={(index) => {
        libraryZone = "grid";
        libraryIndex = index;
      }}
      onActivate={openDetail}
      onOptions={openMenu}
      onColumns={(columns) => (libraryColumns = columns)}
    />
  {:else if emptyHome}
    <EmptyHome
      mode={inputMode}
      title={emptyHome.title}
      body={emptyHome.body}
      actions={emptyHome.actions}
      focusedIndex={covered ? -1 : Math.min(emptyIndex, emptyHome.actions.length - 1)}
      heading={switchSetup?.available ? "On this Mac" : "On this PC"}
      stores={storeLines}
      onFocus={(index) => (emptyIndex = index)}
    />
  {:else if selected}
    <div class="layout home">
      <div class="main-row">
        <HomeHero
          game={selected}
          running={selectedIsRunning}
          {now}
          error={launchError}
          achievements={achievementsOf(selected)}
          onAchievements={() => selected && openAchievements(selected)}
          mode={inputMode}
          keyed={inputMode !== "keyboard" && homeZone === "shelf"}
          onPrimary={() => selected && playOrReturn(selected)}
          {isBroken}
          onBroken={markBroken}
        />
        {#if showFriends}
          <FriendsPanel
            items={friendItems}
            {onlineCount}
            pinned={pinnedFriends}
            loading={friendsLoading}
            needsSetup={friendsNotConnected}
            problems={friendProblems}
            focusedIndex={!covered && homeZone === "friends" ? friendIndex : null}
            onActivate={activateFriendsItem}
            onTogglePin={togglePin}
          />
        {/if}
      </div>
    </div>
    <section class="shelf" aria-label="Recently played">
      <h2>Recently Played</h2>
      <Shelf
        games={homeGames}
        {selectedIndex}
        active={!covered && homeZone === "shelf"}
        {runningGameId}
        {isBroken}
        onBroken={markBroken}
        onSelect={(index) => {
          homeZone = "shelf";
          selectedIndex = index;
        }}
        onLaunch={playOrReturn}
        onOptions={(index) => {
          selectedIndex = index;
          openMenu(homeGames[index] ?? null);
        }}
      />
    </section>
  {/if}

  {#if !powerOpen && !menuGame}
    <TopBar current={currentTab} mode={inputMode} clock={clockLabel(now)} {controllers} onTab={goToTab} />
  {/if}

  {#if view === "library" && launchError}
    <p class="error" role="alert">{launchError}</p>
  {/if}

  <!-- The side panel carries its own. -->
  {#if !menuGame && !powerOpen}
    <div class="hints-bar" class:over={connectDialog !== null || installTarget !== null || (view === "detail" && viewerIndex !== null)}>
      <Hints mode={inputMode} {hints} onPress={pressHint} />
    </div>
  {/if}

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
    <section class="waiting surface" class:top={bannerTop} bind:this={banner} aria-live="polite">
      <span class="spinner" aria-hidden="true"></span>
      <span class="waiting-text">
        <strong>Waiting for Steam</strong>
        <span>Pick a drive and confirm in Steam's window, with ✕ in Steam's controller mode or a click. Lounge comes back once the download starts.</span>
      </span>
      {#if waitingBack}
        <div class="stop">
          <Hints mode={inputMode} hints={[{ action: "back", label: "Stop waiting" }]} onPress={stopWaitingForInstall} />
        </div>
      {:else}
        <button type="button" class="btn" onclick={stopWaitingForInstall}>Stop waiting</button>
      {/if}
    </section>
  {/if}

  {#if notice}
    <p class="notice surface" role="status">{notice}</p>
  {/if}

  {#if connectDialog}
    {@const network = connectDialog}
    <ConnectDialog
      bind:this={connectDialogElement}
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
      onHint={pressHint}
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
      onHint={pressHint}
      onClose={closeGameSettings}
    />
  {/if}

  {#if menuGame}
    <SidePanel label="Options" {now} mode={inputMode} {hints} showBattery={controllers.length < 2} onClose={closeMenu} onHint={pressHint}>
      <PanelGame game={menuGame} fallbackName={menuGame.name} lines={menuLines} />
      <PanelList items={menuItems} focusedIndex={menuIndex} onFocus={(index) => (menuIndex = index)} />
    </SidePanel>
  {/if}

  {#if powerOpen}
    <SidePanel label="Control Center" {now} mode={inputMode} {hints} showBattery={controllers.length < 2} onClose={closePower} onHint={pressHint}>
      {#if powerListed}
        <PanelList
          title={powerTitle}
          note={powerConfirmation?.note ?? outputsHint}
          items={powerItems}
          focusedIndex={powerIndex}
          onFocus={(index) => (powerIndex = index)}
        />
      {:else}
        <PanelSound {outputs} {volume} focused={powerFocused} onFocus={focusPower} onActivate={activatePower} onVolume={changeVolume} />
        {#if controllers.length > 1}
          <PanelControllers {controllers} pinged={pingedControllers} />
        {/if}
      {/if}
      {#if powerNote}
        <p class="error" role="alert">{powerNote}</p>
      {/if}
      {#if !powerListed}
        <PanelPower items={CENTER_ROWS[CENTER_ROWS.length - 1]} focused={powerFocused} onFocus={focusPower} onActivate={activatePower} />
      {/if}
    </SidePanel>
  {/if}

  {#if launching}
    <LaunchOverlay
      game={launching}
      heroUrl={usableImage(launching.images.hero)}
      logoUrl={usableImage(launching.images.logo)}
      background={placeholderArt(launching.name)}
      mode={inputMode}
      onHint={pressHint}
    />
  {/if}
</div>

<style>
  .screen {
    position: relative;
    height: 100vh;
    overflow: hidden;
  }

  .hero-art,
  .scrim {
    position: absolute;
    inset: 0;
  }

  .hero-art {
    animation: fade-in 0.28s ease;
  }

  .hero-art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center top;
  }

  .hero-art.faded {
    filter: blur(0.4rem) saturate(1.2);
    transform: scale(1.08);
    opacity: 0.55;
  }

  .scrim.home {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(10, 10, 12, 0.92) 0%, rgba(10, 10, 12, 0.6) 38%, rgba(10, 10, 12, 0) 70%),
      linear-gradient(0deg, var(--bg) 0%, var(--bg) 22%, rgba(10, 10, 12, 0.7) 40%, rgba(10, 10, 12, 0) 65%);
  }

  .scrim.detail {
    background:
      linear-gradient(90deg, rgba(10, 10, 12, 0.94) 0%, rgba(10, 10, 12, 0.7) 40%, rgba(10, 10, 12, 0.1) 75%),
      linear-gradient(0deg, var(--bg) 0%, rgba(10, 10, 12, 0.92) 38%, rgba(10, 10, 12, 0) 65%);
  }

  .scrim.deep {
    background: linear-gradient(180deg, rgba(11, 11, 13, 0.55) 0%, rgba(11, 11, 13, 0.85) 45%, var(--bg) 100%);
  }

  /* The only light of an empty room, on the button in focus. */
  .scrim.nothing {
    background: radial-gradient(9rem 5.6rem at 1.9rem calc(100% - 5.6rem), rgba(255, 255, 255, 0.13) 0, rgba(255, 255, 255, 0.045) 45%, rgba(255, 255, 255, 0) 100%);
  }

  .shelf {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 1.02rem;
    display: flex;
    flex-direction: column;
    gap: 0.24rem;
  }

  .shelf h2 {
    position: relative;
    z-index: 3;
    margin: 0 var(--gutter);
    font-size: 0.2rem;
    line-height: 0.26rem;
    font-weight: 600;
  }

  .hints-bar {
    position: absolute;
    z-index: 5;
    left: var(--gutter);
    right: var(--gutter);
    bottom: 0.32rem;
    pointer-events: none;
  }

  .hints-bar :global(.hint) {
    pointer-events: auto;
  }

  .hints-bar.over {
    z-index: 32;
  }

  .error {
    position: absolute;
    z-index: 5;
    left: var(--gutter);
    bottom: 1.1rem;
    margin: 0;
    font-size: 0.25rem;
    color: var(--danger);
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }

  /* Over the page, under every sheet. */
  .waiting {
    /* Opaque: it can sit over a title or a cover. */
    background: #1e1e22;
    position: fixed;
    z-index: 9;
    left: 50%;
    bottom: 1.3rem;
    width: 13rem;
    padding: 0.32rem 0.4rem;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 0.28rem;
  }

  .waiting.top {
    top: 1.3rem;
    bottom: auto;
  }

  .stop :global(.hints) {
    height: 0.64rem;
  }

  .stop :global(.hint) {
    height: 0.64rem;
    padding: 0 0.3rem 0 0.14rem;
    border-radius: 0.32rem;
    background: var(--fill);
  }

  .spinner {
    flex-shrink: 0;
    width: 0.56rem;
    height: 0.56rem;
    border-radius: 50%;
    border: 0.05rem solid rgba(255, 255, 255, 0.15);
    border-top-color: var(--text);
    animation: spin 0.9s linear infinite;
  }

  .waiting-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.04rem;
    font-size: 0.25rem;
    color: var(--text-secondary);
  }

  .waiting-text strong {
    font-size: 0.29rem;
    color: var(--text);
  }

  .waiting .btn {
    height: 0.64rem;
    font-size: 0.25rem;
  }

  .notice {
    position: fixed;
    z-index: 26;
    top: 1.4rem;
    right: var(--gutter);
    max-width: 7rem;
    margin: 0;
    padding: 0.24rem 0.32rem;
    font-size: 0.25rem;
    font-weight: 600;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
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

  .layout {
    position: absolute;
    inset: 0;
    padding: 0.86rem var(--gutter) 0.56rem;
    display: flex;
    flex-direction: column;
  }

  .layout.home {
    bottom: 3.5rem;
    padding-bottom: 0;
  }

  .main-row {
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.48rem;
  }
</style>
