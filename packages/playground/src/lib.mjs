import { stringify } from "yaml";

/** Turns an RFC 3339 time into its exact number of nanoseconds, as a raw JSON number. Throws when the browser can't hold such a number exactly. */
export const parseTime = (v) => {
  if (!JSON.rawJSON) throw new Error("this browser can't hold a time in nanoseconds exactly, so compare_time can't run here");
  const [, time, fraction = "", zone] = /^(.{19})(?:\.(\d+))?(.*)$/.exec(v);
  return JSON.rawJSON(String(BigInt(Date.parse(time + zone)) / 1000n * 1000000000n + BigInt(fraction.padEnd(9, "0").slice(0, 9))));
};

/** Wraps an evaluate function so it returns the first result, or `null` when there is none. */
export const makeRunner = (evaluate) => (doc) => {
  const out = evaluate(doc);
  return out?.length && out[0].result !== undefined ? out[0].result : null;
};

/** Builds the bytes of the document the report is made from: `{"input": ..., "policy": ..., "params": ...}`. The input and the params stay as typed, so big numbers aren't rounded. */
export const reportDocument = (inputText, policy, paramsText) =>
  new TextEncoder().encode(`{"input":${inputText.trim()},"policy":${JSON.stringify(policy)},"params":${paramsText.trim()}}`).buffer;

const NUMBER = /-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/y;

const decimal = (text) => {
  const m = /^(-?)([0-9]+)(?:\.([0-9]+))?(?:[eE]([+-]?[0-9]+))?$/.exec(text);
  if (!m) return null;
  const digits = (m[2] + (m[3] ?? "")).replace(/^0+/, "");
  const exponent = Number(m[4] ?? 0) - (m[3] ?? "").length;
  const trimmed = digits.replace(/0+$/, "");
  if (!trimmed) return "0";
  return `${m[1]}${trimmed}e${exponent + digits.length - trimmed.length}`;
};

/**
 * Lists the numbers in a JSON text that a JavaScript number can't hold exactly. Numbers inside strings are ignored.
 *
 * @example
 * unroundable('{"a":0.1,"b":12345678901234567890}') // ["12345678901234567890"]
 */
export const unroundable = (text) => {
  const found = [];
  let i = 0;
  while (i < text.length) {
    const ch = text[i];
    if (ch === '"') {
      i++;
      while (i < text.length && text[i] !== '"') i += text[i] === "\\" ? 2 : 1;
      i++;
      continue;
    }
    if (ch === "-" || (ch >= "0" && ch <= "9")) {
      NUMBER.lastIndex = i;
      const m = NUMBER.exec(text);
      if (m) {
        const n = Number(m[0]);
        if (!Number.isFinite(n) || decimal(m[0]) !== decimal(String(n))) found.push(m[0]);
        i += m[0].length;
        continue;
      }
    }
    i++;
  }
  return found;
};

/** Writes a count with its word, in the plural unless the count is 1. `plural(2, "check")` is `2 checks`. */
export const plural = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;

/** Writes a policy as YAML. Returns an empty string when there is no policy. */
export const yamlText = (policy) => (policy ? stringify(policy, { lineWidth: 0 }) : "");

const textOf = (node) => (typeof node?.value === "string" ? node.value : (node?.children ?? []).map(textOf).join(""));

/** The text of the heading that starts on `line` in a Markdown tree, or an empty string when none does. */
export const headingText = (tree, line) => {
  const node = (tree?.children ?? []).find((n) => n.type === "heading" && n.position?.start?.line === line);
  return node ? textOf(node) : "";
};

const fieldKey = (name) => name.replace(/ /g, "_");

const sentencesRead = (block, check) => {
  if (!check) return null;
  if (block.kind === "check") return [...(check.for ? [check.for] : []), ...sentencesOf(check.assert)];
  if (block.kind === "option" && check.any_of && Object.hasOwn(check.any_of, block.name)) return sentencesOf(check.any_of[block.name]);
  return null;
};

