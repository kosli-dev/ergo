import test from "node:test";
import assert from "node:assert/strict";
import { layoutRows, policySheet, yamlText, markOf, kindAt, docGroups, plural, policyCounts, varyNotice, canVary, settled, startRun, needsRun, runningText, choosePool, NO_WORKERS, IDLE, canRetry, stale, reportOutcome, exampleFor } from "../src/lib.mjs";
import { WORKER_FAILED } from "@kosli/ergo-runner";

const block = (kind, startLine, endLine, name) => ({ kind, startLine, endLine, ...(name ? { name } : {}) });

test("a block becomes a row at its first line with the height of its lines", () => {
  const rows = layoutRows({ blocks: [block("requirement", 3, 4, "cake")], problems: [] }, "a\nb\n### Cake\ntext");
  assert.deepEqual(rows, [{ top: 3, height: 2, kind: "requirement", head: [{ kind: "name", text: "cake" }], below: [], problems: [] }]);
});

test("rows come out in source order whatever order the blocks came in", () => {
  const rows = layoutRows({ blocks: [block("check", 5, 5), block("title", 1, 1)], problems: [] }, "");
  assert.deepEqual(rows.map((r) => r.top), [1, 5]);
});

test("a block that holds later blocks stops before the first of them", () => {
  const rows = layoutRows({ blocks: [block("check", 2, 5, "any"), block("option", 4, 4, "a"), block("option", 5, 5, "b")], problems: [] }, "");
  assert.deepEqual(rows.map((r) => [r.top, r.height]), [[2, 2], [4, 1], [5, 1]]);
});

test("a block that starts on the same line as a longer one keeps one line of height at least", () => {
  const rows = layoutRows({ blocks: [block("check", 2, 2), block("option", 2, 2)], problems: [] }, "");
  assert.ok(rows.every((r) => r.height >= 1));
});

test("a problem is shown on the row that holds its line", () => {
  const result = { blocks: [block("check", 2, 3), block("prose", 5, 5)], problems: [{ line: 3, message: "a check needs a bold label" }] };
  const rows = layoutRows(result, "");
  assert.deepEqual(rows[0].problems, ["a check needs a bold label"]);
  assert.deepEqual(rows[1].problems, []);
});

const policy = {
  ergo_spec: "v0.2",
  description: "All good.",
  subjects: { batch: { description: "A batch.", from: "batches", identified_by: "id" } },
  requirements: {
    cake: {
      subject: "batch",
      min_subjects: 2,
      require: "some",
      checks: {
        nut_free: { description: "No nuts.", assert: 'allergens does not contain "nuts"' },
        both: { assert: ["a is 1", "b is 2"], for: "every items" },
        either: { any_of: { first: "a is 1", second: ["b is 2", "c is 3"] } },
      },
    },
    plain: { subject: "batch", checks: {} },
  },
};

test("the policy sheet lists every requirement and check", () => {
  const sheet = policySheet(policy);
  assert.deepEqual(sheet.requirements.map((r) => r.name), ["cake", "plain"]);
  assert.deepEqual(sheet.requirements[0].checks.map((c) => c.name), ["nut_free", "both", "either"]);
  assert.equal(sheet.description, "All good.");
});

test("the policy sheet gives subject, require and min subjects, with the defaults when they are left out", () => {
  const [cake, plain] = policySheet(policy).requirements;
  assert.deepEqual([cake.subject, cake.require, cake.minSubjects], ["batch", "some", 2]);
  assert.deepEqual([plain.subject, plain.require, plain.minSubjects], ["batch", "every", 1]);
});

test("a check shows its sentences as written, whether one or several, and its for line", () => {
  const [nutFree, both] = policySheet(policy).requirements[0].checks;
  assert.deepEqual(nutFree.sentences, ['allergens does not contain "nuts"']);
  assert.equal(nutFree.description, "No nuts.");
  assert.deepEqual(both.sentences, ["a is 1", "b is 2"]);
  assert.equal(both.for, "for every items");
});

