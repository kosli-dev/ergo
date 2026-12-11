import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { compile } from "@kosli/ergo-markdown";
import * as pkg from "../../../engines/rust/sentences-wasm/pkg/ergo_policy_sentences_wasm.js";
import { makeParser, readSentence, problemRange, treeTokens, describe, yamlSentences, makeAnalyser, decorateLines, entryAt, hoverOf, sentenceProblems } from "@kosli/ergo-runner";
import { markdownSentences } from "../src/locate.mjs";
import { highlightMarkdown, highlightYaml } from "../src/highlight.mjs";

pkg.initSync({ module: readFileSync(new URL("../../../engines/rust/sentences-wasm/pkg/ergo_policy_sentences_wasm_bg.wasm", import.meta.url)) });
const parser = makeParser(pkg);
const policy = (checks, forLine = "") => `---
ergo_spec: v0.10-dev
---

# Items

## Subjects

### item

- From \`items\`
- Identified by \`id\`

## Requirements

### Item

- Subject \`item\`

Checks:

${checks.map((c) => `- **Named**: Has a name\n  ${forLine}${c}`).join("\n")}
`;

const markdownEntries = (source) => makeAnalyser(parser, "code")(markdownSentences(source, compile(source).blocks));
const markedText = (tokens) => tokens.filter((t) => t.problem).map((t) => t.text).join("");
const lineOf = (source, text) => source.split("\n").findIndex((l) => l.includes(text));

const kindOf = (line) => {
  for (const kind of ["check", "for", "from"]) {
    const read = parser.read(kind, line);
    if (read.tree) return [kind, read.tree];
  }
  return null;
};

test("a check that is written wrong is underlined in the Markdown with the message of checkProblems", () => {
  const source = policy(["`x is not null`"]);
  const entries = markdownEntries(source);
  assert.deepEqual(sentenceProblems(entries), [{ line: lineOf(source, "x is not null") + 1, message: '"is not null" is written "exists"' }]);
  const lines = decorateLines(highlightMarkdown(source, compile(source).blocks), source, entries);
  assert.equal(markedText(lines[lineOf(source, "x is not null")]), "x is not null");
});

test("a line that is fixed loses its underline and its message", () => {
  const source = policy(["`x exists`"]);
  const entries = markdownEntries(source);
  assert.deepEqual(sentenceProblems(entries), []);
  const lines = decorateLines(highlightMarkdown(source, compile(source).blocks), source, entries);
  assert.ok(lines.every((tokens) => markedText(tokens) === ""));
});

test("a parse error with a column underlines from that column", () => {
  const source = policy(['`x is "a`']);
  const entries = markdownEntries(source);
  assert.deepEqual(sentenceProblems(entries).map((p) => p.message), ["unclosed quote at column 6"]);
  const lines = decorateLines(highlightMarkdown(source, compile(source).blocks), source, entries);
  assert.equal(markedText(lines[lineOf(source, 'x is "a')]), '"a');
});

test("a parse error without a column underlines the whole sentence", () => {
  const source = policy(["`x is`"]);
  const entries = markdownEntries(source);
  assert.deepEqual(sentenceProblems(entries).map((p) => p.message), ["doesn't parse"]);
  const lines = decorateLines(highlightMarkdown(source, compile(source).blocks), source, entries);
  assert.equal(markedText(lines[lineOf(source, "x is")]), "x is");
});

test("a for line and a check are read with the aliases of the for line", () => {
  const source = policy(["`count of deployments whose env equals env is 1`"], "`for every environments as env`\n  ");
  assert.deepEqual(sentenceProblems(markdownEntries(source)), []);
  const without = policy(["`count of deployments whose env equals env is 1`"]);
  assert.equal(sentenceProblems(markdownEntries(without)).length, 1);
});

test("a for line is underlined from the message of forProblems and a from line from fromProblems", () => {
  const source = policy(["`x exists`"], "`for every xs as x, every x.ys as x`\n  ").replace("`items`", "`every`");
  const messages = sentenceProblems(markdownEntries(source)).map((p) => p.message);
  assert.deepEqual(messages, ["\"every\" is a word of the grammar: write \".every\"", "x is given twice"]);
});

test("a sentence in the YAML view is underlined and a fixed one is not", () => {
  const yaml = `subjects:
  item:
    from: items
requirements:
  r:
    subject: item
    checks:
      c:
        assert:
          - x is not null
          - x exists
`;
  const entries = makeAnalyser(parser)(yamlSentences(yaml));
  assert.deepEqual(sentenceProblems(entries), [{ line: 10, message: '"is not null" is written "exists"' }]);
  const lines = decorateLines(highlightYaml(yaml), yaml, entries);
  assert.equal(markedText(lines[9]), "x is not null");
  assert.equal(markedText(lines[10]), "");
});

