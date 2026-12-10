import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parse as parseYaml } from "yaml";
import { loadEngines, testLines, testText, outcome, outcomeYaml, addExample, makeChecker, report } from "../src/index.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm, spec, runOn } from "./support.mjs";

const wasm = { opaWasm, rustWasm, sentencesWasm };
const glue = { opa, rust: rustGlue, sentences: sentencesGlue };
const engines = loadEngines(wasm, glue);
await engines.ready;
const regoVersion = /^version := "(.+)"$/m.exec(readFileSync(new URL("../../../dist/ergo.rego", import.meta.url), "utf8"))[1];

const yamlOf = (name) => readFileSync(new URL(`./examples/${name}.yaml`, import.meta.url), "utf8").replace("{{spec}}", spec);
const policyOf = (name) => parseYaml(yamlOf(name));
const failing = () =>
  parseYaml(
    yamlOf("approvals")
      .replace("{id: d2, author: ann, approver: bob}", '{id: d2, author: ann, approver: ""}')
      .replace("            - deployment d2 passes approver_set\n", ""),
  );
const textOf = async (name, policy, options) => testText(testLines(await runOn(engines.testers[name], policy), { all: true, ...options }));
const withoutEngine = (text) => text.replace(/^engine: .*\n/, "");

test("the two examples of CLI.md's policy pass on both engines, as ergo test says", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], policyOf("approvals"));
    assert.deepEqual(found.examples.map((e) => [e.name, e.passed]), [
      ["a deployment needs an approver", true],
      ["nobody approves their own deployment", true],
    ], name);
    assert.deepEqual(found.summary, { examples: 2, passed: 2, failed: 0, refused: 0, missing: 0, findings: 0, not_run: 0 }, name);
    assert.deepEqual(found.missing, [], name);
    assert.equal(withoutEngine(await textOf(name, policyOf("approvals"))), "✓ a deployment needs an approver\n  deployment d1 fails approver_set because approver is missing\n  deployment d2 passes approver_set\n✓ nobody approves their own deployment\n  deployment d1 passes not_self_approved\n  deployment d2 fails not_self_approved\n\n∴ 2 examples: 2 passed, 0 failed\n", name);
  }
});

const BAD_WHEN_HINT = 'stops reading at column 33 ("202612-21"), where it expected a number, a path, a string, false, first, item, last, null, the or true';

test("an example whose when line doesn't parse is refused with a hint, and the other examples run, on both engines", async () => {
  const policy = policyOf("approvals");
  policy.tests.examples.unshift({ name: "bad when", input: { deployments: [{ id: "d1", author: "ann", approver: "bob" }] }, when: "deployments[0].approver becomes 202612-21", outcome: ["compliant"] });
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], policy);
    assert.deepEqual(found.examples.map((e) => [e.name, e.passed, e.refused]), [
      ["bad when", false, true],
      ["a deployment needs an approver", true, false],
      ["nobody approves their own deployment", true, false],
    ], name);
    assert.deepEqual(found.summary, { examples: 3, passed: 2, failed: 0, refused: 1, missing: 0, findings: 0, not_run: 0 }, name);
    assert.equal(withoutEngine(testText(testLines(found))), `✗ bad when\n  when: doesn't parse\n  hint: ${BAD_WHEN_HINT}\n✓ a deployment needs an approver\n✓ nobody approves their own deployment\n\n∴ 3 examples: 2 passed, 0 failed, 1 refused\n`, name);
  }
});

test("a line with no row says why from the failed $min_subjects row, with a hint for a subject without from, on both engines", async () => {
  const policy = {
    ergo_spec: spec,
    subjects: { loan: { identified_by: "id" } },
    requirements: { due: { subject: "loan", checks: { due_date_set: "due exists" } } },
    tests: { examples: [{ name: "a loan needs a due date", input: { loans: [{ id: "L1" }] }, outcome: [{ due: ["loan L1 fails due_date_set"] }] }] },
  };
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], policy);
    assert.deepEqual(found.examples[0].problems, [
      "the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing",
      'hint: loan has no "from", so it reads the input\'s field "loan": write "from" to name the list its subjects are in',
    ], name);
  }
});