test("a requirement's title is its name with spaces for underscores", () => {
  const sheet = policySheet({ requirements: { cake_batch: {}, "cake batch": {} } });
  assert.deepEqual(sheet.requirements.map((r) => [r.name, r.title]), [["cake_batch", "cake batch"], ["cake batch", "cake batch"]]);
});

test("an any_of check shows each option with its sentences", () => {
  const either = policySheet(policy).requirements[0].checks[2];
  assert.deepEqual(either.sentences, []);
  assert.deepEqual(either.options, [
    { name: "first", sentences: ["a is 1"] },
    { name: "second", sentences: ["b is 2", "c is 3"] },
  ]);
});

test("the subjects keep where they come from and what names them", () => {
  assert.deepEqual(policySheet(policy).subjects, [{ name: "batch", description: "A batch.", from: "batches", identifiedBy: "id" }]);
});

test("no policy gives no sheet and no YAML", () => {
  assert.equal(policySheet(null), null);
  assert.equal(yamlText(null), "");
});

test("YAML keeps a long sentence on one line", () => {
  const long = "a ".repeat(100).trim();
  const text = yamlText({ checks: { x: { assert: long } } });
  assert.ok(text.includes(long));
});

const tree = (start, end) => ({ position: { start: { line: start }, end: { line: end } } });

test("a node that overlaps a check gets the check colour even when it also overlaps a field", () => {
  assert.equal(markOf(tree(4, 8), [block("field", 4, 4), block("check", 6, 7)]), "check");
});

test("a node that overlaps only a field gets the declaration colour", () => {
  assert.equal(markOf(tree(4, 4), [block("field", 4, 4)]), "declare");
});

test("a node that overlaps only a title gets the other colour", () => {
  assert.equal(markOf(tree(1, 1), [block("title", 1, 1)]), "other");
});

test("a node that overlaps only prose, or nothing, gets no colour", () => {
  assert.equal(markOf(tree(2, 3), [block("prose", 2, 3)]), null);
  assert.equal(markOf(tree(9, 9), [block("check", 1, 2)]), null);
  assert.equal(markOf({}, [block("check", 1, 2)]), null);
});

test("a count says one thing or several things", () => {
  assert.equal(plural(1, "check"), "1 check");
  assert.equal(plural(0, "check"), "0 checks");
  assert.equal(plural(4, "problem"), "4 problems");
});

test("a problem on a line no block covers still gets a row at that line", () => {
  const rows = layoutRows({ blocks: [{ kind: "check", name: "a", startLine: 1, endLine: 2 }], problems: [{ line: 4, message: "a check needs a bold label" }] }, "x\ny\n\nz");
  assert.deepEqual(rows.at(-1), { top: 4, height: 1, kind: "problem", head: [], below: [], problems: ["a check needs a bold label"] });
  assert.equal(rows.length, 2);
});

test("a check's row shows what the compiler read, not the source again", () => {
  const result = {
    policy: { requirements: { cake: { checks: {
      nut_free: { description: "No nuts", assert: "allergens does not contain \"nuts\"" },
      made: { description: "Says how", any_of: { recipe: ["a is 1", "b is 2"] } },
    } } } },
    problems: [],
    blocks: [
      block("requirement", 1, 1, "cake"),
      block("check", 2, 3, "nut_free"),
      block("check", 4, 6, "made"),
      block("option", 5, 6, "recipe"),
    ],
  };
  const rows = layoutRows(result, "");
  assert.deepEqual(rows[1].head, [{ kind: "name", text: "nut_free" }, { kind: "said", text: "No nuts" }]);
  assert.deepEqual(rows[1].below, [{ kind: "sentence", text: "allergens does not contain \"nuts\"" }]);
  assert.deepEqual(rows[2].head, [{ kind: "name", text: "made" }, { kind: "said", text: "Says how" }]);
  assert.deepEqual(rows[2].below, []);
  assert.deepEqual(rows[3].below, [{ kind: "sentence", text: "a is 1" }, { kind: "sentence", text: "b is 2" }]);
});

