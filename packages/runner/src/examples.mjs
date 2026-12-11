import { isMap, isScalar, isSeq, parse, parseDocument, stringify, visit } from "yaml";
import { unroundable } from "./report.mjs";

const FUNCTIONS = ["exampleRuns", "exampleResults", "outcome"];

const error = (kind, message) => Object.assign(new Error(message), { kind });

const messageOf = (e) => (typeof e?.message === "string" ? e.message : String(e));

const attempt = (kind, prefix, fn) => {
  try {
    return fn();
  } catch (e) {
    if (e?.stopped) throw e;
    throw error(kind, prefix + messageOf(e));
  }
};

/**
 * Wraps the functions of the Rust Wasm glue (`ergo-policy-wasm`) that read and check examples: `exampleRuns`, `exampleResults` and `outcome`. `guard` wraps each call, like the one `stopOnPanic` uses for reports, so a panic in one stops them all.
 *
 * Returns `{runs, changeFindings, partRuns, results, outcome}`, where `changeFindings` is `undefined` for a glue built before it built the reports of the changes of `vary` itself, or `{missing}` with the names the glue lacks, for a Rust engine built before it had them.
 */
export const makeChecker = (glue, guard = (fn) => fn) => {
  const missing = FUNCTIONS.filter((name) => typeof glue[name] !== "function");
  if (missing.length) return { missing };
  return {
    runs: guard((policyText, vary = "read") => JSON.parse(glue.exampleRuns(policyText, vary))),
    changeFindings:
      typeof glue.exampleChangeFindings === "function" && typeof glue.exampleChangeRuns !== "function"
        ? guard((policyText, vary, firstText, from, count, build) => JSON.parse(glue.exampleChangeFindings(policyText, vary, firstText, from, count, build)))
        : undefined,
    partRuns: typeof glue.examplePartRuns === "function" ? guard((policyText, vary, firstText) => JSON.parse(glue.examplePartRuns(policyText, vary, firstText))) : undefined,
    results: guard((policyText, vary, firstText, changesText, partsText) => JSON.parse(glue.exampleResults(policyText, vary, firstText, changesText, partsText))),
    outcome: guard((reportText, policyText) => glue.outcome(reportText, policyText)),
  };
};

const usable = (checker) => {
  if (!checker) throw error("checker", "The Rust engine didn't load, and it reads and checks the examples for both engines.");
  if (checker.missing) throw error("checker", "This page's Rust engine is too old to run examples.");
  return checker;
};

const count = (n) => Number.isInteger(n) && n >= 0;

const strings = (list) => Array.isArray(list) && list.every((one) => typeof one === "string");

const notRun = (found) =>
  found.examples.length === 0 &&
  strings(found.policy_problems) &&
  found.policy_problems.length > 0 &&
  found.summary.not_run > 0 &&
  found.summary.not_run === found.summary.examples &&
  found.summary.passed === 0 &&
  found.summary.failed === 0 &&
  found.summary.missing === 0 &&
  (found.findings ?? []).length === 0 &&
  found.summary.findings === 0;

const ran = (found) =>
  (found.policy_problems === undefined || (Array.isArray(found.policy_problems) && found.policy_problems.length === 0)) &&
  (found.summary.not_run ?? 0) === 0 &&
  found.summary.examples === found.examples.length &&
  (found.summary.refused ?? 0) === found.examples.filter((one) => one.refused === true).length &&
  found.summary.failed + (found.summary.refused ?? 0) === found.examples.filter((one) => !one.passed).length;

const readable = (found) =>
  Array.isArray(found?.examples) &&
  found.examples.every((one) => typeof one?.name === "string" && typeof one.passed === "boolean") &&
  Array.isArray(found.missing) &&
  found.missing.every((one) => typeof one === "string") &&
  count(found.summary?.examples) &&
  count(found.summary.passed) &&
  count(found.summary.failed) &&
  (found.summary.refused === undefined || count(found.summary.refused)) &&
  count(found.summary.missing) &&
  found.summary.missing === found.missing.length &&
  (found.findings === undefined || (Array.isArray(found.findings) && found.findings.every(finding) && found.summary.findings === found.findings.length)) &&
  (found.summary.not_run === undefined || count(found.summary.not_run)) &&
  (notRun(found) || ran(found));

const finding = (one) => typeof one?.text === "string" && Array.isArray(one.changes) && one.changes.every((change) => typeof change === "string");

const VARIES = ["none", "read", "all"];

