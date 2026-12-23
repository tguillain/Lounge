/** While Lounge waits for Steam to start an install, the player keeps browsing.
 *  ○ gives the wait up only when it has nothing else to close: a sheet comes
 *  first, then an open page. */
export const waitingTakesBack = ({ waiting, sheetOpen, view }: { waiting: boolean; sheetOpen: boolean; view: string }): boolean =>
  waiting && !sheetOpen && !PAGES.includes(view);

/** The screens opened over a tab, that ○ leaves. */
const PAGES = ["detail", "achievements", "settings"];
