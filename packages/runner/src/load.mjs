import { makeParser } from "./sentences.mjs";
import { engineMessage, loadEngine, makeRustRunner, panicGuard, timed } from "./engines.mjs";
import { makeChecker } from "./examples.mjs";
import { makeRunner, parseTime, reportDocument } from "./report.mjs";

/** Compiles the bytes of each Wasm file in `wasm`, like `{opaWasm, rustWasm}`, once, and resolves to the same keys with a `WebAssembly.Module` each, which `loadEngines` takes in place of the bytes and which a worker can be sent. Bytes that don't compile stay as they are, so `loadEngines` says why that engine didn't load. */
export const compileWasm = async (wasm) =>
  Object.fromEntries(await Promise.all(Object.entries(wasm).map(async ([name, bytes]) => [name, await WebAssembly.compile(bytes).catch(() => bytes)])));

/**
 * Loads the engines from their Wasm files. `wasm` holds the bytes of each file: `opaWasm` (the Rego engine compiled by OPA, with an entry point whose name ends in `/report` that takes `{input, policy, params}` and gives `ergo.report`, and one whose name ends in `/compile` that takes `{policy}` and gives `ergo.compile`), `rustWasm` (`ergo-policy-wasm`) and `sentencesWasm` (`ergo-policy-sentences-wasm`). `glue` holds what runs them: `opa` (the `@open-policy-agent/opa-wasm` module), `rust` (the JavaScript glue of `ergo-policy-wasm`) and `sentences` (the glue of `ergo-policy-sentences-wasm`). `onChange` is called each time an engine loads or fails to load.
 *
 * Returns `{parser, runners, testers, checker, timers, errors, ready}` at once. `parser` reads sentences, or is `null` when the sentences Wasm didn't load. `runners.opa` and `runners.rust` appear as the engines load, and so do `testers.opa` and `testers.rust`, which run examples with `examples`. `checker` reads and checks examples and writes outcome lines, from the Rust engine, and stays `null` when it didn't load, `timers` say how long the last report of each took, `errors` say why an engine didn't load, and `ready` settles when both have loaded or failed.
 */
export const loadEngines = ({ opaWasm, rustWasm, sentencesWasm }, { opa, rust, sentences }, onChange = () => {}) => {
  const engines = { parser: null, runners: {}, testers: {}, checker: null, timers: {}, errors: {} };
  try {
    sentences.initSync({ module: sentencesWasm });
    engines.parser = makeParser(sentences);
  } catch {
    engines.parser = null;
  }
  const loaded = (name, timer, run) => {
    engines.timers[name] = timer;
    loadEngine(engines.runners, name, run);
    onChange();
  };
  const failed = (name, e) => {
    engines.errors[name] = engineMessage(name, "failed", e.message);
    onChange();
  };
  engines.ready = (async () => {
    await null;
    try {
      rust.initSync({ module: rustWasm });
      const guard = panicGuard("rust");
      const timer = timed(rust.report);
      const run = guard(makeRustRunner(timer));
      engines.checker = makeChecker(rust, guard);
      engines.testers.rust = { compile: (policyValue) => policyValue, fromCompiled: (policyValue) => (inputText, paramsText) => run(inputText, policyValue, paramsText), checker: engines.checker, reportsInside: true };
      loaded("rust", timer, run);
    } catch (e) {
      failed("rust", e);
    }
    let policy;
    try {
      policy = await opa.loadPolicy(opaWasm, { initial: 16 }, { "time.parse_rfc3339_ns": parseTime });
    } catch (e) {
      failed("opa", e);
      return;
    }
    const entry = (suffix) => Object.keys(policy.entrypoints ?? {}).find((name) => name.endsWith(suffix));
    const reportEntry = entry("/report") ?? 0;
    const compileEntry = entry("/compile");
    const evaluate = timed((doc) => policy.evaluate(doc, reportEntry));
    const run = makeRunner(evaluate);
    const compile = makeRunner((doc) => policy.evaluate(doc, compileEntry));
    const compilePolicy = (policyValue) => {
      if (compileEntry === undefined) throw new Error("this page's Rego engine was built without ergo.compile, which runs the examples");
      return compile(new TextEncoder().encode(`{"policy":${JSON.stringify(policyValue)}}`).buffer);
    };
    const fromCompiled = (compiled) => {
      if (typeof compiled !== "object" || compiled === null || Array.isArray(compiled) || Object.keys(compiled).length === 0) throw new Error("ergo.compile gave no compiled policy");
      return (inputText, paramsText) => run(reportDocument(inputText, compiled, paramsText));
    };
    engines.testers.opa = { compile: compilePolicy, fromCompiled, checker: engines.checker };
    loaded("opa", evaluate, (inputText, policyValue, paramsText) => run(reportDocument(inputText, policyValue, paramsText)));
  })();
  return engines;
};
