import { demo } from "./demo";
/** Drawn artwork for invented games, so the browser preview looks like a real
 *  library without anyone's cover art. */
type Motif = "sunset" | "neon" | "forest" | "sea" | "castle" | "wake" | "planet" | "snow" | "map" | "blocks" | "glass" | "hills";

type Look = { motif: Motif; sky: string; light: string; ground: string; ink: string; font: string; spacing?: number };

const SERIF = "Georgia, 'Times New Roman', serif";
const SANS = "'Helvetica Neue', Arial, sans-serif";

const LOOKS: Record<string, Look> = {
  "Ashen Horizon": { motif: "sunset", sky: "#2a1210", light: "#ff8a3d", ground: "#33140f", ink: "#ffd9ac", font: SERIF },
  "Neon Drift": { motif: "neon", sky: "#150a2b", light: "#ff4fb0", ground: "#12081f", ink: "#f2b8e8", font: SANS, spacing: 6 },
  Verdant: { motif: "forest", sky: "#15251a", light: "#b7d98a", ground: "#0c170f", ink: "#dbe8b8", font: SERIF },
  "The Depths": { motif: "sea", sky: "#06232b", light: "#3fd0c4", ground: "#04141a", ink: "#c8fff6", font: SANS, spacing: 14 },
  "Northern Keep": { motif: "castle", sky: "#0b1633", light: "#6fa8ff", ground: "#070e1f", ink: "#dce7ff", font: SERIF },
  Wake: { motif: "wake", sky: "#0d3140", light: "#8ec9d8", ground: "#0a2532", ink: "#e8f6f8", font: SANS, spacing: 10 },
  Orbit: { motif: "planet", sky: "#1b1035", light: "#e58c6a", ground: "#0e0820", ink: "#f5ddd0", font: SANS, spacing: 10 },
  "White Rally": { motif: "snow", sky: "#8fa6b8", light: "#eef4f8", ground: "#dfe8ee", ink: "#b3201c", font: SANS },
  Archipelago: { motif: "map", sky: "#1f6f86", light: "#e3d28c", ground: "#3f7d4c", ink: "#f4f1da", font: SERIF },
  "Workshop 9": { motif: "blocks", sky: "#8a6a2c", light: "#3fb6b0", ground: "#c2612f", ink: "#fff1d0", font: SANS },
  "Glass City": { motif: "glass", sky: "#161833", light: "#c9a4e8", ground: "#1a1530", ink: "#ffe4ee", font: SANS, spacing: 10 },
};

const lookOf = (name: string): Look => {
  const hue = [...name].reduce((sum, character) => (sum * 31 + character.charCodeAt(0)) % 360, 0);
  return (
    LOOKS[name] ?? {
      motif: "hills",
      sky: `hsl(${hue},40%,14%)`,
      light: `hsl(${hue},70%,62%)`,
      ground: `hsl(${hue},45%,9%)`,
      ink: `hsl(${hue},60%,88%)`,
      font: SANS,
    }
  );
};

const repeat = (count: number, draw: (index: number) => string): string => Array.from({ length: count }, (_, i) => draw(i)).join("");