const unreadable = () => error("checker", "The Rust engine gave results for the examples that this page can't read, so none of them counts as passed.");

const engineOf = (reports) => {
  const engine = reports.find((one) => typeof one?.engine?.name === "string")?.engine;
  return engine ? { name: engine.name, version: typeof engine.version === "string" ? engine.version : null } : null;
};

const HAS_TESTS = ["tests", "examples", "example_params"];

const DECIMAL = /^[-+]?(\d|\.\d)[\d.]*([eE][-+]?\d+)?$/;

const wholeDiffers = (source, value) => BigInt(source) !== BigInt(value);

const roundedNumbers = (yamlText) => {
  const doc = parseDocument(yamlText);
  if (doc.errors.length || !isMap(doc.contents)) return [];
  const found = [];
  for (const key of HAS_TESTS) {
    const node = doc.contents.get(key, true);
    if (node === undefined) continue;
    visit(node, {
      Scalar(_, one) {
        if (!isScalar(one) || typeof one.value !== "number" || typeof one.source !== "string") return;
        const { value, source } = one;
        if (!Number.isFinite(value)) found.push(source);
        else if (DECIMAL.test(source)) found.push(...unroundable(source.replace(/^([-+]?)\./, "$10.").replace(/^\+/, "")));
        else if (Number.isInteger(value) && wholeDiffers(source, value)) found.push(source);
      },
    });
  }
  return [...new Set(found)];
};

const prepare = (tester, policy) => tester.fromCompiled(tester.compile(policy));

const buildParts = (tester, parts) => {
  const prepared = new Map();
  return attempt("engine", "", () =>
    parts.map((one) => {
      const key = JSON.stringify(one?.policy);
      if (!prepared.has(key)) prepared.set(key, prepare(tester, one.policy));
      return prepared.get(key)(JSON.stringify(one.input), JSON.stringify(one.params ?? {}));
    }),
  );
};

const CHUNK_BYTES = 16 * 1024 * 1024;

const FIRST_CHUNK = 32;

const CHUNK_MS = 300;

/** The number of changes of `vary` for the next chunk, from the chunk before: `{count, ms, bytes}` is how many changes it had, how many milliseconds of work it took and how many bytes of findings it gave. It takes as many as fit in about 300 ms at the same pace, at most four times as many and at least one, and never more than fit in 16 MB of findings. When `ms` isn't a number, the count stays as it was, within the same 16 MB. */
export const nextChunk = ({ count: n, ms, bytes }) => {
  const byTime = Number.isFinite(ms) && ms >= 0 ? Math.min(4 * n, Math.floor((n * CHUNK_MS) / Math.max(1, ms))) : n;
  const byBytes = Math.floor(CHUNK_BYTES / Math.max(1, bytes / n));
  return Math.max(1, Math.min(byTime, byBytes));
};

const reduceChanges = (tester, { policyText, vary, firstText, compiled, from, count: n }) => {
  const started = performance.now();
  let failure = null;
  let bytes = 0;
  let run = null;
  const builder = tester.reportsInside
    ? undefined
    : (inputText, paramsText) => {
        try {
          const text = JSON.stringify((run ??= tester.fromCompiled(compiled))(inputText, paramsText));
          bytes += text.length;
          return text;
        } catch (e) {
          failure = e;
          throw e;
        }
      };
  let chunk;
  try {
    chunk = tester.checker.changeFindings(policyText, vary, firstText, from, n, builder);
  } catch (e) {
    if (e?.stopped) throw e;
    if (failure) throw error("engine", messageOf(failure));
    throw error("written", "The examples are written wrong: " + messageOf(e));
  }
  if (!count(chunk?.total) || !Array.isArray(chunk.findings) || chunk.findings.length !== n) throw unreadable();
  return { total: chunk.total, findings: chunk.findings, bytes: builder ? bytes : JSON.stringify(chunk.findings).length, ms: Math.round(performance.now() - started) };
};

