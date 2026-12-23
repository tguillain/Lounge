import { previewImages, previewLight } from "./preview-art";
import { demo } from "./demo";
import type { Controller, GameSetting, Achievement, AchievementsResult, Game, PlaySession, Store } from "./types";

const HOUR = 3600;

/** The clock of the preview: the scene's own when it sets one. */
const nowSeconds = () => Math.floor((demo?.now?.getTime() ?? Date.now()) / 1000);

const RECENT_PREVIEW_MINUTES: Record<string, number> = { "Ashen Horizon": 730, "The Depths": 405, Orbit: 90 };

/** A game with no title art and a name too long for one line. */
const untitled = (game: Game): Game => ({
  ...game,
  name: "The Depths: Chronicles of the Sunken Northern Kingdom, Definitive Edition",
  images: { ...game.images, logo: null },
});

const previewGame = (name: string, store: Store, hoursAgo: number, sizeGb: number, playedHours: number): Game => ({
  id: `preview:${name}`,
  store,
  name,
  lastPlayed: hoursAgo === 0 ? 0 : nowSeconds() - hoursAgo * HOUR,
  sizeOnDisk: sizeGb * 1024 ** 3,
  playTime: Math.round(playedHours * 60),
  recentPlayTime: store === "epic" ? null : (RECENT_PREVIEW_MINUTES[name] ?? 0),
  launchUri: "",
  installed: true,
  images: previewImages(name),
  hidden: false,
  download: null,
});

const FILLERS = ["Copper Vale", "Night Ferry", "Paper Moon", "Salt Road", "Tin Garden", "Deep Signal", "Old Quarry", "Long Winter", "Blue Hour"];

/** "Copper Vale", "Copper Vale 2"… for the long lists of the preview. */
const fillerName = (index: number) => {
  const series = Math.floor(index / FILLERS.length);
  return series === 0 ? FILLERS[index % FILLERS.length] : `${FILLERS[index % FILLERS.length]} ${series + 1}`;
};

export const previewLibrary = (installing = false): Game[] => {
  const games = [
    previewGame("Ashen Horizon", "steam", 2, 78, 212),
    previewGame("Neon Drift", "epic", 26, 24, 9.4),
    { ...previewGame("Verdant", "steam", 50, 6, 0.6), download: { kind: "update" as const, state: "downloading" as const, percent: 45 } },
    demo?.logo === "none" ? untitled(previewGame("The Depths", "steam", 73, 41, 38.5)) : previewGame("The Depths", "steam", 73, 41, 38.5),
    previewGame("Northern Keep", "steam", 146, 12, 9.2),
    previewGame("Wake", "steam", 700, 9, 1340),
    previewGame("Orbit", "steam", 2000, 15, 57),
    previewGame("White Rally", "steam", 900, 22, 17),
    previewGame("Archipelago", "steam", 1500, 11, 12),
    previewGame("Workshop 9", "steam", 0, 2, 9),
  ];
  // 18 Steam and 6 Epic games, and a long tail of hidden tools.
  for (let index = 0; index < 14; index += 1) {
    games.push(previewGame(fillerName(index), index < 5 ? "epic" : "steam", 0, 3, 0));
  }
  for (let index = 14; index < 41; index += 1) {
    games.push({ ...previewGame(fillerName(index), "steam", 0, 1, 0), hidden: true });
  }
  if (installing) {
    games.push({
      ...previewGame("Glass City", "steam", 0, 30, 0),
      download: { kind: "install", state: "downloading", percent: 78 },
    });
  }
  return games;
};

/** Steam games the preview owns but hasn't installed: 99 of them. */
export const previewOwned = (): Game[] =>
  Array.from({ length: 99 }, (_, index) => {
    const name = ["Glass City", "Pixel Monk", "The Chains", "Station Delta"][index] ?? fillerName(index + 41);
    return { ...previewGame(name, "steam", 0, 0, 0), id: `preview:owned:${name}`, installed: false };
  });

