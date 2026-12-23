import { describe, expect, it } from "vitest";
import { CENTER_ROWS, FIRST_SPOT, QUICK_ROWS, itemAt, moveSpot, spotOf, stepVolume, type QuickItem } from "./quick-menu";

type Move = "up" | "down" | "left" | "right";

const walkIn = (rows: QuickItem[][], from: QuickItem, moves: Move[]) =>
  itemAt(rows, moves.reduce((spot, move) => moveSpot(rows, spot, move), spotOf(rows, from)));
const walk = (from: QuickItem, ...moves: Move[]) => walkIn(QUICK_ROWS, from, moves);
const walkCenter = (from: QuickItem, ...moves: Move[]) => walkIn(CENTER_ROWS, from, moves);

describe("moveSpot", () => {
  it("starts on Back to Lounge in a game, and on Sound in Lounge", () => {
    expect(itemAt(QUICK_ROWS, FIRST_SPOT)).toBe("lounge");
    expect(itemAt(CENTER_ROWS, FIRST_SPOT)).toBe("sound");
  });

  it("goes down through the blocks", () => {
    expect(walk("lounge", "down")).toBe("sound");
    expect(walk("quit", "down")).toBe("output");
    expect(walk("output", "down")).toBe("volume");
    expect(walk("volume", "down")).toBe("settings");
    expect(walkCenter("output", "down", "down")).toBe("settings");
  });

  it("lands on the matching side of a wider or narrower row", () => {
    expect(walk("shut-down", "up")).toBe("volume");
    expect(walk("volume", "up")).toBe("sound");
  });

  it("stops at the edges instead of wrapping around", () => {
    expect(walk("lounge", "up")).toBe("lounge");
    expect(walk("sleep", "down")).toBe("sleep");
    expect(walk("lounge", "left")).toBe("lounge");
    expect(walkCenter("shut-down", "right")).toBe("shut-down");
  });

  it("moves sideways inside a row", () => {
    expect(walk("lounge", "right")).toBe("quit");
    expect(walk("settings", "right", "right", "right")).toBe("shut-down");
    expect(walkCenter("settings", "right")).toBe("quit-lounge");
  });
});

describe("stepVolume", () => {
  it("moves by 5 and snaps an odd level to the next step", () => {
    expect(stepVolume(70, "right")).toBe(75);
    expect(stepVolume(70, "left")).toBe(65);
    expect(stepVolume(42, "right")).toBe(45);
    expect(stepVolume(42, "left")).toBe(40);
  });

  it("stays between 0 and 100", () => {
    expect(stepVolume(100, "right")).toBe(100);
    expect(stepVolume(0, "left")).toBe(0);
    expect(stepVolume(98, "right")).toBe(100);
  });
});
