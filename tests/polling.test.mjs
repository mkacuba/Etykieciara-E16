import test from "node:test";
import assert from "node:assert/strict";
import { pollDelayMs } from "../src/utils/e16-polling.ts";

test("poll quickly while printing, including when IPP still reports idle", () => {
  assert.equal(pollDelayMs("busy", false), 2_000);
  assert.equal(pollDelayMs("ready", true), 2_000);
  assert.equal(pollDelayMs("ready", false), 30_000);
});

test("a blocked job does not trigger rapid polling", () => {
  assert.equal(pollDelayMs("offline", true), 60_000);
  assert.equal(pollDelayMs("offline", false), 60_000);
  assert.equal(pollDelayMs("stopped", true), 30_000);
  assert.equal(pollDelayMs("unknown", false), 30_000);
});
