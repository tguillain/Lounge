import { describe, expect, it } from "vitest";
import { FIRST_SPOT, itemAt, moveSpot, spotOf, stepVolume } from "./quick-menu";

const walk = (from: Parameters<typeof spotOf>[0], ...moves: ("up" | "down" | "left" | "right")[]) =>
  itemAt(moves.reduce(moveSpot, spotOf(from)));

describe("moveSpot", () => {
  it("starts on Back to Lounge", () => {
    expect(itemAt(FIRST_SPOT)).toBe("lounge");
  });

  it("goes down through the modules", () => {
    expect(walk("lounge", "down")).toBe("volume");
    expect(walk("lounge", "down", "down")).toBe("output");
    expect(walk("output", "down")).toBe("settings");
  });

  it("lands on the matching side of a wider or narrower row", () => {
    expect(walk("shut-down", "up")).toBe("output");
    expect(walk("quit", "down")).toBe("volume");
  });

  it("stops at the edges instead of wrapping around", () => {
    expect(walk("lounge", "up")).toBe("lounge");
    expect(walk("sleep", "down")).toBe("sleep");
    expect(walk("lounge", "left")).toBe("lounge");
    expect(walk("shut-down", "right")).toBe("shut-down");
  });

  it("moves sideways inside a row", () => {
    expect(walk("lounge", "right")).toBe("quit");
    expect(walk("settings", "right", "right", "right")).toBe("shut-down");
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
