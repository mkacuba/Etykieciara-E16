/** E16 profile: 8 dots/mm, 96 printable dots across a 15 mm roll. */
export const head = 96;
export const dpmm = 8;
export const maxLength = 120 * dpmm;
const minLength = 10 * dpmm;
export const edge = 12;
// Physical lead-in measured on the E16. Only the matching tail is rasterized.
export const calibratedFeedMm = 3;

export function fitLabel(image: Pick<ImageData, "data" | "width" | "height">, left: boolean, startMm = 0, endMm = calibratedFeedMm, reverse = false) {
  const { data, width, height } = image;
  const across = left ? height : width;
  const along = left ? width : height;
  let first = along;
  let last = -1;
  let top = across;
  let bottom = -1;
  // Rotate clockwise for left-edge feed. Composite transparent pixels over white.
  const gray = (x: number, y: number) => {
    const i = 4 * (left ? (height - 1 - x) * width + y : y * width + x);
    const value = (data[i] * 299 + data[i + 1] * 587 + data[i + 2] * 114) / 1000;
    return 255 - Math.round(((255 - value) * data[i + 3]) / 255);
  };
  for (let y = 0; y < along; y++) {
    for (let x = 0; x < across; x++) {
      if (gray(x, y) === 255) continue;
      first = Math.min(first, y);
      last = y;
      top = Math.min(top, x);
      bottom = Math.max(bottom, x);
    }
  }
  if (last < 0) return { error: "e16.empty" } as const;
  if (bottom - top + 1 > head) return { error: "e16.wide" } as const;
  const ink = last - first + 1;
  if (ink > maxLength) return { error: "e16.long" } as const;
  // Rounding and the printer's minimum page length must not push the design back.
  const leading = Math.min(maxLength - ink, Math.max(0, Math.round(startMm * dpmm)));
  const trailing = Math.max(0, Math.round(endMm * dpmm));
  const length = Math.min(maxLength, Math.max(minLength, Math.ceil((ink + leading + trailing) / dpmm) * dpmm));
  const start = first - leading;
  // Preserve cross-roll placement unless a wider template would clip actual ink.
  const offset = Math.max(bottom - head + 1, Math.min(top, Math.floor((across - head) / 2)));
  const pixels = new Uint8Array(head * length).fill(255);
  for (let y = first; y <= last; y++) {
    for (let x = top; x <= bottom; x++) pixels[(y - start) * head + x - offset] = gray(x, y);
  }
  // Rotate just the ink 180 degrees. Padding stays at the same physical ends.
  if (reverse) pixels.subarray(leading * head, (leading + ink) * head).reverse();
  return { pixels, length, leading, ending: length - ink - leading } as const;
}

/** Screen-only geometry. Extra feed and colored guides never enter the print buffer. */
export function previewLayout(length: number, left: boolean, gross: boolean, feedMm: number, reverse = false) {
  const pad = gross ? edge : 0;
  const feed = gross ? Math.round(feedMm * dpmm) : 0;
  const across = head + 2 * pad;
  return {
    width: left ? length + feed : across,
    height: left ? across : length + feed,
    x: left ? (reverse ? 0 : feed) : pad,
    y: left ? pad : (reverse ? 0 : feed),
    feed,
  };
}

/** Editor-only insets in dots. The design keeps its original (0, 0) at the inner frame. */
export function editorFrame(left: boolean, reverse: boolean, leadingMm: number, trailingMm: number) {
  const start = Math.round(leadingMm * dpmm);
  const end = Math.round(trailingMm * dpmm);
  const before = reverse ? end : start;
  const after = reverse ? start : end;
  return left
    ? { left: before, right: after, top: edge, bottom: edge }
    : { left: edge, right: edge, top: before, bottom: after };
}
