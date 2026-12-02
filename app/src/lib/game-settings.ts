import type { GameSetting } from "./types";

/** A line of the settings sheet: a setting, a section heading's first row, or
 *  one of the two actions at the end. */
export type SettingsLine =
  | { kind: "setting"; setting: GameSetting; section: string | null }
  | { kind: "more"; hidden: number }
  | { kind: "reset" };

const neededValue = (setting: GameSetting): [string, string] | null => {
  const [env, value] = setting.needs?.split("=") ?? [];
  return env && value !== undefined ? [env, value] : null;
};

/** A sub-setting shows only while the setting it depends on has the value it
 *  needs; one naming a setting the list doesn't have always shows. */
export const isShown = (setting: GameSetting, settings: GameSetting[]): boolean => {
  const needed = neededValue(setting);
  if (!needed) {
    return true;
  }
  const parent = settings.find((candidate) => candidate.env === needed[0]);
  return !parent || parent.value === needed[1];
};

/** The settings marked basic come first; the others wait behind "More
 *  settings" until the player asks. A list with no basic marks shows whole. */
export const settingsLines = (settings: GameSetting[], showAll: boolean): SettingsLine[] => {
  const shown = settings.filter((setting) => isShown(setting, settings));
  const hasBasic = shown.some((setting) => setting.level === "basic");
  const visible = showAll || !hasBasic ? shown : shown.filter((setting) => setting.level === "basic");
  const lines: SettingsLine[] = [];
  let section: string | null = null;
  for (const setting of visible) {
    lines.push({ kind: "setting", setting, section: setting.section !== section ? setting.section : null });
    section = setting.section;
  }
  if (visible.length < shown.length) {
    lines.push({ kind: "more", hidden: shown.length - visible.length });
  }
  if (settings.some((setting) => setting.value !== setting.defaultValue)) {
    lines.push({ kind: "reset" });
  }
  return lines;
};

const decimals = (step: number): number => {
  const text = String(step);
  return text.includes(".") ? text.length - text.indexOf(".") - 1 : 0;
};

export const valueLabel = (setting: GameSetting): string => {
  if (setting.kind === "toggle") {
    return setting.value === setting.on ? "On" : "Off";
  }
  if (setting.kind === "choice") {
    return setting.options.find(([value]) => value === setting.value)?.[1] ?? setting.value;
  }
  const number = Number(setting.value);
  return Number.isFinite(number) ? number.toFixed(decimals(setting.step ?? 1)) : setting.value;
};

/** The value one step to the left or right: choices go round, a toggle flips,
 *  a range moves by its step and stops at its ends. */
export const stepValue = (setting: GameSetting, direction: -1 | 1): string => {
  if (setting.kind === "toggle") {
    return setting.value === setting.on ? (setting.off ?? setting.value) : (setting.on ?? setting.value);
  }
  if (setting.kind === "choice") {
    const count = setting.options.length;
    if (count === 0) {
      return setting.value;
    }
    const at = setting.options.findIndex(([value]) => value === setting.value);
    return setting.options[(Math.max(0, at) + direction + count) % count][0];
  }
  const step = setting.step ?? 1;
  const min = setting.min ?? Number.NEGATIVE_INFINITY;
  const max = setting.max ?? Number.POSITIVE_INFINITY;
  const current = Number(setting.value);
  const start = Number.isFinite(current) ? current : Number(setting.defaultValue);
  const next = Math.min(max, Math.max(min, Math.round((start + direction * step) / step) * step));
  return next.toFixed(decimals(step));
};
