import { readFileSync } from "node:fs";
import { exampleChangeFindings, exampleResults, exampleRuns, initSync, outcome, report, sentenceProblems } from "./pkg/ergo_policy_wasm.js";

initSync({ module: readFileSync(new URL("./pkg/ergo_policy_wasm_bg.wasm", import.meta.url)) });

const spec = /^_spec := "(.*)"$/m.exec(
  readFileSync(new URL("../../rego/src/shared/basics.rego", import.meta.url), "utf8"),
)[1];
const policy = {
  ergo_spec: spec,
  subjects: { item: { from: "items", identified_by: "id" } },
  requirements: { r: { subject: "item", checks: { ok: "n is 1" } } },
};
const built = JSON.parse(report(JSON.stringify({ items: [{ id: "a", n: 1 }] }), JSON.stringify(policy), "{}"));
if (built.engine?.name !== "ergo-rust") {
  throw new Error(`unexpected engine: ${JSON.stringify(built.engine)}`);
}
if (built.compliant !== true) {
  throw new Error(`report isn't compliant: ${JSON.stringify(built)}`);
}
let thrown;
try {
  report(1, "{}", "{}");
} catch (error) {
  thrown = error;
}
if (!(thrown instanceof TypeError) || thrown.message !== "input must be a string, not number") {
  throw new Error(`wanted a TypeError for a number input, got ${thrown}`);
}
const problems = JSON.parse(
  sentenceProblems(JSON.stringify({ requirements: { r: { checks: { c: "approved_by is a non empty string" } } } })),
);
if (problems.length !== 1 || problems[0].place !== "/requirements/r/checks/c" || problems[0].column !== 18) {
  throw new Error(`unexpected sentence problems: ${JSON.stringify(problems)}`);
}
const withExample = {
  ...policy,
  tests: {
    examples: [
      {
        name: "n is 1",
        input: { items: [{ id: "a", n: 2 }] },
        outcome: [{ r: ["item a fails ok because n is 2"] }],
      },
    ],
  },
};
const read = JSON.parse(exampleRuns(JSON.stringify(withExample)));
if (read.length !== 2 || read[1].when !== null) {
  throw new Error(`unexpected example runs without a vary, which is read: ${JSON.stringify(read)}`);
}
const runs = JSON.parse(exampleRuns(JSON.stringify(withExample), "none"));
if (runs.length !== 1 || runs[0].name !== "n is 1" || runs[0].when !== null) {
  throw new Error(`unexpected example runs: ${JSON.stringify(runs)}`);
}
const runReport = report(JSON.stringify(runs[0].input), JSON.stringify(withExample), JSON.stringify(runs[0].params));
const found = JSON.parse(exampleResults(JSON.stringify(withExample), "none", JSON.stringify([JSON.parse(runReport)]), "[]", "[]"));
if (found.summary.examples !== 1 || found.summary.failed !== 0) {
  throw new Error(`unexpected example results: ${JSON.stringify(found)}`);
}
const lines = outcome(runReport, JSON.stringify(withExample));
if (!lines.startsWith("- not compliant\n")) {
  throw new Error(`unexpected outcome: ${lines}`);
}
const varied = JSON.stringify(withExample);
const firstReports = JSON.stringify(JSON.parse(exampleRuns(varied, "read")).map((one) => JSON.parse(report(JSON.stringify(one.input), varied, JSON.stringify(one.params)))));
const { total } = JSON.parse(exampleChangeFindings(varied, "read", firstReports, 0, 0));
if (!(total > 0)) {
  throw new Error(`unexpected total of changes: ${total}`);
}
const insideRust = exampleChangeFindings(varied, "read", firstReports, 0, total);
const other = await import("./pkg/ergo_policy_wasm.js?other");
other.initSync({ module: readFileSync(new URL("./pkg/ergo_policy_wasm_bg.wasm", import.meta.url)) });
const byFunction = exampleChangeFindings(varied, "read", firstReports, 0, total, (input, params) => other.report(input, varied, params));
if (insideRust !== byFunction) {
  throw new Error(`findings built by a function differ: ${insideRust} ${byFunction}`);
}
const throwOf = (fn) => {
  try {
    fn();
  } catch (e) {
    return e;
  }
  throw new Error("expected a throw");
};
const failed = throwOf(() =>
  exampleChangeFindings(varied, "read", firstReports, 0, 1, () => {
    throw new Error("out of memory");
  }),
);
if (!(failed instanceof Error) || failed.message !== "the report of change 0 wasn't built: out of memory") {
  throw new Error(`unexpected error of a build that throws: ${failed}`);
}
const notText = throwOf(() => exampleChangeFindings(varied, "read", firstReports, 0, 1, () => 1));
if (notText.message !== "the report of change 0 wasn't built: build must return a string, not number") {
  throw new Error(`unexpected error of a build that gives a number: ${notText}`);
}
const notFunction = throwOf(() => exampleChangeFindings(varied, "read", firstReports, 0, 1, "report"));
if (!(notFunction instanceof TypeError) || notFunction.message !== "build must be a function, not string") {
  throw new Error(`unexpected error of a build that isn't a function: ${notFunction}`);
}
if (exampleChangeFindings(varied, "read", firstReports, 0, total) !== insideRust) {
  throw new Error("the module isn't usable after a build that throws");
}
console.log(`ergo-policy-wasm built a report with ${built.engine.name}`);
