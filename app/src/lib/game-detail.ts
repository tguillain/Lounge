import type { Download, Friend, Game, GameDetails, Picture, StoreInfo } from "./types";

export type DetailAction = "play" | "else" | "achievements" | "settings" | "players" | "folder" | "options";

export type DetailSpot = { row: "actions" | "pictures"; index: number };

export const FIRST_DETAIL_SPOT: DetailSpot = { row: "actions", index: 0 };

const MAX_GENRES = 3;

export const detailActions = (options: {
  achievements: boolean;
  folder: boolean;
  settings?: boolean;
  players?: boolean;
  /** While the game installs there is nothing to play: only another game. */
  installing?: boolean;
}): DetailAction[] =>
  options.installing
    ? ["else", "options"]
    : [
        "play",
        ...(options.achievements ? (["achievements"] as const) : []),
        ...(options.settings ? (["settings"] as const) : []),
        ...(options.players ? (["players"] as const) : []),
        ...(options.folder ? (["folder"] as const) : []),
        "options",
      ];

export const moveDetail = (
  spot: DetailSpot,
  direction: "up" | "down" | "left" | "right",
  actionCount: number,
  pictureCount: number,
): DetailSpot | null => {
  const length = spot.row === "actions" ? actionCount : pictureCount;
  if (direction === "left" || direction === "right") {
    const index = Math.max(0, Math.min(length - 1, spot.index + (direction === "right" ? 1 : -1)));
    return { row: spot.row, index };
  }
  if (spot.row === "actions") {
    if (direction === "up") {
      return null;
    }
    return pictureCount > 0 ? { row: "pictures", index: 0 } : spot;
  }
  return direction === "up" ? { row: "actions", index: 0 } : spot;
};

export const genresLine = (store: StoreInfo | null): string | null =>
  store && store.genres.length > 0 ? store.genres.slice(0, MAX_GENRES).join(" · ") : null;

export const creditsLine = (store: StoreInfo | null): string | null => {
  const parts = [store?.developers[0], store?.releaseDate].filter((part): part is string => Boolean(part));
  return parts.length > 0 ? parts.join(" · ") : null;
};

/** What the progress line says while a game installs or converts. */
export const installProgress = (download: Download): { title: string; note: string } => {
  const percent = download.percent === null ? "" : ` ${download.percent}%`;
  if (download.kind === "convert") {
    return { title: `Converting${percent}`, note: "nxnative keeps converting when you leave this page." };
  }
  if (download.state === "paused") {
    return { title: `Paused${percent}`, note: "Resume the download in Steam." };
  }
  if (download.state === "queued") {
    return { title: "Waiting to install", note: "Steam starts it after its other downloads." };
  }
  return { title: `Installing${percent}`, note: "Steam keeps downloading when you leave this page." };
};

export const friendsPlaying = (friends: Friend[], gameName: string): Friend[] => {
  const wanted = gameName.trim().toLowerCase();
  return friends.filter((friend) => friend.game?.trim().toLowerCase() === wanted);
};

/** Games you own but haven't installed, minus the ones already on this PC. */
export const notInstalledOnly = (owned: Game[], installed: Game[]): Game[] => {
  const here = new Set(installed.map((game) => game.id));
  return owned.filter((game) => !here.has(game.id)).map((game) => ({ ...game, installed: false }));
};

export const libraryFolder = (installDir: string | null): string | null => {
  if (!installDir) {
    return null;
  }
  const at = installDir.toLowerCase().indexOf("\\steamapps\\");
  return at > 0 ? installDir.slice(0, at) : installDir;
};

export const picturesOf = (details: GameDetails | null): { title: string; pictures: Picture[] } | null => {
  if (details && details.screenshots.length > 0) {
    return { title: "Your screenshots", pictures: details.screenshots };
  }
  if (details?.store && details.store.screenshots.length > 0) {
    return { title: "Screenshots", pictures: details.store.screenshots };
  }
  return null;
};
