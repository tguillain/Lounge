import { describe, expect, it } from "vitest";
import { isShown, settingsLines, stepValue, valueLabel } from "./game-settings";
import type { GameSetting } from "./types";

const setting = (overrides: Partial<GameSetting>): GameSetting => ({
  env: "DM_X",
  kind: "choice",
  section: "Game",
  label: "X",
  note: "",
  defaultValue: "1",
  options: [],
  min: null,
  max: null,
  step: null,
  on: null,
  off: null,
  level: null,
  needs: null,
  value: "1",
  ...overrides,
});

const mode = setting({ env: "DM_OPMODE", label: "Console mode", options: [["1", "Docked"], ["0", "Handheld"]], level: "basic" });
const rumble = setting({ env: "DM_RUMBLE", kind: "toggle", section: "Controls", label: "Game rumble", on: "1", off: "0", level: "basic" });
const gain = setting({
  env: "DM_RUMBLE_GAIN",
  kind: "range",
  section: "Controls",
  label: "Rumble strength",
  defaultValue: "1.0",
  value: "1.0",
  min: 0,
  max: 3,
  step: 0.1,
  needs: "DM_RUMBLE=1",
});
const hud = setting({ env: "DM_METAL_HUD", kind: "toggle", section: "Performance", label: "Performance HUD", defaultValue: "0", value: "0", on: "1", off: "0" });
const all = [mode, rumble, gain, hud];

describe("settingsLines", () => {
  it("shows the basic settings first, with a way to the others", () => {
    const lines = settingsLines(all, false);
    expect(lines.map((line) => (line.kind === "setting" ? line.setting.env : line.kind))).toEqual(["DM_OPMODE", "DM_RUMBLE", "more"]);
    expect(lines[2]).toEqual({ kind: "more", hidden: 2 });
  });

  it("heads each section once", () => {
    const sections = settingsLines(all, true).flatMap((line) => (line.kind === "setting" && line.section ? [line.section] : []));
    expect(sections).toEqual(["Game", "Controls", "Performance"]);
  });

  it("hides a sub-setting while its parent is off, and offers a reset once something changed", () => {
    const changed = [mode, { ...rumble, value: "0" }, gain, hud];
    const lines = settingsLines(changed, true);
    expect(lines.some((line) => line.kind === "setting" && line.setting.env === "DM_RUMBLE_GAIN")).toBe(false);
    expect(lines.at(-1)).toEqual({ kind: "reset" });
    expect(isShown({ ...gain, needs: "DM_UNKNOWN=1" }, all)).toBe(true);
  });
});

describe("changing a setting", () => {
  it("goes round the choices and flips toggles", () => {
    expect(stepValue(mode, 1)).toBe("0");
    expect(stepValue({ ...mode, value: "0" }, 1)).toBe("1");
    expect(stepValue(mode, -1)).toBe("0");
    expect(stepValue(rumble, 1)).toBe("0");
  });

  it("moves a range by its step and stops at its ends", () => {
    expect(stepValue(gain, 1)).toBe("1.1");
    expect(stepValue({ ...gain, value: "3.0" }, 1)).toBe("3.0");
    expect(stepValue({ ...gain, value: "0" }, -1)).toBe("0.0");
  });

  it("reads values as the game's window shows them", () => {
    expect(valueLabel(mode)).toBe("Docked");
    expect(valueLabel(rumble)).toBe("On");
    expect(valueLabel({ ...gain, value: "2" })).toBe("2.0");
  });
});