const firstRound = (tester, { policyText, vary }) => {
  const checker = usable(tester.checker);
  if (vary !== "none" && !checker.changeFindings) throw error("checker", "This page's Rust engine is too old to run the changes of vary.");
  if (!checker.partRuns) throw error("checker", "This page's Rust engine is too old to check that each option and sentence of a check decides its row.");
  const runs = attempt("written", "The examples are written wrong: ", () => checker.runs(policyText, vary));
  if (!Array.isArray(runs)) throw unreadable();
  const { compiled, first } = attempt("engine", "", () => {
    const compiled = runs.length ? tester.compile(JSON.parse(policyText)) : null;
    const run = runs.length ? tester.fromCompiled(compiled) : null;
    return { compiled, first: runs.map((one) => run(JSON.stringify(one.input), JSON.stringify(one.params ?? {}))) };
  });
  const firstText = JSON.stringify(first);
  const total = vary === "none" ? 0 : reduceChanges(tester, { policyText, vary, firstText, from: 0, count: 0 }).total;
  return { firstText, total, compiled, engine: engineOf(first) };
};

const partsRound = (tester, { policyText, vary, firstText }) => {
  const parts = attempt("written", "The examples are written wrong: ", () => tester.checker.partRuns(policyText, vary, firstText));
  if (!Array.isArray(parts)) throw unreadable();
  const reports = buildParts(tester, parts);
  return { partsText: JSON.stringify(reports), engine: engineOf(reports) };
};

const resultsRound = (tester, { policyText, vary, firstText, changesText, partsText }) =>
  attempt("written", "The examples are written wrong: ", () => tester.checker.results(policyText, vary, firstText, changesText, partsText));

/** The jobs of a run of `examples` that a worker does, by the `type` of the job: each takes one of the `testers` that `loadEngines` gives and the job, and gives what the page needs next. */
export const EXAMPLE_JOBS = { first: firstRound, chunk: reduceChanges, parts: partsRound, results: resultsRound };

/** The error a run of `examples` or a job of a pool rejects with when its `AbortSignal` stops it: kind `"aborted"`. */
export const aborted = () => error("aborted", "The run was stopped.");

const allChanges = async (ask, size, { firstText, total, compiled }, { chunk, signal, onProgress }) => {
  const slots = [];
  const running = new Set();
  let last = null;
  let done = 0;
  let from = 0;
  const most = size > 1 ? Math.ceil(total / (3 * size)) : total;
  const handOut = () => {
    const at = from;
    const n = Math.min(last ? nextChunk(last) : chunk, most, total - at);
    from += n;
    const job = ask({ type: "chunk", firstText, compiled, from: at, count: n }).then((found) => {
      running.delete(job);
      if (found?.total !== total || !Array.isArray(found.findings) || found.findings.length !== n || !count(found.bytes)) throw unreadable();
      slots[at] = found.findings;
      last = { count: n, ms: found.ms, bytes: found.bytes };
      done += n;
      if (!signal?.aborted) onProgress({ done, total });
    });
    running.add(job);
  };
  while (from < total || running.size) {
    while (from < total && running.size < size) handOut();
    await Promise.race(running);
  }
  return slots.flat();
};

