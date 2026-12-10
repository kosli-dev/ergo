import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parse as parseYaml } from "yaml";
import { loadEngines, testLines, testText, makeChecker, handle } from "../src/index.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm, spec, runOn } from "./support.mjs";

const engines = loadEngines({ opaWasm, rustWasm, sentencesWasm }, { opa, rust: rustGlue, sentences: sentencesGlue });
await engines.ready;

const policy = parseYaml(readFileSync(new URL("./examples/vary.yaml", import.meta.url), "utf8").replace("{{spec}}", spec));
const withoutEngine = (text) => text.replace(/^engine: .*\n/, "");

const varyText = "✓ two approvers are enough (two_approvers)\n  pr 7 passes two\n✓ one approver is not (one_approver)\n  pr 8 fails two\n✗ on input two_approvers, pr 7 passes two of approved, but fails it\n  when pull_requests[0].approvers gets a copy of its last item at the end\n  when pull_requests[0].approvers gets a copy of its first item at the start\n✗ on input one_approver, pr 8 fails two of approved, but passes it\n  when pull_requests[0].approvers gets a copy of its last item at the end\n\n∴ 2 examples: 2 passed, 0 failed, 2 findings\n";

test("with a vary of read, a check that ignores a changed input is a finding on both engines, as ergo test says", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], policy, undefined, { vary: "read" });
    assert.deepEqual(
      found.findings,
      [
        {
          text: "on input two_approvers, pr 7 passes two of approved, but fails it",
          changes: ["when pull_requests[0].approvers gets a copy of its last item at the end", "when pull_requests[0].approvers gets a copy of its first item at the start"],
        },
        { text: "on input one_approver, pr 8 fails two of approved, but passes it", changes: ["when pull_requests[0].approvers gets a copy of its last item at the end"] },
      ],
      name,
    );
    assert.deepEqual(found.summary, { examples: 2, passed: 2, failed: 0, refused: 0, missing: 0, findings: 2, not_run: 0 }, name);
    assert.equal(withoutEngine(testText(testLines(found, { all: true }))), varyText, name);
  }
});

test("without a vary the examples run with read, as ergo test does", async () => {
  for (const name of ["opa", "rust"]) {
    assert.deepEqual(await runOn(engines.testers[name], policy), await runOn(engines.testers[name], policy, undefined, { vary: "read" }), name);
  }
});

test("with a vary of none there are no findings and the text has no mention of them", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], policy, undefined, { vary: "none" });
    assert.deepEqual(found.findings, [], name);
    assert.equal(found.summary.findings, 0, name);
    assert.equal(withoutEngine(testText(testLines(found, { all: true }))), "✓ two approvers are enough (two_approvers)\n  pr 7 passes two\n✓ one approver is not (one_approver)\n  pr 8 fails two\n\n∴ 2 examples: 2 passed, 0 failed\n", name);
  }
});

const changed = (inputText) => inputText.includes("copy");

test("the Rust engine builds the reports of the changes itself, so none of them crosses as text", async () => {
  const crossed = [];
  const rust = engines.testers.rust;
  const watched = { ...rust, fromCompiled: (one) => { const run = rust.fromCompiled(one); return (inputText, paramsText) => { crossed.push(inputText); return run(inputText, paramsText); }; } };
  assert.deepEqual((await runOn(watched, policy, undefined, { vary: "read" })).findings, (await runOn(engines.testers.opa, policy, undefined, { vary: "read" })).findings);
  assert.ok(crossed.length > 0);
  assert.deepEqual(crossed.filter(changed), []);
});

test("the Rego engine compiles the policy once for a whole run of several chunks, not once in each chunk", async () => {
  const rego = engines.testers.opa;
  let compiles = 0;
  const counting = { ...rego, compile: (one) => { if (JSON.stringify(one) === JSON.stringify(policy)) compiles++; return rego.compile(one); } };
  const progress = [];
  await runOn(counting, policy, undefined, { vary: "read", chunk: 1, onProgress: (done) => progress.push(done) });
  assert.ok(progress.length > 1);
  assert.equal(compiles, 1);
});

test("a report of a change that can't be built is an engine error with its message", async () => {
  const rego = engines.testers.opa;
  const failing = { ...rego, fromCompiled: (one) => { const run = rego.fromCompiled(one); return (inputText, paramsText) => { if (changed(inputText)) throw new Error("out of memory"); return run(inputText, paramsText); }; } };
  await assert.rejects(() => runOn(failing, policy, undefined, { vary: "read" }), (e) => e.kind === "engine" && e.message === "out of memory");
});