test("a check's row falls back to its source line when the policy has problems", () => {
  const rows = layoutRows({ policy: null, problems: [], blocks: [block("requirement", 1, 1, "cake"), block("check", 2, 3, "a")] }, "### Cake\n- **A**: x\n  `y`");
  assert.deepEqual(rows[1].head, [{ kind: "name", text: "a" }]);
  assert.deepEqual(rows[1].below, [{ kind: "source", text: "- **A**: x" }]);
});

test("a one-line option shows its sentence on the same line as its name", () => {
  const result = {
    policy: { requirements: { r: { checks: { c: { any_of: { declared: "some ids is in $params.allowed", known: ["a is 1", "b is 2"] } } } } } },
    problems: [],
    blocks: [block("requirement", 1, 1, "r"), block("check", 2, 5, "c"), block("option", 3, 3, "declared"), block("option", 4, 5, "known")],
  };
  const rows = layoutRows(result, "");
  assert.deepEqual(rows[2].head, [{ kind: "name", text: "declared" }, { kind: "sentence", text: "some ids is in $params.allowed" }]);
  assert.deepEqual(rows[2].below, []);
});

test("a field's row shows its value as the compiler read it", () => {
  const result = {
    policy: { subjects: { component: { from: "components", identified_by: "name" } }, requirements: { r: { subject: "component", min_subjects: 0, checks: {} } } },
    problems: [],
    blocks: [
      block("subject", 1, 3, "component"),
      block("field", 2, 2, "from"),
      block("field", 3, 3, "identified by"),
      block("requirement", 4, 6, "r"),
      block("field", 5, 5, "subject"),
      block("field", 6, 6, "min subjects"),
    ],
  };
  const heads = layoutRows(result, "").filter((r) => r.kind === "field").map((r) => r.head);
  assert.deepEqual(heads, [
    [{ kind: "name", text: "from" }, { kind: "value", text: "components" }],
    [{ kind: "name", text: "identified by" }, { kind: "value", text: "name" }],
    [{ kind: "name", text: "subject" }, { kind: "value", text: "component" }],
    [{ kind: "name", text: "min subjects" }, { kind: "value", text: "0" }],
  ]);
});

test("the title's row shows the heading's text without the Markdown marks", () => {
  const tree = { children: [{ type: "heading", depth: 1, position: { start: { line: 1 } }, children: [{ type: "text", value: "Component " }, { type: "inlineCode", value: "licences" }] }] };
  const rows = layoutRows({ policy: null, problems: [], blocks: [block("title", 1, 1)] }, "# Component `licences`", tree);
  assert.deepEqual(rows[0].head, [{ kind: "name", text: "Component licences" }]);
});

test("a description's row shows every line of its paragraphs, blank lines included", () => {
  const rows = layoutRows({ policy: { description: "One two.\n\nThree." }, problems: [], blocks: [block("title", 1, 1), block("description", 3, 6)] }, "# T\n\nOne\ntwo.\n\nThree.\n");
  assert.deepEqual(rows[1].head, [{ kind: "source", text: "One" }]);
  assert.deepEqual(rows[1].below, [{ kind: "source", text: "two." }, { kind: "source", text: "\u00a0" }, { kind: "source", text: "Three." }]);
});

test("a Checks: row counts the checks in the list after it, options aside", () => {
  const blocks = [block("requirement", 1, 9, "r"), block("checks", 2, 2), block("check", 4, 6, "a"), block("option", 5, 6, "o"), block("check", 7, 7, "b"), block("checks", 9, 9)];
  const rows = layoutRows({ policy: null, problems: [], blocks }, "");
  assert.deepEqual(rows.filter((r) => r.kind === "checks").map((r) => r.head), [[{ kind: "name", text: "2 checks" }], [{ kind: "name", text: "0 checks" }]]);
});

