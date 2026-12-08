import test from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";

const src = fileURLToPath(new URL("../src", import.meta.url));
const BANNED = /\b(document|window|localStorage|sessionStorage|navigator)\b/;

test("no source file of the package uses the page: document, window, localStorage, sessionStorage or navigator", () => {
  const files = readdirSync(src).filter((f) => f.endsWith(".mjs"));
  assert.ok(files.length > 0);
  const offending = files.filter((f) => BANNED.test(readFileSync(join(src, f), "utf8")));
  assert.deepEqual(offending, []);
});
