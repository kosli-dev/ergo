import test from "node:test";
import assert from "node:assert/strict";
import { loadEngines, compileWasm, report, tables } from "../src/index.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm, policy, inputText } from "./support.mjs";

const wasm = { opaWasm, rustWasm, sentencesWasm };
const glue = { opa, rust: rustGlue, sentences: sentencesGlue };

test("compileWasm compiles each Wasm file once into a module the engines load from, and keeps bytes that don't compile", async () => {
  const empty = new Uint8Array();
  const compiled = await compileWasm({ opaWasm, rustWasm, broken: empty });
  assert.ok(compiled.opaWasm instanceof WebAssembly.Module);
  assert.ok(compiled.rustWasm instanceof WebAssembly.Module);
  assert.equal(compiled.broken, empty);
  const engines = loadEngines({ ...compiled, sentencesWasm }, glue);
  await engines.ready;
  assert.deepEqual(engines.errors, {});
  assert.deepEqual(Object.keys(engines.testers).sort(), ["opa", "rust"]);
});

test("loadEngines gives a parser and both engines, and each runs a report with no page", async () => {
  let changes = 0;
  const engines = loadEngines(wasm, glue, () => changes++);
  assert.ok(engines.parser);
  await engines.ready;
  assert.equal(changes, 2);
  assert.deepEqual(engines.errors, {});
  const verdicts = {};
  for (const name of ["opa", "rust"]) {
    const out = report(engines.runners[name], { policy, inputText, paramsText: "{}" });
    verdicts[name] = tables(out)[0].rows.map((r) => [r.subject, r.cells.big.passed]);
    assert.equal(typeof engines.timers[name].ms, "number");
  }
  assert.deepEqual(verdicts.opa, [['"a"', false], ['"b"', true]]);
  assert.deepEqual(verdicts.rust, verdicts.opa);
});

test("loadEngines works without an onChange callback", async () => {
  const engines = loadEngines(wasm, glue);
  await engines.ready;
  assert.deepEqual(Object.keys(engines.runners).sort(), ["opa", "rust"]);
});

test("an engine that fails to load is named in errors and the other still loads", async () => {
  const broken = { initSync: () => { throw new Error("no module"); } };
  const engines = loadEngines({ ...wasm, opaWasm: new Uint8Array([1, 2, 3]) }, { opa, rust: broken, sentences: broken });
  assert.equal(engines.parser, null);
  await engines.ready;
  assert.equal(engines.errors.rust, "The Rust engine didn't load: no module");
  assert.match(engines.errors.opa, /^The Rego engine didn't load: /);
  assert.deepEqual(engines.runners, {});
});

test("an onChange that throws after the Rego engine loaded does not make it an error", async () => {
  let changes = 0;
  const engines = loadEngines(wasm, glue, () => {
    if (++changes === 2) throw new Error("render failed");
  });
  await engines.ready.catch(() => {});
  assert.equal(engines.errors.opa, undefined);
  assert.equal(typeof engines.runners.opa, "function");
});
