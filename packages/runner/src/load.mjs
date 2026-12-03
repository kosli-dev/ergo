import { makeParser } from "./sentences.mjs";
import { engineMessage, loadEngine, makeRustRunner, stopOnPanic, timed } from "./engines.mjs";
import { makeRunner, parseTime, reportDocument } from "./report.mjs";

/**
 * Loads the engines from their Wasm files. `wasm` holds the bytes of each file: `opaWasm` (the Rego engine compiled by OPA, whose entry point takes `{input, policy, params}`), `rustWasm` (`ergo-policy-wasm`) and `sentencesWasm` (`ergo-policy-sentences-wasm`). `glue` holds what runs them: `opa` (the `@open-policy-agent/opa-wasm` module), `rust` (the JavaScript glue of `ergo-policy-wasm`) and `sentences` (the glue of `ergo-policy-sentences-wasm`). `onChange` is called each time an engine loads or fails to load.
 *
 * Returns `{parser, runners, timers, errors, ready}` at once. `parser` reads sentences, or is `null` when the sentences Wasm didn't load. `runners.opa` and `runners.rust` appear as the engines load, `timers` say how long the last report of each took, `errors` say why an engine didn't load, and `ready` settles when both have loaded or failed.
 */
export const loadEngines = ({ opaWasm, rustWasm, sentencesWasm }, { opa, rust, sentences }, onChange = () => {}) => {
  const engines = { parser: null, runners: {}, timers: {}, errors: {} };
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
      const timer = timed(rust.report);
      loaded("rust", timer, stopOnPanic("rust", makeRustRunner(timer)));
    } catch (e) {
      failed("rust", e);
    }
    let policy;
    try {
      policy = await opa.loadPolicy(opaWasm, undefined, { "time.parse_rfc3339_ns": parseTime });
    } catch (e) {
      failed("opa", e);
      return;
    }
    const evaluate = timed((doc) => policy.evaluate(doc));
    const run = makeRunner(evaluate);
    loaded("opa", evaluate, (inputText, policyValue, paramsText) => run(reportDocument(inputText, policyValue, paramsText)));
  })();
  return engines;
};
