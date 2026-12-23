/** Scenes for looking at the interface in a plain browser, against the design:
 *  `?scene=game&pad=playstation`. Only in development, and never in the app. */
export type DemoScene =
  | "home"
  | "game"
  | "library"
  | "installing"
  | "quickmenu"
  | "nogames"
  // Screens the design doesn't draw.
  | "stats"
  | "settings"
  | "achievements"
  | "friends"
  | "search"
  | "menu"
  | "connect"
  | "viewer"
  | "players"
  | "install"
  | "power"
  | "emptysearch";

/** A title art of another shape on the game page, or none with a very long name: `&logo=tall`. */
export type DemoLogo = "square" | "tall" | "wide" | "none";

export type Demo = { scene: DemoScene | null; pad: "playstation" | "xbox" | null; now: Date | null; logo: DemoLogo | null; controllers: number };

const read = (): Demo | null => {
  if (!import.meta.env.DEV || typeof window === "undefined" || "__TAURI_INTERNALS__" in window) {
    return null;
  }
  const query = new URLSearchParams(window.location?.search ?? "");
  const pad = query.get("pad");
  const now = query.get("now");
  return {
    scene: query.get("scene") as DemoScene | null,
    pad: pad === "playstation" || pad === "xbox" ? pad : null,
    now: now ? new Date(now) : null,
    logo: query.get("logo") as DemoLogo | null,
    // `scene=players&controllers=4`: a Switch game's sheet with everything on it.
    controllers: Number(query.get("controllers") ?? 0),
  };
};

export const demo = read();
