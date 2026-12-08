import { parse } from "@kosli/ergo-markdown";

const INNER = { check: true, option: true };

const innermost = (blocks, line, accept) => {
  let best = null;
  for (const b of blocks) {
    if (b.startLine <= line && line <= b.endLine && accept(b) && (!best || b.startLine >= best.startLine)) best = b;
  }
  return best;
};

const codeNodes = (node, out = []) => {
  if (node.type === "inlineCode") out.push(node);
  for (const child of node.children ?? []) codeNodes(child, out);
  return out;
};

/** The kind of the innermost check, option or from block at a line, or `null`. `check` and `option` are sentence blocks and `field` is a `from` field. */
export const blockKindAt = (blocks, line) => {
  const b = innermost(blocks, line, (x) => INNER[x.kind] || (x.kind === "field" && x.name === "from"));
  return b ? (b.kind === "field" ? "from" : b.kind) : null;
};

const trimmed = (text) => {
  const lead = text.length - text.trimStart().length;
  return { text: text.trim(), lead };
};

/** Finds every sentence in a policy written as Markdown: the code spans of checks and options, which are `for` lines when they start with `for `, and the code span of a subject's `from` field. `blocks` is what `compile` gives, and `policy` is the compiled policy, which tells a check its requirement's subject. Each sentence is `{kind, line, start, end, text, exact, group, forText, subject}`, where `line` counts from 1, `start` and `end` are positions in that line, `exact` says the text is what the line holds there, `group` names the check it belongs to and `forText` is that check's `for` line. Gives `{sentences, subjects}`. */
export const markdownSentences = (source, blocks, policy = null) => {
  const lines = source.split("\n");
  const found = [];
  let tree;
  try {
    tree = parse(source);
  } catch {
    return { sentences: [], subjects: [] };
  }
  for (const node of codeNodes(tree)) {
    const line = node.position.start.line;
    const block = innermost(blocks, line, (b) => INNER[b.kind] || (b.kind === "field" && b.name === "from"));
    if (!block) continue;
    const text = lines[line - 1] ?? "";
    const raw = source.slice(node.position.start.offset, node.position.end.offset);
    const ticks = /^`+/.exec(raw)?.[0].length ?? 0;
    let col = node.position.start.column - 1 + ticks;
    let value = node.value;
    if (text.slice(col, col + value.length) !== value && text.slice(col + 1, col + 1 + value.length) === value) col++;
    const exact = text.slice(col, col + value.length) === value && node.position.end.line === line;
    const isFor = block.kind === "check" && value.startsWith("for ");
    const skip = isFor ? 4 : 0;
    const body = trimmed(value.slice(skip));
    found.push({
      kind: block.kind === "field" ? "from" : isFor ? "for" : "check",
      line,
      start: col + skip + body.lead,
      end: col + skip + body.lead + body.text.length,
      text: body.text,
      exact,
      group: block.kind === "field" ? null : block.startLine,
      blockKind: block.kind,
    });
  }
  const forOf = new Map();
  for (const s of found) if (s.kind === "for" && !forOf.has(s.group)) forOf.set(s.group, s.text);
  const subjectBlocks = blocks.filter((b) => b.kind === "subject");
  const requirementBlocks = blocks.filter((b) => b.kind === "requirement");
  const subjectOfCheck = (s) => {
    const name = innermost(requirementBlocks, s.line, () => true)?.name;
    const subject = typeof name === "string" ? policy?.requirements?.[name]?.subject : null;
    return typeof subject === "string" ? subject : null;
  };
  const sentences = found.map((s) => ({
    ...s,
    forText: s.kind === "check" ? (forOf.get(s.group) ?? null) : null,
    subject: s.kind === "from" ? (innermost(subjectBlocks, s.line, () => true)?.name ?? null) : s.kind === "check" ? subjectOfCheck(s) : null,
    parts: {},
  }));
  return { sentences, subjects: subjectBlocks.map((b) => b.name).filter((n) => typeof n === "string") };
};
