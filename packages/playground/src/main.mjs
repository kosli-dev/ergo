import { compile, parse } from "@kosli/ergo-markdown";
import opa from "@open-policy-agent/opa-wasm";
import * as rustGlue from "ergo-policy-wasm";
import * as sentencesGlue from "ergo-policy-sentences-wasm";
import { ENGINES, ENGINE_LABELS, readEngine, engineNote, engineMessage, loadEngines, compileWasm, poolSize, makeParser, handle, inThreadPool, tables, sentences, parseJson, unroundable, makeAnalyser, decorateLines, entryAt, hoverOf, sentenceProblems, examples as runExamples, testLines, MARKS } from "@kosli/ergo-runner";
import { highlightMarkdown, highlightYaml } from "./highlight.mjs";
import { EMPTY, fromMarkdown, fromYaml, pastedPolicy, loadKept, sampleNames, blocksYaml } from "./twoway.mjs";
import { markdownSentences, blockKindAt } from "./locate.mjs";
import { completionAt } from "./complete.mjs";
import { LABELS, noteView, showsLegend, pick, readLayout, layoutText, markdownOn, pickable, readReportShow } from "./layout.mjs";
import { savedEdit, saveEdit, forgetEdit } from "./saved.mjs";
import { layoutRows, policySheet, markOf, kindAt, docGroups, plural, policyCounts, varyNotice, canVary, settled, startRun, needsRun, runningText, choosePool, IDLE, stale, canRetry, reportOutcome, exampleFor } from "./lib.mjs";

const { samples, wasm, rustWasm, sentencesWasm } = window.EDITOR;
const decode = (text) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
const LH = 22;
const PAD = 12;
const $ = (id) => document.getElementById(id);
const src = $("src");
const gutter = $("gutter");
const diags = $("diags");
const bands = $("bands");
const hl = $("hl");

const markdown = markdownOn(window.location.search);
$("notice").hidden = !markdown;
const listed = sampleNames(samples, markdown);
let current = listed[0];
let last = null;
let kept = EMPTY;
let sampleYaml = "";
let syncing = false;
let reportInput = "";
let reportParams = "";

const storage = (() => {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
})();
const remember = (key, value) => {
  try {
    storage.setItem("ergo-editor:" + key, value);
  } catch {
    return;
  }
};
const recall = (key) => {
  try {
    return storage.getItem("ergo-editor:" + key);
  } catch {
    return null;
  }
};
let layout = readLayout(recall("layout"), markdown);
let engine = readEngine(recall("engine"));
let reportShow = readReportShow(recall("report-show"));
let allVariations = false;
const shows = (view) => layout.left === view || layout.right === view;

const el = (tag, cls, text) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text !== undefined) n.textContent = text;
  return n;
};

const sentenceParser = (() => {
  try {
    sentencesGlue.initSync({ module: decode(sentencesWasm) });
    return makeParser(sentencesGlue);
  } catch {
    return null;
  }
})();
const engineWasm = { opaWasm: decode(wasm), rustWasm: decode(rustWasm) };
const workerUrl = (() => {
  try {
    return URL.createObjectURL(new Blob([document.getElementById("worker").textContent], { type: "text/javascript" }));
  } catch {
    return null;
  }
})();
const onThread = () => {
  let pageEngines = null;
  const base = inThreadPool((job) => handle(job, pageEngines));
  return {
    size: 1,
    run: async (job, signal) => {
      pageEngines ??= loadEngines(engineWasm, { opa, rust: rustGlue, sentences: {} });
      await pageEngines.ready;
      return base.run(job, signal);
    },
  };
};
const { pool, notice: poolNotice } = choosePool(() => new Worker(workerUrl), onThread, () => redrawExamples(), {
  size: poolSize(navigator.hardwareConcurrency - 1),
  first: compileWasm(engineWasm).then((compiled) => ({ wasm: compiled })),
});
const markdownAnalyser = makeAnalyser(sentenceParser, "code");
let markdownEntries = null;
let yamlEntries = null;
let markdownSubjects = [];
let yamlSubjects = [];

const paint = (into, lines) => {
  const frag = document.createDocumentFragment();
  lines.forEach((tokens, i) => {
    if (i) frag.append("\n");
    for (const t of tokens) {
      if (t.kind === "plain" && !t.problem) frag.append(document.createTextNode(t.text));
      else frag.append(el("span", `h-${t.kind}${t.problem ? " h-problem" : ""}`, t.text));
    }
  });
  into.replaceChildren(frag);
};

const follow = () => {
  bands.style.transform = `translateY(${-src.scrollTop}px)`;
  hl.style.transform = `translate(${-src.scrollLeft}px, ${-src.scrollTop}px)`;
};

const drawSource = () => {
  const blocks = last?.blocks ?? [];
  const located = markdownSentences(src.value, blocks, last?.policy ?? null);
  markdownSubjects = located.subjects;
  markdownEntries = markdownAnalyser(located);
  paint(hl, decorateLines(highlightMarkdown(src.value, blocks), src.value, markdownEntries));
  hl.append("\n");
  follow();
};

const yamlBox = el("textarea", "code");
yamlBox.spellcheck = false;
yamlBox.setAttribute("aria-label", "Policy in YAML");
const yamlHl = el("pre", "hl");
const yamlNotes = el("div", "diags");
yamlNotes.hidden = true;
const yamlPane = (() => {
  const layer = el("div", "hlwrap");
  layer.setAttribute("aria-hidden", "true");
  layer.append(yamlHl);
  const field = el("div", "field");
  field.append(layer, yamlBox);
  const pane = el("div", "yamlpane");
  pane.append(field, yamlNotes);
  return pane;
})();
let yamlPending = false;
let flashing = false;

