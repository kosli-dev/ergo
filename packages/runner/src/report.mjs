/** Turns an RFC 3339 time into its exact number of nanoseconds, as a raw JSON number. Throws when the browser can't hold such a number exactly. */
export const parseTime = (v) => {
  if (!JSON.rawJSON) throw new Error("this browser can't hold a time in nanoseconds exactly, so compare_time can't run here");
  if (v.length < 19 || /[\n\r\u2028\u2029]/.test(v)) throw new TypeError("not a time");
  const time = v.slice(0, 19);
  let end = 19;
  if (v[end] === ".") {
    end++;
    while (end < v.length && v[end] >= "0" && v[end] <= "9") end++;
  }
  const hasFraction = end > 20;
  const fraction = hasFraction ? v.slice(20, end) : "";
  const zone = v.slice(hasFraction ? end : 19);
  return JSON.rawJSON(String(BigInt(Date.parse(time + zone)) / 1000n * 1000000000n + BigInt(fraction.padEnd(9, "0").slice(0, 9))));
};

/** Wraps an evaluate function so it returns the first result, or `null` when there is none. */
export const makeRunner = (evaluate) => (doc) => {
  const out = evaluate(doc);
  return out?.length && out[0].result !== undefined ? out[0].result : null;
};

/** Builds the bytes of the JSON the report is made from: `{"input": ..., "policy": ..., "params": ...}`. The input and the params stay as typed, so big numbers aren't rounded. */
export const reportDocument = (inputText, policy, paramsText) =>
  new TextEncoder().encode(`{"input":${inputText.trim()},"policy":${JSON.stringify(policy)},"params":${paramsText.trim()}}`).buffer;

const NUMBER = /-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/y;

const decimal = (text) => {
  const m = /^(-?)([0-9]+)(?:\.([0-9]+))?(?:[eE]([+-]?[0-9]+))?$/.exec(text);
  if (!m) return null;
  const digits = (m[2] + (m[3] ?? "")).replace(/^0+/, "");
  const exponent = Number(m[4] ?? 0) - (m[3] ?? "").length;
  let last = digits.length;
  while (last > 0 && digits[last - 1] === "0") last--;
  const trimmed = digits.slice(0, last);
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

/** Runs a policy on an input and params with an engine from `loadEngines` and returns the report, or `null` when the engine gives none. `inputText` and `paramsText` are JSON texts, kept as typed so big numbers aren't rounded. `policy` is the policy as an object. Throws what the engine throws. */
export const report = (engine, { policy, inputText, paramsText }) => engine(inputText, policy, paramsText);

/** Turns a report into one table per requirement. Same as `reportTables`. */
export const tables = reportTables;