/** Seven weeks of evenings, with a few days off, for the browser preview. */
export const previewSessions = (): PlaySession[] => {
  const games = ["preview:Ashen Horizon", "preview:The Depths", "preview:Neon Drift", "preview:Ashen Horizon", "preview:Orbit"];
  const now = demo?.now ?? new Date();
  const sessions: PlaySession[] = [];
  for (let daysAgo = 80; daysAgo >= 4; daysAgo -= 1) {
    if (daysAgo % 7 === 4 || daysAgo % 9 === 6) {
      continue;
    }
    const start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - daysAgo, 20, (daysAgo * 7) % 50).getTime() / 1000;
    const minutes = 35 + ((daysAgo * 37) % 65);
    sessions.push({ gameId: games[daysAgo % games.length], start, end: start + minutes * 60 });
  }
  const today = Math.floor(now.getTime() / 1000);
  sessions.push({ gameId: "preview:The Depths", start: today - 73 * HOUR - 100 * 60, end: today - 73 * HOUR });
  sessions.push({ gameId: "preview:Ashen Horizon", start: today - 2 * HOUR - 75 * 60, end: today - 2 * HOUR });
  return sessions;
};

export const previewColor = (game: Game) => previewLight(game.name);

const PREVIEW_ACHIEVEMENTS: [string, string, number, number | null, boolean][] = [
  ["First Light", "Finish the prologue.", 94.1, 2, false],
  ["Cartographer", "Uncover every region of the map.", 18.4, 30, false],
  ["Untouchable", "Beat a boss without taking damage.", 4.2, 75, false],
  ["Collector", "Find 50 relics.", 27.5, null, false],
  ["Night Owl", "Play for an hour after midnight.", 35.2, null, false],
  ["Perfectionist", "Unlock every other achievement.", 0.04, null, false],
  ["The Truth", "Learn what happened at the lighthouse.", 12.0, null, true],
  ["Old Friends", "Reunite the crew.", 61.7, 160, true],
];

const PREVIEW_COUNTS: Record<string, [unlocked: number, total: number]> = {
  "Ashen Horizon": [3, 8],
  "The Depths": [12, 40],
  "Northern Keep": [5, 22],
};

export const previewAchievements = (game: Game): AchievementsResult => {
  const counts = PREVIEW_COUNTS[game.name];
  if (game.store !== "steam" || !counts) {
    return { status: "none" };
  }
  const [unlocked, total] = counts;
  const now = nowSeconds();
  const achievements: Achievement[] = Array.from({ length: total }, (_, index) => {
    const [name, description, rarity, , hidden] = PREVIEW_ACHIEVEMENTS[index % PREVIEW_ACHIEVEMENTS.length];
    const series = Math.floor(index / PREVIEW_ACHIEVEMENTS.length);
    return {
      id: `${name} ${series}`,
      name: series === 0 ? name : `${name} ${series + 1}`,
      description,
      icon: null,
      // The first was just now, the rest days ago.
      unlockedAt: index >= unlocked ? null : index === 0 ? now - 20 * 60 : now - index * 48 * HOUR,
      hidden,
      rarity,
    };
  });
  return { status: "ready", unlocked, total, achievements, complete: true };
};

export const previewControllers = (count: number): Controller[] =>
  Array.from({ length: count }, (_, index) => ({
    id: `preview-pad:${index + 1}`,
    name: index % 2 === 0 ? "DualSense Wireless Controller" : "Xbox Wireless Controller",
    kind: index % 2 === 0 ? ("dualsense" as const) : ("xbox" as const),
    player: index + 1,
    wireless: index > 0,
    battery: { percent: [65, 90, 15, 45][index % 4], charging: index === 1 },
  }));

/** What a Switch game adds to the Players sheet, for the browser preview. */
export const previewPlayersExtras = {
  join: {
    env: "DM_PAD_PRESS_TO_JOIN",
    kind: "toggle",
    section: "",
    label: "Press a button to join",
    note: "",
    defaultValue: "1",
    options: [],
    min: null,
    max: null,
    step: null,
    value: "1",
    on: "1",
    off: "0",
  } as unknown as GameSetting,
  phones: {
    url: "http://192.168.1.10:8080/pad",
    qrSvg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 5 5"><path d="M0 0h2v2H0zm3 0h2v2H3zM0 3h2v2H0zm3 0h1v1H3zm1 1h1v1H4z"/></svg>',
  },
};
