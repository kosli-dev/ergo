import { makeAnalyser } from "./analyse.mjs";
import { LineCounter, parseDocument, isMap, isScalar, isSeq } from "yaml";

const keyName = (node) => (isScalar(node) ? String(node.value) : null);

const pairsOf = (node) => (isMap(node) ? node.items : []);

const getPair = (map, name) => pairsOf(map).find((p) => keyName(p.key) === name)?.value ?? null;

/** Finds every sentence in a policy written as YAML: each subject's `from`, and each check's `for`, `assert` and `any_of` options. Each is `{kind, line, start, end, text, exact, forText, subject, parts}`, as `markdownSentences` gives, and `parts` is the subject's `has` as `{alias: path}`. A text that is inside quotes or spans lines has `exact: false` unless it is written as it reads. Gives `{sentences, subjects}`. */
export const yamlSentences = (text) => {
  const counter = new LineCounter();
  let doc;
  try {
    doc = parseDocument(text, { lineCounter: counter });
  } catch {
    return { sentences: [], subjects: [] };
  }
  const lines = text.split("\n");
  const sentences = [];
  const at = (node, kind, extra) => {
    if (!isScalar(node) || typeof node.value !== "string" || !node.range) return;
    const value = node.value.trim();
    if (value === "") return;
    const first = counter.linePos(node.range[0]);
    const block = node.type === "BLOCK_LITERAL" || node.type === "BLOCK_FOLDED";
    let line = first.line;
    let col = first.col - 1;
    if (block) {
      const content = lines.slice(line, counter.linePos(Math.max(node.range[1] - 1, node.range[0])).line);
      const used = content.map((l, i) => [l, line + 1 + i]).filter(([l]) => l.trim() !== "");
      line = used.length ? used[0][1] : line + 1;
      col = used.length ? used[0][0].length - used[0][0].trimStart().length : 0;
    } else if (node.type === "QUOTE_DOUBLE" || node.type === "QUOTE_SINGLE") col++;
    const row = lines[line - 1] ?? "";
    const exact = row.slice(col, col + value.length) === value;
    const last = counter.linePos(node.range[1]);
    const quoted = node.type === "QUOTE_DOUBLE" || node.type === "QUOTE_SINGLE";
    const rawEnd = !block && last.line === line ? last.col - 1 - (quoted ? 1 : 0) : col + value.length;
    sentences.push({ kind, line, start: col, end: exact ? col + value.length : Math.max(rawEnd, col + 1), text: value, exact, ...extra });
  };
  const subjects = getPair(doc.contents, "subjects");
  const subjectNames = pairsOf(subjects).map((p) => keyName(p.key)).filter((n) => n !== null);
  const partsOf = new Map();
  for (const p of pairsOf(subjects)) {
    const name = keyName(p.key);
    const parts = {};
    for (const part of pairsOf(getPair(p.value, "has"))) {
      const alias = keyName(part.key);
      const path = isScalar(part.value) ? part.value.value : isMap(part.value) ? getPair(part.value, "from")?.value : null;
      if (alias !== null && typeof path === "string") parts[alias] = path;
    }
    partsOf.set(name, parts);
    const from = getPair(p.value, "from");
    at(from, "from", { subject: name, forText: null, parts });
  }
  for (const r of pairsOf(getPair(doc.contents, "requirements"))) {
    const subject = getPair(r.value, "subject")?.value;
    const parts = typeof subject === "string" ? (partsOf.get(subject) ?? {}) : {};
    for (const c of pairsOf(getPair(r.value, "checks"))) {
      const check = c.value;
      const forNode = getPair(check, "for");
      const forText = isScalar(forNode) && typeof forNode.value === "string" ? forNode.value.trim() : null;
      const ctx = { subject: typeof subject === "string" ? subject : null, parts };
      at(forNode, "for", { ...ctx, forText: null });
      const asserts = (node) => (isSeq(node) ? node.items : [node]);
      for (const a of asserts(getPair(check, "assert"))) at(a, "check", { ...ctx, forText });
      for (const o of pairsOf(getPair(check, "any_of"))) for (const a of asserts(o.value)) at(a, "check", { ...ctx, forText: null });
    }
  }
  return { sentences, subjects: subjectNames };
};

const analysers = new WeakMap();

/** Reads the sentences of a policy written as YAML with `parser` (from `loadEngines`). Gives `{entries, subjects}`: `entries` has one entry for each sentence, `{kind, line, start, end, text, exact, problems, tokens, lines, ...}` as `makeAnalyser` gives, where `problems` are `{message, start, end}`, and `subjects` lists the subject names. `entries` is `null` when `parser` is `null` or has stopped. */
export const sentences = (parser, text) => {
  const located = yamlSentences(text);
  if (!parser) return { entries: null, subjects: located.subjects };
  if (!analysers.has(parser)) analysers.set(parser, makeAnalyser(parser, "plain"));
  return { entries: analysers.get(parser)(located), subjects: located.subjects };
};
