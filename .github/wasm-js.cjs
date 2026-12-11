const fs = require("fs");
const path = require("path");
const { execFileSync } = require("child_process");

const [runtimeDir] = process.argv.slice(2);
const runtime = path.join(runtimeDir, "node_modules/@open-policy-agent/opa-wasm");
const { loadPolicy } = require(runtime);
const provided = require(path.join(runtime, "src/builtins/index.js"));

const budgetsOnly = process.env.ERGO_WASM_BUDGETS_ONLY === "1";

execFileSync(".github/build-ergo.sh");
let tests = [];
if (!budgetsOnly) {
  tests = execFileSync("git", ["ls-files", "*_test.rego"], { encoding: "utf8" }).split("\n").filter(Boolean).flatMap((file) => {
    const source = fs.readFileSync(file, "utf8");
    const pkg = source.match(/^package ([\w.]+)/m)[1].replaceAll(".", "/");
    return [...new Set(source.match(/^test_\w+/gm))].map((name) => `${pkg}/${name}`);
  });
  const bundle = path.join(runtimeDir, "suite.tar.gz");
  execFileSync("opa", ["build", "-t", "wasm", ...tests.flatMap((t) => ["-e", t]), "-o", bundle, "--ignore", "src", "engines/rego", "dist", "spec:spec", "examples:examples"]);
  execFileSync("tar", ["-xzf", bundle, "-C", runtimeDir, "/policy.wasm", "/data.json"]);
}

const ergoDir = path.join(runtimeDir, "ergo");
fs.mkdirSync(ergoDir, { recursive: true });
fs.writeFileSync(path.join(ergoDir, "entrypoint.rego"), "package entrypoint\n\nreport := data.ergo.report(input.document, input.policy, input.params)\n\nviolations := data.ergo.violations(input.report)\n\nas_sentences := data.ergo.as_sentences(input.policy)\n\ncompile := data.ergo.compile(input.policy)\n");
execFileSync("opa", ["build", "-t", "wasm", "-e", "entrypoint/report", "-e", "entrypoint/violations", "-e", "entrypoint/as_sentences", "-e", "entrypoint/compile", "-o", path.join(ergoDir, "ergo.tar.gz"), "dist/ergo.rego", path.join(ergoDir, "entrypoint.rego")]);
execFileSync("tar", ["-xzf", path.join(ergoDir, "ergo.tar.gz"), "-C", ergoDir, "/policy.wasm"]);

const parseTime = (v) => {
  const [, time, fraction = "", zone] = /^(.{19})(?:\.(\d+))?(.*)$/.exec(v);
  return JSON.rawJSON(String(BigInt(Date.parse(time + zone)) / 1000n * 1000000000n + BigInt(fraction.padEnd(9, "0").slice(0, 9))));
};

const load = (dir, memory) => loadPolicy(fs.readFileSync(path.join(dir, "policy.wasm")), memory, { "time.parse_rfc3339_ns": parseTime });

const builtinsOf = (policy) => {
  const { builtins, opa_json_dump } = policy.wasmInstance.exports;
  const start = opa_json_dump(builtins());
  const memory = new Uint8Array(policy.mem.buffer);
  return Object.keys(JSON.parse(Buffer.from(memory.slice(start, memory.indexOf(0, start))).toString()));
};

