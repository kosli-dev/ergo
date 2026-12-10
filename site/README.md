# Ergo site

The landing page and docs for Ergo, built with [Hugo](https://gohugo.io/) (0.157, extended).

## What follows the release and what follows `main`

Each page follows the release of what it describes, so nothing on the site is ahead of what people can install. These parts come from a release:

| Part                                 | From the release                                                                                              | Release it follows                                  |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| Getting started and the reference    | the tag's `README.md` and `REFERENCE.md`, with `X.Y.Z-dev` written `X.Y.Z` as in the released `ergo.rego`     | the latest `spec-vX.Y`                              |
| The tutorial                         | the tag's `assets/js/tutorial/`, `assets/css/tutorial.css`, `layouts/tutorial.html` and `content/tutorial.md` | the latest `spec-vX.Y`                              |
| The Ergo the tutorial runs           | the `ergo.rego` attached to the release, compiled to Wasm                                                     | the newest `rego-vX.Y.Z` that reads the latest spec |
| The bakery page's example            | the tag's `examples/`                                                                                         | the latest `spec-vX.Y`                              |
| The home page's examples and reports | the tag's `data/examples.yaml`, or this one when the tag has none                                             | the latest `spec-vX.Y`                              |
| "Ergo with OPA"                      | the tag's `OPA.md`                                                                                            | the latest `rego-vX.Y.Z`                            |
| "Ergo CLI"                           | the tag's `CLI.md`                                                                                            | the latest `rust-vX.Y.Z`                            |
| `ergo_spec` on the home page         | the `_spec` of the released `ergo.rego`                                                                       | the `ergo.rego` the tutorial runs                   |
| The spec link and `/spec/X.Y/`       | the published `spec-vX.Y` releases                                                                            | every `spec-vX.Y`                                   |

The docs and the OPA page always go together: the docs come from a tag that has `OPA.md` if and only if the OPA page is built, so the short README never ships without the page it links to, and the long README, which has the engines in it, never ships next to an OPA or CLI page. When the newest spec that a published `rego-vX.Y.Z` reads and the latest `rego-vX.Y.Z` both have `OPA.md`, the docs come from that spec. When only the latest `rego-vX.Y.Z` has it, because no spec release does yet, they come from that release. When neither has it, the site keeps the old layout, everything from the latest `rego-vX.Y.Z` tag, with no OPA or CLI page. The OPA page comes from the latest `rego-vX.Y.Z`, and the CLI page from the latest `rust-vX.Y.Z` when it has `CLI.md` and the OPA page is built. `prepare.sh` says which it chose and fails if the two ever disagree. `release.json` has empty `opa` and `cli` for a page that wasn't built, and a link to such a page turns into plain text. `check_build.py` fails when a docs page links to a page or a heading that isn't there.

Everything else follows `main`: the home page's layout, design and words, the other pages, the CSS other than `tutorial.css`, and the bakery page's text. The playground interface follows `main`, and its engines and samples follow releases.

## Run it locally

You need the tags, [OPA](https://www.openpolicyagent.org/), `curl`, `openssl`, Python 3 and Node 24. To see the site as it's deployed, from the latest release, you also need the [GitHub CLI](https://cli.github.com/), logged in:

```sh
git fetch --tags
site/prepare.sh
site/check.sh
hugo server -s site
```

To see your own changes instead, like tutorial steps for something that isn't released yet, build from the working tree:

```sh
site/prepare.sh --working-tree
site/check.sh
hugo server -s site
```

Then open http://localhost:1313. Hugo picks up edits to the working tree's tutorial, layouts, CSS and home page examples as you save them. Run `site/prepare.sh --working-tree` again after you change `ergo.rego`, `README.md`, `REFERENCE.md` or `examples/`.

`site/prepare.sh` writes what Hugo needs into folders git ignores, and Hugo stops with a message naming the script when they're missing:

- `site/prepared/` holds what comes from the release, laid out like `site/`, and where a file is in both, Hugo uses the one in `site/prepared/`. It always holds `README.md`, `REFERENCE.md`, `OPA.md` and `CLI.md` for the docs (the last two only when the release has them) and `examples/` for the bakery page, from the release or the working tree, so run the script again after you edit those. The example files end in `.txt`, and the released `ergo.rego` is `ergo.rego.txt`, because OPA loads every `.rego`, `.json` and `.yaml` file under the folder it's given, and they'd clash with the repo's own.
- `site/prepared/data/release.json` holds the versions the home page shows: the `ergo.rego` the tutorial runs, the tags that the OPA and CLI pages come from (`opa` and `cli`, empty in the old layout), the newest published `rust-vX.Y.Z` release (empty when there is none, and then the home page leaves it out), the newest published `spec-vX.Y` release, and the spec that `ergo.rego` reads.
- `site/assets/tutorial/` holds `ergo.rego` compiled to Wasm, and OPA's Wasm runtime.
- `site/static/spec/` holds the schemas of every published spec release, from `site/spec-schemas.sh`.

The script picks the newest `rego-vX.Y.Z`, `rust-vX.Y.Z` and `spec-vX.Y` releases by version, and ignores drafts, pre-releases and tags of any other shape. It fails when there's no such release, or when a release's tag isn't fetched. With `--working-tree`, it takes the spec and the Rust release from the `spec-vX.Y` and `rust-vX.Y.Z` tags instead, so it needs no GitHub CLI.

`site/check.sh` tests what `site/prepare.sh` wrote. From the working tree, it runs the tutorial's tests and checks the home page's examples against the working tree's `ergo.rego`. From the release, it runs the released tutorial's tests, checks the home page's examples against the released `ergo.rego`, and checks that the released tutorial still has what it needs from `main`: the CSS variables and classes it took from `ergo.css`, the partials its layout calls, and the files its scripts import.

After `hugo` builds the site, `site/check_build.py <folder>` checks that the built tutorial writes the spec of the Ergo it runs, that its script has the strings of the tutorial `site/prepare.sh` chose and none that only the other one has, that its page has that tutorial's layout and title, that its CSS has that `tutorial.css`'s classes, properties, colours and lengths, and that the home page shows the examples `site/check.sh` checked. That catches a mount in `hugo.toml` that lets `main`'s file win over the release's.

The deploy also builds `packages/playground` and `site/playground.sh` puts it at `/playground/` with a `noindex` meta tag, and also writes a small page at `/editor/` that sends old links on to it. The top navigation of every page links to it, and so does the home page's start section. `check_build.py` fails when the home page has no link to it, when `sitemap.xml` lists either page, or when either page has no `noindex` tag. `site/prepare-playground.sh <empty folder>` stages the playground and its Markdown compiler from the commit being deployed, takes the samples from the latest published `rego-vX.Y.Z` release, replaces `ergo.rego` with that release's asset, and stages the Rust sources from the latest published `rust-vX.Y.Z` release. Drafts and prereleases are excluded. The deploy builds both Rust Wasm packages with the released toolchain and the wasm-bindgen version in its lockfile, then reads the Rego release's sample catalogue and builds the staged playground. Before deployment it runs the playground tests inside that staged folder with the same catalogue, checking the current interface against the released Wasm, Rego and sample reports. The parser tests use the Rust release's sentence corpus. A failing test stops deployment. A new sample on `main` therefore does not require an engine release. It fails if either engine has no published release or a build fails. Local playground builds still use the working tree.

CI does all of this from the working tree and from the release on every pull request, and the deploy runs the release checks before it publishes.

## The tutorial

`/tutorial/` teaches check sentences one step at a time, with Ergo running in the reader's browser as Wasm. The logic that builds the policy and grades each step is in `assets/js/tutorial/lib.mjs`, with no page code in it. The steps' text, hints and goals are in the same file. Its tests, in `lib.test.mjs`, run the built Wasm.

## The home page's examples

The policies, inputs and reports in the hero, the "problem" section and the policy next to the notes come from `data/examples.yaml`. `site/check_examples.py` runs each policy and fails when the report says something else than the page: a row's subject, check, result or cause, or a value it shows. The page can leave out an input, like `require`. An input with `list: <field>` is shown on its own line as that field of each of its items, like `approvers: ann, bob`, so the line comes from the value the check compared. The Ergo policies leave out `ergo_spec`, and the page adds the spec of the `ergo.rego` it runs with.

The "Write the examples first" section shows a `tests` block and what `ergo test` prints for it, from `data/tests_example.yaml`. `site/check_tests_example.py` adds the block to the deploy policy, runs the `ergo` in `ERGO_BIN` and fails when its output or exit code differs from the page. CI runs it in the `docs-run-ergo` job, which has the `ergo` command.

## Files

| What                                   | Where                                                                                                                               |
| -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Landing page copy                      | front matter in `content/_index.md`                                                                                                 |
| Landing page layout                    | `layouts/home.html`                                                                                                                 |
| Home page examples                     | `data/examples.yaml`, checked by `check_examples.py`                                                                                |
| Docs page shell                        | `layouts/page.html`                                                                                                                 |
| How the docs are read                  | `content/docs/_content.gotmpl` and `[module]` in `hugo.toml`                                                                        |
| Styles and colour tokens               | `assets/css/ergo.css`                                                                                                               |
| Logo                                   | `static/brand/ergo-wordmark-white.svg` (master), inlined in `layouts/_partials/wordmark.html` and `mark.html`; `static/favicon.svg` |
| Tutorial page and layout               | `content/tutorial.md`, `layouts/tutorial.html`                                                                                      |
| Tutorial script and styles             | `assets/js/tutorial/`, `assets/css/tutorial.css`                                                                                    |
| Site settings (repo links, status bar) | `hugo.toml`                                                                                                                         |

## Edit the landing page copy

The words on the landing page live in the front matter of `content/_index.md`, one block per section. The examples and their reports are in `data/examples.yaml`.

Most text is Markdown, so `` `code` ``, `*emphasis*` and `**bold**` work. Write `==ergo==` to get the highlighted name. Headings, labels and button text are plain text.

## Deploy

GitHub Pages serves the site at https://ergo.finos.org. `.github/workflows/pages.yml` builds `site/` and deploys it each time the `test` workflow passes on `main`, and the release workflow starts it after each release. You can also run it by hand from the Actions tab, on `main`. Before an automatic build runs the tested commit, `.github/pages-source.sh` checks that it is part of `main`, so a run from an unmerged branch cannot supply build code.

The custom domain is set in the repo's **Settings → Pages**, with a DNS `CNAME` record pointing `ergo` at `finos-labs.github.io`.

## Colour is syntax

Each colour means one thing, everywhere:

| Colour | Hex       | Means                       |
| ------ | --------- | --------------------------- |
| Lime   | `#D6FF4D` | passed, evidence            |
| Signal | `#FE5431` | failed                      |
| Violet | `#733DF7` | system: `$` checks and keys |
| Paper  | `#F7F7EF` | human text                  |
| Ink    | `#080F1A` | structure, background       |
