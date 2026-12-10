import { makePool, WORKER_FAILED, addExample } from "@kosli/ergo-runner";
import { stringify } from "yaml";

/** Writes a count with its word, in the plural unless the count is 1. `plural(2, "check")` is `2 checks`. */
export const plural = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;

/** Writes a policy as YAML. Returns an empty string when there is no policy. */
export const yamlText = (policy) => (policy ? stringify(policy, { lineWidth: 0 }) : "");

const textOf = (node) => (typeof node?.value === "string" ? node.value : (node?.children ?? []).map(textOf).join(""));

/** The text of the heading that starts on `line` in a Markdown tree, or an empty string when none does. */
export const headingText = (tree, line) => {
  const node = (tree?.children ?? []).find((n) => n.type === "heading" && n.position?.start?.line === line);
  return node ? textOf(node) : "";
};

const fieldKey = (name) => name.replace(/ /g, "_");

const sentencesRead = (block, check) => {
  if (!check) return null;
  if (block.kind === "check") return [...(check.for ? [check.for] : []), ...sentencesOf(check.assert)];
  if (block.kind === "option" && check.any_of && Object.hasOwn(check.any_of, block.name)) return sentencesOf(check.any_of[block.name]);
  return null;
};

const linesOf = (block, height, raw, at, more, checks) => {
  const item = (kind, text) => ({ kind, text: String(text) });
  if (block.kind === "front matter") {
    return { head: at.policy?.ergo_spec ? [item("name", "ergo_spec"), item("value", at.policy.ergo_spec)] : [item("source", raw)], below: [] };
  }
  if (block.kind === "title") return { head: [item("name", headingText(at.tree, block.startLine) || raw)], below: [] };
  if (block.kind === "prose") return { head: [item("quiet", raw)], below: [] };
  if (block.kind === "checks") return { head: [item("name", plural(checks, "check"))], below: [] };
  if (block.kind === "description") return { head: [item("source", raw)], below: more.map((line) => item("source", line || "\u00a0")) };
  const head = block.name ? [item("name", block.name)] : [];
  if (block.kind === "field") {
    const value = at.owner?.[fieldKey(block.name ?? "")];
    if (value !== undefined && typeof value !== "object") head.push(item("value", value));
    return { head, below: [] };
  }
  if (block.kind === "check" || block.kind === "option") {
    const sentences = sentencesRead(block, at.check);
    if (!sentences) return { head, below: height > 1 ? [item("source", raw)] : [] };
    if (block.kind === "check" && at.check.description) head.push(item("said", at.check.description));
    const lines = sentences.map((text) => item("sentence", text));
    return height > 1 ? { head, below: lines } : { head: [...head, ...lines], below: [] };
  }
  return { head, below: [] };
};

const checksAfter = (sorted, i) => {
  let count = 0;
  for (const b of sorted.slice(i + 1)) {
    if (b.kind === "check") count++;
    else if (b.kind !== "option") break;
  }
  return count;
};

/** Turns the result of `compile` into one row per block, for the Blocks view. Each row has the line it starts on, its height in lines, its kind, what to show on its first line (`head`) and below it, and the problems on its lines. Problems that fall outside every block get a row of their own. `source` is the Markdown and `tree` its syntax tree. */
export const layoutRows = (result, source = "", tree = null) => {
  const lines = source.split("\n");
  const sorted = [...result.blocks].sort((a, b) => a.startLine - b.startLine || b.endLine - a.endLine);
  const at = { policy: result.policy, tree, owner: null, requirement: null, check: null };
  const rows = sorted.map((b, i) => {
    if (b.kind === "subject") at.owner = result.policy?.subjects?.[b.name] ?? null;
    if (b.kind === "requirement") at.owner = at.requirement = result.policy?.requirements?.[b.name] ?? null;
    if (b.kind === "check") at.check = at.requirement?.checks?.[b.name] ?? null;
    const next = sorted[i + 1];
    const endLine = next && next.startLine <= b.endLine ? Math.max(b.startLine, next.startLine - 1) : b.endLine;
    const height = endLine - b.startLine + 1;
    return {
      top: b.startLine,
      height,
      kind: b.kind,
      ...linesOf(b, height, (lines[b.startLine - 1] ?? "").trim(), at, lines.slice(b.startLine, endLine).map((line) => line.trim()), checksAfter(sorted, i)),
      problems: result.problems.filter((p) => p.line >= b.startLine && p.line <= endLine).map((p) => p.message),
    };
  });
  const loose = result.problems
    .filter((p) => !rows.some((r) => p.line >= r.top && p.line < r.top + r.height))
    .map((p) => ({ top: p.line, height: 1, kind: "problem", head: [], below: [], problems: [p.message] }));
  return [...rows, ...loose].sort((a, b) => a.top - b.top);
};

