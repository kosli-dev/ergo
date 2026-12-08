import test from "node:test";
import assert from "node:assert/strict";
import { editKey, yamlKey, hashText, savedEdit, saveEdit, forgetEdit } from "../src/saved.mjs";

const memory = (entries = {}) => {
  const map = new Map(Object.entries(entries));
  return {
    get length() {
      return map.size;
    },
    key: (i) => [...map.keys()][i] ?? null,
    getItem: (k) => (map.has(k) ? map.get(k) : null),
    setItem: (k, v) => map.set(k, String(v)),
    removeItem: (k) => map.delete(k),
    map,
  };
};

test("a saved edit is keyed by the sample's name and its shipped text", () => {
  assert.notEqual(yamlKey("bakery", "a"), yamlKey("bakery", "b"));
  assert.notEqual(yamlKey("bakery", "a"), yamlKey("any of", "a"));
  assert.notEqual(yamlKey("bakery", "a"), editKey("bakery", "a"));
  assert.equal(hashText("same"), hashText("same"));
});

test("an edit comes back while the sample is the same", () => {
  const storage = memory();
  saveEdit(storage, "bakery", "shipped", "edited");
  assert.deepEqual(savedEdit(storage, "bakery", "shipped"), { text: "edited", shape: "yaml", edited: true, dropped: false, old: null });
});

test("an edit saved against an older sample is dropped when the sample changes", () => {
  const storage = memory();
  saveEdit(storage, "bakery", "old sample", "edited");
  assert.deepEqual(savedEdit(storage, "bakery", "new sample"), { text: "new sample", shape: "markdown", edited: false, dropped: true, old: null });
  assert.equal(storage.map.size, 0);
});

test("an edit saved before edits were keyed by the sample is dropped", () => {
  const storage = memory({ "ergo-editor:bakery": "- from: `things`", "ergo-editor:any of": "kept" });
  assert.deepEqual(savedEdit(storage, "bakery", "shipped"), { text: "shipped", shape: "markdown", edited: false, dropped: true, old: null });
  assert.deepEqual([...storage.map.keys()], ["ergo-editor:any of"]);
});

test("nothing is saved while the policy is the shipped sample's", () => {
  const storage = memory();
  saveEdit(storage, "bakery", "shipped", null);
  assert.equal(storage.map.size, 0);
  saveEdit(storage, "bakery", "shipped", "edited");
  saveEdit(storage, "bakery", "shipped", null);
  assert.equal(storage.map.size, 0);
});

test("forgetting an edit gives the shipped sample back", () => {
  const storage = memory();
  saveEdit(storage, "bakery", "shipped", "edited");
  forgetEdit(storage, "bakery", "shipped");
  assert.deepEqual(savedEdit(storage, "bakery", "shipped"), { text: "shipped", shape: "markdown", edited: false, dropped: false, old: null });
});

test("storage that throws leaves the shipped sample and saves nothing", () => {
  const broken = {
    get length() {
      throw new Error("blocked");
    },
    getItem() {
      throw new Error("blocked");
    },
    setItem() {
      throw new Error("blocked");
    },
    removeItem() {
      throw new Error("blocked");
    },
  };
  assert.deepEqual(savedEdit(broken, "bakery", "shipped"), { text: "shipped", shape: "markdown", edited: false, dropped: false, old: null });
  assert.equal(saveEdit(broken, "bakery", "shipped", "edited"), false);
  assert.doesNotThrow(() => forgetEdit(broken, "bakery", "shipped"));
});

test("a save reports whether it worked", () => {
  const storage = memory();
  assert.equal(saveEdit(storage, "bakery", "shipped", "edited"), true);
  assert.equal(saveEdit(storage, "bakery", "shipped", null), true);
});

test("a save that fails removes the older edit, so a reload never shows it as current", () => {
  const storage = memory();
  saveEdit(storage, "bakery", "shipped", "edit A");
  storage.setItem = () => {
    throw new Error("QuotaExceededError");
  };
  assert.equal(saveEdit(storage, "bakery", "shipped", "edit B"), false);
  assert.deepEqual(savedEdit(storage, "bakery", "shipped"), { text: "shipped", shape: "markdown", edited: false, dropped: false, old: null });
});


test("an edit saved as Markdown before the page kept YAML comes back as Markdown, each time until its YAML is saved", () => {
  const storage = memory({ [editKey("bakery", "shipped")]: "old markdown" });
  for (let i = 0; i < 2; i++) assert.deepEqual(savedEdit(storage, "bakery", "shipped"), { text: "old markdown", shape: "markdown", edited: true, dropped: false, old: "old markdown" });
});

test("saving YAML keeps an old Markdown edit that is told to stay, and loading it says so", () => {
  const storage = memory({ [editKey("bakery", "shipped")]: "old markdown" });
  saveEdit(storage, "bakery", "shipped", "its yaml", true);
  assert.deepEqual(savedEdit(storage, "bakery", "shipped"), { text: "its yaml", shape: "yaml", edited: true, dropped: false, old: "old markdown" });
  assert.deepEqual([...storage.map.keys()].sort(), [editKey("bakery", "shipped"), yamlKey("bakery", "shipped")].sort());
});

test("once the YAML of an old Markdown edit is saved, the Markdown edit is removed", () => {
  const storage = memory({ [editKey("bakery", "shipped")]: "old markdown" });
  saveEdit(storage, "bakery", "shipped", "its yaml");
  assert.deepEqual(savedEdit(storage, "bakery", "shipped"), { text: "its yaml", shape: "yaml", edited: true, dropped: false, old: null });
  assert.deepEqual([...storage.map.keys()], [yamlKey("bakery", "shipped")]);
});

test("forgetting an edit removes an old Markdown edit too", () => {
  const storage = memory({ [editKey("bakery", "shipped")]: "old markdown" });
  saveEdit(storage, "bakery", "shipped", "its yaml");
  storage.setItem(editKey("bakery", "shipped"), "old markdown");
  forgetEdit(storage, "bakery", "shipped");
  assert.equal(storage.map.size, 0);
});