test("results whose refused count doesn't match the examples refused are an error, never a pass", async () => {
  const runs = () => [];
  const tester = (results) => ({ compile: () => null, fromCompiled: () => () => ({}), checker: { runs, partRuns: () => [], results } });
  const refused = { name: "a", passed: false, refused: true, problems: ["when: doesn't parse"], expected: [], actual: [], variations: null };
  for (const summary of [
    { examples: 1, passed: 0, failed: 1, refused: 0, missing: 0, findings: 0, not_run: 0 },
    { examples: 1, passed: 0, failed: 0, refused: 2, missing: 0, findings: 0, not_run: 0 },
    { examples: 1, passed: 0, failed: 0, refused: -1, missing: 0, findings: 0, not_run: 0 },
  ]) {
    await assert.rejects(() => runOn(tester(() => ({ examples: [refused], missing: [], findings: [], summary })), { tests: {} }, undefined, { vary: "none" }), (e) => e.kind === "checker" && /can't read/.test(e.message), JSON.stringify(summary));
  }
});

test("the results name the engine first, from its report", async () => {
  assert.ok((await textOf("opa", policyOf("approvals"))).startsWith(`engine: ergo-rego ${regoVersion}\n`));
  assert.match(await textOf("rust", policyOf("approvals")), /^engine: ergo-rust \S+\n/);
  assert.deepEqual((await runOn(engines.testers.opa, policyOf("approvals"))).engine, { name: "ergo-rego", version: regoVersion });
});

const failedText = `✗ a deployment needs an approver
  no line says deployment d2 fails approver_set because approver is ""
  expected:
    - approved:
        - deployment d1 fails approver_set because approver is missing
  actual:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 fails approver_set because approver is ""
✓ nobody approves their own deployment
  deployment d1 passes not_self_approved
  deployment d2 fails not_self_approved

∴ 2 examples: 1 passed, 1 failed
`;

test("a failed example gives its no line says, what it expected and what the report says, on both engines", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], failing());
    const [first] = found.examples;
    assert.equal(first.passed, false, name);
    assert.deepEqual(first.problems, ['no line says deployment d2 fails approver_set because approver is ""'], name);
    assert.deepEqual(first.expected, [{ approved: ["deployment d1 fails approver_set because approver is missing"] }], name);
    assert.equal(withoutEngine(await textOf(name, failing())), failedText, name);
  }
});

const wrong = () => ({ ...policyOf("approvals"), ergo_spec: "v0.0" });

test("a policy written wrong is said once and none of its examples is run, on both engines", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], wrong());
    assert.deepEqual(found.examples, [], name);
    assert.equal(found.policy_problems.length, 1, name);
    assert.match(found.policy_problems[0], /^the policy is written wrong: /, name);
    assert.deepEqual(found.summary, { examples: 2, passed: 0, failed: 0, refused: 0, missing: 0, findings: 0, not_run: 2 }, name);
    const text = withoutEngine(await textOf(name, wrong()));
    assert.equal(text.match(/the policy is written wrong/g).length, 1, name);
    assert.ok(text.endsWith("\n∴ 2 examples: not run\n"), name);
    assert.ok(text.startsWith("✗ the policy is written wrong: "), name);
  }
});

test("the lines of a policy written wrong put each hint one level under its problem", () => {
  const found = { engine: null, examples: [], missing: [], policy_problems: ["the policy is written wrong: a: b", "  hint: c"], summary: { examples: 1, passed: 0, failed: 0, missing: 0, findings: 0, not_run: 1 } };
  assert.equal(testText(testLines(found)), "✗ the policy is written wrong: a: b\n  hint: c\n\n∴ 1 example: not run\n");
});

