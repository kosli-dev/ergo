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

const withTests = `${bakeryYaml}tests:
  examples:
    - name: a nut-free batch passes
      input:
        batches:
          - {id: b1, allergens: [], bake: {temp_c: 180, minutes: 30}}
      outcome:
        - cake_batch:
            - batch b1 passes nut_free
`;

test("a policy with tests is kept, and no Markdown edit rewrites its YAML while the Markdown can't say it", () => {
  const kept = fromYaml(bakeryKept, withTests);
  assert.equal(kept.yaml, withTests);
  assert.deepEqual(kept.unsaid.map((p) => p.path), ["tests"]);
  assert.equal(kept.markdown, bakery);
  assert.equal(fromMarkdown(kept, bakery.replace("175", "170")), kept);
});