const linesOf = (block, height, raw, at, more, checks) => {
  const item = (kind, text) => ({ kind, text: String(text) });
  if (block.kind === "front matter") {
    return { head: at.policy?.ergo_spec ? [item("name", "ergo_spec"), item("value", at.policy.ergo_spec)] : [item("source", raw)], below: [] };
  }
  if (block.kind === "title") return { head: [item("name", headingText(at.tree, block.startLine) || raw)], below: [] };
  if (block.kind === "prose") return { head: [item("quiet", raw)], below: [] };
  if (block.kind === "checks") return { head: [item("name", plural(checks, "check"))], below: [] };
  if (block.kind === "description") return { head: [item("source", raw)], below: more.map((line) => item("source", line || "\u00a0")) };
  const head = block.name ? [item("name", block.name)] : [];
  if (block.kind === "field") {
    const value = at.owner?.[fieldKey(block.name ?? "")];
    if (value !== undefined && typeof value !== "object") head.push(item("value", value));
    return { head, below: [] };
  }
  if (block.kind === "check" || block.kind === "option") {
    const sentences = sentencesRead(block, at.check);
    if (!sentences) return { head, below: height > 1 ? [item("source", raw)] : [] };
    if (block.kind === "check" && at.check.description) head.push(item("said", at.check.description));
    const lines = sentences.map((text) => item("sentence", text));
    return height > 1 ? { head, below: lines } : { head: [...head, ...lines], below: [] };
  }
  return { head, below: [] };
};

const checksAfter = (sorted, i) => {
  let count = 0;
  for (const b of sorted.slice(i + 1)) {
    if (b.kind === "check") count++;
    else if (b.kind !== "option") break;
  }
  return count;
};

/** Turns the result of `compile` into one row per block, for the Blocks view. Each row has the line it starts on, its height in lines, its kind, what to show on its first line (`head`) and below it, and the problems on its lines. Problems that fall outside every block get a row of their own. `source` is the Markdown and `tree` its syntax tree. */
export const layoutRows = (result, source = "", tree = null) => {
  const lines = source.split("\n");
  const sorted = [...result.blocks].sort((a, b) => a.startLine - b.startLine || b.endLine - a.endLine);
  const at = { policy: result.policy, tree, owner: null, requirement: null, check: null };
  const rows = sorted.map((b, i) => {
    if (b.kind === "subject") at.owner = result.policy?.subjects?.[b.name] ?? null;
    if (b.kind === "requirement") at.owner = at.requirement = result.policy?.requirements?.[b.name] ?? null;
    if (b.kind === "check") at.check = at.requirement?.checks?.[b.name] ?? null;
    const next = sorted[i + 1];
    const endLine = next && next.startLine <= b.endLine ? Math.max(b.startLine, next.startLine - 1) : b.endLine;
    const height = endLine - b.startLine + 1;
    return {
      top: b.startLine,
      height,
      kind: b.kind,
      ...linesOf(b, height, (lines[b.startLine - 1] ?? "").trim(), at, lines.slice(b.startLine, endLine).map((line) => line.trim()), checksAfter(sorted, i)),
      problems: result.problems.filter((p) => p.line >= b.startLine && p.line <= endLine).map((p) => p.message),
    };
  });
  const loose = result.problems
    .filter((p) => !rows.some((r) => p.line >= r.top && p.line < r.top + r.height))
    .map((p) => ({ top: p.line, height: 1, kind: "problem", head: [], below: [], problems: [p.message] }));
  return [...rows, ...loose].sort((a, b) => a.top - b.top);
};

const sentencesOf = (assert) => (assert === undefined ? [] : Array.isArray(assert) ? assert : [assert]);

const checkSheet = (name, check) => ({
  name,
  description: check.description ?? "",
  sentences: sentencesOf(check.assert),
  for: check.for ? `for ${check.for}` : "",
  options: Object.entries(check.any_of ?? {}).map(([optionName, option]) => ({
    name: optionName,
    sentences: sentencesOf(option),
  })),
});