const kindsByLetter = (tokens) => tokens.flatMap((t) => Array.from(t.text, () => t.kind));

test("a line with a sentence that doesn't read keeps the pattern colours and gets an underline", () => {
  const source = policy(['`x is "a`']);
  const blocks = compile(source).blocks;
  const plain = highlightMarkdown(source, blocks);
  const lines = decorateLines(plain, source, markdownEntries(source));
  const i = lineOf(source, 'x is "a');
  assert.deepEqual(kindsByLetter(lines[i]), kindsByLetter(plain[i]));
  assert.equal(markedText(lines[i]), '"a');
});

test("without the sentences Wasm nothing is changed and the pattern colours stay", () => {
  const source = policy(["`x is not null`"]);
  const blocks = compile(source).blocks;
  const analyse = makeAnalyser(null, "code");
  const entries = analyse(markdownSentences(source, blocks));
  assert.equal(entries, null);
  const plain = highlightMarkdown(source, blocks);
  assert.equal(decorateLines(plain, source, entries), plain);
  assert.deepEqual(sentenceProblems(entries), []);
  assert.equal(entryAt(entries, 1, 0), null);
});

test("a parser that throws is dropped, and the analyser gives null from then on", () => {
  const broken = makeParser({ ...pkg, parseCheck: () => { throw new WebAssembly.RuntimeError("unreachable"); } });
  const source = policy(["`x exists`"]);
  const analyse = makeAnalyser(broken, "code");
  assert.equal(analyse(markdownSentences(source, compile(source).blocks)), null);
  assert.equal(broken.read("for", "every xs as x"), null);
  assert.equal(readSentence(broken, "check", "x exists"), null);
  assert.equal(readSentence(null, "check", "x exists"), null);
});

const reading = (line, aliases = [], ctx = {}) => {
  const [kind, tree] = kindOf(line);
  return describe(kind, tree, ctx).join("\n");
};

test("hover shows the reading and the problems of the sentence under the pointer", () => {
  const source = policy(["`x is not null`", "`x is at least 2`"]);
  const entries = markdownEntries(source);
  const line = lineOf(source, "x is at least 2") + 1;
  const entry = entryAt(entries, line, source.split("\n")[line - 1].indexOf("at least"));
  assert.deepEqual(hoverOf(entry), { problems: [], lines: ["Passes when x is at least 2. Fails when x is missing, null or not a number."] });
  const bad = entryAt(entries, lineOf(source, "x is not null") + 1, 6);
  assert.deepEqual(hoverOf(bad).problems, ['"is not null" is written "exists"']);
  assert.equal(entryAt(entries, 1, 0), null);
});

test("markdownSentences finds each sentence with its place, its for line and its subject", () => {
  const source = readFileSync(new URL("../../markdown/cases/for-line-peer-approval/policy.ergo.md", import.meta.url), "utf8");
  const { sentences, subjects } = markdownSentences(source, compile(source).blocks);
  assert.deepEqual(subjects, ["release"]);
  assert.deepEqual(sentences.map((s) => s.kind), ["from", "check", "for", "check", "check"]);
  const lines = source.split("\n");
  for (const s of sentences) assert.equal(lines[s.line - 1].slice(s.start, s.end), s.text);
  assert.deepEqual(sentences.map((s) => s.forText), [null, null, null, "every pull_requests as pr, some pr.approvers as approver", "every pull_requests as pr, some pr.approvers as approver"]);
  assert.equal(sentences[0].subject, "release");
  assert.deepEqual(sentenceProblems(makeAnalyser(parser, "code")({ sentences, subjects })), []);
});

test("a Markdown check gets the subject of its requirement from the compiled policy", () => {
  const source = readFileSync(new URL("../../markdown/cases/for-line-peer-approval/policy.ergo.md", import.meta.url), "utf8");
  const compiled = compile(source);
  const withPolicy = markdownSentences(source, compiled.blocks, compiled.policy).sentences;
  const subjectOf = Object.values(compiled.policy.requirements)[0].subject;
  assert.deepEqual(withPolicy.filter((s) => s.kind === "check").map((s) => s.subject), [subjectOf, subjectOf, subjectOf]);
  assert.deepEqual(markdownSentences(source, compiled.blocks).sentences.filter((s) => s.kind === "check").map((s) => s.subject), [null, null, null]);
});

const one = (text, parts, kind = "check") => {
  const entries = makeAnalyser(parser, "code")({ sentences: [{ kind, text, forText: null, parts, subject: "s", exact: true, start: 10, end: 10 + text.length, line: 1 }], subjects: [] });
  return entries[0];
};