/** The scene on a 1000×1000 square, the subject around (cx, 520). */
const scene = (look: Look, shift: number): string => {
  const { motif, light, ground } = look;
  const cx = 500 + shift;
  switch (motif) {
    case "sunset":
      return `<circle cx="${cx + 80}" cy="520" r="130" fill="#ffe3bd"/><path d="M-500 640L-200 560 60 620 300 540 560 630 800 560 1100 620 1500 540V1500H-500z" fill="#6d2c1c"/><path d="M-500 700L0 650 420 720 900 660 1500 720V1500H-500z" fill="${ground}"/><path d="M${cx + 240} 700l18-300h24l18 300z" fill="#1c0b09"/><circle cx="${cx + 270}" cy="385" r="16" fill="#fff3d6"/>`;
    case "neon":
      return `${repeat(22, (i) => `<rect x="${i * 70 - 260}" y="${380 + ((i * 53) % 130)}" width="16" height="${600 - 380 - ((i * 53) % 130)}" fill="${i % 3 ? "#7ac8ff" : light}" opacity=".7"/>`)}<rect x="-500" y="600" width="2000" height="900" fill="${ground}"/><path d="M${cx - 90} 760q10-60 90-60t90 60z" fill="#05030a"/><rect x="${cx - 80}" y="744" width="160" height="7" fill="${light}"/>`;
    case "forest":
      return `${repeat(16, (i) => `<rect x="${i * 120 - 420}" y="-100" width="${34 + (i % 3) * 14}" height="900" fill="#1f3a25" opacity="${0.55 + (i % 2) * 0.35}"/>`)}<rect x="-500" y="740" width="2000" height="760" fill="${ground}"/><path d="M${cx - 70} 750v-90a70 70 0 0 1 140 0v90z" fill="#dfeec0"/>`;
    case "sea":
      return `${repeat(6, (i) => `<path d="M${cx - 260 + i * 110} -100l60 0 120 900h-90z" fill="${light}" opacity=".12"/>`)}<path d="M${cx - 260} 470q130-110 380-60 110 25 190-20-20 70 40 100-90-5-130 20-180 110-480-40z" fill="#0b3d45"/><g transform="translate(${cx - 190} 680)"><path d="M46 0l280-90v60z" fill="#fff0c4" opacity=".3"/><ellipse rx="56" ry="30" fill="#d8a02c"/><circle cx="24" r="13" fill="#cdeff0"/></g>`;
    case "castle":
      return `<path d="M-500 660L100 560 380 650 700 540 1500 660V1500H-500z" fill="#c9d6f0" opacity=".5"/><path d="M${cx - 150} 760V560h50v-60l35-70 35 70v60h60V420l40-90 40 90v140h40v-40l30-60 30 60v240z" fill="${ground}"/>${repeat(8, (i) => `<rect x="${cx - 120 + i * 34}" y="${620 + (i % 3) * 30}" width="9" height="16" fill="#ffd98a"/>`)}<rect x="-500" y="750" width="2000" height="750" fill="${ground}"/>`;
    case "wake":
      return `${repeat(30, (i) => `<rect x="${(i * 197) % 1300 - 150}" y="${(i * 131) % 1000}" width="90" height="5" fill="${light}" opacity=".18"/>`)}<path d="M${cx} 380L${cx - 240} 1100h90zM${cx} 380L${cx + 20} 1100h90z" fill="#fff" opacity=".35"/><ellipse cx="${cx + 8}" cy="370" rx="22" ry="62" transform="rotate(20 ${cx} 370)" fill="#e9e2d4"/>`;
    case "planet":
      return `${repeat(40, (i) => `<circle cx="${(i * 173) % 1200 - 100}" cy="${(i * 89) % 900}" r="${1 + (i % 3)}" fill="#fff" opacity=".7"/>`)}<circle cx="${cx}" cy="540" r="180" fill="${light}"/><path d="M${cx - 170} 500h340M${cx - 180} 560h360" stroke="#f4c3a0" stroke-width="30"/><ellipse cx="${cx}" cy="545" rx="330" ry="80" transform="rotate(-18 ${cx} 545)" fill="none" stroke="#e9c3d8" stroke-width="18"/>`;
    case "snow":
      return `<path d="M-500 520L150 430 480 500 800 420 1500 510V1500H-500z" fill="#6f8696"/>${repeat(30, (i) => `<path d="M${i * 52 - 280} 620l18-${60 + (i % 4) * 20} 18 ${60 + (i % 4) * 20}z" fill="#2f4752"/>`)}<rect x="-500" y="610" width="2000" height="890" fill="${ground}"/><g transform="translate(${cx} 720)" fill="#b3201c"><path d="M-110 30v-40l40-10 30-40h80l30 40 50 10v40z"/><circle cx="-60" cy="34" r="24" fill="#111"/><circle cx="70" cy="34" r="24" fill="#111"/></g>`;
    case "map":
      return repeat(14, (i) => {
        const x = (i * 211) % 1100 - 40 + shift;
        const y = (i * 157) % 900 + 60;
        return `<ellipse cx="${x}" cy="${y}" rx="${70 + (i % 4) * 30}" ry="${45 + (i % 3) * 20}" fill="${light}"/><ellipse cx="${x}" cy="${y}" rx="${50 + (i % 4) * 26}" ry="${28 + (i % 3) * 16}" fill="${ground}"/>`;
      });
    case "blocks":
      return repeat(70, (i) => {
        const column = i % 7;
        const x = column * 130 + (Math.floor(i / 7) % 2) * 65 + shift - 40;
        const y = 300 + Math.floor(i / 7) * 62;
        const top = ["#e8b25c", "#3fb6b0", "#e07a3c", "#efe6cf"][(i * 7 + column) % 4];
        return `<path d="M${x} ${y}l62-31 62 31-62 31z" fill="${top}"/><path d="M${x} ${y}l62 31v44l-62-31z" fill="#7a4a24"/><path d="M${x + 124} ${y}l-62 31v44l62-31z" fill="#a9662f"/>`;
      });
    case "glass":
      return `<circle cx="${cx + 90}" cy="560" r="330" fill="#ffd9d0" opacity=".45"/>${repeat(14, (i) => {
        const x = i * 105 - 240 + shift;
        const top = 340 + ((i * 97) % 260);
        const color = ["#7fc4c4", "#9b86d6", "#e8a7a0", "#f0cd92"][i % 4];
        return `<path d="M${x} 1100V${top}l48-56 48 40v${1100 - top}z" fill="${color}" stroke="#1a1530" stroke-width="5"/><path d="M${x} ${top + 90}l96 70M${x + 96} ${top + 40}L${x} ${top + 210}M${x} ${top + 250}l96 90" stroke="#1a1530" stroke-width="4"/>`;
      })}`;
    case "hills":
      return `<circle cx="${cx + 60}" cy="430" r="90" fill="${light}"/><path d="M-500 660Q100 480 500 660T1500 620V1500H-500z" fill="${light}" opacity=".3"/><path d="M-500 760Q200 620 700 760T1500 720V1500H-500z" fill="${ground}"/>`;
  }
};

