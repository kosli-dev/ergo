import test from "node:test";
import assert from "node:assert/strict";
import { compile } from "@kosli/ergo-markdown";
import { EMPTY, fromMarkdown, fromYaml } from "../src/twoway.mjs";
import { yamlText } from "../src/lib.mjs";
import { readSample } from "../build.mjs";

const bakery = readSample("baking").source;
const bakeryYaml = yamlText(compile(bakery).policy);
const bakeryKept = fromMarkdown(EMPTY, bakery);

test("a YAML policy with a check's when field is kept as typed, and run", () => {
  const yaml = bakeryYaml.replace('assert: allergens does not contain "nuts"', 'assert: allergens does not contain "nuts"\n        when: every allergens becomes "nuts"');
  assert.notEqual(yaml, bakeryYaml);
  const kept = fromYaml(bakeryKept, yaml);
  assert.equal(kept.yaml, yaml);
  assert.ok(Object.values(kept.policy.requirements).some((r) => Object.values(r.checks).some((c) => c.when === 'every allergens becomes "nuts"')));
});
