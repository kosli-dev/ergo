import test from "node:test";
import assert from "node:assert/strict";
import { examples, handle, answer, serve, serveFirst, makePool, inThreadPool, poolSize, WORKER_FAILED } from "../src/index.mjs";
import { nextChunk } from "../src/examples.mjs";

const fakeSpawn = (respond) => {
  const workers = [];
  const spawn = (onMessage, onError) => {
    const one = { posted: [], terminated: false, onMessage, onError };
    one.post = (message) => {
      one.posted.push(message);
      respond(message, one);
    };
    one.terminate = () => {
      one.terminated = true;
    };
    workers.push(one);
    return one;
  };
  return { spawn, workers };
};

const reply = (one, message, value) => queueMicrotask(() => one.onMessage({ id: message.id, ok: true, value }));

const policy = { tests: {} };

const firstOf = (total) => ({ firstText: "[]", total, engine: null });

test("an aborted run rejects as aborted, terminates the busy worker and gives no progress after the abort", async () => {
  const controller = new AbortController();
  const { spawn, workers } = fakeSpawn((message, one) => {
    const { job } = message;
    if (job.type === "first") return reply(one, message, firstOf(3));
    if (job.type === "parts") return reply(one, message, { partsText: "[]", engine: null });
    if (job.from === 0) return reply(one, message, { total: 3, findings: [{ text: "t", changes: [] }], bytes: 10 });
    queueMicrotask(() => controller.abort());
  });
  const progress = [];
  await assert.rejects(
    examples(makePool(spawn), policy, undefined, { engine: "rust", chunk: 1, signal: controller.signal, onProgress: (one) => progress.push(one) }),
    (e) => e.kind === "aborted",
  );
  assert.deepEqual(progress, [{ done: 1, total: 3 }]);
  assert.equal(workers.length, 1);
  assert.equal(workers[0].terminated, true);
});

test("after an abort the next job starts a fresh worker", async () => {
  const controller = new AbortController();
  const { spawn, workers } = fakeSpawn((message, one) => {
    if (message.job.hold) return queueMicrotask(() => controller.abort());
    reply(one, message, "done");
  });
  const pool = makePool(spawn);
  await assert.rejects(pool.run({ hold: true }, controller.signal), (e) => e.kind === "aborted");
  assert.equal(await pool.run({}), "done");
  assert.equal(workers.length, 2);
  assert.equal(workers[0].terminated, true);
  assert.equal(workers[1].terminated, false);
});

test("a job whose signal already aborted never reaches the worker", async () => {
  const { spawn, workers } = fakeSpawn(() => assert.fail("posted"));
  await assert.rejects(makePool(spawn).run({}, AbortSignal.abort()), (e) => e.kind === "aborted");
  assert.ok(workers.every((one) => one.posted.length === 0));
});

test("the pool starts its worker at once, so an error before the first job is heard", () => {
  const { spawn, workers } = fakeSpawn(() => {});
  makePool(spawn);
  assert.equal(workers.length, 1);
});

test("a worker that dies while idle is replaced before the next job, which gets its answer", async () => {
  const { spawn, workers } = fakeSpawn((message, one) => reply(one, message, "done"));
  const pool = makePool(spawn);
  workers[0].onError(new Error("gone"));
  assert.equal(workers[0].terminated, true);
  assert.equal(await pool.run({}), "done");
  assert.equal(workers.length, 2);
  assert.deepEqual(workers[0].posted, []);
});

test("a worker that can't be started again fails the job with one plain message", async () => {
  let started = 0;
  const spawn = (onMessage, onError) => {
    started += 1;
    if (started > 1) throw new Error("blocked");
    return { post: () => queueMicrotask(() => onError(new Error("gone"))), terminate: () => {} };
  };
  const pool = makePool(spawn);
  await assert.rejects(pool.run({}), (e) => e.kind === "worker" && e.message === WORKER_FAILED);
  await assert.rejects(pool.run({}), (e) => e.kind === "worker" && e.message === WORKER_FAILED);
});