const yamlSentenceNotes = el("div", "diags");
yamlSentenceNotes.hidden = true;
yamlPane.append(yamlSentenceNotes);

const drawYaml = () => {
  const read = sentences(sentenceParser, yamlBox.value);
  yamlSubjects = read.subjects;
  yamlEntries = read.entries;
  paint(yamlHl, decorateLines(highlightYaml(yamlBox.value), yamlBox.value, yamlEntries));
  const found = sentenceProblems(yamlEntries);
  yamlSentenceNotes.hidden = found.length === 0;
  yamlSentenceNotes.replaceChildren(
    ...found.map((p) => {
      const row = el("div", "diag");
      row.append(el("span", "where", "line " + p.line), el("span", null, p.message));
      return row;
    }),
  );
  yamlHl.append("\n");
  yamlHl.style.transform = `translate(${-yamlBox.scrollLeft}px, ${-yamlBox.scrollTop}px)`;
};

const showYamlNotes = () => {
  const problems = kept.policy || kept.problems.length ? kept.problems : [{ path: "Policy", message: "The Markdown has problems, so there is no YAML for it yet. They're listed at the bottom of the page." }];
  yamlNotes.hidden = problems.length === 0;
  yamlNotes.replaceChildren(
    ...problems.map((p) => {
      const row = el("div", "diag");
      row.append(el("span", "where", p.path), el("span", null, p.message));
      return row;
    }),
  );
};

const mdNotes = el("div", "diags");
mdNotes.hidden = true;
const mdPane = el("div", "yamlpane");

const showMarkdownNotes = () => {
  src.readOnly = kept.unsaid.length > 0;
  mdNotes.hidden = !src.readOnly;
  const head = el("div", "diag");
  head.append(el("span", "where", "Markdown"), el("span", null, "The Markdown can't show this policy, so you can't edit it here, and it shows the last policy it could. Edit the YAML instead."));
  mdNotes.replaceChildren(
    head,
    ...kept.unsaid.map((p) => {
      const row = el("div", "diag");
      row.append(el("span", "where", p.path || "policy"), el("span", null, p.message));
      return row;
    }),
  );
};

const fromYamlBox = () => {
  clearTimeout(yamlTimer);
  yamlPending = false;
  kept = fromYaml(kept, yamlBox.value);
  refresh();
};

const flash = (text) => {
  flashing = true;
  $("note").textContent = text;
  setTimeout(() => {
    flashing = false;
    if (!flashing) $("note").textContent = noteText();
  }, 4000);
};

const kindClass = (kind) => kind.replace(/ /g, "-");
const GROUP = { check: "check", option: "check", subject: "declare", requirement: "declare", field: "declare", checks: "declare", prose: "prose" };
const TAGS = { "front matter": "front matter" };

const viewBlocks = (result, into) => {
  const rows = layoutRows(result, src.value, parseTree(src.value));
  const total = src.value.split("\n").length;
  const map = el("div", "map");
  map.style.height = total * LH + PAD * 2 + "px";
  for (const row of rows) {
    const box = el("div", `mblk g-${GROUP[row.kind] ?? "other"}${row.problems.length ? " has-problem" : ""}`);
    box.style.top = (row.top - 1) * LH + PAD + "px";
    box.style.height = row.height * LH + "px";
    box.append(el("span", "tag", TAGS[row.kind] ?? row.kind));
    const body = el("span", "body");
    const CLASS = { name: "name", said: "said", sentence: "said sentence", value: "said value", source: "detail", quiet: "quiet" };
    if (row.head.length) {
      const [first, ...rest] = row.head;
      const head = el("span", CLASS[first.kind], first.text);
      for (const line of rest) head.append(el("span", CLASS[line.kind], line.text));
      body.append(head);
    }
    for (const line of row.below) body.append(el("span", line.kind === "sentence" ? "detail sentence" : "detail", line.text));
    for (const message of row.problems) body.append(el("span", "problem", message));
    box.append(body);
    box.addEventListener("click", () => goto(row.top));
    map.append(box);
  }
  into.replaceChildren(map);
  if (shows("markdown")) into.scrollTop = src.scrollTop;
};

const sentenceLines = (sentences, into) => {
  for (const s of sentences) into.append(el("div", "expr", s));
};

const noPolicy = (what) =>
  kept.problems.length ? `The YAML isn't a policy yet, so ${what}. Its problems are listed under it.` : `The Markdown has problems, so ${what}. They're listed at the bottom of the page.`;