/**
 * Runs the examples of `policy`, a policy as an object, on one engine, the way `ergo test` does, and gives a promise. `pool` runs each job of the run, from `makePool` (in a worker) or `inThreadPool` (on this thread), and `options.engine` names the engine whose tester in the worker's `loadEngines` builds the reports, `"opa"` or `"rust"`. The Rust engine reads the examples and their variations and checks each outcome, whichever engine builds the reports. The Rego engine compiles the policy once in the first round, with `ergo.compile`, and the first round gives the compiled policy back so that each chunk of changes builds its reports from it, each report in its own evaluation.
 *
 * Resolves to `null` when the policy has no `tests`, and otherwise to `{engine, examples, missing, findings, policy_problems, summary}`: `engine` is `{name, version}` from the first report, or `null` when no report says, each example is `{name, passed, refused, problems, expected, actual, variations}`, where `refused` is `true` for an example whose `for` or `when` lines are written wrong, which ran no report and whose `problems` say why, each line that doesn't parse followed by a `hint:` line, a line the report has no row for says why when its subject's `$min_subjects` row failed, like `the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing`, followed by a `hint:` line when the subject has no `from`, `missing` lists each check that no example shows failing, or none shows passing, like `no example shows approver_set of approved failing`, and each option of an `any_of` or sentence of a check that no example shows deciding its row, like `no example shows option authors of reviewed of four_eyes passing alone`, only when every example passed, `findings` lists each row a change of `vary` moved, as `{text, changes}`, only when every example passed, and `summary` is `{examples, passed, failed, refused, missing, findings, not_run}`. When the policy is written wrong, `policy_problems` says why once, each problem with its hints, `examples` is empty and `not_run` counts every example, because none was run. A missing check or a finding fails the run, as an example that failed does.
 *
 * `options.vary` is `"none"`, `"read"` or `"all"`, and `"read"` when left out, as `ergo test --vary` takes. With `"read"` or `"all"` each input the examples use is run again as written and with changes that must not matter, and a row that a change moves is a finding. It takes a second round of reports: the Rust engine says which inputs to change from the reports of the first. The changes go out in chunks, `options.chunk` of them first (32 when left out), up to `pool.size` at a time, and on a pool of more than one worker no chunk holds more than a third of one worker's even share of the changes, rounded up, and `options.onProgress` gets `{done, total}` as each chunk comes back. The findings keep the order of the changes, whatever order the chunks come back in.
 *
 * A third round builds reports with one option of an `any_of`, or one sentence of a check, left out of the policy: the Rust engine gives each run with the policy to build it with, and this prepares each such policy once. A report that can't be built rejects, as in the first round.
 *
 * `source` is the YAML text the policy was read from. The page reads numbers into JavaScript numbers, which round some, so when `source` is given and a number under `tests`, `examples` or `example_params` would be rounded or isn't finite, this rejects with an error of kind `"written"` that names it, and runs nothing. A caller that has the text must pass it.
 *
 * `options.signal`, an `AbortSignal`, stops the run: no more jobs go out, the pool stops the job it is running, no more progress comes, and the promise rejects with kind `"aborted"`.
 *
 * Rejects with an error whose `kind` says what went wrong: `"vary"` when `options.vary` isn't one of the three words, `"written"` when the examples are written wrong as a whole, like two examples with one name (an example whose own `for` or `when` lines are written wrong is refused alone, and the others run), `"engine"` when the engine couldn't build a report, `"checker"` when the Rust engine isn't there, is too old to build the third round, or gives results this can't read, and `"worker"` when the pool's worker failed. An error that has `stopped` comes from a panic of the Rust engine. When one job fails, the run stops its other jobs that are still out, as an abort does, and rejects with that job's error. It never gives an example as passed when it couldn't tell.
 */
export const examples = async (pool, policy, source, { engine, vary = "read", chunk = FIRST_CHUNK, signal, onProgress = () => {} } = {}) => {
  if (!VARIES.includes(vary)) throw error("vary", "vary must be none, read or all");
  if (policy === null || typeof policy !== "object" || !HAS_TESTS.some((key) => key in policy)) return null;
  const rounded = typeof source === "string" ? roundedNumbers(source) : [];
  if (rounded.length) throw error("written", `The page would round ${rounded.join(", ")}, so the examples wouldn't hold the numbers as written.`);
  const policyText = JSON.stringify(policy);
  const stop = new AbortController();
  const onAbort = () => stop.abort();
  signal?.addEventListener("abort", onAbort);
  const ask = async (job) => {
    if (stop.signal.aborted) throw aborted();
    return pool.run({ engine, policyText, vary, ...job }, stop.signal);
  };
  try {
    return await rounds(ask, pool.size, vary, { chunk, signal: stop.signal, onProgress });
  } catch (e) {
    stop.abort();
    throw e;
  } finally {
    signal?.removeEventListener("abort", onAbort);
  }
};

const rounds = async (ask, size, vary, options) => {
  const first = await ask({ type: "first" });
  if (typeof first?.firstText !== "string" || !count(first.total)) throw unreadable();
  const out = first.total ? allChanges(ask, size, first, options) : Promise.resolve([]);
  const [changes, parts] = await Promise.all([out, ask({ type: "parts", firstText: first.firstText })]);
  if (typeof parts?.partsText !== "string") throw unreadable();
  const found = await ask({ type: "results", firstText: first.firstText, changesText: JSON.stringify(changes), partsText: parts.partsText });
  if (!readable(found)) throw unreadable();
  if (vary !== "none" && found.findings === undefined) throw error("checker", "This page's Rust engine is too old to report the findings of vary.");
  const findings = found.findings ?? [];
  return { engine: first.engine ?? parts.engine ?? null, examples: found.examples, missing: found.missing, findings, policy_problems: found.policy_problems ?? [], summary: { ...found.summary, findings: findings.length } };
};

/**
 * Writes the outcome of `report` for `policy`, both as objects, as the YAML lines `ergo report --format outcome` prints, with the Rust engine's `checker` from `makeChecker`. Throws an error of kind `"outcome"` with the reason when a row can't be shown yet, and of kind `"checker"` when the Rust engine isn't there.
 */
