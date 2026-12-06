import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parse as parseYaml } from "yaml";
import { loadEngines, examples, testLines, testText, makeChecker } from "../src/index.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm, spec } from "./support.mjs";

const engines = loadEngines({ opaWasm, rustWasm, sentencesWasm }, { opa, rust: rustGlue, sentences: sentencesGlue });
await engines.ready;

const policy = parseYaml(readFileSync(new URL("./examples/vary.yaml", import.meta.url), "utf8").replace("{{spec}}", spec));
const withoutEngine = (text) => text.replace(/^engine: .*\n/, "");

const varyText = "✓ two approvers are enough\n✓ one approver is not\n✗ on input two_approvers, pr 7 passes two of approved, but fails it\n  when pull_requests[0].approvers gets a copy of its last item at the end\n  when pull_requests[0].approvers gets a copy of its first item at the start\n✗ on input one_approver, pr 8 fails two of approved, but passes it\n  when pull_requests[0].approvers gets a copy of its last item at the end\n\n∴ 2 examples: 2 passed, 0 failed, 2 findings\n";

test("with a vary of read, a check that ignores a changed input is a finding on both engines, as ergo test says", () => {
  for (const name of ["opa", "rust"]) {
    const found = examples(engines.testers[name], policy, undefined, { vary: "read" });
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
    assert.deepEqual(found.summary, { examples: 2, passed: 2, failed: 0, missing: 0, findings: 2 }, name);
    assert.equal(withoutEngine(testText(testLines(found, { all: true }))), varyText, name);
  }
});

test("without a vary the examples run with read, as ergo test does", () => {
  for (const name of ["opa", "rust"]) {
    assert.deepEqual(examples(engines.testers[name], policy), examples(engines.testers[name], policy, undefined, { vary: "read" }), name);
  }
});

test("with a vary of none there are no findings and the text has no mention of them", () => {
  for (const name of ["opa", "rust"]) {
    const found = examples(engines.testers[name], policy, undefined, { vary: "none" });
    assert.deepEqual(found.findings, [], name);
    assert.equal(found.summary.findings, 0, name);
    assert.equal(withoutEngine(testText(testLines(found, { all: true }))), "✓ two approvers are enough\n✓ one approver is not\n\n∴ 2 examples: 2 passed, 0 failed\n", name);
  }
});

test("a vary that is not none, read or all is refused, and a Rust engine without the second round says it is too old", () => {
  assert.throws(() => examples(engines.testers.rust, policy, undefined, { vary: "some" }), (e) => e.kind === "vary" && e.message === "vary must be none, read or all");
  const old = makeChecker({ report: () => "null", exampleRuns: () => "[]", exampleResults: () => "{}", outcome: () => "" });
  assert.throws(
    () => examples({ prepare: () => () => ({}), checker: old }, policy, undefined, { vary: "read" }),
    (e) => e.kind === "checker" && e.message === "This page's Rust engine is too old to run the changes of vary.",
  );
});

test("a bad vary is refused for a policy with no tests too", () => {
  assert.throws(() => examples(engines.testers.rust, {}, undefined, { vary: "some" }), (e) => e.kind === "vary" && e.message === "vary must be none, read or all");
  assert.equal(examples(engines.testers.rust, {}, undefined, { vary: "read" }), null);
});

test("results with no findings are refused for a vary that is not none, as from an engine too old for it", () => {
  const results = JSON.stringify({ examples: [], missing: [], summary: { examples: 0, passed: 0, failed: 0, missing: 0 } });
  const old = makeChecker({ report: () => "null", exampleRuns: () => "[]", exampleChangeRuns: () => JSON.stringify({ total: 0, runs: [] }), exampleChangeFindings: () => "[]", examplePartRuns: () => "[]", exampleResults: () => results, outcome: () => "" });
  assert.throws(
    () => examples({ prepare: () => () => ({}), checker: old }, policy, undefined, { vary: "read" }),
    (e) => e.kind === "checker" && e.message === "This page's Rust engine is too old to report the findings of vary.",
  );
  assert.deepEqual(examples({ prepare: () => () => ({}), checker: old }, policy, undefined, { vary: "none" }).findings, []);
});

test("a one-finding summary is singular and a finding with no changes is one line", () => {
  const lines = testLines({ engine: null, examples: [], missing: [], findings: [{ text: "on input x, a b", changes: [] }], summary: { examples: 0, passed: 0, failed: 0, missing: 0, findings: 1 } });
  assert.deepEqual(
    lines.map((l) => [l.depth, l.mark, l.text]),
    [[0, "fail", "on input x, a b"], [0, "therefore", "0 examples: 0 passed, 0 failed, 1 finding"]],
  );
});
