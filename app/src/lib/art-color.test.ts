import { describe, expect, it } from "vitest";
import { artColorOf } from "./art-color";

const pixels = (...colors: [number, number, number][]) => new Uint8ClampedArray(colors.flatMap((color) => [...color, 255]));

describe("artColorOf", () => {
  it("takes the most present vivid color, at full brightness", () => {
    expect(artColorOf(pixels([200, 20, 20], [200, 20, 20], [20, 20, 200]))).toEqual([255, 0, 0]);
  });

  it("gives a pale color enough saturation to read as a light", () => {
    const [red, green, blue] = artColorOf(pixels([180, 130, 130])) ?? [0, 0, 0];
    expect([red, green === blue, green]).toEqual([255, true, 140]);
  });

  it("finds no color in a gray image", () => {
    expect(artColorOf(pixels([90, 90, 90], [10, 10, 10], [240, 240, 240]))).toBeNull();
  });
});