const escape = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;");

const url = (svg: string) => `data:image/svg+xml,${encodeURIComponent(svg)}`;

const title = (look: Look, name: string, x: number, y: number, size: number, width: number, anchor = "middle"): string => {
  const words = look.spacing ? name.toUpperCase() : name;
  const fit = words.length * size * 0.62 > width ? ` textLength="${width}" lengthAdjust="spacingAndGlyphs"` : "";
  return `<text x="${x}" y="${y}" fill="${look.ink}" font-family="${look.font}" font-size="${size}" font-weight="${look.spacing ? 400 : 700}" letter-spacing="${look.spacing ?? 0}" text-anchor="${anchor}"${fit}>${escape(words)}</text>`;
};

const picture = (look: Look, width: number, height: number, view: string, overlay = "", shift = 0): string =>
  url(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${look.sky}"/><stop offset=".55" stop-color="${look.light}" stop-opacity=".75"/><stop offset="1" stop-color="${look.ground}"/></linearGradient></defs><rect width="${width}" height="${height}" fill="${look.sky}"/><svg width="${width}" height="${height}" viewBox="${view}" preserveAspectRatio="xMidYMid slice" overflow="hidden"><rect x="-500" y="-200" width="2000" height="1100" fill="url(#s)"/>${scene(look, shift)}</svg>${overlay}</svg>`,
  );

/** The title, two words on two lines when it's long. */
const stacked = (look: Look, name: string, x: number, y: number, size: number, width: number, anchor = "middle"): string => {
  const at = name.lastIndexOf(" ");
  return at < 0 || name.length < 10
    ? title(look, name, x, y + size * 0.5, size, width, anchor)
    : title(look, name.slice(0, at), x, y, size, width, anchor) + title(look, name.slice(at + 1), x, y + size, size, width, anchor);
};

const LOGO_SIZES: Record<string, [number, number]> = {
  "Ashen Horizon": [600, 200],
  "Neon Drift": [400, 217],
  Verdant: [600, 122],
  "The Depths": [760, 68],
  "Northern Keep": [350, 211],
  "Glass City": [430, 219],
};

const DEMO_LOGO_SIZES = { square: [400, 400], tall: [220, 460], wide: [1400, 90] } as const;

const logo = (look: Look, name: string): string => {
  const shape = name === "The Depths" && demo?.logo && demo.logo !== "none" ? DEMO_LOGO_SIZES[demo.logo] : null;
  const [width, height] = shape ?? LOGO_SIZES[name] ?? [600, 180];
  const lines = height >= 180 && name.includes(" ") ? 2 : 1;
  const size = lines === 2 ? height * 0.44 : height * 0.84;
  const text =
    lines === 2
      ? title(look, name.slice(0, name.lastIndexOf(" ")), 0, size * 0.9, size, width, "start") +
        title(look, name.slice(name.lastIndexOf(" ") + 1), 0, size * 2, size, width, "start")
      : `<text x="0" y="${height * 0.82}" fill="${look.ink}" font-family="${look.font}" font-size="${size}" letter-spacing="${look.spacing ?? 0}" textLength="${width}" lengthAdjust="spacingAndGlyphs">${escape(look.spacing ? name.toUpperCase() : name)}</text>`;
  return url(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${text}</svg>`);
};

export const previewImages = (name: string) => {
  const look = lookOf(name);
  return {
    hero: picture(look, 1920, 1080, "-60 130 1000 562", "", 190),
    logo: logo(look, name),
    logoIsDark: false,
    header: picture(look, 410, 231, "50 230 900 507", stacked(look, name, 205, 172, 34, 300)),
    cover: picture(look, 240, 360, "230 150 540 810", stacked(look, name, 120, 52, 34, 200)),
  };
};

export const previewScreenshot = (name: string, index: number): string =>
  picture(
    lookOf(name),
    640,
    360,
    ["0 180 1000 562", "200 340 600 338", "-150 100 1300 731", "300 250 700 394", "-60 360 760 428", "120 120 800 450"][index % 6],
    "",
    [-220, 150, -60, 240, -150, 60][index % 6],
  );

export const previewLight = (name: string): [number, number, number] => {
  const colors: Record<string, [number, number, number]> = {
    "Ashen Horizon": [255, 186, 120],
    "The Depths": [104, 232, 214],
    "Glass City": [255, 214, 190],
    "Neon Drift": [255, 120, 200],
    Verdant: [183, 217, 138],
  };
  return colors[name] ?? [180, 200, 255];
};
