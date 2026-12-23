/** The Recently played row, in mockup pixels: cards of one size, the first at
 *  the left margin, the next ones peeking past the right edge. */
export const TILE_WIDTH = 410;
export const SHELF_GAP = 40;
export const SHELF_GUTTER = 80;

export type ShelfLayout = { fullCards: number; step: number };

export const shelfLayout = (width: number, unit: number): ShelfLayout => {
  const step = (TILE_WIDTH + SHELF_GAP) * unit;
  const room = width - (2 * SHELF_GUTTER - SHELF_GAP) * unit;
  return { fullCards: step > 0 ? Math.max(1, Math.floor(room / step + 1e-6)) : 1, step };
};

export const firstVisibleCard = (first: number, selected: number, fullCards: number): number => {
  if (selected < first) {
    return selected;
  }
  if (selected > first + fullCards - 1) {
    return selected - fullCards + 1;
  }
  return first;
};