/** Turns a policy into the plain lists the Document view shows: subjects, requirements and their checks, with the defaults filled in. Returns `null` when there is no policy. */
export const policySheet = (policy) => {
  if (!policy) return null;
  return {
    description: policy.description ?? "",
    subjects: Object.entries(policy.subjects ?? {}).map(([name, s]) => ({
      name,
      description: s.description ?? "",
      from: s.from ?? "",
      identifiedBy: s.identified_by ?? "",
    })),
    requirements: Object.entries(policy.requirements ?? {}).map(([name, r]) => ({
      name,
      title: name.replace(/_/g, " "),
      description: r.description ?? "",
      subject: r.subject ?? "",
      require: r.require ?? "every",
      minSubjects: r.min_subjects ?? 1,
      checks: Object.entries(r.checks ?? {}).map(([checkName, check]) => checkSheet(checkName, check)),
    })),
  };
};

const GROUPS = { check: "check", option: "check", subject: "declare", requirement: "declare", field: "declare", checks: "declare" };
const PRIORITY = ["check", "declare", "other"];

/** Says what a Markdown node is for, so it can be marked: `"check"`, `"declare"` or `"other"`, or `null` when it is no part of a block. A check wins over a declaration when both cover the node. */
export const markOf = (node, blocks) => {
  const start = node.position?.start?.line;
  const end = node.position?.end?.line;
  if (start === undefined) return null;
  const groups = blocks
    .filter((b) => b.kind !== "prose" && b.startLine <= end && b.endLine >= start)
    .map((b) => GROUPS[b.kind] ?? "other");
  return PRIORITY.find((g) => groups.includes(g)) ?? null;
};

/** Says which list or paragraph kind a Markdown node starts: `"option"`, `"check"`, `"field"` or `"checks"`, or `null` for anything else. */
export const kindAt = (node, blocks) => {
  const start = node.position?.start?.line;
  const kinds = blocks.filter((b) => b.startLine === start).map((b) => b.kind);
  return ["option", "check", "field", "checks"].find((k) => kinds.includes(k)) ?? null;
};

/** Groups a document's top-level nodes for the Document view: each `###` heading and everything up to the next heading of level 3 or above becomes `{heading, nodes}`; every other node stays as it is. */
export const docGroups = (nodes) => {
  const out = [];
  let group = null;
  for (const node of nodes) {
    if (node.type === "heading" && node.depth <= 3) {
      group = node.depth === 3 ? { heading: node, nodes: [node] } : null;
      out.push(group ?? node);
    } else if (group) group.nodes.push(node);
    else out.push(node);
  }
  return out;
};

/** Reads JSON text. Returns `{ok: true, value}`, or `{ok: false, message}` with a message that names what was being read (`what`). Never throws. */
export const parseJson = (text, what) => {
  let value;
  try {
    value = JSON.parse(text);
  } catch (e) {
    return { ok: false, message: `The ${what} isn't valid JSON yet. ${e.message}` };
  }
  return { ok: true, value };
};

const subjectLabel = (subject) => {
  const parents = Object.entries(subject.in ?? {}).map(([k, v]) => `${k} ${JSON.stringify(v)}`);
  return [JSON.stringify(subject.id), ...(parents.length ? [`in ${parents.join(", ")}`] : [])].join(" ");
};

/** Turns a report into one table per requirement: its status, the checks, a row for each subject with a cell for each check (`passed` and `cause`), and the results that belong to no subject under `general`. */
export const reportTables = (report) => {
  const rows = report?.results ?? [];
  return Object.entries(report?.requirements ?? {}).map(([name, requirement]) => {
    const mine = rows.filter((r) => r.requirement === name);
    const checks = [];
    const subjects = [];
    const general = [];
    for (const row of mine) {
      const cell = { passed: row.passed === true, cause: String(row.cause ?? "") };
      if (row.subject?.id === null || row.subject?.id === undefined) {
        general.push({ check: row.check, ...cell });
        continue;
      }
      if (!checks.includes(row.check)) checks.push(row.check);
      const label = subjectLabel(row.subject);
      const open = subjects.find((s) => s.subject === label && !(row.check in s.cells));
      if (open) open.cells[row.check] = cell;
      else subjects.push({ subject: label, cells: { [row.check]: cell } });
    }
    return {
      name,
      status: requirement.status ?? "",
      checks,
      rows: subjects,
      general,
    };
  });
};

/** Says whether the YAML box must keep what the user typed: true while the problems of the last YAML edit are not empty, because a refused edit never reached the model and a redraw would throw it away. */
export const keepsRefusedYaml = (problems) => problems.length > 0;