test("a job aborted while it waits in the queue rejects at once, before the job ahead ends", async () => {
  let release;
  const { spawn } = fakeSpawn((message, one) => {
    if (message.job.hold) release = () => reply(one, message, "held");
    else reply(one, message, "next");
  });
  const pool = makePool(spawn);
  const ahead = pool.run({ hold: true });
  const controller = new AbortController();
  const queued = pool.run({}, controller.signal);
  controller.abort();
  const waited = new Promise((resolve) => setTimeout(() => resolve("waiting"), 20));
  const first = await Promise.race([queued.then(() => "resolved", (e) => e.kind), waited]);
  assert.equal(first, "aborted");
  release();
  assert.equal(await ahead, "held");
  assert.equal(await pool.run({}), "next");
});

test("an answer the page can't read rejects the whole run and replaces the worker", async () => {
  for (const bad of [null, { id: 99, ok: true, value: 1 }, { ok: true }, { ok: false }, { ok: "yes", value: 1 }]) {
    const { spawn, workers } = fakeSpawn((message, one) => {
      if (workers.length > 1) return reply(one, message, firstOf(0));
      queueMicrotask(() => one.onMessage(bad && { id: message.id, ...bad }));
    });
    const pool = makePool(spawn);
    await assert.rejects(examples(pool, policy, undefined, { engine: "rust" }), (e) => e.kind === "worker" && e.message === WORKER_FAILED, JSON.stringify(bad));
    assert.equal(workers[0].terminated, true);
    assert.equal(await pool.run({}).then((value) => value.total), 0);
  }
});

test("a worker that crashes rejects the run with one plain message and is replaced", async () => {
  const { spawn, workers } = fakeSpawn((message, one) => queueMicrotask(() => one.onError(new Error("unreachable"))));
  await assert.rejects(examples(makePool(spawn), policy, undefined, { engine: "rust" }), (e) => e.kind === "worker" && e.message === WORKER_FAILED);
  assert.equal(workers[0].terminated, true);
});

test("an engine error keeps its kind and the worker, but a panic replaces the worker", async () => {
  const { spawn, workers } = fakeSpawn((message, one) => queueMicrotask(() => one.onMessage({ id: message.id, ok: false, message: "boom", kind: message.job.kind, stopped: message.job.stopped })));
  const pool = makePool(spawn);
  await assert.rejects(pool.run({ kind: "engine", stopped: false }), (e) => e.kind === "engine" && e.message === "boom" && e.stopped === false);
  assert.equal(workers[0].terminated, false);
  await assert.rejects(pool.run({ stopped: true }), (e) => e.kind === null && e.stopped === true);
  assert.equal(workers[0].terminated, true);
});

test("a message from a worker that was replaced is ignored", async () => {
  const { spawn, workers } = fakeSpawn((message, one) => {
    if (workers.length === 1) return queueMicrotask(() => one.onError(new Error("gone")));
    reply(one, message, "fresh");
  });
  const pool = makePool(spawn);
  await assert.rejects(pool.run({}));
  assert.equal(await pool.run({}), "fresh");
  workers[0].onMessage({ id: 2, ok: true, value: "stale" });
  workers[0].onError(new Error("stale"));
  assert.equal(workers[1].terminated, false);
});

test("the pool on this thread stops between jobs when the run is aborted", async () => {
  const pool = inThreadPool((job) => job.n * 2);
  assert.equal(await pool.run({ n: 2 }), 4);
  await assert.rejects(pool.run({ n: 2 }, AbortSignal.abort()), (e) => e.kind === "aborted");
});

test("a chunk answer of the wrong shape fails the run, never counts as no findings", async () => {
  for (const chunk of [{ total: 2, findings: [], bytes: 0 }, { total: 1, findings: [{}], bytes: -1 }, null]) {
    const pool = inThreadPool((job) => (job.type === "first" ? firstOf(1) : chunk));
    await assert.rejects(examples(pool, policy, undefined, { engine: "rust" }), (e) => e.kind === "checker");
  }
  const noFirst = inThreadPool(() => ({ firstText: 1 }));
  await assert.rejects(examples(noFirst, policy, undefined, { engine: "rust" }), (e) => e.kind === "checker");
  const noParts = inThreadPool((job) => (job.type === "first" ? firstOf(0) : null));
  await assert.rejects(examples(noParts, policy, undefined, { engine: "rust" }), (e) => e.kind === "checker");
});