test("results that say not run but don't hold together are refused, so no example counts as passed", async () => {
  const good = { examples: [], missing: [], policy_problems: ["the policy is written wrong: a: b"], summary: { examples: 2, passed: 0, failed: 0, missing: 0, findings: 0, not_run: 2 } };
  const refused = [
    { ...good, summary: { ...good.summary, not_run: 1 } },
    { ...good, summary: { ...good.summary, passed: 1 } },
    { ...good, policy_problems: [7] },
    { ...good, examples: [{ name: "a", passed: true }] },
    { ...good, policy_problems: [], summary: { ...good.summary, not_run: 2 } },
    { ...good, policy_problems: null },
    { ...good, policy_problems: "" },
    { ...good, policy_problems: { length: 0 } },
    { ...good, policy_problems: { length: 1, every: () => true } },
    { ...good, examples: [], policy_problems: ["x"], summary: { examples: 0, passed: 0, failed: 0, missing: 0, findings: 0, not_run: 0 } },
  ];
  for (const found of refused) {
    const tester = { checker: { ...engines.testers.rust.checker, results: () => found } };
    await assert.rejects(() => runOn({ ...engines.testers.rust, checker: tester.checker }, policyOf("approvals")), { kind: "checker" });
  }
});

const named = () => {
  const policy = policyOf("approvals");
  const [first, second] = policy.tests.examples;
  policy.tests.inputs = { "no approver": first.input };
  policy.tests.examples = [{ ...first, input: "no approver" }, second];
  return policy;
};

test("with all, a passed example names its input and lists the lines of its report, and without all it doesn't, on both engines", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], named());
    assert.equal(found.examples[0].input_name, "no approver", name);
    assert.equal(found.examples[1].input_name, null, name);
    assert.equal(
      withoutEngine(await textOf(name, named())),
      "✓ a deployment needs an approver (no approver)\n  deployment d1 fails approver_set because approver is missing\n  deployment d2 passes approver_set\n✓ nobody approves their own deployment\n  deployment d1 passes not_self_approved\n  deployment d2 fails not_self_approved\n\n∴ 2 examples: 2 passed, 0 failed\n",
      name,
    );
    assert.equal(withoutEngine(await textOf(name, named(), { all: false })), "✓ a deployment needs an approver\n✓ nobody approves their own deployment\n\n∴ 2 examples: 2 passed, 0 failed\n", name);
  }
});

test("a failed example names its input with all and not without it", async () => {
  const policy = failing();
  policy.tests.inputs = { "an empty approver": policy.tests.examples[0].input };
  policy.tests.examples[0].input = "an empty approver";
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], policy);
    assert.equal(testLines(found, { all: true })[1].text, "a deployment needs an approver (an empty approver)", name);
    assert.equal(testLines(found, { all: false })[1].text, "a deployment needs an approver", name);
  }
});

const withTicket = () => parseYaml(yamlOf("approvals").replace("      not_self_approved: approver does not equal author\n", "      not_self_approved: approver does not equal author\n      has_ticket: ticket is a non-empty string\n"));

test("when every example passed, each check no example shows failing or passing is missing, with the fail mark, on both engines", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], withTicket());
    assert.deepEqual(found.missing, ["no example shows has_ticket of approved failing", "no example shows has_ticket of approved passing"], name);
    assert.deepEqual(found.summary, { examples: 2, passed: 2, failed: 0, refused: 0, missing: 2, findings: 0, not_run: 0 }, name);
    assert.equal(
      withoutEngine(await textOf(name, withTicket())),
      "✓ a deployment needs an approver\n  deployment d1 fails approver_set because approver is missing\n  deployment d2 passes approver_set\n✓ nobody approves their own deployment\n  deployment d1 passes not_self_approved\n  deployment d2 fails not_self_approved\n✗ no example shows has_ticket of approved failing\n✗ no example shows has_ticket of approved passing\n\n∴ 2 examples: 2 passed, 0 failed, 2 checks without an example\n",
      name,
    );
  }
});

test("a line YAML would read otherwise is quoted in what the report says, as ergo test quotes it", async () => {
  assert.match(withoutEngine(await textOf("rust", policyOf("quoted"))), /\n {4}- four_eyes:\n {8}- 'deployment d1 fails not_by_author because item 1 of approvers: approver is "ann", and author is "ann"'\n/);
});

