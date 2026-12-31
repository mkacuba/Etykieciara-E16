import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const readLocale = async (code) =>
  JSON.parse(await readFile(new URL(`../src/locale/dicts/${code}.json`, import.meta.url), "utf8"));

test("English and Polish translations cover every locale key exactly", async () => {
  const [english, polish] = await Promise.all([readLocale("en"), readLocale("pl")]);
  assert.deepEqual(Object.keys(polish).sort(), Object.keys(english).sort());
  for (const [locale, dictionary] of [["en", english], ["pl", polish]]) {
    for (const [key, value] of Object.entries(dictionary)) {
      assert.equal(typeof value, "string", `${locale}.${key} must be a string`);
      assert.notEqual(value.trim(), "", `${locale}.${key} must not be empty`);
    }
  }
  assert.deepEqual([english["lang.name"], polish["lang.name"]], ["English", "Polski"]);
});