export const outcome = (checker, report, policy) => {
  const usableChecker = usable(checker);
  return attempt("outcome", "", () => usableChecker.outcome(JSON.stringify(report), JSON.stringify(policy)));
};

const escaped = (c) => /[\u0000-\u001f\u007f-\u009f\u2028\u2029\ufeff\ufffe\uffff]/.test(c);

const ESCAPES = { '"': '\\"', "\\": "\\\\", "\t": "\\t", "\n": "\\n" };

const doubleQuoted = (text) =>
  `"${[...text].map((c) => ESCAPES[c] ?? (escaped(c) ? `\\u${c.codePointAt(0).toString(16).toUpperCase().padStart(4, "0")}` : c)).join("")}"`;

const scalar = (text) => {
  if ([...text].some(escaped)) return doubleQuoted(text);
  const plain = stringify([text], { lineWidth: 0 }) === `- ${text}\n` && stringify({ [text]: 0 }, { lineWidth: 0 }) === `${text}: 0\n`;
  return plain ? text : `'${text.replace(/'/g, "''")}'`;
};

/**
 * Writes outcome items, a list of lines and `{heading: [lines]}`, as the YAML lines `ergo test` shows under `expected:` and `actual:`, quoting a line only when YAML would read it otherwise.
 *
 * @example
 * outcomeYaml(["not compliant", {approved: ["deployment d1 passes approver_set"]}])
 * // "- not compliant\n- approved:\n    - deployment d1 passes approver_set\n"
 */
export const outcomeYaml = (items) =>
  items
    .map((item) => {
      if (typeof item === "string") return `- ${scalar(item)}\n`;
      const [[heading, lines]] = Object.entries(item);
      return `- ${scalar(heading)}:\n${lines.map((line) => `    - ${scalar(line)}\n`).join("")}`;
    })
    .join("");

const VARIATIONS_SHOWN = 3;

const line = (depth, mark, text) => ({ depth, mark, text });

const block = (items) =>
  outcomeYaml(items)
    .split("\n")
    .filter(Boolean)
    .map((text) => line(2, null, text));

const reportLines = (items) => items.flatMap((item) => (typeof item === "string" ? [item] : Object.values(item)[0])).map((text) => line(1, null, text));

const variationLines = (variations, all) => {
  const picked = all ? variations : variations.filter((one) => one.passed !== true);
  const most = all ? picked.length : VARIATIONS_SHOWN;
  const lines = picked.slice(0, most).flatMap((one) => [line(1, one.passed === true ? "pass" : "fail", one.changed), ...one.problems.map((problem) => line(2, null, problem))]);
  if (picked.length > most) lines.push(line(1, null, `and ${picked.length - most} more`));
  return lines;
};

/**
 * Turns what `examples` gives into the lines `ergo test --show all` prints, each `{depth, mark, text}`, where `mark` is `"pass"`, `"fail"`, `"therefore"` or `null`. The first line names the engine, from the reports or else from `engine`. Under an example with a `when` line come the first 3 variations that broke it and `and N more`, or, with `all`, every variation, marked. With `all`, an example that gave its input a name in `tests.inputs` says it after its name, like `a good loan (a loan)`, and a passed example lists the lines of the report it covers one level below. A refused example has the mark `"fail"` and its problems, with their `hint:` lines, one level below. Each missing check has the mark `"fail"`, and so has each finding, with its changes one level below, and the summary counts the refused examples, the missing checks and the findings, like `3 examples: 2 passed, 0 failed, 1 refused` or `2 examples: 2 passed, 0 failed, 2 checks without an example, 1 finding`, when there are any.
 */