const fourEyesAll = `✗ the author may approve too, if someone else does (other_approvers)
  the outcome doesn't agree on 5 of 5 variations
  ✗ deployments[0].approvers is now ["ann", "bob", "cat", "dan", "eve"]
    the report says deployment d1 fails not_by_author with cause value because item 1 of approvers: approver is "ann", and author is "ann"
  ✗ deployments[0].approvers is now ["bob", "ann", "cat", "dan", "eve"]
    the report says deployment d1 fails not_by_author with cause value because item 2 of approvers: approver is "ann", and author is "ann"
  ✗ deployments[0].approvers is now ["bob", "cat", "ann", "dan", "eve"]
    the report says deployment d1 fails not_by_author with cause value because item 3 of approvers: approver is "ann", and author is "ann"
  ✗ deployments[0].approvers is now ["bob", "cat", "dan", "ann", "eve"]
    the report says deployment d1 fails not_by_author with cause value because item 4 of approvers: approver is "ann", and author is "ann"
  ✗ deployments[0].approvers is now ["bob", "cat", "dan", "eve", "ann"]
    the report says deployment d1 fails not_by_author with cause value because item 5 of approvers: approver is "ann", and author is "ann"
  expected:
    - four_eyes:
        - deployment d1 passes not_by_author
✓ approval by the author alone isn't enough (other_approvers)
  ✓ deployments[0].approvers[0] is now "ann", and deployments[0].approvers[1] is now "ann", and deployments[0].approvers[2] is now "ann", and deployments[0].approvers[3] is now "ann", and deployments[0].environment is now "dev"

∴ 2 examples: 1 passed, 1 failed
`;

const fourEyesShort = `✗ the author may approve too, if someone else does
  the outcome doesn't agree on 5 of 5 variations
  ✗ deployments[0].approvers is now ["ann", "bob", "cat", "dan", "eve"]
    the report says deployment d1 fails not_by_author with cause value because item 1 of approvers: approver is "ann", and author is "ann"
  ✗ deployments[0].approvers is now ["bob", "ann", "cat", "dan", "eve"]
    the report says deployment d1 fails not_by_author with cause value because item 2 of approvers: approver is "ann", and author is "ann"
  ✗ deployments[0].approvers is now ["bob", "cat", "ann", "dan", "eve"]
    the report says deployment d1 fails not_by_author with cause value because item 3 of approvers: approver is "ann", and author is "ann"
  and 2 more
  expected:
    - four_eyes:
        - deployment d1 passes not_by_author
✓ approval by the author alone isn't enough

∴ 2 examples: 1 passed, 1 failed
`;

test("an example with when lines, a value from tests.values and with cause runs every variation on both engines", async () => {
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], policyOf("four_eyes"));
    assert.deepEqual(found.examples.map((e) => [e.name, e.passed, e.variations.length]), [
      ["the author may approve too, if someone else does", false, 5],
      ["approval by the author alone isn't enough", true, 1],
    ], name);
    assert.equal(withoutEngine(await textOf(name, policyOf("four_eyes"))), fourEyesAll, name);
  }
});

test("without show all, an example with a when line lists the first 3 variations that broke it and how many more did", async () => {
  for (const name of ["opa", "rust"]) {
    assert.equal(withoutEngine(await textOf(name, policyOf("four_eyes"), { all: false })), fourEyesShort, name);
  }
});

const counting = () => {
  const calls = [];
  const wrapped = {
    loadPolicy: async (...args) => {
      const loaded = await opa.loadPolicy(...args);
      const evaluate = loaded.evaluate.bind(loaded);
      loaded.evaluate = (doc, entrypoint) => {
        calls.push(entrypoint);
        return evaluate(doc, entrypoint);
      };
      return loaded;
    },
  };
  return { calls, wrapped };
};

test("the Rego engine compiles the policy once, then builds one report for each example and each variation, each in its own evaluation", async () => {
  const { calls, wrapped } = counting();
  const counted = loadEngines(wasm, { ...glue, opa: wrapped });
  await counted.ready;
  calls.length = 0;
  await runOn(counted.testers.opa, policyOf("four_eyes"), undefined, { vary: "none" });
  assert.deepEqual(calls.filter((c) => c.endsWith("/compile")).length, 1);
  assert.deepEqual(calls.filter((c) => c.endsWith("/report")).length, 6);
  assert.equal(calls.length, 7);
  assert.ok(calls[0].endsWith("/compile"));
});

