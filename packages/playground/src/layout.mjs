/** The views the playground can show, in the order the pickers list them. */
export const VIEWS = ["yaml", "report", "examples", "policy", "markdown", "blocks", "doc"];

/** The name each view shows. */
export const LABELS = { yaml: "YAML", report: "Report", examples: "Examples (experimental)", policy: "Policy", markdown: "Markdown (experimental)", blocks: "Blocks", doc: "Document" };

/** The views shown when nothing else was chosen: YAML on the left and the Report on the right. */
export const DEFAULT_LAYOUT = { left: "yaml", right: "report" };

/** Shows `view` on `side` (`"left"` or `"right"`) and returns the new layout. When the other side already shows it, the two sides swap. */
export const pick = (layout, side, view) => {
  const other = side === "left" ? "right" : "left";
  if (layout[side] === view) return layout;
  if (layout[other] === view) return { [side]: view, [other]: layout[side] };
  return { ...layout, [side]: view };
};

/** The views that show the Markdown, and that the page hides unless its URL has `?markdown`. */
export const MARKDOWN_VIEWS = ["markdown", "blocks", "doc"];

const shown = (layout, markdown) => {
  if (markdown) return layout;
  const hidden = (view) => MARKDOWN_VIEWS.includes(view);
  const left = hidden(layout.left) ? (layout.right === "yaml" ? "report" : "yaml") : layout.left;
  const right = hidden(layout.right) ? (left === "yaml" ? "report" : "yaml") : layout.right;
  return { left, right };
};

/** Reads a layout from its JSON text. Anything that isn't two different views gives `DEFAULT_LAYOUT`. When `markdown` is false, a pane saved on a view in `MARKDOWN_VIEWS` opens on YAML, or on the Report when the other pane shows YAML. */
export const readLayout = (text, markdown = true) => {
  try {
    const { left, right } = JSON.parse(text);
    if (VIEWS.includes(left) && VIEWS.includes(right) && left !== right) return shown({ left, right }, markdown);
  } catch {
    return DEFAULT_LAYOUT;
  }
  return DEFAULT_LAYOUT;
};

/** Writes a layout as JSON text, for storing. */
export const layoutText = (layout) => JSON.stringify({ left: layout.left, right: layout.right });

/** Gives the view the note under the page is about: the pane you edit (`"yaml"` or `"markdown"`, the left one when both), else the right pane. */
export const noteView = (layout) => [layout.left, layout.right].find((v) => v === "yaml" || v === "markdown") ?? layout.right;

/** Says whether the colour legend is worth showing: some open pane shows Markdown or Blocks, the views that colour lines the way it says. */
export const showsLegend = (layout) => [layout.left, layout.right].some((v) => v === "markdown" || v === "blocks");

/** Says whether the page shows the Markdown tabs: true when the query string `search`, like `location.search`, has `markdown`. */
export const markdownOn = (search) => new URLSearchParams(search).has("markdown");

/** The views the pickers list: every view when `markdown` is true, else every view but those in `MARKDOWN_VIEWS`. */
export const pickable = (markdown) => (markdown ? VIEWS : VIEWS.filter((v) => !MARKDOWN_VIEWS.includes(v)));

/** What the Report view can show under its boxes: the tables, or the outcome lines that `ergo report --format outcome` prints. */
export const REPORT_SHOWS = ["tables", "outcome"];

/** Reads what the Report view shows from its saved text. Anything that isn't one of `REPORT_SHOWS` gives the tables. */
export const readReportShow = (text) => (REPORT_SHOWS.includes(text) ? text : "tables");