Promise.all([budgetsOnly ? null : load(runtimeDir, { initial: 36 }), load(ergoDir, { initial: 16 })]).then(async ([policy, ergo]) => {
  const outside = builtinsOf(ergo).filter((b) => b !== "time.parse_rfc3339_ns");
  if (outside.length > 0) {
    console.error(`ergo uses built-ins that OPA's Wasm build runs outside the module: ${outside.join(", ")}`);
    process.exit(1);
  }

  let failed = [];
  if (!budgetsOnly) {
    const needed = builtinsOf(policy);
    const missing = needed.filter((b) => !provided[b] && b !== "time.parse_rfc3339_ns");
    if (missing.length > 0) {
      console.error(`ergo uses built-ins the Wasm JS runtime doesn't have: ${missing.join(", ")}`);
      process.exit(1);
    }

    policy.setData(JSON.parse(fs.readFileSync(path.join(runtimeDir, "data.json"), "utf8"), (_, v, context) => (typeof v === "number" ? JSON.rawJSON(context.source) : v)));
    failed = tests.filter((test) => {
      try {
        return policy.evaluate({}, test)[0]?.result !== true;
      } catch (e) {
        console.error(`${test}: ${e.message}`);
        return true;
      }
    });
    failed.forEach((test) => console.error(`FAIL ${test}`));
    console.log(`PASS: ${tests.length - failed.length}/${tests.length} with the Wasm JS runtime`);
  }

  const document = { deployments: Array.from({ length: 100 }, (_, i) => ({ id: `d-${i}`, environment: i % 3 ? "prod" : "staging", ...(i % 2 ? { approved_by: "a" } : {}), tests: [{ ok: i % 5 > 0 }, { ok: true }] })) };
  const budgetPolicy = {
    ergo_spec: "v0.10-dev",
    subjects: { deployment: { from: 'deployments whose environment is "prod"', identified_by: "id" } },
    requirements: {
      approved: { subject: "deployment", checks: { approved: "approved_by is a non-empty string" } },
      tested: { subject: "deployment", require: "some", checks: { tested: "every tests.ok is true" } },
    },
  };
  const sentencePolicy = {
    ergo_spec: "v0.10-dev",
    subjects: budgetPolicy.subjects,
    requirements: {
      approved: {
        subject: "deployment",
        checks: {
          approved: "approved_by is a non-empty string",
          environment: 'environment is one of "prod", "staging"',
          tests: "tests is not empty",
        },
      },
    },
  };
  const chainPolicy = {
    ergo_spec: "v0.10-dev",
    subjects: {
      deployment: { from: 'deployments whose environment is "prod"', identified_by: "id" },
      test: { from: "every deployment.tests", identified_by: "its position" },
    },
    requirements: { approved: { subject: "test", checks: { ok: "ok is true and deployment.approved_by exists" } } },
  };
  const forPolicy = {
    ergo_spec: "v0.10-dev",
    subjects: budgetPolicy.subjects,
    requirements: {
      approved: {
        subject: "deployment",
        checks: {
          approved: { for: "every tests as t", assert: ["t.ok is true", "approved_by is a non-empty string"] },
          expected: { for: "every tests as t", assert: "t.ok is $params.ok" },
        },
      },
    },
  };
  const numbers = { rows: Array.from({ length: 100 }, (_, i) => ({ id: `r-${i}`, n: 1000 + i, m: 1000 + i, f: 0.5 + i / 1000 })) };
  const numbersPolicy = {
    ergo_spec: "v0.10-dev",
    subjects: { row: { from: "rows", identified_by: "id" } },
    requirements: {
      approved: {
        subject: "row",
        checks: {
          same: "n equals m",
          small: "n is at most 5000",
          close: "f equals 0.5 within 1",
          listed: "n is one of 1000, 1001, 1002",
        },
      },
    },
  };
  const measure = async (name, policy, rows, matching, budgetMB, params = {}, doc = document) => {
    const fresh = await load(ergoDir, { initial: 16 });
    const report = fresh.evaluate({ document: doc, policy, params }, "entrypoint/report")[0].result;
    const usedMB = (fresh.wasmInstance.exports.opa_heap_ptr_get() - fresh.baseHeapPtr) / 1e6;
    const sound = report.results.length === rows && report.requirements.approved.subjects.matching === matching;
    console.log(`A report on 100 ${name} used ${usedMB.toFixed(1)} MB of Wasm memory (budget ${budgetMB} MB)`);
    if (!sound) console.error("The memory budget's report didn't come out as expected, so its measurement can't be trusted");
    if (usedMB > budgetMB) console.error(`That's over the budget. Wasm doesn't cache function calls and frees nothing until the report is done, so look for something worked out again per row, or a large regular expression compiled for every report, or for every parent of a subject read from another subject.`);
    return sound && usedMB <= budgetMB;
  };
  const withEvery = await measure("deployments with a check on every test", budgetPolicy, 338, 66, 29);
  const withSentences = await measure("deployments with three checks on each deployment", sentencePolicy, 301, 66, 20);
  const withChain = await measure("deployments with the tests of each prod deployment as subjects", chainPolicy, 266, 132, 45);
  const withFor = await measure("deployments with two for checks on each deployment", forPolicy, 235, 66, 118, { ok: true });
  const withNumbers = await measure("rows with four checks that compare numbers", numbersPolicy, 403, 100, 53, {}, numbers);
  const mixedKinds = [
    ['every status of tests whose kind is "unit" is "passed"', false],
    ['every status of tests whose kind is "unit" is "PASSED" ignoring case', false],
    ["n is 2", true],
    ['kind is "X" ignoring case', true],
    ['every status of tests is "passed"', false],
    ['some status that is not "failed" of tests whose kind is "unit" and whose cost is at least 1 is "passed"', true],
    ['count of tests whose kind is "unit" is 2', true],
    ['every .count of tests whose kind is "unit", if any, is at least 1', true],
    ['every tests.status is one of "passed", "failed" and n is 2', true],
    ['count of status of tests whose kind is "unit" is 2', true],
    ['sum of cost of tests whose kind is "unit" is 10', true],
    ['count of distinct status of tests whose kind is "unit" is 2', true],
    ['every distinct status of tests whose kind is "unit" is "passed"', false],
    ['some cost of tests whose kind is "e2e" is at least 5', true],
  ];
  const mixedChecks = Object.fromEntries(Array.from({ length: 120 }, (_, i) => [`c${i}`, mixedKinds[i % mixedKinds.length][0]]));
  const mixedPolicy = { ergo_spec: "v0.10-dev", subjects: { build: { from: "builds", identified_by: "id" } }, requirements: { r: { subject: "build", checks: mixedChecks } } };
  const mixedDoc = { builds: [{ id: "b1", n: 2, kind: "x", tests: [{ kind: "unit", status: "passed", cost: 4, count: 1 }, { kind: "e2e", status: "failed", cost: 9, count: 1 }, { kind: "unit", status: "failed", cost: 6, count: 1 }] }] };
  const mixed = await (async () => {
    const fresh = await load(ergoDir, { initial: 16 });
    try {
      const report = fresh.evaluate({ document: mixedDoc, policy: mixedPolicy, params: {} }, "entrypoint/report")[0].result;
      const usedMB = (fresh.wasmInstance.exports.opa_heap_ptr_get() - fresh.baseHeapPtr) / 1e6;
      const wrong = Object.keys(mixedChecks).filter((c, i) => report.results.find((r) => r.check === c)?.passed !== mixedKinds[i % mixedKinds.length][1]);
      console.log(`A report that reads sentences of main's patterns and fields in front of lists in one evaluation used ${usedMB.toFixed(1)} MB of Wasm memory`);
      if (wrong.length > 0) console.error(`It gave the wrong verdict for ${wrong.join(", ")}`);
      return wrong.length === 0;
    } catch (e) {
      console.error(`A report that reads sentences of main's patterns and fields in front of lists in one evaluation stopped: ${e.message}`);
      return false;
    }
  })();
  process.exit(failed.length > 0 || !withEvery || !withSentences || !withChain || !withFor || !withNumbers || !mixed ? 1 : 0);
});