test("a policy with no tests gives no results and runs nothing", async () => {
  let ran = 0;
  const tester = { compile: () => { ran++; return null; }, fromCompiled: () => { ran++; return () => null; }, checker: engines.testers.rust.checker };
  const { tests, ...plain } = policyOf("approvals");
  assert.ok(tests);
  assert.equal(await runOn(tester, plain), null);
  assert.equal(ran, 0);
});

const writtenWrong = (policy, message) =>
  assert.rejects(() => runOn(engines.testers.opa, policy), (e) => e.kind === "written" && e.message === `The examples are written wrong: ${message}`);

test("tests that are missing a part, null or of the wrong type are refused as written wrong, never passed", async () => {
  const { tests, ...plain } = policyOf("approvals");
  assert.ok(tests);
  await writtenWrong({ ...plain, tests: null }, "tests isn't an object");
  await writtenWrong({ ...plain, tests: 5 }, "tests isn't an object");
  await writtenWrong({ ...plain, tests: {} }, "the policy has no examples");
  await writtenWrong({ ...plain, tests: { examples: [] } }, "the policy has no examples");
  await writtenWrong({ ...plain, tests: { exampels: [] } }, "tests has an unknown key exampels");
  await writtenWrong({ ...plain, examples: [] }, "examples moved under tests, write it as tests.examples");
});

test("an engine that throws on a run is an error for the whole run, never a pass", async () => {
  const tester = { compile: () => null, fromCompiled: () => () => { throw new Error("boom"); }, checker: engines.testers.rust.checker };
  await assert.rejects(() => runOn(tester, policyOf("approvals")), (e) => e.kind === "engine" && e.message === "boom");
});

test("an engine that throws while it prepares the policy is an error for the whole run", async () => {
  const tester = { compile: () => { throw new Error("no compile"); }, fromCompiled: () => () => null, checker: engines.testers.rust.checker };
  await assert.rejects(() => runOn(tester, policyOf("approvals")), (e) => e.kind === "engine" && e.message === "no compile");
});

test("a run that gives no report fails its example", async () => {
  const tester = { compile: () => null, fromCompiled: () => () => null, checker: engines.testers.rust.checker };
  const found = await runOn(tester, policyOf("approvals"), undefined, { vary: "none" });
  assert.deepEqual(found.examples.map((e) => e.passed), [false, false]);
  assert.equal(found.engine, null);
});

