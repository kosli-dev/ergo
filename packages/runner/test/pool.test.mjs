import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parse as parseYaml } from "yaml";
import { loadEngines, examples, handle, inThreadPool, makePool } from "../src/index.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm, spec } from "./support.mjs";

const engines = loadEngines({ opaWasm, rustWasm, sentencesWasm }, { opa, rust: rustGlue, sentences: sentencesGlue });
await engines.ready;

const source = readFileSync(new URL("./examples/vary.yaml", import.meta.url), "utf8").replace("{{spec}}", spec);
const policy = parseYaml(source);

const reversing = (size) => {
  const held = [];
  return {
    size,
    run: (job) =>
      new Promise((resolve, reject) => {
        const settle = () => {
          try {
            resolve(handle(job, engines));
          } catch (e) {
            reject(e);
          }
        };
        if (job.type !== "chunk") return settle();
        held.push(settle);
        if (held.length === 1) setTimeout(() => held.splice(0).reverse().forEach((one) => one()));
      }),
  };
};

const inThread = inThreadPool((job) => handle(job, engines));

test("examples gives the same result whatever order the chunks finish in", async () => {
  for (const engine of ["opa", "rust"]) {
    const inOrder = await examples(inThread, policy, source, { engine, vary: "read" });
    const reversed = await examples(reversing(3), policy, source, { engine, vary: "read", chunk: 1 });
    assert.ok(inOrder.findings.length > 0, engine);
    assert.deepEqual(reversed, inOrder, engine);
  }
});

test("examples writes the policy as text once for the run, and each job carries that text and not the policy", async () => {
  const jobs = [];
  const inThread = inThreadPool((job) => handle(job, engines));
  const recording = { size: 1, run: (job, signal) => (jobs.push(job), inThread.run(job, signal)) };
  for (const engine of ["rust", "opa"]) {
    jobs.length = 0;
    const found = await examples(recording, policy, undefined, { engine, chunk: 1 });
    assert.equal(found.summary.findings, 2, engine);
    assert.deepEqual([...new Set(jobs.map((job) => job.type))], ["first", "chunk", "parts", "results"], engine);
    assert.ok(jobs.every((job) => job.policyText === JSON.stringify(policy) && !("policy" in job)), engine);
  }
});

const reversingSpawn = () => {
  const held = [];
  let busy = 0;
  let most = 0;
  const spawn = (onMessage) => ({
    post: ({ id, job }) => {
      const settle = () => {
        busy -= 1;
        try {
          onMessage({ id, ok: true, value: handle(job, engines) });
        } catch (e) {
          onMessage({ id, ok: false, message: e.message, kind: e.kind ?? null, stopped: false });
        }
      };
      busy += 1;
      most = Math.max(most, busy);
      if (job.type !== "chunk") return queueMicrotask(settle);
      held.push(settle);
      if (held.length === 1) setTimeout(() => held.splice(0).reverse().forEach((one) => one()));
    },
    terminate: () => {},
  });
  return { spawn, most: () => most };
};

test("examples on a pool of 1, 2 or 4 workers gives the same result when the chunks finish in reverse order", async () => {
  for (const engine of ["opa", "rust"]) {
    const inOrder = await examples(inThread, policy, source, { engine, vary: "all" });
    for (const size of [1, 2, 4]) {
      const { spawn, most } = reversingSpawn();
      assert.deepEqual(await examples(makePool(spawn, size), policy, source, { engine, vary: "all", chunk: 1 }), inOrder, `${engine} ${size}`);
      assert.equal(most(), size, `${engine} ${size}`);
    }
  }
});
