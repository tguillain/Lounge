import type { Download, Game } from "./types";

export type Downloads = Record<string, Download>;

export const downloadLabel = (download: Download): string => {
  if (download.kind === "convert") {
    return download.percent === null ? "Converting" : `Converting ${download.percent}%`;
  }
  if (download.state === "paused") {
    return "Download paused";
  }
  if (download.state === "queued") {
    return download.kind === "install" ? "Waiting to install" : "Update queued";
  }
  const action = download.kind === "install" ? "Installing" : "Updating";
  return download.percent === null ? action : `${action} ${download.percent}%`;
};

const sameDownload = (a: Download | null, b: Download | null): boolean =>
  a === b || (a !== null && b !== null && a.kind === b.kind && a.state === b.state && a.percent === b.percent);

export const applyDownloads = (games: Game[], downloads: Downloads): { games: Game[]; needsRescan: boolean } => {
  const known = new Set(games.map((game) => game.id));
  const fromSteam = (game: Game) => game.download !== null && game.download.kind !== "convert";
  const finished = games.some((game) => fromSteam(game) && !downloads[game.id]);
  const started = Object.keys(downloads).some((id) => !known.has(id));
  return {
    games: games.map((game) => {
      if (game.download?.kind === "convert") {
        return game;
      }
      const download = downloads[game.id] ?? null;
      return sameDownload(game.download, download) ? game : { ...game, download };
    }),
    needsRescan: finished || started,
  };
};

/** Puts a conversion's progress on its dump, and takes it off the others. */
export const applyConversion = (games: Game[], progress: { dumpId: string; percent: number | null } | null): Game[] =>
  games.map((game) => {
    const converting = progress !== null && game.id === progress.dumpId;
    if (converting) {
      const download: Download = { kind: "convert", state: "downloading", percent: progress.percent };
      return sameDownload(game.download, download) ? game : { ...game, download };
    }
    return game.download?.kind === "convert" ? { ...game, download: null } : game;
  });