test("the front matter's row shows the spec version the policy reads", () => {
  const rows = layoutRows({ policy: { ergo_spec: "v0.2" }, problems: [], blocks: [block("front matter", 1, 3)] }, "---\nergo_spec: v0.2\n---");
  assert.deepEqual(rows[0].head, [{ kind: "name", text: "ergo_spec" }, { kind: "value", text: "v0.2" }]);
});

test("a list that starts with a check is a check list, even inside a requirement that starts on the same line", () => {
  assert.equal(kindAt(tree(6, 9), [block("requirement", 6, 12), block("check", 6, 7)]), "check");
});

test("a list of options is an option list, not a check list", () => {
  assert.equal(kindAt(tree(7, 8), [block("check", 6, 8), block("option", 7, 7)]), "option");
});

test("the Checks paragraph and a field list are told apart from prose", () => {
  assert.equal(kindAt(tree(5, 5), [block("checks", 5, 5)]), "checks");
  assert.equal(kindAt(tree(3, 4), [block("field", 3, 3), block("field", 4, 4)]), "field");
  assert.equal(kindAt(tree(3, 4), [block("prose", 3, 4)]), null);
  assert.equal(kindAt({}, [block("check", 1, 2)]), null);
});

test("each ### heading groups what follows it up to the next heading of level 3 or above", () => {
  const h = (depth) => ({ type: "heading", depth });
  const p = () => ({ type: "paragraph" });
  const [title, intro, section, a, a1, h4, a2, b, b1] = [h(1), p(), h(2), h(3), p(), h(4), p(), h(3), p()];
  assert.deepEqual(docGroups([title, intro, section, a, a1, h4, a2, b, b1]), [
    title,
    intro,
    section,
    { heading: a, nodes: [a, a1, h4, a2] },
    { heading: b, nodes: [b, b1] },
  ]);
});

test("a level 2 heading ends the group before it", () => {
  const a = { type: "heading", depth: 3 };
  const two = { type: "heading", depth: 2 };
  const after = { type: "paragraph" };
  assert.deepEqual(docGroups([a, two, after]), [{ heading: a, nodes: [a] }, two, after]);
});

test("the counts at the top are the requirements and checks of the policy", () => {
  const policy = { requirements: { a: { checks: { x: "x is 1", y: "y is 1" } }, b: {}, c: { checks: { z: "z is 1" } } } };
  assert.deepEqual(policyCounts(policy), { requirements: 3, checks: 3 });
});

test("a policy that isn't read, or has odd requirements, counts nothing it can't see", () => {
  assert.deepEqual(policyCounts(null), { requirements: 0, checks: 0 });
  assert.deepEqual(policyCounts({ requirements: "x" }), { requirements: 0, checks: 0 });
  assert.deepEqual(policyCounts({ requirements: { a: null, b: { checks: [1] } } }), { requirements: 2, checks: 0 });
});

test("the notice after trying other inputs says there are no findings only when every example passed and none is missing", () => {
  const found = (summary) => ({ findings: [], summary: { examples: 2, passed: 2, failed: 0, missing: 0, findings: 0, ...summary } });
  assert.equal(varyNotice(found({})), "No findings: the examples held on every other input.");
  assert.match(varyNotice(found({ missing: 1 })), /every example passes and none is missing/);
  assert.match(varyNotice(found({ failed: 1, passed: 1 })), /every example passes and none is missing/);
  assert.match(varyNotice(found({ refused: 1, passed: 1 })), /every example passes and none is missing/);
  assert.equal(varyNotice(found({ passed: 0, not_run: 2 })), null);
  assert.equal(varyNotice({ findings: [{ text: "x", changes: [] }], summary: { examples: 1, passed: 1, failed: 0, missing: 0, findings: 1 } }), null);
});

