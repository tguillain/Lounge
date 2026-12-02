import { describe, expect, it } from "vitest";
import { controllerDetail, controllerName, playerLights } from "./controllers";
import type { Controller } from "./types";

const pad = (overrides: Partial<Controller>): Controller => ({
  id: "dualsense:1",
  name: "DualSense",
  kind: "dualsense",
  player: 1,
  wireless: true,
  battery: { percent: 80, charging: false },
  ...overrides,
});

describe("playerLights", () => {
  it("lights the player number as a PS5 does", () => {
    expect(playerLights(1)).toEqual([false, false, true, false, false]);
    expect(playerLights(2)).toEqual([false, true, false, true, false]);
    expect(playerLights(4)).toEqual([true, true, false, true, true]);
    expect(playerLights(7)).toEqual([true, true, true, true, true]);
  });
});

describe("controller cards", () => {
  it("names a controller and says how it's connected", () => {
    expect(controllerName(pad({}))).toBe("DualSense");
    expect(controllerName(pad({ kind: "other", name: "Pro Controller" }))).toBe("Pro Controller");
    expect(controllerDetail(pad({}))).toBe("Bluetooth · 80%");
    expect(controllerDetail(pad({ wireless: false, battery: { percent: 100, charging: true } }))).toBe("USB · 100%, charging");
    expect(controllerDetail(pad({ wireless: null, battery: null }))).toBe("");
  });
});
