import test from "node:test";
import assert from "node:assert/strict";
import { compile } from "@kosli/ergo-markdown";
import { EMPTY, fromMarkdown, fromYaml, sampleNames } from "../src/twoway.mjs";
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

test("a sample is turned into YAML on load, and its Markdown is the sample as written", () => {
  assert.deepEqual(bakeryKept, { yaml: bakeryYaml, policy: compile(bakery).policy, problems: [], markdown: bakery, unsaid: [] });
});

test("a sample whose Markdown has problems loads with no YAML and its Markdown open to edit", () => {
  const { source } = readSample("mistyped-fields");
  assert.deepEqual(fromMarkdown(EMPTY, source), { ...EMPTY, markdown: source });
});

test("the Markdown follows a YAML edit it can say, with editing on", () => {
  const kept = fromYaml(bakeryKept, bakeryYaml.replace("is between 175 and 200", "is between 170 and 200"));
  assert.match(kept.markdown, /is between 170 and 200/);
  assert.deepEqual(kept.unsaid, []);
});

test("the Markdown catches up and editing turns on again once the YAML is back to what the Markdown can say", () => {
  const kept = fromYaml(fromYaml(bakeryKept, withTests), bakeryYaml.replace("is between 175 and 200", "is between 170 and 200"));
  assert.match(kept.markdown, /is between 170 and 200/);
  assert.deepEqual(kept.unsaid, []);
});

test("YAML that doesn't parse is kept, with its problems, and the Markdown can't show it", () => {
  const text = "ergo_spec: v0.2\nsubjects: [\n";
  const kept = fromYaml(bakeryKept, text);
  assert.equal(kept.yaml, text);
  assert.equal(kept.policy, null);
  assert.ok(kept.problems.length > 0);
  assert.deepEqual(kept.unsaid, kept.problems);
  assert.equal(kept.markdown, bakery);
});

test("a Markdown edit that changes the policy writes the YAML again from it", () => {
  const kept = fromMarkdown(bakeryKept, bakery.replace("is between 175 and 200", "is between 170 and 200"));
  assert.match(kept.yaml, /is between 170 and 200/);
  assert.match(kept.policy.requirements.cake_batch.checks.temp_ok.assert, /170/);
});

test("a Markdown edit that leaves the policy as it was keeps the YAML as typed", () => {
  const typed = fromYaml(bakeryKept, bakeryYaml.replace('assert: allergens does not contain "nuts"', 'assert:\n          - allergens does not contain "nuts"'));
  const kept = fromMarkdown(typed, typed.markdown.replace("## Requirements", "\n\n## Requirements"));
  assert.equal(kept.yaml, typed.yaml);
  assert.match(kept.markdown, /\n\n\n\n## Requirements/);
});

test("a Markdown edit with problems keeps the last YAML, so the report runs the last policy that read", () => {
  const broken = bakery.replace("- **nut_free**:", "- nut_free:");
  const kept = fromMarkdown(bakeryKept, broken);
  assert.equal(kept.yaml, bakeryYaml);
  assert.equal(kept.markdown, broken);
});

test("a YAML edit replaces Markdown that has problems with a new document", () => {
  const broken = fromMarkdown(bakeryKept, bakery.replace("- **nut_free**:", "- nut_free:"));
  const kept = fromYaml(broken, bakeryYaml);
  assert.deepEqual(kept.unsaid, []);
  assert.ok(compile(kept.markdown).policy);
});

test("a sample whose Markdown has problems, which has no YAML, is listed only with ?markdown", () => {
  const samples = { bakery: readSample("baking"), "mistyped fields": readSample("mistyped-fields") };
  assert.deepEqual(sampleNames(samples, false), ["bakery"]);
  assert.deepEqual(sampleNames(samples, true), ["bakery", "mistyped fields"]);
});