test("other inputs are offered unless the first run says not run, because they can't say more than it does", () => {
  const found = (summary) => ({ findings: [], summary: { examples: 2, passed: 2, failed: 0, missing: 0, findings: 0, ...summary } });
  assert.equal(canVary(found({})), true);
  assert.equal(canVary(found({ passed: 0, not_run: 0, failed: 2 })), true);
  assert.equal(canVary(found({ passed: 0, not_run: 2 })), false);
});

test("a run that settles stores its result when its key is still the current run", () => {
  const state = startRun("rust\nyaml");
  assert.deepEqual(state, { key: "rust\nyaml", running: true, found: null, message: null });
  assert.deepEqual(settled(state, "rust\nyaml", { found: { summary: 1 } }), { key: "rust\nyaml", running: false, found: { summary: 1 }, message: null });
  assert.deepEqual(settled(state, "rust\nyaml", { message: "bad" }), { key: "rust\nyaml", running: false, found: null, message: "bad" });
});

test("a run that settles after typing or an engine switch started another run stores nothing", () => {
  const state = startRun("opa\nnew yaml");
  assert.equal(settled(state, "opa\nold yaml", { found: { summary: 1 } }), state);
  assert.equal(settled(state, "rust\nnew yaml", { message: "bad" }), state);
});

test("a run that settles twice keeps its first result", () => {
  const done = settled(startRun("k"), "k", { found: 1 });
  assert.equal(settled(done, "k", { found: 2 }), done);
});

test("a run that was stopped leaves no result and no run, so the next one can start", () => {
  const stopped = settled(startRun("k"), "k", { aborted: true });
  assert.deepEqual(stopped, { key: null, running: false, found: null, message: null });
  assert.equal(needsRun(stopped, "k"), true);
});

test("a run is needed when no run or result has the current key", () => {
  assert.equal(needsRun({ key: null }, "k"), true);
  assert.equal(needsRun(startRun("k"), "k"), false);
  assert.equal(needsRun(settled(startRun("k"), "k", { found: 1 }), "k"), false);
  assert.equal(needsRun(startRun("old"), "k"), true);
});

test("the running text says the examples are checked, or how many other inputs were tried", () => {
  assert.equal(runningText("none", null), "Checking the examples...");
  assert.equal(runningText("read", null), "Trying other inputs...");
  assert.equal(runningText("read", { done: 120, total: 450 }), "Trying other inputs... 120 of 450");
});

test("choosePool runs the jobs on this thread with a notice when the browser can't start a worker", async () => {
  const onThread = { size: 1, run: async (job) => ({ on: "thread", job }) };
  const chosen = choosePool(
    () => {
      throw new Error("SecurityError");
    },
    () => onThread,
  );
  assert.deepEqual(await chosen.pool.run({ type: "report" }), { on: "thread", job: { type: "report" } });
  assert.equal(chosen.notice(), NO_WORKERS);
  assert.equal(NO_WORKERS, "This browser couldn't start background workers, so the page may pause while it checks the examples.");
});

const ticks = async () => {
  for (let i = 0; i < 3; i++) await Promise.resolve();
};

test("choosePool runs the jobs on the worker it started, and on a new worker after one fails", async () => {
  const started = [];
  const makeWorker = () => {
    const worker = { posted: [], terminated: false, postMessage: (m) => worker.posted.push(m), terminate: () => (worker.terminated = true) };
    started.push(worker);
    return worker;
  };
  const chosen = choosePool(makeWorker, () => assert.fail("a worker started"));
  assert.equal(chosen.notice(), null);
  assert.equal(started.length, 1);
  const first = chosen.pool.run({ type: "outcome" });
  await ticks();
  assert.equal(started.length, 1);
  assert.deepEqual(started[0].posted, [{ id: 1, job: { type: "outcome" } }]);
  started[0].onmessage({ data: { id: 1, ok: true, value: "lines" } });
  assert.equal(await first, "lines");
  const second = chosen.pool.run({ type: "outcome" });
  await ticks();
  started[0].onerror();
  await assert.rejects(second, { kind: "worker" });
  assert.equal(started[0].terminated, true);
  chosen.pool.run({ type: "outcome" });
  await ticks();
  assert.equal(started.length, 2);
  assert.deepEqual(started[1].posted, [{ id: 3, job: { type: "outcome" } }]);
});

