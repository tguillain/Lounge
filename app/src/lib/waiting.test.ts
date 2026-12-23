import { describe, expect, it } from "vitest";
import { waitingTakesBack } from "./waiting";

describe("waitingTakesBack", () => {
  it("stops the wait from a tab with nothing open", () => {
    for (const view of ["home", "library", "stats"]) {
      expect(waitingTakesBack({ waiting: true, sheetOpen: false, view })).toBe(true);
    }
  });

  it("leaves ○ to an open sheet before anything else", () => {
    expect(waitingTakesBack({ waiting: true, sheetOpen: true, view: "home" })).toBe(false);
    expect(waitingTakesBack({ waiting: true, sheetOpen: true, view: "detail" })).toBe(false);
  });

  it("leaves ○ to an open page before the wait", () => {
    for (const view of ["detail", "achievements", "settings"]) {
      expect(waitingTakesBack({ waiting: true, sheetOpen: false, view })).toBe(false);
    }
  });

  it("does nothing when nothing is awaited", () => {
    expect(waitingTakesBack({ waiting: false, sheetOpen: false, view: "home" })).toBe(false);
  });
});