const engines = {
  runners: { rust: (inputText, policyValue, paramsText) => ({ inputText, policyValue, paramsText }), opa: () => undefined },
  timers: { rust: { ms: 3 } },
  testers: {},
  errors: { opa: "The Rego engine didn't load: no." },
  checker: { outcome: (reportText, policyText) => `${reportText} ${policyText}` },
};

test("handle builds a report with its time, and says when the engine isn't there", () => {
  assert.deepEqual(handle({ type: "report", engine: "rust", policy: 1, inputText: "{}", paramsText: "[]" }, engines), { report: { inputText: "{}", policyValue: 1, paramsText: "[]" }, ms: 3 });
  assert.deepEqual(handle({ type: "report", engine: "opa" }, { ...engines, timers: {} }), { report: null, ms: null });
  assert.throws(() => handle({ type: "report", engine: "rust" }, { ...engines, runners: {} }), (e) => e.kind === "failed" && e.message === "The Rust engine is still loading.");
  assert.throws(() => handle({ type: "first", engine: "opa" }, engines), (e) => e.kind === "failed" && e.message === "The Rego engine didn't load: no.");
  assert.throws(() => handle({ type: "first", engine: "rust" }, engines), (e) => e.kind === "failed" && e.message === "The Rust engine is still loading.");
});

test("handle writes outcome lines and refuses a job it doesn't know", () => {
  assert.equal(handle({ type: "outcome", report: { a: 1 }, policy: {} }, engines), '{"a":1} {}');
  for (const type of ["toString", "nope", undefined]) assert.throws(() => handle({ type }, engines), (e) => e.kind === "worker");
  assert.throws(() => handle(null, engines), (e) => e.kind === "worker");
});

test("answer wraps what handle gives or throws, with the error's kind and whether the engine stopped", () => {
  assert.deepEqual(answer({ id: 1, job: { type: "outcome", report: 1, policy: 2 } }, engines), { id: 1, ok: true, value: "1 2" });
  assert.deepEqual(answer({ id: 2, job: { type: "nope" } }, engines), { id: 2, ok: false, message: "The worker can't do a job of type nope.", kind: "worker", stopped: false });
  const throwing = { ...engines, checker: { outcome: () => { throw "plain"; } } };
  assert.deepEqual(answer({ id: 3, job: { type: "outcome" } }, throwing), { id: 3, ok: false, message: "plain", kind: "outcome", stopped: false });
  const stopping = { ...engines, runners: { rust: () => { throw Object.assign(new Error("stopped"), { stopped: true }); } } };
  assert.deepEqual(answer({ id: 4, job: { type: "report", engine: "rust" } }, stopping), { id: 4, ok: false, message: "stopped", kind: null, stopped: true });
});

test("serve answers each message once the engines are ready", async () => {
  let ready;
  const posted = [];
  let listener;
  serve({ ...engines, ready: new Promise((resolve) => (ready = resolve)) }, (listen) => (listener = listen), (one) => posted.push(one));
  const done = listener({ id: 7, job: { type: "outcome", report: 1, policy: 2 } });
  assert.deepEqual(posted, []);
  ready();
  await done;
  assert.deepEqual(posted, [{ id: 7, ok: true, value: "1 2" }]);
});

test("serveFirst loads the engines from the Wasm in the first message and answers each message after it", async () => {
  const loadedWith = [];
  const posted = [];
  let listener;
  serveFirst(
    (wasm) => {
      loadedWith.push(wasm);
      return { ...engines, ready: Promise.resolve() };
    },
    (listen) => (listener = listen),
    (one) => posted.push(one),
  );
  await listener({ wasm: { rustWasm: "bytes" } });
  assert.deepEqual(loadedWith, [{ rustWasm: "bytes" }]);
  assert.deepEqual(posted, []);
  await listener({ id: 1, job: { type: "outcome", report: 1, policy: 2 } });
  await listener({ id: 2, job: { type: "outcome", report: 3, policy: 4 } });
  assert.equal(loadedWith.length, 1);
  assert.deepEqual(posted, [
    { id: 1, ok: true, value: "1 2" },
    { id: 2, ok: true, value: "3 4" },
  ]);
});