test("choosePool starts as many workers as its size, and sends each one the first message before any job", async () => {
  const started = [];
  const makeWorker = () => {
    const worker = { posted: [], postMessage: (m) => worker.posted.push(m), terminate: () => {} };
    started.push(worker);
    return worker;
  };
  const chosen = choosePool(makeWorker, () => assert.fail("on this thread"), () => {}, { size: 2, first: Promise.resolve({ wasm: "modules" }) });
  assert.equal(chosen.pool.size, 2);
  assert.equal(started.length, 2);
  chosen.pool.run({ type: "report" });
  chosen.pool.run({ type: "outcome" });
  await ticks();
  assert.deepEqual(started.map((one) => one.posted), [
    [{ wasm: "modules" }, { id: 1, job: { type: "report" } }],
    [{ wasm: "modules" }, { id: 2, job: { type: "outcome" } }],
  ]);
});

const fakeWorkers = () => {
  const started = [];
  const makeWorker = () => {
    const worker = { posted: [], terminated: false, postMessage: (m) => worker.posted.push(m), terminate: () => (worker.terminated = true) };
    started.push(worker);
    return worker;
  };
  return { started, makeWorker };
};

const thread = { size: 1, run: async (job) => ({ on: "thread", job }) };

test("choosePool runs the job on this thread with the notice when the worker fails before its first answer, as a blocked worker does", async () => {
  const { started, makeWorker } = fakeWorkers();
  const chosen = choosePool(makeWorker, () => thread);
  const job = chosen.pool.run({ type: "report" });
  await ticks();
  started[0].onerror();
  assert.deepEqual(await job, { on: "thread", job: { type: "report" } });
  assert.equal(chosen.notice(), NO_WORKERS);
  assert.deepEqual(await chosen.pool.run({ type: "outcome" }), { on: "thread", job: { type: "outcome" } });
  assert.equal(started.length, 1);
});

test("choosePool falls back to this thread when the worker fails while idle before it ever answered", async () => {
  const { started, makeWorker } = fakeWorkers();
  const chosen = choosePool(makeWorker, () => thread);
  started[0].onerror();
  const job = chosen.pool.run({ type: "report" });
  await ticks();
  started[1].onerror();
  assert.deepEqual(await job, { on: "thread", job: { type: "report" } });
  assert.equal(chosen.notice(), NO_WORKERS);
});

test("choosePool keeps the worker after it answered once, so a later failure is a failed run and not a fallback", async () => {
  const { started, makeWorker } = fakeWorkers();
  const chosen = choosePool(makeWorker, () => assert.fail("fell back"));
  const first = chosen.pool.run({ type: "report" });
  await ticks();
  started[0].onmessage({ data: { id: 1, ok: true, value: "made" } });
  assert.equal(await first, "made");
  const second = chosen.pool.run({ type: "report" });
  await ticks();
  started[0].onerror();
  await assert.rejects(second, { kind: "worker", message: WORKER_FAILED });
  assert.equal(chosen.notice(), null);
});

test("a run that failed because its worker did can be tried again, which clears its result so the same text runs again", () => {
  const failed = settled(startRun("k"), "k", { message: WORKER_FAILED });
  assert.equal(canRetry(failed), true);
  assert.equal(needsRun(IDLE, "k"), true);
  assert.equal(canRetry(settled(startRun("k"), "k", { message: "The examples are written wrong: x" })), false);
  assert.equal(canRetry(startRun("k")), false);
});

test("a report whose worker failed settles as a failed run, so Try again shows and runs the same key again", () => {
  const failed = settled(startRun("k"), "k", reportOutcome({ message: WORKER_FAILED }));
  assert.equal(canRetry(failed), true);
  assert.equal(needsRun(IDLE, "k"), true);
  const linesFailed = settled(startRun("k"), "k", reportOutcome({ report: { ok: true }, ms: 3, lines: { message: WORKER_FAILED } }));
  assert.equal(canRetry(linesFailed), true);
});