const viewPolicy = (into) => {
  const sheet = policySheet(kept.policy);
  if (!sheet) {
    into.replaceChildren(el("p", "empty", noPolicy("there is nothing to show yet")));
    return;
  }
  const spec = el("div", "spec");
  if (sheet.description) spec.append(el("p", "empty words", sheet.description));
  if (sheet.subjects.length) {
    const card = el("div", "req");
    const head = el("header");
    head.append(el("h3", null, "Subjects"));
    card.append(head);
    for (const s of sheet.subjects) {
      card.append(el("div", "grouphead", s.name));
      if (s.description) card.append(el("div", "subj words", s.description));
      const line = el("div", "subj");
      const a = el("span");
      a.append(document.createTextNode("from "), el("code", null, s.from));
      const b = el("span");
      b.append(document.createTextNode("identified by "), el("code", null, s.identifiedBy));
      line.append(a, b);
      card.append(line);
    }
    spec.append(card);
  }
  for (const r of sheet.requirements) {
    const card = el("div", "req");
    const head = el("header");
    if (r.title !== r.name) head.append(el("span", "id", r.name));
    head.append(el("h3", null, r.title));
    if (r.description) head.append(el("p", "words", r.description));
    const badges = el("div", "badges");
    badges.append(
      el("span", "badge", "subject: " + r.subject),
      el("span", "badge", "require: " + r.require),
      el("span", "badge", "min subjects: " + r.minSubjects),
    );
    head.append(badges);
    card.append(head);
    if (r.checks.length) card.append(el("div", "grouphead", "Checks"));
    for (const c of r.checks) {
      const row = el("div", "chk");
      row.append(el("span", "cname", c.name));
      if (c.description) row.append(el("div", "desc words", c.description));
      if (c.for) row.append(el("div", "expr for", c.for));
      sentenceLines(c.sentences, row);
      if (c.options.length) {
        const nest = el("div", "nest");
        nest.append(el("div", "role", "passes when any one of these is met"));
        for (const o of c.options) {
          const inner = el("div", "nest");
          inner.append(el("div", "role", o.name));
          sentenceLines(o.sentences, inner);
          nest.append(inner);
        }
        row.append(nest);
      }
      card.append(row);
    }
    spec.append(card);
  }
  into.replaceChildren(spec);
};

const inline = (nodes, into) => {
  for (const n of nodes ?? []) {
    if (n.type === "text") into.append(document.createTextNode(n.value));
    else if (n.type === "inlineCode") into.append(el("code", null, n.value));
    else if (n.type === "strong") {
      const s = el("strong");
      inline(n.children, s);
      into.append(s);
    } else if (n.type === "emphasis") {
      const s = el("em");
      inline(n.children, s);
      into.append(s);
    } else if (n.type === "delete") {
      const s = el("s");
      inline(n.children, s);
      into.append(s);
    } else if (n.type === "break") into.append(document.createTextNode(" "));
    else if (n.children) inline(n.children, into);
    else if (n.value) into.append(document.createTextNode(n.value));
  }
};

const block = (node, blocks) => {
  if (node.type === "heading") {
    const h = el("h" + Math.min(3, node.depth));
    inline(node.children, h);
    return h;
  }
  if (node.type === "thematicBreak") return el("hr");
  if (node.type === "code") return el("pre", null, node.value);
  if (node.type === "blockquote") {
    const q = el("blockquote");
    for (const c of node.children ?? []) q.append(block(c, blocks));
    return q;
  }
  if (node.type === "list") {
    const list = el(node.ordered ? "ol" : "ul");
    const kind = kindAt(node, blocks);
    if (kind) list.classList.add("k-" + kind);
    for (const item of node.children ?? []) {
      const li = el("li");
      for (const c of item.children ?? []) li.append(block(c, blocks));
      list.append(li);
    }
    return list;
  }
  if (node.type === "table") {
    const wrap = el("div", "tw");
    const t = el("table");
    (node.children ?? []).forEach((row, i) => {
      const tr = el("tr");
      for (const cell of row.children ?? []) {
        const c = el(i === 0 ? "th" : "td");
        inline(cell.children, c);
        tr.append(c);
      }
      t.append(tr);
    });
    wrap.append(t);
    return wrap;
  }
  if (node.type === "paragraph" && kindAt(node, blocks) === "checks") return el("p", "label", "Checks");
  const p = el("p");
  inline(node.children, p);
  return p;
};

const parseTree = (text) => {
  try {
    return parse(text);
  } catch {
    return { children: [] };
  }
};

const viewDoc = (result, into) => {
  const tree = parseTree(src.value);
  const doc = el("div", "doc");
  for (const item of docGroups(tree.children)) {
    const node = item.heading ?? item;
    let out;
    if (item.heading) {
      out = el("section", "sec");
      for (const n of item.nodes) out.append(block(n, result.blocks));
    } else out = block(item, result.blocks);
    const mark = node.type === "list" ? null : markOf(node, result.blocks);
    if (mark) out.classList.add("mark", "mark-" + mark);
    doc.append(out);
  }
  into.replaceChildren(doc.children.length ? doc : el("p", "empty", "Nothing to show yet."));
};

const viewYaml = () => {
  if (document.activeElement !== yamlBox && yamlBox.value !== kept.yaml) {
    yamlBox.value = kept.yaml;
    drawYaml();
  }
  showYamlNotes();
};

const table = (t) => {
  const wrap = el("div");
  const head = el("h3", null, t.name.replace(/_/g, " "));
  head.append(el("span", "status", t.status.replace(/_/g, " ")));
  wrap.append(head);
  if (t.rows.length) {
    const scroll = el("div", "tw");
    const tb = el("table");
    const hr = el("tr");
    hr.append(el("th", null, "Subject"));
    for (const c of t.checks) hr.append(el("th", null, c));
    tb.append(hr);
    for (const row of t.rows) {
      const tr = el("tr");
      tr.append(el("td", null, row.subject));
      for (const c of t.checks) {
        const cell = row.cells[c];
        const td = el("td", cell ? (cell.passed ? "pass" : "fail") : "");
        if (cell) {
          td.append(document.createTextNode(cell.passed ? "passed" : "failed"));
          if (!cell.passed) td.append(el("small", null, cell.cause));
        }
        tr.append(td);
      }
      tb.append(tr);
    }
    scroll.append(tb);
    wrap.append(scroll);
  }
  if (t.general.length) {
    const scroll = el("div", "tw");
    const tb = el("table");
    const hr = el("tr");
    hr.append(el("th", null, "Rule about the requirement itself"), el("th", null, "Result"));
    tb.append(hr);
    for (const g of t.general) {
      const tr = el("tr");
      tr.append(el("td", null, g.check), el("td", g.passed ? "pass" : "fail", g.passed ? "passed" : "failed: " + g.cause));
      tb.append(tr);
    }
    scroll.append(tb);
    scroll.style.marginTop = ".6rem";
    wrap.append(scroll);
  }
  return wrap;
};

