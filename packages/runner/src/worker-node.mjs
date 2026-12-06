import { parentPort, workerData } from "node:worker_threads";
import { loadEngines } from "./load.mjs";
import { serve } from "./worker.mjs";

const { wasm, glue } = workerData;
const [opa, rust] = await Promise.all([import(glue.opa), import(glue.rust)]);
const engines = loadEngines(wasm, { opa: opa.default ?? opa, rust, sentences: {} });

serve(
  engines,
  (onMessage) => parentPort.on("message", onMessage),
  (message) => parentPort.postMessage(message),
);
