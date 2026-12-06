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
 * A pool of one worker, made with `spawn(onMessage, onError)`, which starts a worker and gives `{post, terminate}`. The pool starts it at once, so an error while the worker starts is heard, and gives `{size: 1, run(job, signal)}`: `run` posts `{id, job}`, one job at a time, and resolves to the `value` of the answer `{id, ok, value}`, or rejects with an error from `{id, ok: false, message, kind, stopped}`.
 *
 * When `signal` aborts a job that is running, the pool terminates the worker, because a Wasm call can't be stopped half way, and rejects with kind `"aborted"`. A job aborted while it waits for the one ahead rejects at once. When the worker fails, sends an answer that isn't one of these, or says the Rust engine stopped after a panic, the pool rejects with kind `"worker"` (or the panic's error) and terminates it. A worker that fails while it has no job is terminated too. The next job starts a fresh worker, and when that can't start, the job rejects with kind `"worker"`.
 */
export const makePool = (spawn) => {
  let worker = null;
  let ids = 0;
  let queue = Promise.resolve();
  let current = null;
  const drop = (one) => {
    one.terminate();
    if (worker === one) worker = null;
  };
  const start = () => {
    const one = spawn(
      (reply) => one === worker && current?.onMessage(reply),
      () => one === worker && (current ? current.onError() : drop(one)),
    );
    return one;
  };
  worker = start();
  const once = (job, signal) =>
    new Promise((resolve, reject) => {
      if (signal?.aborted) return reject(aborted());
      const id = ++ids;
      let one;
      const end = (settle, value, stop) => {
        signal?.removeEventListener("abort", onAbort);
        current = null;
        if (stop) drop(one);
        settle(value);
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
      try {
        worker ??= start();
      } catch {
        return reject(failed());
      }
      one = worker;
      current = { onMessage, onError: () => end(reject, failed(), true) };
      signal?.addEventListener("abort", onAbort);
      one.post({ id, job });
    });
  const stopped = (signal) =>
    new Promise((resolve, reject) => {
      if (signal.aborted) return reject(aborted());
      signal.addEventListener("abort", () => reject(aborted()), { once: true });
    });
  return {
    size: 1,
    run: (job, signal) => {
      const result = queue.then(() => once(job, signal));
      queue = result.catch(() => {});
      return signal ? Promise.race([result, stopped(signal)]) : result;
    },
  };
};

/** The same port as `makePool`, for a page where no worker could start: `handle(job)` runs on this thread, after a `setTimeout`, so other tasks of the page, like a click or a key, can run between jobs, so jobs go one at a time and an aborted run stops between jobs. */
export const inThreadPool = (handle) => ({
  size: 1,
  run: async (job, signal) => {
    await new Promise((resolve) => setTimeout(resolve));
    if (signal?.aborted) throw aborted();
    return handle(job);
  },
});