const plainly = (e) => e.stopped || e.kind === "worker" || e.kind === "failed";

const outcomeText = async (report, policy, signal) => {
  try {
    return { text: await pool.run({ type: "outcome", report, policy }, signal) };
  } catch (e) {
    if (e.kind === "aborted") throw e;
    return { message: plainly(e) || e.kind === "checker" ? e.message : `The outcome lines can't show this report yet: ${e.message}` };
  }
};

const takeReport = () => ({ engine, policy: kept.policy, yaml: kept.yaml, inputText: reportInput, paramsText: reportParams });

const currentReport = async (taken, signal, withLines) => {
  if (!taken.policy) return { message: noPolicy("it can't run yet") };
  const input = parseJson(taken.inputText, "input");
  if (!input.ok) return { message: input.message };
  const params = parseJson(taken.paramsText, "params");
  if (!params.ok) return { message: params.message };
  let made;
  try {
    made = await pool.run({ type: "report", engine: taken.engine, policy: taken.policy, inputText: taken.inputText, paramsText: taken.paramsText }, signal);
  } catch (e) {
    if (e.kind === "aborted") throw e;
    return { message: plainly(e) ? e.message : engineMessage(taken.engine, "run", e.message) };
  }
  if (made.report === null) return { message: "Ergo gave no report for this policy and input." };
  return { report: made.report, ms: made.ms, lines: withLines ? await outcomeText(made.report, taken.policy, signal) : null };
};

const ADD_LABEL = "Add as example";

const addAsExample = async (button) => {
  if (yamlPending) fromYamlBox();
  const taken = takeReport();
  let made;
  try {
    made = await currentReport(taken, undefined, true);
  } catch {
    return;
  }
  const lines = made.report ? made.lines : made;
  if (yamlPending) fromYamlBox();
  const added = lines.text === undefined ? { ok: false, message: lines.message } : exampleFor(taken, kept.yaml, lines.text);
  if (!added.ok) {
    flash(added.message);
    return;
  }
  kept = fromYaml(kept, added.yaml);
  yamlBox.value = kept.yaml;
  drawYaml();
  refresh();
  flash(`Added "${added.name}" to tests.examples in the YAML, with every outcome line. Keep the lines it is about.`);
  button.textContent = "Added";
  setTimeout(() => {
    button.textContent = ADD_LABEL;
  }, 1400);
};

const addButton = () => {
  const b = el("button", "ghost", ADD_LABEL);
  b.title = "Add the Report's input and params, and every outcome line, as a new example in the YAML";
  b.addEventListener("click", () => addAsExample(b));
  return b;
};

const copyButton = (text) => {
  const b = el("button", "ghost", "Copy");
  b.title = "Copy the outcome lines";
  b.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(text);
      b.textContent = "Copied";
    } catch {
      b.textContent = "Blocked";
    }
    setTimeout(() => {
      b.textContent = "Copy";
    }, 1400);
  });
  return b;
};

const showOutcome = (out, lines) => {
  if (lines.text === undefined) return out.append(el("p", "notice", lines.message));
  const tools = el("div", "buttons");
  tools.append(copyButton(lines.text), addButton());
  out.append(tools, el("pre", "lines", lines.text));
};

let reported = IDLE;
let reportStop = null;
let reportOut = null;

const retryButton = (onClick) => {
  const b = el("button", "ghost", "Try again");
  b.addEventListener("click", onClick);
  return b;
};

const reportKey = () => [engine, kept.yaml, reportInput, reportParams, reportShow].join("\n");

const showReport = (out) => {
  reportOut = out;
  const key = reportKey();
  if (needsRun(reported, key)) {
    reportStop?.abort();
    const stop = (reportStop = new AbortController());
    reported = startRun(key);
    currentReport(takeReport(), stop.signal, reportShow === "outcome")
      .then(
        reportOutcome,
        (e) => (e.kind === "aborted" ? { aborted: true } : { message: e.message }),
      )
      .then((outcome) => {
        reported = settled(reported, key, outcome);
        if (reportOut?.isConnected) showReport(reportOut);
      });
  }
  out.replaceChildren();
  if (reported.running) return out.append(el("p", "notice info", "Building the report..."));
  const made = reported.found ?? { message: reported.message };
  if (!made.report) {
    out.append(el("p", made.info ? "notice info" : "notice", made.message));
    if (canRetry(reported)) out.append(retryButton(() => ((reported = IDLE), showReport(out))));
    return;
  }
  const { report } = made;
  out.append(el("p", "notice info", [report.compliant ? "Every requirement is met." : "At least one requirement is not met.", engineNote(report, made.ms)].filter(Boolean).join(" ")));
  const rounded = [...new Set([...unroundable(reportInput), ...unroundable(reportParams)])];
  if (rounded.length) {
    out.append(
      el(
        "p",
        "notice info",
        `Ergo checked ${rounded.join(", ")} as written, but this page shows ${rounded.length === 1 ? "it" : "them"} rounded, because a JavaScript number can't hold ${rounded.length === 1 ? "it" : "them"}.`,
      ),
    );
  }
  if (reportShow === "outcome") return showOutcome(out, made.lines);
  for (const t of tables(report)) out.append(table(t));
  const raw = el("details");
  raw.append(el("summary", null, "The full report as JSON"), el("pre", null, JSON.stringify(report, null, 2)));
  out.append(raw);
};

