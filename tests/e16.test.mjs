import test from "node:test";
import assert from "node:assert/strict";
import { editorFrame, calibratedFeedMm, fitLabel, previewLayout } from "../src/utils/e16-raster.ts";

function image(width, height, marks) {
  const data = new Uint8ClampedArray(width * height * 4).fill(255);
  for (const [x, y] of marks) data.fill(0, 4 * (y * width + x), 4 * (y * width + x) + 3);
  return { width, height, data };
}

test("empty, transparent, overwide and overlong labels cannot print", () => {
  const empty = image(100, 96, []);
  empty.data.fill(0);
  assert.equal(fitLabel(empty, true).error, "e16.empty");
  assert.equal(fitLabel(image(100, 97, [[0, 0], [1, 96]]), true).error, "e16.wide");
  assert.equal(fitLabel(image(961, 96, [[0, 0], [960, 1]]), true).error, "e16.long");
});

test("crop both ends, retain inner spaces, rotate left edge to top", () => {
  const page = fitLabel(image(960, 96, [[80, 0], [247, 95]]), true, 1, 1);
  assert.equal(page.length, 23 * 8);
  assert.equal(page.pixels[8 * 96 + 95], 0);
  assert.equal(page.pixels[175 * 96], 0);
  assert.equal(page.pixels.filter(x => x === 0).length, 2);
});

test("portrait and landscape give equivalent output", () => {
  assert.deepEqual(fitLabel(image(96, 400, [[95, 10], [0, 199]]), false),
    fitLabel(image(400, 96, [[10, 0], [199, 95]]), true));
});

test("clamp margins at media limits without cropping ink", () => {
  for (const [ink, mm] of [[1, 10], [65, 12], [88, 14], [800, 103], [960, 120]]) {
    const page = fitLabel(image(960, 96, [[0, 10], [ink - 1, 11]]), true);
    assert.equal(page.length, mm * 8);
    assert.equal(page.pixels.filter(x => x === 0).length, 2);
  }
});

test("minimum length and rounding never add a leading gap", () => {
  const tiny = image(400, 96, [[150, 33]]);
  for (const [mm, dots] of [[0, 0], [0.125, 1], [1, 8], [2.5, 20]]) {
    const page = fitLabel(tiny, true, mm);
    assert.equal(page.leading, dots);
    assert.equal(page.ending, 79 - dots);
    assert.equal(page.pixels.indexOf(0), dots * 96 + 62);
  }
  const full = fitLabel(image(960, 96, [[0, 0], [959, 95]]), true, 3);
  assert.equal(full.leading, 0);
  assert.equal(full.ending, 0);
});

test("gross includes both tape edges and simulated feed only in screen geometry", () => {
  assert.deepEqual(previewLayout(184, true, true, 2.5), {width: 204, height: 120, x: 20, y: 12, feed: 20});
  assert.deepEqual(previewLayout(184, false, true, 2.5), {width: 120, height: 204, x: 12, y: 20, feed: 20});
  assert.deepEqual(previewLayout(184, true, false, 2.5), {width: 184, height: 96, x: 0, y: 0, feed: 0});
});

test("end first rotates asymmetric content without mirroring or swapping physical margins", () => {
  const img = image(240, 96, [[20, 2], [21, 2], [187, 80]]);
  const page = fitLabel(img, true, 0, 1, true);
  assert.equal(page.leading, 0);
  assert.equal(page.ending, 8);
  assert.equal(page.pixels[80], 0);
  assert.equal(page.pixels[167 * 96 + 2], 0);
  assert.equal(page.pixels[166 * 96 + 2], 0);
  assert.ok(page.pixels.slice(-8 * 96).every(v => v === 255));
  assert.equal(page.pixels.filter(x => x === 0).length, 3);
  assert.equal(fitLabel(img, true, 0, 0, true).ending, 0);
});

test("gross adds 3 mm to the first edge only, including bottom-first feed", () => {
  assert.deepEqual(previewLayout(176, true, true, 3, true), {width: 200, height: 120, x: 0, y: 12, feed: 24});
  assert.deepEqual(previewLayout(176, false, true, 3, true), {width: 120, height: 200, x: 12, y: 0, feed: 24});
  const imageTop = image(96, 168, [[0, 0], [90, 167]]);
  const page = fitLabel(imageTop, false, 1, 2, true);
  assert.equal(page.leading, 8);
  assert.equal(page.ending, 16);
  assert.equal(page.pixels.indexOf(0), 8 * 96 + 5);
});

test("calibrated E16 balances the 3 mm physical lead with one printed tail", () => {
  const page = fitLabel(image(240, 96, [[20, 0], [187, 95]]), true);
  const gross = previewLayout(page.length, true, true, calibratedFeedMm);
  assert.equal(page.leading, 0);
  assert.equal(page.ending, 24);
  assert.equal(gross.feed, page.ending);
  assert.equal(gross.width, 27 * 8);
  assert.equal(page.length, 24 * 8);
});

test("editor frame surrounds the printable area independently of the preview switch", () => {
  assert.deepEqual(editorFrame(true, false, 3, 3), {left:24, right:24, top:12, bottom:12});
  assert.deepEqual(editorFrame(true, true, 3, 1), {left:8, right:24, top:12, bottom:12});
  assert.deepEqual(editorFrame(false, false, 3, 1), {left:12, right:12, top:24, bottom:8});
  assert.deepEqual(editorFrame(false, true, 3, 1), {left:12, right:12, top:8, bottom:24});
});