test("the next chunk takes as many changes as fit in about 300 ms of the last chunk's work, at most four times as many, and at least one", () => {
  assert.equal(nextChunk({ count: 32, ms: 100, bytes: 3200 }), 96);
  assert.equal(nextChunk({ count: 200, ms: 600, bytes: 3200 }), 100);
  assert.equal(nextChunk({ count: 32, ms: 0, bytes: 3200 }), 128);
  assert.equal(nextChunk({ count: 3, ms: 5000, bytes: 30 }), 1);
});

test("the next chunk never holds more than 16 MB of findings, and keeps its size when the last chunk gave no time", () => {
  const mb = 1024 * 1024;
  assert.equal(nextChunk({ count: 10, ms: 10, bytes: 10 * 8 * mb }), 2);
  assert.equal(nextChunk({ count: 10, ms: 10, bytes: 10 * 32 * mb }), 1);
  assert.equal(nextChunk({ count: 10, ms: undefined, bytes: 100 }), 10);
});

test("examples sizes each chunk from the time the worker took for the one before", async () => {
  const counts = [];
  const { spawn } = fakeSpawn((message, one) => {
    const { job } = message;
    if (job.type === "first") return reply(one, message, firstOf(60));
    if (job.type === "parts") return reply(one, message, { partsText: "[]", engine: null });
    if (job.type === "results") return reply(one, message, { examples: [], missing: [], findings: [], summary: { examples: 0, passed: 0, failed: 0, missing: 0 } });
    counts.push(job.count);
    reply(one, message, { total: 60, findings: Array(job.count).fill(null), bytes: job.count, ms: job.count * 20 });
  });
  await examples(makePool(spawn), policy, undefined, { engine: "rust", chunk: 32 }).catch(() => {});
  assert.deepEqual(counts, [32, 15, 13]);
});

test("a pool has as many workers as the machine runs threads at once, from one to eight", () => {
  assert.deepEqual([0, 1, 3, 8, 16, -2, 2.5, NaN, undefined].map(poolSize), [1, 1, 3, 8, 8, 1, 2, 1, 1]);
});

const runReply = (message, one, total, onChunk) => {
  const { job } = message;
  if (job.type === "first") return reply(one, message, firstOf(total));
  if (job.type === "parts") return reply(one, message, { partsText: "[]", engine: null });
  if (job.type === "results") return reply(one, message, { examples: [], missing: [], findings: [], summary: { examples: 0, passed: 0, failed: 0, missing: 0, findings: 0 } });
  onChunk(message, one);
};

test("a pool of several starts each of its workers at once and runs as many jobs at the same time", async () => {
  const held = [];
  const { spawn, workers } = fakeSpawn((message, one) => held.push(() => reply(one, message, message.job.n)));
  const pool = makePool(spawn, 3);
  assert.equal(pool.size, 3);
  assert.equal(workers.length, 3);
  const jobs = [1, 2, 3].map((n) => pool.run({ n }));
  await null;
  assert.deepEqual(workers.map((one) => one.posted.length), [1, 1, 1]);
  held.forEach((release) => release());
  assert.deepEqual(await Promise.all(jobs), [1, 2, 3]);
});

test("a report goes to a free worker while a chunk holds another", async () => {
  const { spawn, workers } = fakeSpawn((message, one) => !message.job.hold && reply(one, message, "report"));
  const pool = makePool(spawn, 2);
  pool.run({ hold: true });
  const report = pool.run({ type: "report" });
  await null;
  assert.deepEqual(workers.map((one) => one.posted.length), [1, 1]);
  assert.equal(await report, "report");
});

test("a run on a pool of several never puts more than a third of one worker's share of the changes in a chunk", async () => {
  for (const [size, total] of [
    [2, 48],
    [4, 48],
    [8, 25],
    [4, 50],
  ]) {
    const counts = [];
    const { spawn } = fakeSpawn((message, one) =>
      runReply(message, one, total, () => {
        counts.push(message.job.count);
        reply(one, message, { total, findings: Array(message.job.count).fill(null), bytes: message.job.count, ms: 1 });
      }),
    );
    await examples(makePool(spawn, size), policy, undefined, { engine: "rust" });
    assert.ok(counts.every((count) => count <= Math.ceil(total / (3 * size))), `${size}: ${counts}`);
    assert.equal(counts.reduce((a, b) => a + b, 0), total);
  }
});

