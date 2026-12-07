import { aborted } from "./examples.mjs";

/** What a run says when its worker failed, crashed or sent an answer the page can't read. */
export const WORKER_FAILED = "The background worker that runs the engines failed, so there is no result. Try again.";

const failed = () => Object.assign(new Error(WORKER_FAILED), { kind: "worker" });

const wellFormed = (reply, id) => reply?.id === id && (reply.ok === true ? "value" in reply : reply.ok === false && typeof reply.message === "string");

const fromReply = (reply) => {
  if (reply.ok) return reply.value;
  throw Object.assign(new Error(reply.message), { kind: reply.kind ?? null, stopped: reply.stopped === true });
};

/**
 * A pool of `size` workers, one when left out, each made with `spawn(onMessage, onError)`, which starts a worker and gives `{post, terminate}`. The pool starts them at once, so an error while a worker starts is heard, and when one can't start it terminates the ones it started and throws. It gives `{size, run(job, signal)}`: `run` posts `{id, job}` to a worker that has no job, or waits in turn for the first one to be free, and resolves to the `value` of the answer `{id, ok, value}`, or rejects with an error from `{id, ok: false, message, kind, stopped}`. A worker does one job at a time.
 *
 * When `signal` aborts a job that is running, the pool terminates its worker, because a Wasm call can't be stopped half way, and rejects with kind `"aborted"`. A job aborted while it waits for a worker rejects at once. When a worker fails, sends an answer that isn't one of these, or says the Rust engine stopped after a panic, the pool rejects with kind `"worker"` (or the panic's error) and terminates it. A worker that fails while it has no job is terminated too. The next job in its place starts a fresh worker, and when that can't start, the job rejects with kind `"worker"`.
 */
export const makePool = (spawn, size = 1) => {
  let ids = 0;
  const waiting = [];
  const drop = (place, one) => {
    one.terminate();
    if (place.worker === one) place.worker = null;
  };
  const start = (place) => {
    const one = spawn(
      (reply) => one === place.worker && place.current?.onMessage(reply),
      () => one === place.worker && (place.current ? place.current.onError() : drop(place, one)),
    );
    return one;
  };
  const places = Array.from({ length: size }, () => ({ worker: null, current: null }));
  try {
    for (const place of places) place.worker = start(place);
  } catch (e) {
    for (const place of places) place.worker?.terminate();
    throw e;
  }
  const begin = (place, { job, signal, resolve, reject }) => {
    if (signal?.aborted) return reject(aborted());
    try {
      place.worker ??= start(place);
    } catch {
      return reject(failed());
    }
    const id = ++ids;
    const one = place.worker;
    const end = (settle, value, stop) => {
      signal?.removeEventListener("abort", onAbort);
      place.current = null;
      if (stop) drop(place, one);
      settle(value);
      next();
    };
    const onAbort = () => end(reject, aborted(), true);
    const onMessage = (reply) => {
      if (!wellFormed(reply, id)) return end(reject, failed(), true);
      try {
        end(resolve, fromReply(reply), false);
      } catch (e) {
        end(reject, e, e.stopped);
      }
    };
    place.current = { onMessage, onError: () => end(reject, failed(), true) };
    signal?.addEventListener("abort", onAbort);
    one.post({ id, job });
  };
  const next = () => {
    for (const place of places) {
      while (!place.current && waiting.length) {
        const task = waiting.shift();
        task.signal?.removeEventListener("abort", task.onQueuedAbort);
        begin(place, task);
      }
    }
  };
  return {
    size,
    run: (job, signal) =>
      new Promise((resolve, reject) => {
        if (signal?.aborted) return reject(aborted());
        const task = { job, signal, resolve, reject };
        task.onQueuedAbort = () => {
          waiting.splice(waiting.indexOf(task), 1);
          reject(aborted());
        };
        signal?.addEventListener("abort", task.onQueuedAbort);
        waiting.push(task);
        next();
      }),
  };
};

/** The number of workers for a pool on a machine that can run `cores` threads at once: `cores`, from one to eight, and one when `cores` isn't a number. */
export const poolSize = (cores) => (Number.isFinite(cores) ? Math.min(8, Math.max(1, Math.floor(cores))) : 1);

/** The same port as `makePool`, for a page where no worker could start: `handle(job)` runs on this thread, after a `setTimeout`, so other tasks of the page, like a click or a key, can run between jobs, so jobs go one at a time and an aborted run stops between jobs. */
export const inThreadPool = (handle) => ({
  size: 1,
  run: async (job, signal) => {
    await new Promise((resolve) => setTimeout(resolve));
    if (signal?.aborted) throw aborted();
    return handle(job);
  },
});