const sentencesOf = (assert) => (assert === undefined ? [] : Array.isArray(assert) ? assert : [assert]);

const checkSheet = (name, check) => ({
  name,
  description: check.description ?? "",
  sentences: sentencesOf(check.assert),
  for: check.for ? `for ${check.for}` : "",
  options: Object.entries(check.any_of ?? {}).map(([optionName, option]) => ({
    name: optionName,
    sentences: sentencesOf(option),
  })),
});

/** Turns a policy into the plain lists the Document view shows: subjects, requirements and their checks, with the defaults filled in. Returns `null` when there is no policy. */
export const policySheet = (policy) => {
  if (!policy) return null;
  return {
    description: policy.description ?? "",
    subjects: Object.entries(policy.subjects ?? {}).map(([name, s]) => ({
      name,
      description: s.description ?? "",
      from: s.from ?? "",
      identifiedBy: s.identified_by ?? "",
    })),
    requirements: Object.entries(policy.requirements ?? {}).map(([name, r]) => ({
      name,
      title: name.replace(/_/g, " "),
      description: r.description ?? "",
      subject: r.subject ?? "",
      require: r.require ?? "every",
      minSubjects: r.min_subjects ?? 1,
      checks: Object.entries(r.checks ?? {}).map(([checkName, check]) => checkSheet(checkName, check)),
    })),
  };
};

const GROUPS = { check: "check", option: "check", subject: "declare", requirement: "declare", field: "declare", checks: "declare" };
const PRIORITY = ["check", "declare", "other"];

/** Says what a Markdown node is for, so it can be marked: `"check"`, `"declare"` or `"other"`, or `null` when it is no part of a block. A check wins over a declaration when both cover the node. */
export const markOf = (node, blocks) => {
  const start = node.position?.start?.line;
  const end = node.position?.end?.line;
  if (start === undefined) return null;
  const groups = blocks
    .filter((b) => b.kind !== "prose" && b.startLine <= end && b.endLine >= start)
    .map((b) => GROUPS[b.kind] ?? "other");
  return PRIORITY.find((g) => groups.includes(g)) ?? null;
};

/** Says which list or paragraph kind a Markdown node starts: `"option"`, `"check"`, `"field"` or `"checks"`, or `null` for anything else. */
export const kindAt = (node, blocks) => {
  const start = node.position?.start?.line;
  const kinds = blocks.filter((b) => b.startLine === start).map((b) => b.kind);
  return ["option", "check", "field", "checks"].find((k) => kinds.includes(k)) ?? null;
};

/** Groups a document's top-level nodes for the Document view: each `###` heading and everything up to the next heading of level 3 or above becomes `{heading, nodes}`; every other node stays as it is. */
export const docGroups = (nodes) => {
  const out = [];
  let group = null;
  for (const node of nodes) {
    if (node.type === "heading" && node.depth <= 3) {
      group = node.depth === 3 ? { heading: node, nodes: [node] } : null;
      out.push(group ?? node);
    } else if (group) group.nodes.push(node);
    else out.push(node);
  }
  return out;
};

const entries = (value) => (value && typeof value === "object" && !Array.isArray(value) ? Object.values(value) : []);

/** Counts the requirements of a policy and the checks under them, for the top of the page. Counts nothing where the policy has no object to count in. */
export const policyCounts = (policy) => {
  const requirements = entries(policy?.requirements);
  return { requirements: requirements.length, checks: requirements.reduce((n, r) => n + entries(r?.checks).length, 0) };
};

/** The state of a view's run before any run, or after one was stopped or is tried again: no key, not running, no result. */
export const IDLE = Object.freeze({ key: null, running: false, found: null, message: null });

/** The state of a view's run that has just started for `key`, the text and engine it runs on. */
export const startRun = (key) => ({ key, running: true, found: null, message: null });

/** The state after the run for `key` ends with `outcome`, `{found}`, `{message}` or `{aborted: true}`. It changes nothing when `state` is a run for another key or has already ended, and a stopped run leaves `IDLE`. */
export const settled = (state, key, outcome) => {
  if (state.key !== key || !state.running) return state;
  if (outcome.aborted) return IDLE;
  return { key, running: false, found: outcome.found ?? null, message: outcome.message ?? null };
};

/** Whether a view must start a run for `key`: no run or result in `state` has that key. */
export const needsRun = (state, key) => state.key !== key;

/** Whether a run in `state` is still out for another key than `key`, so its text or engine changed and it must be stopped. */
export const stale = (state, key) => state.running && state.key !== key;

