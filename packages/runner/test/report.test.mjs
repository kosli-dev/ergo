import test from "node:test";
import assert from "node:assert/strict";
import { parseJson, reportTables, makeRunner, reportDocument, unroundable, parseTime } from "../src/index.mjs";

test("JSON that does not parse is reported with what it was", () => {
  const out = parseJson("{", "input");
  assert.equal(out.ok, false);
  assert.match(out.message, /^The input isn't valid JSON yet\./);
});

test("any JSON is accepted, as Ergo takes any input and params", () => {
  assert.deepEqual(parseJson("[]", "params"), { ok: true, value: [] });
  assert.deepEqual(parseJson("null", "input"), { ok: true, value: null });
  assert.deepEqual(parseJson('"x"', "params"), { ok: true, value: "x" });
  assert.deepEqual(parseJson('{"a": 1}', "params"), { ok: true, value: { a: 1 } });
});

test("the report's document holds the input and params as written, so no number is rounded", () => {
  const doc = reportDocument('{"n": 9007199254740993, "d": 1.0000000000000001}', { p: 1 }, "[1e400]");
  assert.ok(doc instanceof ArrayBuffer);
  assert.equal(
    new TextDecoder().decode(doc),
    '{"input":{"n": 9007199254740993, "d": 1.0000000000000001},"policy":{"p":1},"params":[1e400]}',
  );
});

test("numbers a JavaScript number can't hold as written are found, and strings are skipped", () => {
  assert.deepEqual(
    unroundable('{"a": 9007199254740993, "b": 1.0000000000000001, "c": 1e400, "s": "9007199254740993"}'),
    ["9007199254740993", "1.0000000000000001", "1e400"],
  );
  assert.deepEqual(unroundable('{"a": 9007199254740992, "b": 1.50, "c": 1e2, "d": -0.1, "e": 2.5e-3}'), []);
  assert.deepEqual(unroundable('{"s": "a\\"b 99999999999999999999", "n": 1}'), []);
});

test("the runner passes input, policy and params together and returns null when there is no result", () => {
  let seen;
  const run = makeRunner((doc) => {
    seen = doc;
    return [{ result: { compliant: true } }];
  });
  const doc = reportDocument('{"a": 1}', { p: 1 }, '{"q": 1}');
  assert.deepEqual(run(doc), { compliant: true });
  assert.equal(seen, doc);
  assert.equal(makeRunner(() => [])(doc), null);
  assert.equal(makeRunner(() => [{}])(doc), null);
});

const report = {
  requirements: { cake: { status: "not_met" } },
  results: [
    { requirement: "cake", check: "$well_formed", subject: { type: "batch", id: null }, passed: true, cause: "satisfied" },
    { requirement: "cake", check: "nut_free", subject: { type: "batch", id: "b1" }, passed: true, cause: "satisfied" },
    { requirement: "cake", check: "temp_ok", subject: { type: "batch", id: "b1" }, passed: false, cause: "value" },
    { requirement: "cake", check: "nut_free", subject: { type: "batch", id: "b2" }, passed: false, cause: "absent" },
    { requirement: "other", check: "x", subject: { type: "batch", id: "z" }, passed: true, cause: "satisfied" },
  ],
};

test("the report becomes one table per requirement with subjects as rows and checks as columns", () => {
  const [cake] = reportTables(report);
  assert.equal(cake.name, "cake");
  assert.equal(cake.status, "not_met");
  assert.deepEqual(cake.checks, ["nut_free", "temp_ok"]);
  assert.deepEqual(cake.rows.map((r) => r.subject), ['"b1"', '"b2"']);
  assert.deepEqual(cake.rows[0].cells.temp_ok, { passed: false, cause: "value" });
  assert.equal(cake.rows[1].cells.temp_ok, undefined);
});

test("rows about the requirement itself are kept apart from the subjects", () => {
  const [cake] = reportTables(report);
  assert.deepEqual(cake.general, [{ check: "$well_formed", passed: true, cause: "satisfied" }]);
});

test("a subject inside a parent says which parent", () => {
  const [t] = reportTables({
    requirements: { r: {} },
    results: [{ requirement: "r", check: "c", subject: { type: "pr", id: "7", in: { artifact: "sha-1" } }, passed: true, cause: "satisfied" }],
  });
  assert.equal(t.rows[0].subject, '"7" in artifact "sha-1"');
});

test("no report gives no tables", () => {
  assert.deepEqual(reportTables(null), []);
});

test("a subject's label shows its id as JSON, so 1 and \"1\" are two rows", () => {
  const [t] = reportTables({
    requirements: { r: { status: "not_met" } },
    results: [
      { requirement: "r", check: "ok", subject: { id: 1 }, passed: false, cause: "value" },
      { requirement: "r", check: "ok", subject: { id: "1" }, passed: true, cause: "satisfied" },
    ],
  });
  assert.deepEqual(t.rows, [
    { subject: "1", cells: { ok: { passed: false, cause: "value" } } },
    { subject: '"1"', cells: { ok: { passed: true, cause: "satisfied" } } },
  ]);
});

test("two subjects with the same id stay two rows, so a failure is never overwritten", () => {
  const [t] = reportTables({
    requirements: { r: { status: "not_met" } },
    results: [
      { requirement: "r", check: "a", subject: { id: "x" }, passed: false, cause: "value" },
      { requirement: "r", check: "b", subject: { id: "x" }, passed: true, cause: "satisfied" },
      { requirement: "r", check: "a", subject: { id: "x" }, passed: true, cause: "satisfied" },
      { requirement: "r", check: "b", subject: { id: "x" }, passed: true, cause: "satisfied" },
    ],
  });
  assert.equal(t.rows.length, 2);
  assert.deepEqual(t.rows[0].cells.a, { passed: false, cause: "value" });
  assert.deepEqual(t.rows[1].cells.a, { passed: true, cause: "satisfied" });
});

test("a subject's $applies row and its check rows share one row, whatever order they come in", () => {
  const [t] = reportTables({
    requirements: { r: { status: "not_met" } },
    results: [
      { requirement: "r", check: "$applies", subject: { id: 1 }, passed: true, cause: "satisfied" },
      { requirement: "r", check: "$applies", subject: { id: "1" }, passed: true, cause: "satisfied" },
      { requirement: "r", check: "ok", subject: { id: 1 }, passed: false, cause: "absent" },
      { requirement: "r", check: "ok", subject: { id: "1" }, passed: true, cause: "satisfied" },
    ],
  });
  assert.deepEqual(
    t.rows.map((r) => [r.subject, Object.keys(r.cells), r.cells.ok.passed]),
    [
      ["1", ["$applies", "ok"], false],
      ['"1"', ["$applies", "ok"], true],
    ],
  );
});

const timeOf = (v) => {
  try {
    return JSON.stringify(parseTime(v));
  } catch (e) {
    return `${e.name}`;
  }
};

test("parseTime reads zones, fractions of any length and refuses what the regex refused", () => {
  assert.equal(timeOf("2024-01-02T03:04:05Z"), "1704164645000000000");
  assert.equal(timeOf("2024-01-02T03:04:05.5Z"), "1704164645500000000");
  assert.equal(timeOf("2024-01-02T03:04:05.1234567899999Z"), "1704164645123456789");
  assert.equal(timeOf("2024-01-02T03:04:05.123+02:00"), "1704157445123000000");
  assert.equal(timeOf("2024-01-02T03:04:05.Z"), "RangeError");
  assert.equal(timeOf("2024-01-02T03:04:05"), `${BigInt(Date.parse("2024-01-02T03:04:05")) * 1000000n}`);
  assert.equal(timeOf("2024-01-02T03:04:05." + "0".repeat(5000) + "Z"), "1704164645000000000");
  assert.equal(timeOf("short"), "TypeError");
  assert.equal(timeOf(""), "TypeError");
  assert.equal(timeOf("2024-01-02T03:04:05\nZ"), "TypeError");
  assert.equal(timeOf("2024-01-02\nT03:04:05Z"), "TypeError");
  assert.equal(timeOf("2024-01-02T03:04:05Z\n"), "TypeError");
  assert.equal(timeOf("2024-01-02T03:04:05 Z"), "TypeError");
});

test("unroundable trims trailing zeros of long runs and keeps what they mean", () => {
  const z = (n) => "0".repeat(n);
  assert.deepEqual(
    unroundable(`{"a": 1${z(30)}, "b": 0.${z(40)}1, "c": 0.${z(40)}, "d": 1.5${z(30)}, "e": 12345678901234567890${z(30)}, "f": 1.${z(20)}1}`),
    [`12345678901234567890${z(30)}`, `1.${z(20)}1`],
  );
  assert.deepEqual(unroundable(`{"a": 0.0, "b": 100e-2, "c": 1${z(5000)}e-5000}`), []);
});
