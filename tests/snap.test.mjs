import test from "node:test";
import assert from "node:assert/strict";
import { snap } from "../src/utils/snap.ts";

const item = {left: 31, top: 38, width: 20, height: 22};
test("centres on label, aligns adjacent edges independently", () => {
  const a = snap(item, [{left: 54, width: 14, top: 15, height: 10}], 200, 96, 1);
  assert.deepEqual(a.x, {delta: 3, guide: 54});
  assert.deepEqual(a.y, {delta: -1, guide: 48});
});
test("zoom limits snapping, nearest edge wins", () => {
  assert.equal(snap(item, [], 108, 96, 2).x, undefined);
  assert.equal(snap(item, [{left: 52, top: 0, width: 30, height: 12}], 108, 96, 1).x.guide, 52);
});
