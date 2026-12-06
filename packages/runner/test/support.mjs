import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import opa from "@open-policy-agent/opa-wasm";
import { examples as runExamples, handle, inThreadPool } from "../src/index.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

export { opa };

export const rustGlue = await import("../../../engines/rust/wasm/pkg/ergo_policy_wasm.js");
export const sentencesGlue = await import("../../../engines/rust/sentences-wasm/pkg/ergo_policy_sentences_wasm.js");
export const rustWasm = readFileSync(join(root, "engines/rust/wasm/pkg/ergo_policy_wasm_bg.wasm"));
export const sentencesWasm = readFileSync(join(root, "engines/rust/sentences-wasm/pkg/ergo_policy_sentences_wasm_bg.wasm"));

const buildOpaWasm = () => {
  const dir = mkdtempSync(join(tmpdir(), "ergo-runner-"));
  try {
    mkdirSync(join(dir, "src"));
    execFileSync(join(root, ".github", "build-ergo.sh"), { stdio: "ignore" });
    copyFileSync(join(root, "dist", "ergo.rego"), join(dir, "src", "ergo.rego"));
    writeFileSync(join(dir, "src", "runner.rego"), "package runner\n\nimport data.ergo\n\nreport := ergo.report(input.input, input.policy, input.params)\n\ncompile := ergo.compile(input.policy)\n");
    execFileSync("opa", ["build", "-t", "wasm", "-e", "runner/report", "-e", "runner/compile", "-o", join(dir, "bundle.tar.gz"), join(dir, "src")], { stdio: "ignore" });
    execFileSync("tar", ["-xzf", join(dir, "bundle.tar.gz"), "-C", dir, "/policy.wasm"], { stdio: "ignore" });
    return readFileSync(join(dir, "policy.wasm"));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
};

export const opaWasm = buildOpaWasm();

export const spec = /^_spec := "(v[0-9.]+(?:-dev)?)"/m.exec(readFileSync(join(root, "dist", "ergo.rego"), "utf8"))[1];

export const policy = {
  ergo_spec: spec,
  subjects: { item: { from: "items", identified_by: "id" } },
  requirements: { r: { subject: "item", checks: { big: "n is at least 2" } } },
};

export const inputText = '{"items": [{"id": "a", "n": 1}, {"id": "b", "n": 3}]}';


export const runOn = (tester, policy, source, options) => runExamples(inThreadPool((job) => handle(job, { testers: { here: tester } })), policy, source, { ...options, engine: "here" });