test("the parts job goes out next to the chunks, and the results job only after both", async () => {
  const held = [];
  const posted = [];
  const { spawn } = fakeSpawn((message, one) => {
    posted.push(message.job.type);
    runReply(message, one, 4, () => held.push(() => reply(one, message, { total: 4, findings: [null], bytes: 1, ms: 1 })));
  });
  const run = examples(makePool(spawn, 2), policy, undefined, { engine: "rust", chunk: 1 });
  await new Promise((resolve) => setTimeout(resolve));
  while (held.length) {
    held.shift()();
    await new Promise((resolve) => setTimeout(resolve));
  }
  await run;
  assert.deepEqual(posted, ["first", "chunk", "chunk", "parts", "chunk", "chunk", "results"]);
});

test("a chunk that fails rejects the whole run and terminates the other busy workers", async () => {
  const { spawn, workers } = fakeSpawn((message, one) =>
    runReply(message, one, 4, () => {
      if (message.job.from === 0) queueMicrotask(() => one.onError(new Error("unreachable")));
    }),
  );
  await assert.rejects(examples(makePool(spawn, 2), policy, undefined, { engine: "rust", chunk: 1 }), (e) => e.kind === "worker" && e.message === WORKER_FAILED);
  assert.ok(workers.length > 2);
  const answered = ["first", "parts", "results"];
  const kept = workers.filter((one) => !one.terminated);
  assert.deepEqual(kept.flatMap((one) => one.posted.map((message) => message.job.type)).filter((type) => !answered.includes(type)), []);
});

test("an abort terminates every busy worker of a pool of several, and the next jobs start fresh workers", async () => {
  const controller = new AbortController();
  const { spawn, workers } = fakeSpawn((message, one) => {
    if (message.job.hold) return;
    reply(one, message, "fresh");
  });
  const pool = makePool(spawn, 2);
  const held = [pool.run({ hold: true }, controller.signal), pool.run({ hold: true }, controller.signal)];
  controller.abort();
  for (const one of held) await assert.rejects(one, (e) => e.kind === "aborted");
  assert.deepEqual(workers.map((one) => one.terminated), [true, true]);
  assert.deepEqual(await Promise.all([pool.run({}), pool.run({})]), ["fresh", "fresh"]);
  assert.equal(workers.length, 4);
});

const browserSignal = () => {
  const listeners = new Set();
  const signal = { aborted: false, addEventListener: (_, f) => listeners.add(f), removeEventListener: (_, f) => listeners.delete(f) };
  const abort = () => {
    signal.aborted = true;
    for (const f of [...listeners]) if (listeners.has(f)) f();
  };
  return { signal, abort };
};

test("an abort never starts a queued job of the same run on a fresh worker, even when the signal skips listeners added while it fires, as a browser does", async () => {
  for (const size of [1, 2, 4, 8]) {
    const { signal, abort } = browserSignal();
    const { spawn, workers } = fakeSpawn(() => {});
    const pool = makePool(spawn, size);
    const held = Array.from({ length: size }, () => pool.run({ hold: true }, signal));
    const queued = pool.run({ queued: true }, signal);
    abort();
    assert.deepEqual(workers.flatMap((one) => one.posted).filter((message) => message.job.queued), [], `${size}`);
    assert.equal(workers.length, size, `${size}`);
    const waited = new Promise((resolve) => setTimeout(() => resolve("pending"), 20));
    assert.equal(await Promise.race([queued.then(() => "resolved", (e) => e.kind), waited]), "aborted", `${size}`);
    for (const one of held) await assert.rejects(one, (e) => e.kind === "aborted");
  }
});

test("a pool whose third worker can't start terminates the two it started before it throws", () => {
  const started = [];
  const spawn = () => {
    if (started.length === 2) throw new Error("blocked");
    const one = { terminated: false, post: () => {}, terminate: () => (one.terminated = true) };
    started.push(one);
    return one;
  };
  assert.throws(() => makePool(spawn, 4), /blocked/);
  assert.deepEqual(started.map((one) => one.terminated), [true, true]);
});
