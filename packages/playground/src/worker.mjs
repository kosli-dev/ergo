import opa from "@open-policy-agent/opa-wasm";
import * as rust from "ergo-policy-wasm";
import { loadEngines, serveFirst } from "@kosli/ergo-runner";

serveFirst(
  (wasm) => loadEngines(wasm, { opa, rust, sentences: {} }),
  (onMessage) => (self.onmessage = (event) => onMessage(event.data)),
  (message) => self.postMessage(message),
);
