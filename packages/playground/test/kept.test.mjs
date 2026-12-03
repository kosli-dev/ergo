import test from "node:test";
import assert from "node:assert/strict";
import { compile } from "@kosli/ergo-markdown";
import { EMPTY, fromMarkdown, fromYaml, sampleNames, loadKept, blocksYaml } from "../src/twoway.mjs";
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

const unedited = { text: bakery, shape: "markdown", edited: false, dropped: false };

test("a sample with no saved edit loads as its YAML", () => {
  assert.deepEqual(loadKept("bakery", bakery, unedited, false), { kept: bakeryKept, note: null });
});

test("a saved YAML edit loads as typed, even one the Markdown can't say", () => {
  const { kept, note } = loadKept("bakery", bakery, { text: withTests, shape: "yaml", edited: true, dropped: false }, false);
  assert.equal(kept.yaml, withTests);
  assert.equal(note, null);
});

test("an edit saved as Markdown before the page kept YAML loads as the YAML of its policy", () => {
  const old = bakery.replace("is between 175 and 200", "is between 170 and 200");
  const { kept, note } = loadKept("bakery", bakery, { text: old, shape: "markdown", edited: true, dropped: false }, false);
  assert.match(kept.yaml, /is between 170 and 200/);
  assert.equal(kept.markdown, old);
  assert.equal(note, null);
});

test("an edit saved as Markdown with problems loads the sample's YAML, keeps the Markdown and says where to fix it", () => {
  const old = bakery.replace("- **nut_free**:", "- nut_free:");
  const edit = { text: old, shape: "markdown", edited: true, dropped: false };
  const hidden = loadKept("bakery", bakery, edit, false);
  assert.equal(hidden.kept.yaml, bakeryYaml);
  assert.equal(hidden.kept.markdown, old);
  assert.equal(hidden.note, "Your edit of bakery, saved as Markdown, has problems, so it can't become YAML. Add ?markdown to the address to fix it in the Markdown tab.");
  assert.equal(loadKept("bakery", bakery, edit, true).note, "Your edit of bakery, saved as Markdown, has problems, so it can't become YAML. Fix it in the Markdown tab.");
});

test("an edit dropped because the sample changed is said once", () => {
  const { kept, note } = loadKept("bakery", bakery, { ...unedited, dropped: true }, false);
  assert.deepEqual(kept, bakeryKept);
  assert.equal(note, "Your saved edit of bakery was dropped, because the sample changed since you made it.");
});

test("a saved edit still loads when an older one of the same sample was dropped", () => {
  const { kept, note } = loadKept("bakery", bakery, { text: withTests, shape: "yaml", edited: true, dropped: true }, false);
  assert.equal(kept.yaml, withTests);
  assert.match(note, /was dropped/);
});

test("a sample whose Markdown has problems loads with no note when it wasn't edited", () => {
  const { source } = readSample("mistyped-fields");
  assert.deepEqual(loadKept("mistyped fields", source, { text: source, shape: "markdown", edited: false, dropped: false }, true), { kept: { ...EMPTY, markdown: source }, note: null });
});

test("the note about an old Markdown edit with problems is not shown once a YAML edit is saved", () => {
  const old = bakery.replace("- **nut_free**:", "- nut_free:");
  const { kept, note } = loadKept("bakery", bakery, { text: withTests, shape: "yaml", edited: true, dropped: false, old }, false);
  assert.equal(kept.yaml, withTests);
  assert.equal(note, null);
});

test("an old Markdown edit blocks YAML only when it has problems", () => {
  assert.equal(blocksYaml(bakery.replace("- **nut_free**:", "- nut_free:")), true);
  assert.equal(blocksYaml(bakery), false);
  assert.equal(blocksYaml(null), false);
});