const enginePicker = () => {
  const engineLabel = el("label", null, "Engine");
  const engineBox = el("select");
  for (const e of ENGINES) {
    const option = el("option", null, ENGINE_LABELS[e]);
    option.value = e;
    engineBox.append(option);
  }
  engineBox.value = engine;
  engineLabel.append(engineBox);
  engineBox.addEventListener("change", () => {
    engine = readEngine(engineBox.value);
    remember("engine", engine);
    if (last) render(last);
  });
  return engineLabel;
};

const SHOW_LABELS = { tables: "Tables", outcome: "Outcome lines" };

const viewReport = (into) => {
  const run = el("div", "run");
  const inputLabel = el("label", null, "Input");
  const inputBox = el("textarea");
  inputBox.value = reportInput;
  inputBox.spellcheck = false;
  inputLabel.append(inputBox);
  const paramsLabel = el("label", null, "Params");
  const paramsBox = el("textarea", "short");
  paramsBox.value = reportParams;
  paramsBox.spellcheck = false;
  paramsLabel.append(paramsBox);
  const out = el("div");
  out.style.display = "flex";
  out.style.flexDirection = "column";
  out.style.gap = "1rem";
  let timer = 0;
  const again = () => {
    reportInput = inputBox.value;
    reportParams = paramsBox.value;
    clearTimeout(timer);
    timer = setTimeout(() => showReport(out), 200);
  };
  const switcher = el("div", "switch");
  switcher.setAttribute("role", "group");
  switcher.setAttribute("aria-label", "Show the report as");
  for (const [show, label] of Object.entries(SHOW_LABELS)) {
    const b = el("button", null, label);
    b.setAttribute("aria-pressed", String(show === reportShow));
    b.addEventListener("click", () => {
      reportShow = show;
      remember("report-show", show);
      for (const other of switcher.children) other.setAttribute("aria-pressed", String(other === b));
      showReport(out);
    });
    switcher.append(b);
  }
  inputBox.addEventListener("input", again);
  paramsBox.addEventListener("input", again);
  run.append(enginePicker(), inputLabel, paramsLabel, switcher, out);
  into.replaceChildren(run);
  showReport(out);
};

let ranExamples = IDLE;
let examplesStop = null;
let varied = IDLE;
let varyStop = null;
let varyProgress = null;
let varyStatus = null;
let examplesView = null;

const variedKey = () => `${engine}\n${kept.yaml}`;

const redrawExamples = () => {
  if (examplesView?.run.isConnected) viewExamples(examplesView.into);
};

const examplesRun = (vary, signal, onProgress) =>
  runExamples(pool, kept.policy, kept.yaml, { engine, vary, signal, onProgress }).then(
    (found) => ({ found }),
    (e) => (e.kind === "aborted" ? { aborted: true } : { message: e.stopped || e.kind !== "engine" ? e.message : engineMessage(engine, "run", e.message) }),
  );

const examplesFound = () => {
  if (!kept.policy) return { message: noPolicy("its examples can't run yet") };
  const key = variedKey();
  if (needsRun(ranExamples, key)) {
    examplesStop?.abort();
    const stop = (examplesStop = new AbortController());
    ranExamples = startRun(key);
    examplesRun("none", stop.signal).then((outcome) => {
      ranExamples = settled(ranExamples, key, outcome);
      redrawExamples();
    });
  }
  return ranExamples;
};

const showProgress = (progress) => {
  varyProgress = progress;
  if (varyStatus?.isConnected) varyStatus.textContent = runningText("read", progress);
};

const startVaried = () => {
  const key = variedKey();
  varyStop?.abort();
  const stop = (varyStop = new AbortController());
  varied = startRun(key);
  varyProgress = null;
  examplesRun("read", stop.signal, showProgress).then((outcome) => {
    varied = settled(varied, key, outcome);
    redrawExamples();
  });
};

const viewExamples = (into, refocus = false) => {
  const run = el("div", "run");
  const allLabel = el("label", "check");
  const allBox = el("input");
  allBox.type = "checkbox";
  allBox.checked = allVariations;
  allBox.addEventListener("change", () => {
    allVariations = allBox.checked;
    viewExamples(into);
  });
  allLabel.append(allBox, document.createTextNode("Show every variation"));
  run.append(enginePicker(), allLabel);
  examplesView = { into, run };
  const notice = poolNotice();
  if (notice) run.append(el("p", "notice info", notice));
  const typed = examplesFound();
  const trying = varied.running && varied.key === variedKey();
  const tried = !varied.running && varied.key === variedKey() && typed.found ? varied : null;
  const ran = tried && tried.found ? tried : typed;
  const status = (text) => {
    const p = el("p", "notice info", text);
    p.setAttribute("role", "status");
    run.append(p);
    return p;
  };
  if (typed.found && canVary(typed.found)) {
    const tryButton = el("button", "ghost", trying ? "Stop" : "Try other inputs");
    tryButton.title = trying ? "Stops trying other inputs" : "Runs each example again on inputs changed in ways that must not matter, as ergo test --vary read does";
    tryButton.addEventListener("click", () => {
      if (trying) varyStop.abort();
      else startVaried();
      viewExamples(into, true);
    });
    run.append(tryButton);
    if (trying) varyStatus = status(runningText("read", varyProgress));
    if (tried && tried.message) run.append(el("p", "notice", tried.message));
    if (tried && canRetry(tried)) run.append(retryButton(() => ((varied = IDLE), startVaried(), viewExamples(into, true))));
  }
  if (ran.running) status(runningText("none", null));
  else if (ran.message) {
    run.append(el("p", ran.info ? "notice info" : "notice", ran.message));
    if (ran === typed && canRetry(typed)) run.append(retryButton(() => ((ranExamples = IDLE), viewExamples(into, true))));
  }
  else if (ran.found === null) {
    const none = el("div", "buttons");
    none.append(el("p", "notice info", "This policy has no examples yet. Add as example adds the Report's input and params, and every outcome line, under tests.examples."), addButton());
    run.append(none);
  } else {
    const out = el("div", "lines tests");
    for (const line of testLines(ran.found, { all: allVariations, engine: ENGINE_LABELS[engine] })) {
      const row = el("div", line.mark ? "m-" + line.mark : null);
      row.style.paddingLeft = line.depth * 2 + "ch";
      if (line.mark) row.append(el("span", "mark", MARKS[line.mark] + " "));
      row.append(document.createTextNode(line.text));
      out.append(row);
    }
    run.append(out);
    const notice = tried && tried.found ? varyNotice(tried.found) : null;
    if (notice) {
      const status = el("p", "notice info", notice);
      status.setAttribute("role", "status");
      run.append(status);
    }
  }
  into.replaceChildren(run);
  if (refocus) run.querySelector("button.ghost")?.focus();
};

