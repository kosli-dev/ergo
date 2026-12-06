import { readFileSync } from "node:fs";
import { examples, makePool } from "../../src/index.mjs";
import { nodeSpawn } from "../../src/node.mjs";

const [policyText] = process.argv.slice(2);
const rust = new URL("../../../../engines/rust/wasm/pkg/ergo_policy_wasm.js", import.meta.url);
const rustWasm = readFileSync(new URL("../../../../engines/rust/wasm/pkg/ergo_policy_wasm_bg.wasm", import.meta.url));
const pool = makePool(nodeSpawn({ wasm: { opaWasm: new Uint8Array(), rustWasm }, glue: { opa: "@open-policy-agent/opa-wasm", rust: rust.href } }));
const found = await examples(pool, JSON.parse(policyText), undefined, { engine: "rust" });
process.stdout.write(JSON.stringify(found.summary));
