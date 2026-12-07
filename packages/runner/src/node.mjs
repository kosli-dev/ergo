import { Worker } from "node:worker_threads";
import { availableParallelism } from "node:os";
import { makePool, poolSize } from "./pool.mjs";
import { compileWasm } from "./load.mjs";

/**
 * Gives a `spawn` for `makePool` that starts a Node worker thread running `worker-node.mjs`. `workerData` is `{wasm, glue}`: `wasm` holds the bytes of `opaWasm` and `rustWasm`, as `loadEngines` takes them, and `glue` the URLs of the modules that run them, `opa` and `rust`. The worker keeps Node running while a job is out, and not while it waits for one, so a script ends when its last answer comes back.
 *
 * @example
 * const pool = makePool(nodeSpawn({ wasm: { opaWasm, rustWasm }, glue: { opa: opaUrl, rust: rustUrl } }));
 */
export const nodeSpawn = (workerData) => (onMessage, onError) => {
  const worker = new Worker(new URL("./worker-node.mjs", import.meta.url), { workerData });
  worker.on("message", (reply) => {
    worker.unref();
    onMessage(reply);
  });
  worker.on("error", onError);
  worker.on("exit", onError);
  worker.unref();
  return {
    post: (message) => {
      worker.ref();
      worker.postMessage(message);
    },
    terminate: () => worker.terminate(),
  };
};

/** Resolves to a pool from `makePool`, with as many Node worker threads from `nodeSpawn` as `poolSize` gives for this machine. `workerData` is what `nodeSpawn` takes, and this compiles its Wasm once with `compileWasm`, so each worker, and each worker that replaces one, gets the compiled modules and never compiles them again. */
export const nodePool = async ({ wasm, glue }) => makePool(nodeSpawn({ wasm: await compileWasm(wasm), glue }), poolSize(availableParallelism()));
