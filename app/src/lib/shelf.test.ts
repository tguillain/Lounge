import { describe, expect, it } from "vitest";
import { SHELF_GAP, TILE_WIDTH, firstVisibleCard, shelfLayout } from "./shelf";

describe("shelfLayout", () => {
  it("shows four whole cards at 1920 wide, at any scale", () => {
    expect(shelfLayout(1920, 1).fullCards).toBe(4);
    expect(shelfLayout(1280, 2 / 3).fullCards).toBe(4);
    expect(shelfLayout(3840, 2).fullCards).toBe(4);
  });

  it("shows more on an ultrawide screen, and always at least one", () => {
    expect(shelfLayout(2560, 1).fullCards).toBe(5);
    expect(shelfLayout(300, 1).fullCards).toBe(1);
  });

  it("moves one card and its gap at a time", () => {
    expect(shelfLayout(1920, 1).step).toBe(TILE_WIDTH + SHELF_GAP);
  });
});

describe("firstVisibleCard", () => {
  it("keeps the row still while the selection stays in view", () => {
    expect(firstVisibleCard(0, 2, 4)).toBe(0);
    expect(firstVisibleCard(3, 5, 4)).toBe(3);
  });

  it("scrolls one card at a time past either edge", () => {
    expect(firstVisibleCard(0, 4, 4)).toBe(1);
    expect(firstVisibleCard(3, 2, 4)).toBe(2);
  });
});
