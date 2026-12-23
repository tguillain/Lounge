import { describe, expect, it } from "vitest";
import { availableFilters, filterGames, moveInGrid, sidebarItems, sortDetail, sortGames } from "./library";
import type { Game, Store } from "./types";

const game = (name: string, store: Store, lastPlayed: number, sizeGb: number, playTime: number | null, hidden = false): Game => ({
  id: `${store}:${name}`,
  store,
  name,
  lastPlayed,
  sizeOnDisk: sizeGb * 1024 ** 3,
  playTime,
  recentPlayTime: null,
  launchUri: "",
  installed: true,
  images: { hero: null, logo: null, logoIsDark: false, header: null, cover: null },
  hidden,
  download: null,
});

const games = [
  game("Counter-Strike 2", "steam", 300, 69, 1122),
  game("Rocket League", "epic", 200, 25, null),
  game("beamNG.drive", "steam", 100, 52, 8677),
  game("DSX", "steam", 400, 1, 30, true),
];

describe("filterGames", () => {
  it("leaves hidden games out of every store filter", () => {
    expect(filterGames(games, "all").map((g) => g.name)).toEqual(["Counter-Strike 2", "Rocket League", "beamNG.drive"]);
    expect(filterGames(games, "steam").map((g) => g.name)).toEqual(["Counter-Strike 2", "beamNG.drive"]);
  });

  it("shows only hidden games in the hidden filter", () => {
    expect(filterGames(games, "hidden").map((g) => g.name)).toEqual(["DSX"]);
  });

  it("keeps games you own but haven't installed in their own filter", () => {
    const owned = [...games, { ...game("Half-Life 2", "steam", 0, 0, 845), installed: false }];
    expect(filterGames(owned, "all").map((g) => g.name)).not.toContain("Half-Life 2");
    expect(filterGames(owned, "steam").map((g) => g.name)).not.toContain("Half-Life 2");
    expect(filterGames(owned, "not-installed").map((g) => g.name)).toEqual(["Half-Life 2"]);
    expect(availableFilters(owned).map((filter) => filter.label)).toEqual(["All Games", "Steam", "Epic Games", "Not Installed", "Hidden"]);
  });
});

describe("sortGames", () => {
  it("sorts by name without caring about case", () => {
    expect(sortGames(games.slice(0, 3), "name").map((g) => g.name)).toEqual(["beamNG.drive", "Counter-Strike 2", "Rocket League"]);
  });

  it("puts the biggest games first when sorting by size", () => {
    expect(sortGames(games.slice(0, 3), "size")[0].name).toBe("Counter-Strike 2");
  });

  it("puts the most played games first, and games without play time last", () => {
    expect(sortGames(games.slice(0, 3), "playtime").map((g) => g.name)).toEqual(["beamNG.drive", "Counter-Strike 2", "Rocket League"]);
  });
});

describe("sortDetail", () => {
  it("shows the value the library is sorted by", () => {
    expect(sortDetail(games[2], "name", 3700)).toBe("145 h played");
    expect(sortDetail(games[2], "playtime", 3700)).toBe("145 h played");
    expect(sortDetail(games[2], "size", 3700)).toBe("52 GB");
    expect(sortDetail(games[2], "recent", 3700)).toBe("1 hour ago");
  });

  it("shows only the store when it has no play time to show", () => {
    expect(sortDetail(games[1], "name", 3700)).toBe("Epic Games");
  });

  it("keeps hours readable for short and long play times", () => {
    expect(sortDetail(game("A", "steam", 0, 1, 0), "name", 0)).toBe("Never played");
    expect(sortDetail(game("A", "steam", 0, 1, 45), "name", 0)).toBe("45 min played");
    expect(sortDetail(game("A", "steam", 0, 1, 252), "name", 0)).toBe("4.2 h played");
    expect(sortDetail(game("A", "steam", 0, 1, 90000), "name", 0)).toBe("1,500 h played");
  });
});

describe("availableFilters", () => {
  it("only offers stores you have games from, plus the hidden count", () => {
    expect(availableFilters(games).map((f) => f.label)).toEqual(["All Games", "Steam", "Epic Games", "Hidden"]);
  });
});

describe("moveInGrid", () => {
  it("moves between rows and stays on the top row", () => {
    expect(moveInGrid(6, "up", 5, 12)).toEqual({ index: 1, leftEdge: false });
    expect(moveInGrid(2, "up", 5, 12)).toEqual({ index: 2, leftEdge: false });
  });

  it("stops at the right edge and leaves by the left one for the filters", () => {
    expect(moveInGrid(5, "left", 5, 12)).toEqual({ index: 5, leftEdge: true });
    expect(moveInGrid(4, "right", 5, 12)).toEqual({ index: 4, leftEdge: false });
  });

  it("drops to the last game when the row below is shorter", () => {
    expect(moveInGrid(8, "down", 5, 12)).toEqual({ index: 11, leftEdge: false });
    expect(moveInGrid(11, "down", 5, 12)).toEqual({ index: 11, leftEdge: false });
  });
});

describe("Switch games", () => {
  const converted = game("Mario Wonder", "switch", 500, 8, 42);
  const dump = { ...game("Hades II", "switch", 0, 12, null), id: "switch-dump:Hades II", installed: false };
  const notInstalled = { ...game("Portal 2", "steam", 0, 0, 10), installed: false };
  const all = [...games, converted, dump, notInstalled];

  it("keeps dumps to convert apart from the games Steam can install", () => {
    expect(filterGames(all, "to-convert").map((g) => g.name)).toEqual(["Hades II"]);
    expect(filterGames(all, "not-installed").map((g) => g.name)).toEqual(["Portal 2"]);
    expect(filterGames(all, "switch").map((g) => g.name)).toEqual(["Mario Wonder"]);
    expect(filterGames(all, "all").map((g) => g.name)).toContain("Mario Wonder");
  });

  it("offers the Switch and To convert filters only when there is something in them", () => {
    expect(availableFilters(all).map((f) => f.label)).toEqual([
      "All Games",
      "Steam",
      "Epic Games",
      "Switch",
      "To Convert",
      "Not Installed",
      "Hidden",
    ]);
    expect(availableFilters(games).map((f) => f.id)).not.toContain("switch");
  });
});

describe("sidebarItems", () => {
  it("runs from Search through the filters to the four sorts", () => {
    const items = sidebarItems(availableFilters(games));
    expect(items[0]).toEqual({ kind: "search" });
    expect(items).toHaveLength(1 + availableFilters(games).length + 4);
    expect(items.at(-1)).toEqual({ kind: "sort", sort: "size" });
  });

  it("counts what each filter shows", () => {
    for (const filter of availableFilters(games)) {
      expect(filter.count).toBe(filterGames(games, filter.id).length);
    }
  });
});