test("results the checker gives in a shape the page can't read are an error, never a pass", async () => {
  const runs = () => [{ name: "a", when: null, input: {}, params: {} }];
  const tester = (results) => ({ compile: () => null, fromCompiled: () => () => ({}), checker: { runs, partRuns: () => [], results } });
  const policy = { tests: {} };
  for (const results of [
    () => null,
    () => ({}),
    () => ({ examples: [{ name: "a", passed: "yes" }], missing: [], summary: { examples: 1, passed: 1, failed: 0, missing: 0 } }),
    () => ({ examples: [{ name: "a", passed: true }], missing: null, summary: { examples: 1, passed: 1, failed: 0, missing: 0 } }),
    () => ({ examples: [{ name: "a", passed: true }], missing: [], summary: null }),
    () => ({ examples: "a", missing: [], summary: { examples: 1, passed: 1, failed: 0, missing: 0 } }),
    () => ({ examples: [{ name: "a", passed: true }], warnings: [], summary: { examples: 1, passed: 1, failed: 0 } }),
    () => ({ examples: [{ name: "a", passed: true }], missing: [], summary: { examples: 1, passed: 1, failed: 0 } }),
    () => ({ examples: [{ name: "a", passed: true }], missing: ["no example shows c of r failing"], summary: { examples: 1, passed: 1, failed: 0, missing: 0 } }),
    () => ({ examples: [{ name: "a", passed: true }], missing: [7], summary: { examples: 1, passed: 1, failed: 0, missing: 1 } }),
  ]) {
    await assert.rejects(() => runOn(tester(results), policy, undefined, { vary: "none" }), (e) => e.kind === "checker" && /can't read/.test(e.message));
  }
  await assert.rejects(() => runOn({ compile: () => null, fromCompiled: () => () => ({}), checker: { runs: () => null, results: () => null } }, policy, undefined, { vary: "none" }), (e) => e.kind === "checker");
  await assert.rejects(() => runOn({ compile: () => null, fromCompiled: () => () => ({}), checker: { runs, partRuns: () => null, results: () => null } }, policy, undefined, { vary: "none" }), (e) => e.kind === "checker" && /can't read/.test(e.message));
});

test("a Rust engine with no example functions can't run examples, and says it is too old", async () => {
  const checker = makeChecker({ report: () => "null" });
  const tester = { compile: () => null, fromCompiled: () => () => ({}), checker };
  await assert.rejects(() => runOn(tester, policyOf("approvals")), (e) => e.kind === "checker" && e.message === "This page's Rust engine is too old to run examples.");
  assert.throws(() => outcome(checker, {}, {}), (e) => e.kind === "checker" && e.message === "This page's Rust engine is too old to run examples.");
});

test("with no Rust engine, the examples can't be read or checked on either engine", async () => {
  const tester = { compile: () => null, fromCompiled: () => () => ({}), checker: null };
  await assert.rejects(() => runOn(tester, policyOf("approvals")), (e) => e.kind === "checker" && e.message === "The Rust engine didn't load, and it reads and checks the examples for both engines.");
  assert.throws(() => outcome(null, {}, {}), (e) => e.kind === "checker");
});

test("a panic in an example function stops the Rust engine for reports too", async () => {
  const panics = { ...rustGlue, exampleRuns: () => { throw new WebAssembly.RuntimeError("unreachable"); } };
  const stopped = loadEngines(wasm, { ...glue, rust: panics });
  await stopped.ready;
  await assert.rejects(() => runOn(stopped.testers.rust, policyOf("approvals")), (e) => e.stopped === true);
  assert.throws(() => report(stopped.runners.rust, { policy: policyOf("approvals"), inputText: "{}", paramsText: "{}" }), (e) => e.stopped === true);
});

const deployments = '{"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}, {"id": "d2", "author": "cat", "approver": "cat"}]}';
const outcomeText = `- not compliant
- approved is not met:
    - deployment d1 passes approver_set
    - deployment d1 passes not_self_approved
    - deployment d2 passes approver_set
    - deployment d2 fails not_self_approved because approver is "cat", and author is "cat"
`;

test("the outcome lines of a report are those of ergo report --format outcome, for a report of either engine", async () => {
  const { tests, ...policy } = policyOf("approvals");
  assert.ok(tests);
  for (const name of ["opa", "rust"]) {
    const made = report(engines.runners[name], { policy, inputText: deployments, paramsText: "{}" });
    assert.equal(outcome(engines.checker, made, policy), outcomeText, name);
  }
});

test("a report the outcome can't show yet is an error with the reason", async () => {
  const policy = {
    ergo_spec: spec,
    subjects: { deployment: { from: 'deployments whose environment is "prod"', identified_by: "id" } },
    requirements: { approved: { subject: "deployment", checks: { approver_set: "approver is a non-empty string" } } },
  };
  const made = report(engines.runners.rust, { policy, inputText: '{"deployments": [{"id": "d5", "approver": "bob"}]}', paramsText: "{}" });
  assert.throws(
    () => outcome(engines.checker, made, policy),
    (e) => e.kind === "outcome" && e.message === "lines for an $applies row that failed with absent, not value, aren't supported yet, as for deployment d5 in approved",
  );
});

test("a Rego engine built without ergo.compile can't run examples, and still builds reports", async () => {
  const withoutCompile = {
    loadPolicy: async (...args) => {
      const loaded = await opa.loadPolicy(...args);
      loaded.entrypoints = Object.fromEntries(Object.entries(loaded.entrypoints).filter(([name]) => !name.endsWith("/compile")));
      return loaded;
    },
  };
  const built = loadEngines(wasm, { ...glue, opa: withoutCompile });
  await built.ready;
  await assert.rejects(() => runOn(built.testers.opa, policyOf("approvals")), (e) => e.kind === "engine" && e.message === "this page's Rego engine was built without ergo.compile, which runs the examples");
  const { tests, ...policy } = policyOf("approvals");
  assert.ok(tests);
  assert.equal(report(built.runners.opa, { policy, inputText: deployments, paramsText: "{}" }).compliant, false);
});

test("a line with a control character is written with escapes in double quotes, as ergo test writes it", async () => {
  assert.equal(outcomeYaml(["a\tb", 'say "\\" and \u0007 and \u2028', { "it's: x": ["plain"] }]), `- "a\\tb"\n- "say \\"\\\\\\" and \\u0007 and \\u2028"\n- 'it''s: x':\n    - plain\n`);
});

test("the lines name the engine given when no report said which one", async () => {
  const lines = testLines({ engine: null, examples: [], missing: [], summary: { examples: 0, passed: 0, failed: 0, missing: 0 } }, { engine: "Rego engine" });
  assert.equal(testText(lines), "engine: Rego engine\n\n∴ 0 examples: 0 passed, 0 failed\n");
});

test("a failed example whose outcome couldn't be read shows no expected lines", async () => {
  const lines = testLines({
    engine: { name: "ergo-rust", version: "1" },
    examples: [{ name: "a", passed: false, problems: ["the change changes nothing: every variation is the input as written"], expected: [], actual: [], variations: null }],
    missing: [],
    summary: { examples: 1, passed: 0, failed: 1, missing: 0 },
  });
  assert.equal(testText(lines), "engine: ergo-rust 1\n✗ a\n  the change changes nothing: every variation is the input as written\n\n∴ 1 example: 0 passed, 1 failed\n");
  assert.deepEqual(lines[1], { depth: 0, mark: "fail", text: "a" });
});

const withTwo = `${yamlOf("approvals")}`;

test("Add as example appends the input, every outcome line and a placeholder name to tests.examples", async () => {
  const added = addExample(withTwo, { inputText: deployments, paramsText: "{}", outcomeText });
  assert.equal(added.ok, true);
  assert.equal(added.name, "example 3");
  const read = parseYaml(added.yaml);
  assert.deepEqual(read.tests.examples.slice(0, 2), parseYaml(withTwo).tests.examples);
  assert.deepEqual(read.tests.examples[2], { name: "example 3", input: JSON.parse(deployments), outcome: parseYaml(outcomeText) });
  assert.ok(added.yaml.startsWith(withTwo.slice(0, withTwo.indexOf("tests:"))));
});

test("Add as example writes the params only when they aren't {}", async () => {
  const added = addExample(withTwo, { inputText: deployments, paramsText: ' {"max": 3} ', outcomeText });
  assert.deepEqual(parseYaml(added.yaml).tests.examples[2].params, { max: 3 });
  assert.equal("params" in parseYaml(addExample(withTwo, { inputText: deployments, paramsText: " { } ", outcomeText }).yaml).tests.examples[2], false);
});

test("Add as example makes tests.examples when the policy has no tests, and picks a name no example has", async () => {
  const { tests, ...policy } = parseYaml(withTwo);
  assert.ok(tests);
  const plain = withTwo.slice(0, withTwo.indexOf("tests:"));
  const first = addExample(plain, { inputText: "{}", paramsText: "{}", outcomeText: "- compliant\n" });
  assert.deepEqual(parseYaml(first.yaml), { ...policy, tests: { examples: [{ name: "example 1", input: {}, outcome: ["compliant"] }] } });
  const taken = withTwo.replace("name: nobody approves their own deployment", "name: example 3");
  assert.equal(addExample(taken, { inputText: "{}", paramsText: "{}", outcomeText: "- compliant\n" }).name, "example 4");
  const empty = addExample(`${plain}tests:\n  params: {}\n`, { inputText: "{}", paramsText: "{}", outcomeText: "- compliant\n" });
  assert.deepEqual(parseYaml(empty.yaml).tests, { params: {}, examples: [{ name: "example 1", input: {}, outcome: ["compliant"] }] });
  const blank = addExample("", { inputText: "{}", paramsText: "{}", outcomeText: "- compliant\n" });
  assert.deepEqual(parseYaml(blank.yaml), { tests: { examples: [{ name: "example 1", input: {}, outcome: ["compliant"] }] } });
});

test("Add as example refuses what it can't add without changing the YAML, and says why", async () => {
  const refused = (yamlText, boxes, message) => {
    const added = addExample(yamlText, { inputText: "{}", paramsText: "{}", outcomeText: "- compliant\n", ...boxes });
    assert.deepEqual(added, { ok: false, message });
  };
  refused("a: [", {}, "The YAML has problems, so the example can't be added to it.");
  refused("- a\n", {}, "The YAML isn't a policy, so the example can't be added to it.");
  refused("tests: 5\n", {}, "tests isn't an object, so the example can't be added to it.");
  refused("tests:\n  examples: {}\n", {}, "tests.examples isn't a list, so the example can't be added to it.");
  refused("{}", { inputText: "{" }, "The input isn't valid JSON, so it can't be an example.");
  refused("{}", { paramsText: "[" }, "The params aren't valid JSON, so they can't be an example.");
  refused("{}", { inputText: '{"n": 9007199254740993}' }, "The page would round 9007199254740993, so the example wouldn't hold the input as written.");
  refused("{}", { outcomeText: "a: [" }, "The outcome lines aren't a list, so they can't be an example.");
  refused("{}", { outcomeText: "a: 1\n" }, "The outcome lines aren't a list, so they can't be an example.");
});

const roundedPolicy = (tests) => `ergo_spec: ${spec}\nsubjects: {item: {from: items, identified_by: id}}\nrequirements: {small: {subject: item, checks: {limit: n is at most limit}}}\ntests:\n${tests}`;
const bigExample = "  examples:\n    - name: one over the limit passes\n      input: {items: [{id: a, n: 9007199254740993, limit: 9007199254740992}]}\n      outcome: [{small: [item a passes limit]}]\n";

test("examples refuse a number the page would round in tests, on both engines, and never pass the example", async () => {
  const refuses = async (tests, shown) => {
    const text = roundedPolicy(tests);
    for (const name of ["opa", "rust"]) {
      await assert.rejects(
        () => runOn(engines.testers[name], parseYaml(text), text),
        (e) => e.kind === "written" && e.message === `The page would round ${shown}, so the examples wouldn't hold the numbers as written.`,
        name,
      );
    }
  };
  await refuses(bigExample, "9007199254740993");
  await refuses(bigExample.replace("9007199254740993", "1e400"), "1e400");
  const exact = bigExample.replace("9007199254740993", "1.5e2");
  await refuses(`${exact}  values:\n    big: 0.1000000000000000055511151231257827\n`, "0.1000000000000000055511151231257827");
  await refuses(`${exact}  params: {a: 12345678901234567890}\n`, "12345678901234567890");
  await refuses(bigExample.replace("9007199254740993", ".inf"), ".inf");
  await refuses(bigExample.replace("9007199254740993", "0xFFFFFFFFFFFFFFFFF"), "0xFFFFFFFFFFFFFFFFF");
  await refuses(bigExample.replace("n: 9007199254740993", "9007199254740993: 1"), "9007199254740993");
});

test("examples accept numbers a JavaScript number holds exactly, and numbers outside tests", async () => {
  const ok = bigExample.replace("9007199254740993", "1.5e2");
  const text = `${roundedPolicy(ok)}meta: {other: 123456789012345}\n`;
  for (const name of ["opa", "rust"]) assert.equal((await runOn(engines.testers[name], parseYaml(text), text)).examples.length, 1, name);
});

test("a number outside tests is ignored when the policy is written wrong too, so the run says not run and never refuses the number", async () => {
  const ok = bigExample.replace("9007199254740993", "1.5e2");
  const text = `${roundedPolicy(ok)}other: 9007199254740993\n`;
  for (const name of ["opa", "rust"]) {
    const found = await runOn(engines.testers[name], parseYaml(text), text);
    assert.deepEqual(found.examples, [], name);
    assert.equal(found.summary.not_run, 1, name);
  }
});
