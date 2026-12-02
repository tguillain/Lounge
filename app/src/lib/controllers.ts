import type { Controller } from "./types";

/** The DualSense's five white lights for a player number, as Lounge and a
 *  PS5 light them: one in the middle for player 1, then two, three, four,
 *  and all five beyond. */
const PATTERNS = [0b00100, 0b01010, 0b10101, 0b11011, 0b11111];

export const playerLights = (player: number): boolean[] => {
  const pattern = PATTERNS[Math.min(Math.max(player, 1), PATTERNS.length) - 1];
  return [4, 3, 2, 1, 0].map((bit) => (pattern & (1 << bit)) !== 0);
};

const KIND_NAMES: Record<Controller["kind"], string> = {
  dualsense: "DualSense",
  xbox: "Xbox controller",
  phone: "Phone",
  other: "Controller",
};

export const controllerName = (controller: Controller): string =>
  controller.kind === "other" && controller.name ? controller.name : KIND_NAMES[controller.kind];

export const controllerDetail = (controller: Controller): string => {
  const parts: string[] = [];
  if (controller.wireless !== null) {
    parts.push(controller.wireless ? "Bluetooth" : "USB");
  }
  if (controller.battery) {
    parts.push(controller.battery.charging ? `${controller.battery.percent}%, charging` : `${controller.battery.percent}%`);
  }
  return parts.join(" · ");
};
