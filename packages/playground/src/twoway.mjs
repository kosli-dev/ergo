import { parseDocument } from "yaml";
import { compile, apply, render, normalise } from "@kosli/ergo-markdown";
import { yamlText } from "./lib.mjs";

const same = (a, b) => {
  if (a === b) return true;
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false;
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  const ka = Object.keys(a);
  const kb = Object.keys(b);
  return ka.length === kb.length && ka.every((k) => Object.hasOwn(b, k) && same(a[k], b[k]));
};

/** Reads a policy from YAML text. Returns `{policy, problems}`: when the text isn't YAML, or isn't a mapping, `policy` is `null` and each problem has a `path` like `line 3` and a message. */
export const readYaml = (text) => {
  const doc = parseDocument(text);
  if (doc.errors.length) {
    return {
      policy: null,
      problems: doc.errors.map((e) => ({
        path: "line " + (e.linePos?.[0]?.line ?? 1),
        message: e.message.split("\n")[0].replace(/ at line \d+, column \d+:?$/, ""),
      })),
    };
  }
  const policy = doc.toJS();
  if (!policy || typeof policy !== "object" || Array.isArray(policy)) {
    return { policy: null, problems: [{ path: "line 1", message: "a policy is a YAML mapping, starting with ergo_spec: v0.10-dev" }] };
  }
  return { policy, problems: [] };
};

const attempt = (run) => {
  try {
    return run();
  } catch (e) {
    return { markdown: null, changes: [], problems: [{ path: "policy", message: "Ergo couldn't write this policy as Markdown: " + (e?.message ?? e) }] };
  }
};

/** Changes the Markdown `source` so it matches the policy written in the YAML `text`. Returns `{markdown, changes, problems}` like `apply`. An empty `source` gets a new document, and a YAML policy that already matches `source` leaves it as it is. Never throws. */
export const editFromYaml = (source, text) => {
  const read = readYaml(text);
  if (!read.policy) return { markdown: null, changes: [], problems: read.problems };
  return attempt(() => {
    if (!source.trim()) {
      const out = render(read.policy);
      return { markdown: out.markdown, changes: out.markdown ? ["wrote a new document from the YAML"] : [], problems: out.problems };
    }
    const current = compile(source);
    if (current.policy && same(normalise(current.policy), normalise(read.policy))) return { markdown: source, changes: [], problems: [] };
    return apply(source, read.policy);
  });
};

/** What the page keeps before any policy is loaded: `yaml` is the text the page saves and runs, `policy` the policy read from it, `problems` why the YAML isn't a policy, `markdown` the Markdown view of it, and `unsaid` why the Markdown can't show it. */
export const EMPTY = { yaml: "", policy: null, problems: [], markdown: "", unsaid: [] };

const compiled = (text) => {
  try {
    return compile(text);
  } catch {
    return { policy: null };
  }
};

/** Takes the Markdown `text` typed in the Markdown view. When it compiles to a policy that differs from the kept one, the YAML is written again from it. While `unsaid` isn't empty, editing the Markdown is off, so it changes nothing. Returns what the page keeps next, in the shape of `EMPTY`. */
export const fromMarkdown = (kept, text) => {
  if (kept.unsaid.length) return kept;
  const result = compiled(text);
  if (!result.policy) return { ...kept, markdown: text };
  if (kept.policy && same(normalise(kept.policy), normalise(result.policy))) return { ...kept, markdown: text };
  return { yaml: yamlText(result.policy), policy: result.policy, problems: [], markdown: text, unsaid: [] };
};

/** Takes the YAML `text` typed in the YAML view. The page always keeps the text. When the Markdown can say the policy, the Markdown view is changed to match it; when it can't, the Markdown stays as it was and `unsaid` says why. Returns what the page keeps next, in the shape of `EMPTY`. */
export const fromYaml = (kept, text) => {
  const read = readYaml(text);
  if (!read.policy) return { yaml: text, policy: null, problems: read.problems, markdown: kept.markdown, unsaid: read.problems };
  const out = editFromYaml(compiled(kept.markdown).policy ? kept.markdown : "", text);
  if (out.markdown === null) return { yaml: text, policy: read.policy, problems: [], markdown: kept.markdown, unsaid: out.problems };
  return { yaml: text, policy: read.policy, problems: [], markdown: out.markdown, unsaid: [] };
};

/** Says whether text pasted into an empty Markdown view is a YAML policy (it has `ergo_spec`). Returns the text when it is, or `null`. */
export const pastedPolicy = (text) => (Object.hasOwn(readYaml(text).policy ?? {}, "ergo_spec") ? text : null);

/** The names of the samples the page lists, from `samples` (each `{source}`, in Markdown): all of them when `markdown` is true, else only those whose Markdown compiles to a policy, so each has YAML to show. */
export const sampleNames = (samples, markdown) => Object.keys(samples).filter((name) => markdown || compiled(samples[name].source).policy);

/** Says whether `markdown`, an edit saved as Markdown, has problems and so can't become YAML. `null` has none. */
export const blocksYaml = (markdown) => markdown !== null && !compiled(markdown).policy;

/** What the page keeps when it loads the sample `name`, whose Markdown is `source`, with `edit` as `savedEdit` read it. A YAML edit is kept as typed. A Markdown edit, saved before the page kept YAML, is turned into YAML when it compiles, and otherwise stays in the Markdown view next to the sample's YAML. `markdown` says whether the Markdown tabs are on. Returns `{kept, note}`, where `note` is a line to show once, or `null`. */
export const loadKept = (name, source, edit, markdown) => {
  const sample = fromMarkdown(EMPTY, source);
  const kept = edit.shape === "yaml" ? fromYaml(sample, edit.text) : fromMarkdown(sample, edit.text);
  if (edit.dropped) return { kept, note: `Your saved edit of ${name} was dropped, because the sample changed since you made it.` };
  if (edit.shape === "yaml" || !edit.edited || compiled(edit.text).policy) return { kept, note: null };
  const where = markdown ? "Fix it in the Markdown tab." : "Add ?markdown to the address to fix it in the Markdown tab.";
  return { kept, note: `Your edit of ${name}, saved as Markdown, has problems, so it can't become YAML. ${where}` };
};
