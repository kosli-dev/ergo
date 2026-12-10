import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parse as parseYaml } from "yaml";
import { examples, loadEngines, makePool } from "../src/index.mjs";
import { availableParallelism } from "node:os";
import { nodePool, nodeSpawn } from "../src/node.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm, spec, runOn } from "./support.mjs";

const { testers, ready } = loadEngines({ opaWasm, rustWasm, sentencesWasm }, { opa, rust: rustGlue, sentences: sentencesGlue });
await ready;

const policy = parseYaml(readFileSync(new URL("./examples/vary.yaml", import.meta.url), "utf8").replace("{{spec}}", spec));
const glue = { opa: "@open-policy-agent/opa-wasm", rust: new URL("../../../engines/rust/wasm/pkg/ergo_policy_wasm.js", import.meta.url).href };

test("examples on a pool of one Node worker gives what it gives on this thread, on both engines", async () => {
  const pool = makePool(nodeSpawn({ wasm: { opaWasm, rustWasm }, glue }));
  for (const engine of ["rust", "opa"]) {
    assert.deepEqual(await examples(pool, policy, undefined, { engine }), await runOn(testers[engine], policy), engine);
  }
});

test("examples on the Node pool, with a worker for each thread the machine runs at once up to eight, gives what it gives on this thread", async () => {
  const pool = await nodePool({ wasm: { opaWasm, rustWasm }, glue });
  assert.equal(pool.size, Math.min(8, availableParallelism()));
  for (const engine of ["rust", "opa"]) {
    assert.deepEqual(await examples(pool, policy, undefined, { engine, vary: "all", chunk: 1 }), await runOn(testers[engine], policy, undefined, { vary: "all" }), engine);
  }
});

test("a Node script that waits on the pool's worker for its examples ends with their result, as the worker keeps it running while a job is out", () => {
  const run = spawnSync(process.execPath, [fileURLToPath(new URL("./fixtures/node-host.mjs", import.meta.url)), JSON.stringify(policy)], { encoding: "utf8", timeout: 60000 });
  assert.equal(run.stderr, "");
  assert.equal(run.status, 0);
  assert.deepEqual(JSON.parse(run.stdout), { examples: 2, passed: 2, failed: 0, refused: 0, missing: 0, findings: 2, not_run: 0 });
});