const NOTES = {
  markdown: "Write the policy as a document. The YAML follows it while the Markdown can say the policy.",
  blocks: "Each block sits next to the lines it came from.",
  policy: "The policy as Ergo reads it, in plain words.",
  doc: "A coloured edge marks text that Ergo acts on.",
  yaml: markdown
    ? "Edit the policy here. The report and the Markdown follow a moment after you stop typing, or straight away with Ctrl+Enter (⌘Enter)."
    : "Edit the policy here. The report follows a moment after you stop typing, or straight away with Ctrl+Enter (⌘Enter).",
  report: "Runs the policy on the input in your browser.",
  examples: "Runs the policy's examples on the engine you pick, as ergo test does, again each time the YAML changes. Try other inputs also runs them on changed inputs.",
};

const noteText = () => NOTES[noteView(layout)];

const mdView = $("mdview");
mdPane.append(mdView, mdNotes);
const cursor = $("cursor");
const copy = $("copy");
const copyLabel = copy.textContent;
const panes = Object.fromEntries(
  ["left", "right"].map((side) => {
    const root = $("pane-" + side);
    const tabs = {};
    const list = root.querySelector(".tablist");
    for (const view of pickable(markdown)) {
      const b = el("button", "tab", LABELS[view]);
      b.addEventListener("click", () => choose(side, view));
      tabs[view] = b;
      list.append(b);
    }
    const panel = el("div", "panel");
    panel.addEventListener("scroll", () => {
      if (syncing || layout[side] !== "blocks" || !shows("markdown")) return;
      syncing = true;
      src.scrollTop = panel.scrollTop;
      gutter.scrollTop = panel.scrollTop;
      follow();
      syncing = false;
    });
    return [side, { tabs, panel, body: root.querySelector(".body"), tools: root.querySelector(".tools") }];
  }),
);

const place = (into, node) => {
  if (node.parentNode !== into) into.replaceChildren(node);
};

const drawPane = (side, result) => {
  const pane = panes[side];
  const view = layout[side];
  for (const [name, b] of Object.entries(pane.tabs)) b.setAttribute("aria-selected", String(name === view));
  if (view === "markdown") {
    place(pane.body, mdPane);
    place(pane.tools, cursor);
    gutter.scrollTop = src.scrollTop;
    follow();
    return;
  }
  if (view === "yaml") {
    place(pane.body, yamlPane);
    place(pane.tools, copy);
    viewYaml();
    return;
  }
  pane.tools.replaceChildren();
  place(pane.body, pane.panel);
  if (view === "blocks") viewBlocks(result, pane.panel);
  else if (view === "policy") viewPolicy(pane.panel);
  else if (view === "doc") viewDoc(result, pane.panel);
  else if (view === "examples") viewExamples(pane.panel);
  else viewReport(pane.panel);
};

const choose = (side, view) => {
  const before = layout;
  layout = pick(layout, side, view);
  remember("layout", layoutText(layout));
  for (const s of ["left", "right"]) if (layout[s] !== before[s]) panes[s].panel.scrollTop = 0;
  if (last) render(last);
};

const stopStale = () => {
  if (stale(reported, reportKey())) reportStop.abort();
  if (stale(ranExamples, variedKey())) examplesStop.abort();
  if (stale(varied, variedKey())) varyStop.abort();
};