test("a report that was made, or refused for another reason, settles as found and offers no Try again", () => {
  const made = { report: { ok: true }, ms: 3, lines: { text: "- x" } };
  assert.deepEqual(reportOutcome(made), { found: made });
  const refused = { message: "The input isn't valid JSON." };
  assert.deepEqual(reportOutcome(refused), { found: refused });
  assert.equal(canRetry(settled(startRun("k"), "k", reportOutcome(refused))), false);
});

test("a run is stale, and must be stopped, when it is still running for text or an engine that has since changed", () => {
  assert.equal(stale(startRun("old"), "new"), true);
  assert.equal(stale(startRun("new"), "new"), false);
  assert.equal(stale(settled(startRun("old"), "old", { found: 1 }), "new"), false);
  assert.equal(stale(IDLE, "new"), false);
});

const takenYaml = "checks:\n  - name: one\n    subjects: input.a\n    check: it is 2\n";

test("Add as example refuses, and leaves the YAML as it is now, when the YAML changed while the report was being built", () => {
  const taken = { yaml: takenYaml, inputText: '{"a": 2}', paramsText: "{}" };
  const edited = takenYaml.replace("is 2", "is 3");
  assert.deepEqual(exampleFor(taken, edited, "- x"), { ok: false, message: "The YAML changed while the example was being made, so it wasn't added. Click Add as example again." });
});

test("Add as example adds the taken input, params and outcome lines to the YAML when it hasn't changed", () => {
  const taken = { yaml: takenYaml, inputText: '{"a": 2}', paramsText: "{}" };
  const added = exampleFor(taken, takenYaml, "- x");
  assert.equal(added.ok, true);
  assert.equal(added.name, "example 1");
  assert.match(added.yaml, /check: it is 2\ntests:\n  examples:\n    - name: example 1\n      input:\n        a: 2\n      outcome:\n        - x\n/);
});

test("choosePool tells the page once when the jobs move to this thread, so a view drawn before it can show the notice", async () => {
  const { started, makeWorker } = fakeWorkers();
  const moved = [];
  const chosen = choosePool(makeWorker, () => thread, () => moved.push(chosen.notice()));
  const job = chosen.pool.run({ type: "report" });
  await ticks();
  started[0].onerror();
  await job;
  await chosen.pool.run({ type: "outcome" });
  assert.deepEqual(moved, [NO_WORKERS]);
});

test("choosePool fails a job whose message the worker can't take with one plain message, and the next job reaches a fresh worker", async () => {
  for (const first of [undefined, Promise.resolve({ wasm: "modules" })]) {
    const started = [];
    const makeWorker = () => {
      const worker = { posted: [], terminated: false, terminate: () => (worker.terminated = true) };
      worker.postMessage = (message) => {
        if (message.job?.clone === false) throw new Error("could not be cloned");
        worker.posted.push(message);
      };
      started.push(worker);
      return worker;
    };
    const chosen = choosePool(makeWorker, () => assert.fail("fell back"), () => {}, { first });
    const made = chosen.pool.run({ type: "report" });
    await ticks();
    started[0].onmessage({ data: { id: 1, ok: true, value: "made" } });
    assert.equal(await made, "made");
    const failing = chosen.pool.run({ type: "report", clone: false });
    const waited = new Promise((resolve) => setTimeout(() => resolve("pending"), 20));
    assert.deepEqual(await Promise.race([failing.then(() => "resolved", (e) => [e.kind, e.message]), waited]), ["worker", WORKER_FAILED]);
    assert.equal(started[0].terminated, true);
    const after = chosen.pool.run({ type: "report" });
    await ticks();
    const last = started.at(-1);
    last.onmessage({ data: { id: last.posted.at(-1).id, ok: true, value: "again" } });
    assert.equal(await after, "again");
  }
});
