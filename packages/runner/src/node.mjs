import { Worker } from "node:worker_threads";

/**
 * Gives a `spawn` for `makePool` that starts a Node worker thread running `worker-node.mjs`. `workerData` is `{wasm, glue}`: `wasm` holds the bytes of `opaWasm` and `rustWasm`, as `loadEngines` takes them, and `glue` the URLs of the modules that run them, `opa` and `rust`.
 *
 * @example
 * const pool = makePool(nodeSpawn({ wasm: { opaWasm, rustWasm }, glue: { opa: opaUrl, rust: rustUrl } }));
 */
export const nodeSpawn = (workerData) => (onMessage, onError) => {
  const worker = new Worker(new URL("./worker-node.mjs", import.meta.url), { workerData });
  worker.on("message", onMessage);
  worker.on("error", onError);
  worker.unref();
  return { post: (message) => worker.postMessage(message), terminate: () => worker.terminate() };
};
