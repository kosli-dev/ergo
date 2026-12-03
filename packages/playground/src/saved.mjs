const PREFIX = "ergo-editor:";

/** A short fixed hash of a text, as 8 hexadecimal digits. It tells one shipped text from another and isn't meant for anything else. */
export const hashText = (text) => {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h.toString(16).padStart(8, "0");
};

/** The storage key an edit of the example `name` was saved under as Markdown, before the page kept YAML, tied to the text it shipped with (`shipped`). */
export const editKey = (name, shipped) => `${PREFIX}edit:${name}:${hashText(shipped)}`;

/** The storage key for the YAML edit of the example `name`, tied to the Markdown it shipped with (`shipped`), so a new shipped text starts from a clean slate. */
export const yamlKey = (name, shipped) => `${PREFIX}yaml:${name}:${hashText(shipped)}`;

const attempt = (run, fallback) => {
  try {
    return run();
  } catch {
    return fallback;
  }
};

const dropOthers = (storage, name, keep) => {
  const stale = [];
  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i);
    if (!keep.includes(key) && (key === PREFIX + name || key.startsWith(`${PREFIX}edit:${name}:`) || key.startsWith(`${PREFIX}yaml:${name}:`))) stale.push(key);
  }
  for (const key of stale) storage.removeItem(key);
  return stale.length > 0;
};

/** Reads the edit saved for the example `name` from `storage`. Returns `{text, shape, edited, dropped, old}`: the saved text, or `shipped` when there is none; `"yaml"` or `"markdown"`, the language of the text; whether the text was edited; whether edits saved for an older shipped text were removed; and the edit saved as Markdown, or `null`. An edit saved as Markdown, before the page kept YAML, comes back as Markdown until a YAML edit is saved for the same shipped text. Never throws: when the storage fails, it gives `shipped`. */
export const savedEdit = (storage, name, shipped) =>
  attempt(
    () => {
      const yaml = yamlKey(name, shipped);
      const markdown = editKey(name, shipped);
      const dropped = dropOthers(storage, name, [yaml, markdown]);
      const text = storage.getItem(yaml);
      const old = storage.getItem(markdown);
      if (text !== null) return { text, shape: "yaml", edited: true, dropped, old };
      return { text: old ?? shipped, shape: "markdown", edited: old !== null, dropped, old };
    },
    { text: shipped, shape: "markdown", edited: false, dropped: false, old: null },
  );

/** Saves the YAML `yaml` as the edit of the example `name`, and removes an edit of it saved as Markdown unless `keepOld` is true, as it is while that Markdown has problems and can't become YAML. `null` means the policy is the sample's, and removes the YAML edit. Returns `true` when saved, or `false` when the storage failed (and the saved YAML edit is removed). */
export const saveEdit = (storage, name, shipped, yaml, keepOld = false) => {
  const key = yamlKey(name, shipped);
  const saved = attempt(() => {
    if (yaml === null) storage.removeItem(key);
    else {
      storage.setItem(key, yaml);
      if (!keepOld) storage.removeItem(editKey(name, shipped));
    }
    return true;
  }, false);
  if (!saved) attempt(() => storage.removeItem(key), undefined);
  return saved;
};

/** Removes the edit saved for the example `name`, in YAML or in Markdown. Never throws. */
export const forgetEdit = (storage, name, shipped) =>
  attempt(() => {
    storage.removeItem(yamlKey(name, shipped));
    storage.removeItem(editKey(name, shipped));
  }, undefined);
