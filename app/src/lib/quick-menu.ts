export type QuickItem = "lounge" | "quit" | "sound" | "output" | "volume" | "settings" | "quit-lounge" | "sleep" | "restart" | "shut-down";

export type Spot = { row: number; column: number };

/** Top to bottom, as the blocks show. Left and right change the volume on its row. */
export const QUICK_ROWS: QuickItem[][] = [
  ["lounge", "quit"],
  ["sound", "output"],
  ["volume"],
  ["settings", "sleep", "restart", "shut-down"],
];

/** The Control Center: the same panel, with no game to go back to. */
export const CENTER_ROWS: QuickItem[][] = [["sound", "output"], ["volume"], ["settings", "quit-lounge", "sleep", "restart", "shut-down"]];

export const FIRST_SPOT: Spot = { row: 0, column: 0 };

const VOLUME_STEP = 5;

export const itemAt = (rows: QuickItem[][], spot: Spot): QuickItem => rows[spot.row][spot.column];

export const spotOf = (rows: QuickItem[][], item: QuickItem): Spot => {
  const row = rows.findIndex((items) => items.includes(item));
  return row < 0 ? FIRST_SPOT : { row, column: rows[row].indexOf(item) };
};

const matchingColumn = (column: number, from: number, to: number): number =>
  from <= 1 || to <= 1 ? Math.min(column, to - 1) : Math.round((column * (to - 1)) / (from - 1));

export const moveSpot = (rows: QuickItem[][], spot: Spot, direction: "up" | "down" | "left" | "right"): Spot => {
  const items = rows[spot.row];
  if (direction === "left" || direction === "right") {
    const column = Math.max(0, Math.min(items.length - 1, spot.column + (direction === "right" ? 1 : -1)));
    return { row: spot.row, column };
  }
  const row = Math.max(0, Math.min(rows.length - 1, spot.row + (direction === "down" ? 1 : -1)));
  if (row === spot.row) {
    return spot;
  }
  return { row, column: matchingColumn(spot.column, items.length, rows[row].length) };
};

export const stepVolume = (level: number, direction: "left" | "right"): number => {
  const snapped = direction === "right" ? Math.floor(level / VOLUME_STEP) + 1 : Math.ceil(level / VOLUME_STEP) - 1;
  return Math.max(0, Math.min(100, snapped * VOLUME_STEP));
};
