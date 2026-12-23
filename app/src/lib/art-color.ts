import type { ArtColor } from "./api";

/** The color of an image the light bar's code can't read: online artwork, or a
 *  local format other than JPEG and PNG. Same rules as `lightbar.rs`. */

const HUE_BINS = 72;
const NEIGHBOUR_BINS = 2;
const MIN_LIGHT_SATURATION = 0.45;
const SATURATION_BOOST = 1.15;
const SAMPLE_SIZE = 48;
const MIN_SATURATION = 0.25;
const MIN_VALUE = 0.2;
const MIN_COLORFUL_SHARE = 0.03;

type Hsv = { hue: number; saturation: number; value: number };

const toHsv = ([red, green, blue]: ArtColor): Hsv => {
  const [r, g, b] = [red / 255, green / 255, blue / 255];
  const max = Math.max(r, g, b);
  const delta = max - Math.min(r, g, b);
  const sector = delta === 0 ? 0 : max === r ? ((g - b) / delta + 6) % 6 : max === g ? (b - r) / delta + 2 : (r - g) / delta + 4;
  return { hue: sector * 60, saturation: max === 0 ? 0 : delta / max, value: max };
};

/** A full-value color: the light itself, never a dim one. */
const brightColor = (hue: number, saturation: number): ArtColor => {
  const channel = (offset: number) => {
    const k = (offset + hue / 60) % 6;
    return Math.round((1 - saturation * Math.max(0, Math.min(k, 4 - k, 1))) * 255);
  };
  return [channel(5), channel(3), channel(1)];
};

/** The most present vivid color of RGBA pixels, as a light, or `null` for a gray image. */
export const artColorOf = (pixels: Uint8ClampedArray): ArtColor | null => {
  const colorful: { color: ArtColor; bin: number; weight: number }[] = [];
  const weights = new Array<number>(HUE_BINS).fill(0);
  for (let index = 0; index < pixels.length; index += 4) {
    const color: ArtColor = [pixels[index], pixels[index + 1], pixels[index + 2]];
    const { hue, saturation, value } = toHsv(color);
    if (saturation >= MIN_SATURATION && value >= MIN_VALUE) {
      const bin = Math.floor((hue / 360) * HUE_BINS) % HUE_BINS;
      colorful.push({ color, bin, weight: saturation * value });
      weights[bin] += saturation * value;
    }
  }
  if (weights.reduce((sum, weight) => sum + weight, 0) < (pixels.length / 4) * MIN_COLORFUL_SHARE) {
    return null;
  }
  const near = (bin: number, center: number) => {
    const gap = Math.abs(bin - center);
    return Math.min(gap, HUE_BINS - gap) <= NEIGHBOUR_BINS;
  };
  const around = weights.map((_, center) => weights.reduce((sum, weight, bin) => (near(bin, center) ? sum + weight : sum), 0));
  const best = around.indexOf(Math.max(...around));
  const sums = [0, 0, 0];
  let total = 0;
  for (const { color, bin, weight } of colorful) {
    if (near(bin, best)) {
      color.forEach((channel, position) => (sums[position] += channel * weight));
      total += weight;
    }
  }
  const { hue, saturation } = toHsv(sums.map((sum) => Math.round(sum / total)) as ArtColor);
  return brightColor(hue, Math.min(1, Math.max(MIN_LIGHT_SATURATION, saturation * SATURATION_BOOST)));
};

/** Reads an image the screen already shows, from the webview's cache. `null` when
 *  it can't be read, for instance when its server doesn't allow it. */
export const sampleArtColor = async (url: string): Promise<ArtColor | null> => {
  try {
    const response = await fetch(url, { cache: "force-cache" });
    if (!response.ok) {
      return null;
    }
    const bitmap = await createImageBitmap(await response.blob(), { resizeWidth: SAMPLE_SIZE, resizeHeight: SAMPLE_SIZE });
    const context = new OffscreenCanvas(SAMPLE_SIZE, SAMPLE_SIZE).getContext("2d");
    if (!context) {
      return null;
    }
    context.drawImage(bitmap, 0, 0);
    bitmap.close();
    return artColorOf(context.getImageData(0, 0, SAMPLE_SIZE, SAMPLE_SIZE).data);
  } catch {
    return null;
  }
};