/** Whether the run in `state` ended because its worker failed, so a Try again button can set it back to `IDLE` and run the same text again. */
export const canRetry = (state) => !state.running && state.message === WORKER_FAILED;

/** The outcome a Report panel run settles with, from what building the report gave, `made`: `{message: WORKER_FAILED}` when the worker failed while it built the report or its outcome lines, so `canRetry` offers Try again, and `{found: made}` otherwise. */
export const reportOutcome = (made) => (made.message === WORKER_FAILED || made.lines?.message === WORKER_FAILED ? { message: WORKER_FAILED } : { found: made });

/** What Add as example writes, from the values `taken` before its report was built, `{yaml, inputText, paramsText}`, the YAML in the page now, `currentYaml`, and the outcome lines, `outcomeText`: what `addExample` gives for the YAML, or `{ok: false, message}` when the YAML changed since it was taken, because the outcome lines were worked out from the taken policy. */
export const exampleFor = (taken, currentYaml, outcomeText) => {
  if (currentYaml !== taken.yaml) return { ok: false, message: "The YAML changed while the example was being made, so it wasn't added. Click Add as example again." };
  return addExample(currentYaml, { inputText: taken.inputText, paramsText: taken.paramsText, outcomeText });
};

/** The text of a run that is out: checking the examples when `vary` is `"none"`, and otherwise trying other inputs, with `progress`, `{done, total}`, when it has come. */
export const runningText = (vary, progress) => {
  if (vary === "none") return "Checking the examples...";
  return progress ? `Trying other inputs... ${progress.done} of ${progress.total}` : "Trying other inputs...";
};

/** The notice the Examples view shows when the engines run on this thread because no worker could start. */
export const NO_WORKERS = "This browser couldn't start background workers, so the page may pause while it checks the examples.";

const workerSpawn = (makeWorker, onAnswer, first) => (onMessage, onError) => {
  const worker = makeWorker();
  worker.onmessage = (event) => {
    onAnswer();
    onMessage(event.data);
  };
  worker.onerror = onError;
  worker.onmessageerror = onError;
  const send = (message) => {
    try {
      worker.postMessage(message);
    } catch {
      onError();
    }
  };
  if (!first) return { post: send, terminate: () => worker.terminate() };
  let sent = first.then(send);
  return { post: (message) => (sent = sent.then(() => send(message))), terminate: () => worker.terminate() };
};

/**
 * Gives `{pool, notice}`: `pool` runs each job on a worker from `makeWorker()`, through `makePool`, and `notice()` is `NO_WORKERS` once the jobs run on this thread, or `null`. When `makeWorker` throws, or the worker fails before it ever answered, as a worker blocked by the page's Content Security Policy does, the job and every job after it run on `onThread()`, a pool like `inThreadPool`. When a job moves to this thread, `onMove()` is called once, after `notice()` gives `NO_WORKERS`, so a view drawn before can show it. A worker that fails after it answered once, or can't take a job's message, fails that job with kind `"worker"`, and the next job starts a new worker.
 *
 * `options.size` is how many workers the pool runs, one when left out, and `options.first`, when given, is a promise of the message each worker gets before any job, like `{wasm}` with the modules from `compileWasm`, so a worker that starts later, or replaces one, gets the same modules and compiles nothing.
 */
export const choosePool = (makeWorker, onThread, onMove = () => {}, { size = 1, first } = {}) => {
  let answered = false;
  let thread = null;
  const toThread = () => (thread ??= onThread());
  let workers;
  try {
    workers = makePool(workerSpawn(makeWorker, () => (answered = true), first), size);
  } catch {
    toThread();
  }
  const run = async (job, signal) => {
    if (thread) return thread.run(job, signal);
    try {
      return await workers.run(job, signal);
    } catch (e) {
      if (e.kind !== "worker" || e.message !== WORKER_FAILED || answered) throw e;
      if (thread) return thread.run(job, signal);
      toThread();
      onMove();
      return thread.run(job, signal);
    }
  };
  return {
    pool: {
      get size() {
        return thread ? thread.size : workers.size;
      },
      run,
    },
    notice: () => (thread ? NO_WORKERS : null),
  };
};

/** Whether trying other inputs can say more than the first run: it can't when that run says not run. */
export const canVary = (found) => !(found.summary.not_run > 0);

export const varyNotice = (found) => {
  const { failed, refused = 0, missing, findings, not_run: notRun = 0 } = found.summary;
  if (findings > 0 || notRun > 0) return null;
  if (failed > 0 || refused > 0 || missing > 0) return "Findings are shown when every example passes and none is missing.";
  return "No findings: the examples held on every other input.";
};
