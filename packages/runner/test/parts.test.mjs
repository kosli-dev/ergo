import test from "node:test";
import assert from "node:assert/strict";
import { loadEngines, makeChecker } from "../src/index.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm, spec, runOn } from "./support.mjs";

const engines = loadEngines({ opaWasm, rustWasm, sentencesWasm }, { opa, rust: rustGlue, sentences: sentencesGlue });
await engines.ready;

const pullRequest = (name, id, authors, approvers) => ({
  name,
  input: { pull_requests: [{ id, authors_known: authors, approvers_known: approvers }] },
  outcome: [{ four_eyes: [`pull_request ${id} ${authors || approvers ? "passes" : "fails"} reviewed`] }],
});

const reviewed = (list) => ({
  ergo_spec: spec,
  subjects: { pull_request: { from: "pull_requests", identified_by: "id" } },
  requirements: {
    four_eyes: {
      subject: "pull_request",
      checks: { reviewed: { any_of: { authors: "authors_known is true", approvers: "approvers_known is true" } } },
    },
  },
  tests: { examples: list },
});

const bothHold = [pullRequest("both hold", 7, true, true), pullRequest("neither holds", 9, false, false)];
const eachAlone = [...bothHold, pullRequest("only the authors hold", 7, true, false), pullRequest("only the approvers hold", 8, false, true)];

const BOTH_MISSING = [
  "no example shows option approvers of reviewed of four_eyes passing alone",
  "no example shows option authors of reviewed of four_eyes passing alone",
];

test("each option no example shows passing alone is missing, on both engines, and an example for each clears it", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], reviewed(bothHold), undefined, { vary: "none" });
    assert.equal(found.summary.failed, 0, name);
    assert.deepEqual(found.missing, BOTH_MISSING, name);
    assert.equal(found.summary.missing, 2, name);
    assert.deepEqual((await runOn(engines.testers[name], reviewed(eachAlone), undefined, { vary: "read" })).missing, [], name);
  }
});

test("a part whose report can't be built stops the run with the engine's error, as the first round does", async () => {
  const rust = engines.testers.rust;
  const engineError = (e) => e.kind === "engine" && e.message === "no";
  const refusing = { ...rust, fromCompiled: (policy) => (Object.keys(policy.requirements.four_eyes.checks.reviewed.any_of).length === 2 ? rust.fromCompiled(policy) : () => { throw new Error("no"); }) };
  await assert.rejects(() => runOn(refusing, reviewed(eachAlone), undefined, { vary: "none" }), engineError);
  const unprepared = { ...rust, compile: (policy) => { if (Object.keys(policy.requirements.four_eyes.checks.reviewed.any_of).length === 2) return rust.compile(policy); throw new Error("no"); } };
  await assert.rejects(() => runOn(unprepared, reviewed(eachAlone), undefined, { vary: "none" }), engineError);
});

test("a Rust engine without the part runs can't check the examples, and says it is too old", async () => {
  const old = makeChecker({ report: () => "null", exampleRuns: () => "[]", exampleChangeFindings: () => JSON.stringify({ total: 0, findings: [] }), exampleResults: () => "{}", outcome: () => "" });
  await assert.rejects(
    () => runOn({ compile: () => null, fromCompiled: () => () => ({}), checker: old }, reviewed(eachAlone), undefined, { vary: "none" }),
    (e) => e.kind === "checker" && e.message === "This page's Rust engine is too old to check that each option and sentence of a check decides its row.",
  );
});