test("a chunk job whose compiled policy is not an object is an engine error that says so, never findings", () => {
  const policyText = JSON.stringify(policy);
  const first = handle({ type: "first", engine: "opa", policyText, vary: "read" }, engines);
  const job = { type: "chunk", engine: "opa", policyText, vary: "read", firstText: first.firstText, from: 0, count: 1 };
  for (const compiled of [undefined, {}, [], "text", 7, true]) {
    assert.throws(() => handle({ ...job, compiled }, engines), (e) => e.kind === "engine" && e.message === "ergo.compile gave no compiled policy", String(compiled));
  }
});

test("findings of the changes that fail or can't be read are refused", async () => {
  const fake = (exampleChangeFindings) => ({ compile: () => null, fromCompiled: () => () => ({}), checker: makeChecker({ report: () => "null", exampleRuns: () => "[]", exampleChangeFindings, examplePartRuns: () => "[]", exampleResults: () => "{}", outcome: () => "" }) });
  await assert.rejects(() => runOn(fake(() => { throw new Error("no change 0"); }), policy, undefined, { vary: "read" }), (e) => e.kind === "written" && e.message === "The examples are written wrong: no change 0");
  const short = (_p, _v, _f, _from, count) => JSON.stringify({ total: 2, findings: Array(Math.max(0, count - 1)).fill({ base: 0, change: "c", texts: [] }) });
  const moving = (_p, _v, _f, _from, count) => JSON.stringify({ total: 2 + count, findings: Array(count).fill({ base: 0, change: "c", texts: [] }) });
  for (const one of [short, moving]) {
    await assert.rejects(() => runOn(fake(one), policy, undefined, { vary: "read" }), (e) => e.kind === "checker" && e.message.startsWith("The Rust engine gave results for the examples that this page can't read"));
  }
});

test("a glue that still lists the runs of the changes for the page to build is too old for vary", async () => {
  const old = makeChecker({ report: () => "null", exampleRuns: () => "[]", exampleChangeRuns: () => "{}", exampleChangeFindings: () => "[]", examplePartRuns: () => "[]", exampleResults: () => "{}", outcome: () => "" });
  assert.equal(old.changeFindings, undefined);
});

test("a vary that is not none, read or all is refused, and a Rust engine without the second round says it is too old", async () => {
  await assert.rejects(() => runOn(engines.testers.rust, policy, undefined, { vary: "some" }), (e) => e.kind === "vary" && e.message === "vary must be none, read or all");
  const old = makeChecker({ report: () => "null", exampleRuns: () => "[]", exampleResults: () => "{}", outcome: () => "" });
  await assert.rejects(
    () => runOn({ compile: () => null, fromCompiled: () => () => ({}), checker: old }, policy, undefined, { vary: "read" }),
    (e) => e.kind === "checker" && e.message === "This page's Rust engine is too old to run the changes of vary.",
  );
});

test("a bad vary is refused for a policy with no tests too", async () => {
  await assert.rejects(() => runOn(engines.testers.rust, {}, undefined, { vary: "some" }), (e) => e.kind === "vary" && e.message === "vary must be none, read or all");
  assert.equal(await runOn(engines.testers.rust, {}, undefined, { vary: "read" }), null);
});

test("results with no findings are refused for a vary that is not none, as from an engine too old for it", async () => {
  const results = JSON.stringify({ examples: [], missing: [], summary: { examples: 0, passed: 0, failed: 0, missing: 0 } });
  const old = makeChecker({ report: () => "null", exampleRuns: () => "[]", exampleChangeFindings: () => JSON.stringify({ total: 0, findings: [] }), examplePartRuns: () => "[]", exampleResults: () => results, outcome: () => "" });
  await assert.rejects(
    () => runOn({ compile: () => null, fromCompiled: () => () => ({}), checker: old }, policy, undefined, { vary: "read" }),
    (e) => e.kind === "checker" && e.message === "This page's Rust engine is too old to report the findings of vary.",
  );
  assert.deepEqual((await runOn({ compile: () => null, fromCompiled: () => () => ({}), checker: old }, policy, undefined, { vary: "none" })).findings, []);
});

test("a one-finding summary is singular and a finding with no changes is one line", async () => {
  const lines = testLines({ engine: null, examples: [], missing: [], findings: [{ text: "on input x, a b", changes: [] }], summary: { examples: 0, passed: 0, failed: 0, missing: 0, findings: 1 } });
  assert.deepEqual(
    lines.map((l) => [l.depth, l.mark, l.text]),
    [[0, "fail", "on input x, a b"], [0, "therefore", "0 examples: 0 passed, 0 failed, 1 finding"]],
  );
});
