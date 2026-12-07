import test from "node:test";
import assert from "node:assert/strict";
import { loadEngines, sentences } from "../src/index.mjs";
import { opa, opaWasm, rustGlue, rustWasm, sentencesGlue, sentencesWasm } from "./support.mjs";

const { parser } = loadEngines({ opaWasm, rustWasm, sentencesWasm }, { opa, rust: rustGlue, sentences: sentencesGlue });

const yaml = (assert) => `ergo_spec: v0.10-dev
subjects:
  item:
    from: items
    identified_by: id
requirements:
  r:
    subject: item
    checks:
      c:
        assert: ${assert}
`;

test("a sentence that reads gives an entry with no problems and the subject names", () => {
  const { entries, subjects } = sentences(parser, yaml("n is at least 2"));
  assert.deepEqual(subjects, ["item"]);
  const check = entries.find((e) => e.kind === "check");
  assert.equal(check.text, "n is at least 2");
  assert.deepEqual(check.problems, []);
  assert.ok(check.lines.length > 0);
});

test("a sentence that is written wrong gives a problem with its message and its place in the line", () => {
  const { entries } = sentences(parser, yaml("n is atleast 2"));
  const check = entries.find((e) => e.kind === "check");
  assert.ok(check.problems.length > 0);
  assert.equal(typeof check.problems[0].message, "string");
  assert.ok(check.problems[0].start >= check.start && check.problems[0].end <= check.end);
});

test("the same parser gives the same readings again", () => {
  const first = sentences(parser, yaml("n is at least 2"));
  assert.deepEqual(sentences(parser, yaml("n is at least 2")), first);
});

test("without a parser the entries are null and the subjects are still listed", () => {
  assert.deepEqual(sentences(null, yaml("n is at least 2")), { entries: null, subjects: ["item"] });
});

test("text that is not YAML gives no sentences", () => {
  assert.deepEqual(sentences(parser, "a: [1"), { entries: [], subjects: [] });
});
