import test from "node:test";
import assert from "node:assert/strict";
import { STARTER_DATE, preprocessString } from "../src/utils/label-variables.ts";

test("the same starter label follows local midnight and year rollover", (t) => {
  assert.equal(STARTER_DATE, "{dt|DD-MM-YYYY}");
  t.mock.timers.enable({ apis: ["Date"], now: new Date(2026, 11, 31, 23, 59, 59).getTime() });
  assert.equal(preprocessString(STARTER_DATE), "31-12-2026");
  t.mock.timers.tick(1000);
  assert.equal(preprocessString(STARTER_DATE), "01-01-2027");
  assert.equal(preprocessString("31.12.2026"), "31.12.2026");
  assert.equal(preprocessString("{dt+1d|YYYY-MM-DD}"), "2027-01-02");
});
