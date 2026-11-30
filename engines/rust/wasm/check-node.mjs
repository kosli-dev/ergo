import { readFileSync } from "node:fs";
import { initSync, report, sentenceProblems } from "./pkg/ergo_policy_wasm.js";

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
console.log(`ergo-policy-wasm built a report with ${built.engine.name}`);