const render = (result) => {
  last = result;
  stopStale();
  drawSource();
  const lines = src.value.split("\n");
  const kinds = new Array(lines.length).fill("");
  for (const b of result.blocks) {
    for (let i = b.startLine; i <= b.endLine && i <= lines.length; i++) kinds[i - 1] = kindClass(b.kind);
  }
  const written = sentenceProblems(markdownEntries);
  const problems = markdown ? [...result.problems, ...written].sort((a, b) => a.line - b.line) : [];
  const badLines = new Set(problems.map((p) => p.line));
  gutter.replaceChildren(
    ...lines.map((_, i) => el("div", "gline" + (kinds[i] ? " k-" + kinds[i] : "") + (badLines.has(i + 1) ? " bad" : ""), String(i + 1))),
  );
  bands.replaceChildren(
    ...result.blocks
      .filter((b) => b.kind !== "prose")
      .map((b) => {
        const band = el("div", "band b-" + kindClass(b.kind));
        band.style.top = (b.startLine - 1) * LH + PAD + "px";
        band.style.height = (b.endLine - b.startLine + 1) * LH + "px";
        return band;
      }),
  );
  const counts = policyCounts(kept.policy);
  const found = markdown ? problems.length : kept.problems.length + sentenceProblems(yamlEntries).length;
  $("n-req").textContent = plural(counts.requirements, "requirement");
  $("n-chk").textContent = plural(counts.checks, "check");
  $("n-diag-wrap").textContent = plural(found, "problem");
  $("n-diag-wrap").classList.toggle("bad", found > 0);

  diags.hidden = problems.length === 0;
  diags.replaceChildren(
    ...problems.map((p) => {
      const b = el("button", "diag");
      b.append(el("span", "where", "line " + p.line), el("span", null, p.message));
      b.addEventListener("click", () => goto(p.line));
      return b;
    }),
  );

  showMarkdownNotes();
  if (!flashing) $("note").textContent = noteText();
  $("legend").classList.toggle("bare", !showsLegend(layout));
  drawPane("left", result);
  drawPane("right", result);
};

const goto = (line) => {
  if (!shows("markdown")) choose(layout.left === "blocks" ? "right" : "left", "markdown");
  src.scrollTop = Math.max(0, (line - 1) * LH - 60);
  src.focus();
  const pos = src.value.split("\n").slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0);
  src.setSelectionRange(pos, pos);
  const g = gutter.children[line - 1];
  if (g) {
    g.classList.add("hit");
    setTimeout(() => g.classList.remove("hit"), 700);
  }
};

let oldMarkdown = null;
const refresh = () => {
  if (src.value !== kept.markdown) src.value = kept.markdown;
  let result;
  try {
    result = compile(kept.markdown);
  } catch (e) {
    result = { policy: null, blocks: [], problems: [{ line: 1, message: "Ergo couldn't read this document. " + (e?.message ?? e) }] };
  }
  render(result);
  const edited = kept.yaml !== sampleYaml;
  const saved = saveEdit(storage, current, samples[current].source, edited ? kept.yaml : null, blocksYaml(oldMarkdown));
  $("s-edited").textContent = !edited ? "" : saved ? "your edited version" : "your edited version (not saved)";
  $("s-edited").title = edited && !saved ? "This browser won't let the page save your edit, so a reload gives the sample back." : "";
  $("s-edited").classList.toggle("unsaved", edited && !saved);
};

let timer = 0;
src.addEventListener("input", () => {
  drawSource();
  clearTimeout(timer);
  timer = setTimeout(() => {
    kept = fromMarkdown(kept, src.value);
    refresh();
  }, 150);
});
let yamlTimer = 0;
yamlBox.addEventListener("input", () => {
  drawYaml();
  yamlPending = true;
  clearTimeout(yamlTimer);
  yamlTimer = setTimeout(fromYamlBox, 300);
});
yamlBox.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
    e.preventDefault();
    fromYamlBox();
  }
});
yamlBox.addEventListener("scroll", () => {
  yamlHl.style.transform = `translate(${-yamlBox.scrollLeft}px, ${-yamlBox.scrollTop}px)`;
});
yamlBox.addEventListener("blur", () => {
  if (yamlPending) fromYamlBox();
  if (shows("yaml")) viewYaml();
});
src.addEventListener("paste", (e) => {
  if (src.value.trim()) return;
  const text = pastedPolicy(e.clipboardData?.getData("text/plain") ?? "");
  if (!text) return;
  e.preventDefault();
  kept = fromYaml(kept, text);
  refresh();
  flash("Took the pasted YAML as the policy.");
});
src.addEventListener("scroll", () => {
  if (syncing) return;
  syncing = true;
  gutter.scrollTop = src.scrollTop;
  follow();
  for (const side of ["left", "right"]) if (layout[side] === "blocks") panes[side].panel.scrollTop = src.scrollTop;
  syncing = false;
});
for (const ev of ["keyup", "click"]) {
  src.addEventListener(ev, () => {
    cursor.textContent = "line " + (src.value.slice(0, src.selectionStart).split("\n").length);
  });
}

const tip = el("div", "tip");
tip.hidden = true;
document.body.append(tip);
const hideTip = () => {
  tip.hidden = true;
};
let charWidth = 0;
const widthOf = (style) => {
  if (!charWidth) {
    const ctx = document.createElement("canvas").getContext("2d");
    ctx.font = `${style.fontSize} ${style.fontFamily}`;
    charWidth = ctx.measureText("M").width || 8;
  }
  return charWidth;
};
const cellAt = (box, e) => {
  const rect = box.getBoundingClientRect();
  const style = getComputedStyle(box);
  const charWidth = widthOf(style);
  return {
    line: Math.floor((e.clientY - rect.top - parseFloat(style.paddingTop) + box.scrollTop) / LH) + 1,
    col: Math.floor((e.clientX - rect.left - parseFloat(style.paddingLeft) + box.scrollLeft) / charWidth),
  };
};
const showTip = (e, box, entries) => {
  const { line, col } = cellAt(box, e);
  const entry = entryAt(entries, line, col);
  const found = entry && hoverOf(entry);
  if (!found || (found.problems.length === 0 && found.lines.length === 0)) return hideTip();
  tip.replaceChildren(...found.problems.map((m) => el("p", "bad", m)), ...found.lines.map((l, i) => el("p", i === 0 || found.problems.length === 0 ? null : "quiet", l)));
  tip.hidden = false;
  tip.style.left = Math.max(8, Math.min(e.clientX + 12, window.innerWidth - tip.offsetWidth - 8)) + "px";
  tip.style.top = Math.min(e.clientY + 18, window.innerHeight - tip.offsetHeight - 8) + "px";
};
for (const [box, entries] of [
  [src, () => markdownEntries],
  [yamlBox, () => yamlEntries],
]) {
  box.addEventListener("mousemove", (e) => showTip(e, box, entries()));
  for (const ev of ["mouseleave", "input", "scroll", "keydown", "blur"]) box.addEventListener(ev, hideTip);
}