export const testLines = (found, { all = false, engine = "" } = {}) => {
  const lines = [];
  const named = found.engine ? [found.engine.name, found.engine.version].filter((part) => typeof part === "string").join(" ") : engine;
  if (named) lines.push(line(0, null, `engine: ${named}`));
  for (const problem of found.policy_problems ?? []) lines.push(problem.startsWith("  ") ? line(1, null, problem.trimStart()) : line(0, "fail", problem));
  for (const one of found.examples) {
    lines.push(line(0, one.passed ? "pass" : "fail", all && one.input_name ? `${one.name} (${one.input_name})` : one.name));
    if (!one.passed) lines.push(...one.problems.map((problem) => line(1, null, problem)));
    else if (all) lines.push(...reportLines(one.actual ?? []));
    lines.push(...variationLines(one.variations ?? [], all));
    if (one.passed || !one.expected.length) continue;
    lines.push(line(1, null, "expected:"), ...block(one.expected));
    if (!one.variations) lines.push(line(1, null, "actual:"), ...block(one.actual));
  }
  lines.push(...found.missing.map((one) => line(0, "fail", one)));
  for (const one of found.findings ?? []) lines.push(line(0, "fail", one.text), ...one.changes.map((change) => line(1, null, change)));
  const { examples: total, passed, failed, refused = 0, missing, findings = 0, not_run: notRan = 0 } = found.summary;
  if (notRan > 0) return [...lines, line(0, "therefore", `${total} example${total === 1 ? "" : "s"}: not run`)];
  lines.push(line(0, "therefore", `${total} example${total === 1 ? "" : "s"}: ${passed} passed, ${failed} failed${refused ? `, ${refused} refused` : ""}${missing ? `, ${missing} check${missing === 1 ? "" : "s"} without an example` : ""}${findings ? `, ${findings} finding${findings === 1 ? "" : "s"}` : ""}`));
  return lines;
};

/** The sign `testText` writes before a line of each mark, as `ergo test` does on a terminal. */
export const MARKS = { pass: "✓", fail: "✗", therefore: "∴" };

/** Writes the lines of `testLines` as text, two spaces for each level, with the sign of each mark and an empty line before the summary. */
export const testText = (lines) =>
  lines
    .map((one, i) => `${one.mark === "therefore" && i > 0 ? "\n" : ""}${"  ".repeat(one.depth)}${one.mark ? `${MARKS[one.mark]} ` : ""}${one.text}\n`)
    .join("");

const refuse = (message) => ({ ok: false, message });

const json = (text) => {
  try {
    return { ok: true, value: JSON.parse(text) };
  } catch {
    return { ok: false };
  }
};

const outcomeItems = (text) => {
  try {
    const items = parse(text);
    return Array.isArray(items) ? items : null;
  } catch {
    return null;
  }
};

const isEmptyObject = (value) => value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === 0;

/**
 * Appends an example to `tests.examples` in a policy written as YAML, `yamlText`, and keeps the rest of the text as it was written: the input and the params, given as JSON texts, with the params left out when they are `{}`, every outcome line, given as the YAML text `outcome` gives, and a name like `example 3` that no other example has.
 *
 * Returns `{ok: true, yaml, name}`, or `{ok: false, message}` with why it can't, such as YAML that doesn't parse, `tests` or `tests.examples` of the wrong type, or an input with a number the page would round.
 */
export const addExample = (yamlText, { inputText, paramsText, outcomeText }) => {
  const doc = parseDocument(yamlText);
  if (doc.errors.length) return refuse("The YAML has problems, so the example can't be added to it.");
  if (doc.contents !== null && !isMap(doc.contents)) return refuse("The YAML isn't a policy, so the example can't be added to it.");
  const tests = doc.get("tests", true);
  if (tests !== undefined && !isMap(tests)) return refuse("tests isn't an object, so the example can't be added to it.");
  const list = tests?.get("examples", true);
  if (list !== undefined && !isSeq(list)) return refuse("tests.examples isn't a list, so the example can't be added to it.");
  const input = json(inputText);
  if (!input.ok) return refuse("The input isn't valid JSON, so it can't be an example.");
  const params = json(paramsText);
  if (!params.ok) return refuse("The params aren't valid JSON, so they can't be an example.");
  const rounded = [...unroundable(inputText), ...unroundable(paramsText)];
  if (rounded.length) return refuse(`The page would round ${rounded.join(", ")}, so the example wouldn't hold the input as written.`);
  const items = outcomeItems(outcomeText);
  if (!items) return refuse("The outcome lines aren't a list, so they can't be an example.");
  const names = new Set((list?.items ?? []).map((item) => (isMap(item) ? item.get("name") : undefined)));
  let n = (list?.items.length ?? 0) + 1;
  while (names.has(`example ${n}`)) n++;
  const name = `example ${n}`;
  const example = { name, input: input.value, ...(isEmptyObject(params.value) ? {} : { params: params.value }), outcome: items };
  if (list) list.add(doc.createNode(example));
  else if (tests) tests.set("examples", doc.createNode([example]));
  else if (doc.contents) doc.set("tests", doc.createNode({ examples: [example] }));
  else doc.contents = doc.createNode({ tests: { examples: [example] } });
  return { ok: true, yaml: doc.toString({ lineWidth: 0, flowCollectionPadding: false }), name };
};
