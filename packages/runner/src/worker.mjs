import { EXAMPLE_JOBS, outcome } from "./examples.mjs";
import { engineMessage } from "./engines.mjs";

const error = (kind, message) => Object.assign(new Error(message), { kind });

const reportJob = (engines, { engine, policy, inputText, paramsText }) => {
  const run = engines.runners[engine];
  if (!run) throw error("failed", engines.errors[engine] ?? engineMessage(engine, "loading"));
  const report = run(inputText, policy, paramsText) ?? null;
  return { report, ms: engines.timers[engine]?.ms ?? null };
};

/**
 * Does one job for the page, with `engines` from `loadEngines`, and gives its value or throws. A job is `{type, ...}`: `"first"`, `"chunk"`, `"parts"` and `"results"` are the rounds of `examples`, with `engine`, `policyText` (the policy as JSON text) and `vary`, and a `"chunk"` also has the `compiled` policy that `"first"` gave, `"report"` builds the report of `{engine, policy, inputText, paramsText}` as `{report, ms}`, and `"outcome"` writes the outcome lines of `{report, policy}`. It keeps nothing from one job to the next.
 */
export const handle = (job, engines) => {
  if (job?.type === "report") return reportJob(engines, job);
  if (job?.type === "outcome") return outcome(engines.checker, job.report, job.policy);
  const round = Object.hasOwn(EXAMPLE_JOBS, job?.type) ? EXAMPLE_JOBS[job.type] : null;
  if (!round) throw error("worker", `The worker can't do a job of type ${String(job?.type)}.`);
  const tester = engines.testers[job.engine];
  if (!tester) throw error("failed", engines.errors[job.engine] ?? engineMessage(job.engine, "loading"));
  return round(tester, job);
};

/** Answers one message from the page, `{id, job}`, with `{id, ok: true, value}`, or `{id, ok: false, message, kind, stopped}` when `handle` throws. */
export const answer = ({ id, job }, engines) => {
  try {
    return { id, ok: true, value: handle(job, engines) };
  } catch (e) {
    return { id, ok: false, message: typeof e?.message === "string" ? e.message : String(e), kind: e?.kind ?? null, stopped: e?.stopped === true };
  }
};

/** Serves a worker: `listen` is given a function to call with each message from the page, and each answer goes to `post` once `engines` are ready. */
export const serve = (engines, listen, post) =>
  listen(async (message) => {
    await engines.ready;
    post(answer(message, engines));
  });

/** Serves a worker that gets its Wasm in its first message, `{wasm}`: `load(wasm)` gives the engines, as `loadEngines` does, and every message after it is served as `serve` does. */
export const serveFirst = (load, listen, post) => {
  let next = null;
  listen((message) => {
    if (next) return next(message);
    serve(load(message.wasm), (onMessage) => (next = onMessage), post);
  });
};