const popup = el("div", "complete");
popup.hidden = true;
popup.setAttribute("role", "listbox");
document.body.append(popup);
let choices = null;
let accepting = false;
const closeComplete = () => {
  choices = null;
  popup.hidden = true;
};
const drawChoices = () => {
  popup.replaceChildren(
    ...choices.items.map((item, i) => {
      const row = el("div");
      row.setAttribute("role", "option");
      row.setAttribute("aria-selected", String(i === choices.index));
      row.append(el("span", null, item.text), el("small", null, item.kind));
      row.addEventListener("mousedown", (e) => {
        e.preventDefault();
        choices.index = i;
        acceptChoice();
      });
      return row;
    }),
  );
  popup.children[choices.index]?.scrollIntoView({ block: "nearest" });
};
const inputJson = () => {
  try {
    return JSON.parse(reportInput);
  } catch {
    return null;
  }
};
const openComplete = (box, forced) => {
  const before = box.value.slice(0, box.selectionStart);
  if (box.selectionStart !== box.selectionEnd || !sentenceParser) return closeComplete();
  const rows = before.split("\n");
  const line = rows.length;
  const col = rows[line - 1].length;
  const isMarkdown = box === src;
  const found = completionAt(isMarkdown ? "markdown" : "yaml", isMarkdown ? markdownEntries : yamlEntries, box.value.split("\n")[line - 1], line, col, {
    parser: sentenceParser,
    subjects: isMarkdown ? markdownSubjects : yamlSubjects,
    input: inputJson(),
    blockKind: isMarkdown ? blockKindAt(last?.blocks ?? [], line) : null,
  });
  if (!found || found.items.length === 0) return closeComplete();
  const typedText = box.value.slice(before.length - (col - found.from), before.length);
  if (!forced && typedText === "" && !before.endsWith(".")) return closeComplete();
  if (found.items.length === 1 && found.items[0].text === typedText) return closeComplete();
  choices = { box, start: before.length - col, from: found.from, to: found.to, items: found.items, index: 0 };
  popup.hidden = false;
  drawChoices();
  const rect = box.getBoundingClientRect();
  const style = getComputedStyle(box);
  popup.style.left = Math.min(rect.left + parseFloat(style.paddingLeft) + found.from * widthOf(style) - box.scrollLeft, window.innerWidth - popup.offsetWidth - 8) + "px";
  popup.style.top = Math.min(rect.top + parseFloat(style.paddingTop) + line * LH - box.scrollTop, window.innerHeight - popup.offsetHeight - 8) + "px";
};
const acceptChoice = () => {
  const { box, start, from, to, items, index } = choices;
  closeComplete();
  accepting = true;
  box.setRangeText(items[index].text, start + from, start + to, "end");
  box.dispatchEvent(new Event("input"));
  accepting = false;
};
for (const box of [src, yamlBox]) {
  box.addEventListener("input", () => {
    if (!accepting) openComplete(box, false);
  });
  box.addEventListener("keydown", (e) => {
    if (e.key === " " && e.ctrlKey) {
      e.preventDefault();
      openComplete(box, true);
    } else if (choices && choices.box === box) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        choices.index = (choices.index + (e.key === "ArrowDown" ? 1 : choices.items.length - 1)) % choices.items.length;
        drawChoices();
      } else if (e.key === "Tab" || (e.key === "Enter" && !e.ctrlKey && !e.metaKey)) {
        e.preventDefault();
        acceptChoice();
      } else if (e.key === "Escape") closeComplete();
    }
  });
  for (const ev of ["blur", "scroll", "click"]) box.addEventListener(ev, closeComplete);
}

const buttons = {};
const load = (which) => {
  current = which;
  for (const [name, b] of Object.entries(buttons)) b.setAttribute("aria-pressed", String(name === which));
  const source = samples[which].source;
  sampleYaml = fromMarkdown(EMPTY, source).yaml;
  const edit = savedEdit(storage, which, source);
  oldMarkdown = edit.old;
  const loaded = loadKept(which, source, edit, markdown);
  kept = loaded.kept;
  yamlBox.value = kept.yaml;
  drawYaml();
  if (loaded.note) flash(loaded.note);
  reportInput = JSON.stringify(samples[which].input, null, 2);
  reportParams = JSON.stringify(samples[which].params, null, 2);
  src.value = kept.markdown;
  src.scrollTop = 0;
  refresh();
};
for (const name of listed) {
  const b = el("button", null, name);
  b.setAttribute("aria-pressed", "false");
  b.addEventListener("click", () => load(name));
  buttons[name] = b;
  $("samples").insertBefore(b, $("s-reset"));
}
$("s-reset").addEventListener("click", () => {
  forgetEdit(storage, current, samples[current].source);
  load(current);
});

copy.addEventListener("click", async () => {
  const b = copy;
  try {
    await navigator.clipboard.writeText(kept.yaml);
    b.textContent = "Copied";
  } catch {
    b.textContent = "Blocked";
  }
  setTimeout(() => {
    b.textContent = copyLabel;
  }, 1400);
});

load(current);
