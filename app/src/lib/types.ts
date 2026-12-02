export type Store = "steam" | "epic" | "switch";

export type GameImages = {
  hero: string | null;
  logo: string | null;
  logoIsDark: boolean;
  header: string | null;
  cover: string | null;
};

export type Download = {
  kind: "install" | "update" | "convert";
  state: "downloading" | "paused" | "queued";
  percent: number | null;
};

export type Game = {
  id: string;
  store: Store;
  name: string;
  lastPlayed: number;
  sizeOnDisk: number;
  playTime: number | null;
  recentPlayTime: number | null;
  launchUri: string;
  images: GameImages;
  installed: boolean;
  hidden: boolean;
  download: Download | null;
};

export type PlaySession = {
  gameId: string;
  start: number;
  end: number;
};

export type Session = {
  gameId: string;
  startedAt: number;
  game: Game | null;
};

export type Presence = "in-game" | "online" | "away" | "offline";

export type FriendNetwork = "steam" | "psn";

export type Friend = {
  id: string;
  network: FriendNetwork;
  name: string;
  avatar: string | null;
  presence: Presence;
  game: string | null;
  platform: string | null;
  joinUri: string | null;
};

export type FriendsResult =
  | { status: "loading" }
  | { status: "not-configured" }
  | { status: "ready"; friends: Friend[] }
  | { status: "failed"; message: string };

export type OwnedResult =
  | { status: "loading" }
  | { status: "not-configured" }
  | { status: "ready"; games: Game[] }
  | { status: "failed"; message: string };

export type SteamLibrary = { path: string; freeBytes: number; totalBytes: number };

export type InstallWindowNews = { gameId: string; state: "opened" | "closed" | "not-found" };

export type LibraryState =
  | { status: "loading" }
  | { status: "ready"; games: Game[] }
  | { status: "error"; message: string };

export type Preferences = {
  startWithWindows: boolean;
  startWithWindowsAvailable: boolean;
  startFullscreen: boolean;
  vibration: boolean;
  showFriends: boolean;
  sounds: boolean;
  lightbar: boolean;
  quickMenuShortcut: string | null;
  pinnedFriends: string[];
  version: string;
  canUpdate: boolean;
};

export type Battery = { percent: number; charging: boolean };

export type AvailableUpdate = { version: string };

export type UpdateStatus =
  | { state: "idle" }
  | { state: "checking" }
  | { state: "up-to-date" }
  | { state: "available"; version: string }
  | { state: "installing"; version: string; percent: number | null }
  | { state: "failed"; message: string };

export type Toggle = "startFullscreen" | "sounds" | "vibration" | "lightbar" | "showFriends";

export type Achievement = {
  id: string;
  name: string;
  description: string | null;
  icon: string | null;
  unlockedAt: number | null;
  hidden: boolean;
  rarity: number | null;
};

export type AchievementsResult =
  | { status: "loading" }
  | { status: "none" }
  | { status: "ready"; unlocked: number; total: number; achievements: Achievement[]; complete: boolean }
  | { status: "failed"; message: string };

export type AudioOutputKind = "speakers" | "headphones" | "headset" | "display" | "controller" | "other";

export type Volume = { level: number; muted: boolean };

export type Picture = { thumbnail: string; full: string };

export type StoreInfo = {
  description: string | null;
  genres: string[];
  developers: string[];
  releaseDate: string | null;
  screenshots: Picture[];
};

export type GameDetails = {
  store: StoreInfo | null;
  installDir: string | null;
  screenshots: Picture[];
};

export type DetailsResult = { status: "loading" } | ({ status: "ready" } & GameDetails) | { status: "failed"; message: string };

export type AudioOutput = {
  id: string;
  name: string;
  detail: string | null;
  kind: AudioOutputKind;
  current: boolean;
};

export type SwitchPath = "gamesDir" | "dumpsDir" | "keysFile" | "engineDir";

export type ConversionProgress = {
  dumpId: string;
  name: string;
  stage: string | null;
  percent: number | null;
};

export type SwitchSetup = {
  available: boolean;
  gamesDir?: string;
  dumpsDir?: string;
  keysFile?: string;
  engineDir?: string | null;
  engineFound: boolean;
  keysFound: boolean;
  converting: ConversionProgress | null;
};

export type ConversionNews = ConversionProgress & {
  state: "running" | "done" | "failed" | "cancelled";
  message: string | null;
  gameId: string | null;
};

export type GameSetting = {
  env: string;
  kind: "choice" | "range" | "toggle";
  section: string;
  label: string;
  note: string;
  defaultValue: string;
  options: [string, string][];
  min: number | null;
  max: number | null;
  step: number | null;
  on: string | null;
  off: string | null;
  level: string | null;
  needs: string | null;
  value: string;
};

export type Controller = {
  id: string;
  name: string;
  kind: "dualsense" | "xbox" | "phone" | "other";
  player: number;
  wireless: boolean | null;
  battery: Battery | null;
};

export type PhoneLink = { url: string; qrSvg: string };
