# Working on Ergo

Ergo is a Rego library that turns policy evaluation into a structured report. Users take `ergo.rego` from a release and copy it into their own projects, so what we release has to stay a single file with no dependencies.

## Files

- `engines/rego/src/` holds the Rego engine in parts, one folder per area and one file per topic, like `src/checks/compare.rego`. Each part starts with `package ergo` and `import rego.v1`. `src/package.rego` holds the license header and the `METADATA` annotation above `package ergo`, and nothing else.
- `.github/build-ergo.sh` joins the parts into `dist/ergo.rego`, the single file people use, and writes `dist/ergo.rego.map`, which says which part each of its lines comes from. It puts `package.rego` first and the other parts after it, sorted by path, without their `package` and `import` lines. `dist/` isn't committed, so run it after changing a part and before any check. `.github/build-ergo.sh where` reads `dist/ergo.rego:<line>` lines and prints the part and line each one comes from.
- `engines/rego/README.md` is the contributors' page for those parts: the order of the folders and the rule that a call may not point to a later one. `engines/rego/layers-known.txt` lists the calls that still do.
- `engines/rego/tests/` holds its tests, all in `package ergo_test`. A test that calls a rule whose name starts with `_` sits beside that rule's part, like `tests/checks/leaf_ops_test.rego`. A test that goes through `report`, `violations`, `compile` or `as_sentences` sits in a file named after its feature, like `tests/for_lines_test.rego`, and helpers that more than one file uses are in `tests/support_test.rego`. Its name ends in `_test` so that Regal lets it call rules whose names start with `_`, as it does for test files.
- `spec/` is the spec Ergo implements: what each check means as named rules, the syntax, JSON Schemas for a policy and a report, and cases that pin the rules down. `spec/README.md` explains it.
- `engines/rego/tests/spec_test.rego` runs every case in `spec/cases` against `ergo.rego`.
- `README.md` says what Ergo is and walks a new user through a first policy and its report, the same for both engines.
- `OPA.md` is the page for `ergo.rego`: install, how to run it with OPA, Wasm, numbers, `ergo.compile`. `CLI.md` is the page for the `ergo` command: install, how to run it, exit codes, how it reads YAML.
- `REFERENCE.md` describes every field, operator, cause and report entry of the language, the same for both engines.
- `GLOSSARY.md` says what the words the code uses mean (subject, entry, item, root, focus, problem, fault, cause), the same for both engines, and lists where the code doesn't use them the same way yet.
- `CONTRIBUTING.md` holds the FINOS governance: the Technical Charter, the DCO sign-off, the Technical Steering Committee (TSC) and its votes. Under "Working on Ergo" it tells people how to report bugs and send changes, and points them here for the rules.
- `MAINTAINERS.md` lists the maintainers, who are the voting members of the TSC, and says changes to the list go in a pull request approved by a TSC vote.
- `technical-charter.pdf` is the project's Technical Charter. It's a PDF on purpose, so a normal pull request doesn't edit it: `CONTRIBUTING.md` says a change to the charter needs a two-thirds vote of the whole TSC and approval by LF Projects.
- `SECURITY.md` says which releases get fixes and how to report a vulnerability in private.
- `NOTICE` has the FINOS note, the copyright line and the license chosen for each third-party dependency that offers a choice.
- `LICENSE.spdx` describes the package (name, originator, home page, declared license Apache-2.0) in SPDX format.
- `CHANGELOG.md` says what each release of `ergo.rego` changed. The spec has its own in `spec/CHANGELOG.md`, and the Rust engine in `engines/rust/CHANGELOG.md`. A change in what a check means goes in `spec/CHANGELOG.md`, and an engine's own fixes go in that engine's file.
- `CODE_OF_CONDUCT.md` only points to the FINOS Community Code of Conduct.
- `.github/ISSUE_TEMPLATE/` and `.github/pull_request_template.md` are the forms GitHub shows for new issues and pull requests.
- `examples/` holds worked examples. Each one has an input, the same policy in plain Rego and with Ergo, and tests that pin what both versions report.
- `engines/rust/` is a second engine, in Rust. It's a Cargo workspace with five crates: `ergo-policy-sentences` reads sentences and nothing else, `ergo-policy-engine` builds the report, `ergo-policy-cli` is the `ergo` command that prints a report or the violations from JSON or YAML files, and `ergo-policy-wasm` and `ergo-policy-sentences-wasm` wrap them for a browser. Its tests run every case in `spec/cases`, and `engines/rust/known-failures.txt` lists the ones it still fails.
- The spec has engine rules and runner rules (see `spec/README.md`). A runner rule lands in the shared Rust code (`engines/rust/engine/src/examples.rs` and `outcome.rs`), in the Wasm result (`engines/rust/wasm`) and in `packages/runner`, in the same pull request, never in the CLI alone. The runner exists only in Rust: `ergo test --engine rego` builds the reports with `ergo.rego` and checks the examples in Rust, and `ergo.rego` never reads examples.
- `packages/` holds Node tools that build on Ergo, in one pnpm workspace. Someone who only copies `ergo.rego` never needs them.
- `packages/markdown/` compiles a policy written in Markdown into a policy object. It's an experiment, not published.
- `packages/playground/` builds the playground, the web page the site links to as "Try Ergo". It opens on a policy in YAML beside its report, from the Rego engine (`ergo.rego`) or the Rust engine, run in the page. Other tabs show the policy, and let you write it in Markdown, with what the compiler read and the document as a reader sees it. It also reads each sentence with the Rust sentence parser, `ergo-policy-sentences-wasm`, to underline what's written wrong, colour the words, say how a sentence reads and suggest what to type next.

## Checks

`.github/checks.sh` runs most of the commands below, one at a time, and lists at the end the ones that failed. With no flag it runs the quick ones, `--rego` adds `opa test` and the strict `opa eval`, `--spec` adds the checks that need the virtual environment, `--rust` adds the Docker ones, and `--all` is all three. It leaves out the Wasm runs and the coverage run. The list below says what each check means, so change a command there and in the script together. `.github/checks_test.sh` tests the script.

Run these before saying a change is done:

```sh
.github/build-ergo.sh
.github/build-ergo_test.sh
opa check --strict engines/rego dist spec:spec examples:examples --ignore src
opa check --strict --schema .github/closed-input-schema.json dist/ergo.rego
opa capabilities --current | jq '.builtins |= map(select(.nondeterministic != true))' > /tmp/ergo-deterministic.json && opa check --strict --capabilities /tmp/ergo-deterministic.json dist/ergo.rego
opa fmt --list engines/rego examples engines/rust/sentences/tests/oracle
opa test engines/rego dist spec:spec examples:examples --ignore src --timeout 240s
opa eval --strict-builtin-errors -d engines/rego -d dist -d spec:spec -d examples:examples --ignore src --format raw 'count(data) > 0'
regal lint --disable-all --enable-category bugs --disable redundant-existence-check engines/rego examples engines/rust/sentences/tests/oracle
.github/rego-folders.sh
.github/rego-folders_test.sh
python3 .github/rego-layers.py
.github/rego-layers_test.sh
.github/no-inline-tests.sh
.github/no-inline-tests_test.sh
.github/no-array-data.sh
.github/no-array-data_test.sh
.github/dump-diff_test.sh
.github/pr-facts_test.sh
.github/pairs-facts_test.sh
.github/body-facts_test.sh
.github/message-cuts_test.sh
.github/rules_test.sh
.github/gitattributes_test.sh
.github/notice-ships.sh
.github/notice-ships_test.sh
.github/matrix-facts_test.sh
.github/spec-placeholder.sh
.github/spec-placeholder_test.sh
.github/docs-run.sh
.github/docs-run_test.sh
.github/docs-run-release_test.sh
.github/release-version-check_test.sh
.github/rego-part-tests_test.sh
.github/mutants-facts_test.sh
python3 spec/check_rules.py
python3 spec/sweep_test.py
python3 spec/sentences_corpus.py --check
python3 spec/check_rules_test.py
python3 spec/rule_examples_test.py
python3 spec/rule_examples.py --check
python3 -m venv /tmp/ergo-venv && /tmp/ergo-venv/bin/pip install --quiet jsonschema==4.26.0 abnf==2.9.0 && /tmp/ergo-venv/bin/python .github/spec-schemas.py
/tmp/ergo-venv/bin/python spec/check_grammar.py
/tmp/ergo-venv/bin/python spec/check_grammar.py --rust 'docker run --rm -i -v "$PWD":/src -v ergo-rust-target:/target -v ergo-cargo-registry:/usr/local/cargo/registry ergo-rust cargo run --locked -q --release -p ergo-policy-sentences --example read'
```

Run them from the repo root. The scripts behind the `_test.sh` lines, and the ones that only inform (`pr-facts.sh`, `pairs-facts.sh`, `matrix-facts.sh`, `mutants-facts.sh`, `body-facts.sh`, `sync-facts.sh`, `diff-types.py`, `property-check.py`), are described in [`.github/SCRIPTS.md`](.github/SCRIPTS.md). A pull request that changes Rust reports puts the output of `.github/pr-facts.sh` in its body. Run `.github/setup-merge-drivers.sh` once per clone so `engines/rust/known-failures.txt` merges without conflicts. The last three lines use a virtual environment that holds `jsonschema` and `abnf`, and the last one the Docker image that [`engines/rust/README.md`](engines/rust/README.md) builds; it's outside the repo, because some Pythons, like Homebrew's, refuse `pip install` outside one.

`opa fmt --list` should print nothing. If it prints file names, run `opa fmt -w` on them.

The second `opa check` compiles `ergo.rego` the way a host does when it checks `input` against a closed JSON Schema, and should print nothing. If it fails with `undefined ref: input[...]`, Ergo reads something from `input` that the `METADATA` annotation above `package ergo` doesn't declare.

The third `opa check` compiles `ergo.rego` without the built-ins OPA marks as nondeterministic, like `opa.runtime`, `time.now_ns` and `http.send`, and should print nothing. Their answer depends on the machine, not on the policy and the input, and a report must depend only on the policy, the input and the params. A host that runs other people's policies in a sandbox can leave those built-ins out, and then Ergo wouldn't compile there. If it fails with `undefined function`, find a way that doesn't read the machine.

The `opa eval` command runs every test again with `--strict-builtin-errors`, which turns a built-in given the wrong type into an error, and should print `true`. If it prints an error, check the value's type before the built-in on that line, so that Ergo gives the same report with or without the flag. That command is the full local check, since it evaluates all of `data`. CI splits the same check into four parts by test with `.github/strict-part-tests.sh`, so it doesn't evaluate rules that no test reaches.

The `regal lint` command runs [Regal](https://www.openpolicyagent.org/projects/regal)'s rules for likely bugs, and should say `No violations found`. One of them, `leaked-internal-reference`, fails when a file outside `package ergo` calls a rule whose name starts with `_`. Test files are allowed to. `redundant-existence-check` is off because it flags `_verdict_cause(passed) := "satisfied" if passed`, where `if passed` is what stops a `false` from counting as satisfied. The flags are on the command line and not in `.regal/config.yaml`.

Every OPA command here names the folders it loads, and none of them scans the repo, so the workflow files under `.github`, the workspace under `packages` and the Rust engine's test data under `engines/rust` are never loaded as data. OPA puts a JSON or YAML file at a data path that starts from the folder it was given, so `spec:spec` and `examples:examples` keep the cases at `data.spec` and the examples' inputs at `data.examples`, where the tests read them. `engines/rego` and `dist` hold no data, so they need no prefix. The commands that run Ergo load `dist` and `--ignore src`, so they run the built file and skip the parts, which would define every rule a second time. `--ignore` matches a file or folder name anywhere below the folders given, and `engines/rego/src` is the only folder named `src` there. `opa fmt` and `regal lint` read the parts, not the built file. A new folder with Rego under `engines/rego/src` or `engines/rego/tests` needs nothing more. Any other new folder with Rego has to be added to these commands, to `.github/workflows/test.yml` and to `.github/rego-folders.sh`, which fails in CI when a tracked Rego file is in a folder no command loads. `.github/no-array-data.sh` fails when a tracked JSON file directly in `engines/rego`, `spec`, `examples` or `dist` isn't an object, because OPA puts it at the data path of the folder and a list conflicts with the other files there; keep such files in `.github`.

When you change anything under `packages/`, run these too, one at a time:

```sh
cd packages
pnpm install --frozen-lockfile
pnpm check
pnpm test
pnpm -r bundle
```

`pnpm test` fails when a line under `packages/markdown/src` isn't reached by a test. Its tests also build `dist/ergo.rego` and run `ergo.report` with opa on every case in `packages/markdown/cases` that has an input. The editor's tests build the page, which compiles `ergo.rego` to Wasm with the `opa` on your PATH, and check that each sample gives the report its case expects. They also need the Rust engine built to Wasm in `engines/rust/wasm/pkg` and the sentence parser in `engines/rust/sentences-wasm/pkg`: see "Building for a browser" in `engines/rust/README.md`.

When you change `engines/rust/`, run its checks too. There's no need for Rust on your machine: `engines/rust/README.md` has the Docker command, which runs `cargo fmt --check`, Clippy with warnings as errors, the tests, and a Wasm build of `ergo-policy-sentences`. Use `-j 4` and run one at a time, because a full build takes every core otherwise. The Rust version is pinned in `engines/rust/rust-toolchain.toml` and the `Dockerfile` next to it; change both together. CI runs the same checks in the `tests-rust` job.

A change that only adds or changes spec cases can break those checks too, so run the whole `cargo test` for it. Rust runs every case, and the sentence oracle in `engines/rust/sentences/tests/oracle` needs a row for every sentence in the cases. `python3 engines/rust/sentences/tests/oracle/validate.py` checks the rows against `ergo.rego` with the `opa` on your PATH, or the OPA command you give it, and prints the ones that are missing. It fails only when a row differs, so read its output for missing ones. A case Rust fails goes in `known-failures.txt`.

CI runs these checks on pull requests and on pushes to `main` (`.github/workflows/test.yml`), using the OPA version the README names and Regal 0.43.0. That's OPA 1.22.0 (the nightly `tests-wasm` job alone uses 1.23.0), the version the Kosli CLI embeds from v2.53.1. When you change the OPA version the checks use, change it in the README, in `CONTRIBUTING.md`, in every job of `test.yml`, `site-released.yml`, `pages.yml` and `release.yml`, and in the Docker command below. `opaVersion` in `site/hugo.toml` is the oldest OPA that runs Ergo, the one `OPA.md` names, so change it only when that changes.

`tests-wasm-js` runs on every pull request. The Wasm tests (`tests-wasm`) run nightly and by hand (`workflow_dispatch`) in `.github/workflows/nightly.yml`, in four parts, because each part takes 25 to 30 minutes. The `tests-wasm` parts in `test.yml` only print a line, so the four required check names keep reporting. The nightly uses OPA 1.23.0, which frees the memory of the engine that `opa test --target wasm` builds for each test (open-policy-agent/opa#9513). Only that job and the Docker command below use 1.23.0, and CI stays on 1.22.0 otherwise. Run the script below yourself when you change something that ends up in a report. It runs every test compiled to Wasm, with `.github/wasm-tests.sh`, because Wasm walks objects and sets in a different order from `opa eval`, so anything that ends up in the report has to be sorted. The script runs `opa test --target wasm` on batches of at most 50 tests, because OPA 1.22.0 kept the memory of every test until the batch ends and 1.23.0 frees most of it, and a GitHub runner has 16 GB. One batch of 47 tests peaked at 10 GB on 1.23.0 and at 14 GB on 1.22.0. It deals the sorted list of tests out to the batches in turn, so the heavy spec case tests, which sort together, land in different batches. Batches of 100 taken in order reached 14.8 GB. It takes the list of tests from a plain `opa test` run, checks that every one of them ran, and fails when two tests share a name, since it picks tests by name. That needs the Linux build of OPA. The macOS one says `engine not found`, so on a Mac give the script the Docker command to run OPA with:

```sh
.github/wasm-tests.sh docker run --rm -v "$PWD":/src:ro -w /src openpolicyagent/opa:1.23.0
```

CI also runs every test with OPA's JavaScript runtime, `@open-policy-agent/opa-wasm` (`.github/wasm-js.cjs`), because that runtime brings its own versions of some built-ins, like a `sprintf` that formats lists and objects differently, and lacks others. The script compiles each test as a Wasm entrypoint, fails if Ergo uses a built-in the runtime doesn't have (apart from `time.parse_rfc3339_ns`, which it passes in, as `REFERENCE.md` tells Wasm users to), and then runs every test. It also fails if `ergo.report` or `ergo.violations` needs any built-in that OPA's Wasm build runs outside the module. OPA reads the arguments of those built-ins back as Rego, so a string holding a byte-order mark fails the whole evaluation. `time.parse_rfc3339_ns` is allowed because Ergo only passes it strings that already match the RFC 3339 pattern. If you add a function for users to call, add it to the entrypoint the script writes, so the check covers it. `sprintf` is one of them, so build text with `concat` instead. `concat` takes only strings, so write anything else with `_text` first. Last, it builds five reports and fails if one uses more than its budget of Wasm memory: four on 100 deployments, with a check on every test (29 MB), three checks on each deployment (20 MB), the tests of each deployment as subjects (45 MB) and two `for` checks on each deployment (118 MB), and one on 100 rows with four checks that compare numbers (53 MB). It reads the tests' data without losing digits, so the spec cases with long numbers compare what they say. Wasm doesn't cache function calls and frees nothing until the report is done, so something worked out again for every row shows up there long before it slows down `opa eval`. The reports on `main` sit close to those limits, so before adding something that costs memory on every report, measure them on `main` and on your branch. The script prints all five at the end, after running every test. To measure only the five reports, which is what you want on a laptop, set `ERGO_WASM_BUDGETS_ONLY=1`: the script then skips compiling and running the tests and the check for built-ins the runtime lacks, keeps the check for built-ins that run outside the module, and prints the same five lines. Run it from the repo root, with `opa` on your PATH:

```sh
npm install --silent --no-save --prefix /tmp/ergo-wasm-js @open-policy-agent/opa-wasm@1.10.0 && node .github/wasm-js.cjs /tmp/ergo-wasm-js
```

For the five reports alone:

```sh
ERGO_WASM_BUDGETS_ONLY=1 node .github/wasm-js.cjs /tmp/ergo-wasm-js
```

A `spec` job checks the spec. `python3 spec/check_rules.py` fails when a case cites a rule that doesn't exist, or when a rule has no case and isn't listed under "Rules without cases" in `spec/OPEN.md`. It also fails on a rule of more than 1,200 characters or with an example value in it, unless the rule is listed in `spec/rules-long-allowed.txt`, and on a listed rule that no longer fails, so the list only shrinks. In the same way it fails on a rule out of the format `spec/README.md` describes, with no MUST, SHOULD or MAY in its text for one, unless the rule is listed in `spec/rules-unconverted.txt`, and on MUST, SHOULD or MAY in capitals outside a rule's statement. `python3 spec/rule_examples.py --check` fails when the examples under the rules aren't what the script writes from the cases marked `"shown": [rules]`. `.github/spec-schemas.py` builds the report for every case and fails when a report doesn't match `spec/report/schema.json`, when Ergo reads a policy as written correctly but it doesn't match `spec/policy/schema.json`, or when a `$well_formed` row fails without naming what's wrong. `python3 spec/sentences_corpus.py --check` fails when `spec/sentences-corpus.json` no longer holds every line of `spec/sentences-corpus.md`. `spec/check_grammar.py` reads sentences with `ergo.rego` and with a parser built from `spec/sentences.abnf`, and fails when one reads a sentence and the other rejects it as a matter of syntax. With `--rust <command>` it also runs `engines/rust`'s sentence reader (`ergo-policy-sentences`, the `read` example) and fails when Rust and the ABNF disagree, with no list of known ones. With it, the script also reads lines of the `when-line` and `example-for-line` rules, which `ergo.rego` doesn't read, with Rust and the ABNF only. CI does this, and the second command above does it locally through Docker. It also fails when Rust and `ergo.rego` give different problems for a sentence, so a change to one of `ergo.rego`'s messages has to change Rust's in the same pull request. It leaves out only the Rust problems that have `is compared with itself` or `: "sum of" adds up numbers` in them. The sentences are the corpus, the cases, and a few thousand generated from the grammar and changed a little, with a fixed seed. A sentence `ergo.rego` rejects for another reason, like an unknown name, isn't a disagreement. The known ones are listed in `spec/OPEN.md`, and the script fails on a new one and when a listed one no longer disagrees. If `ergo.rego` gives a message that isn't about syntax, add it to `NON_SYNTAX` in the script.

`main` always carries a `-dev` version, like `0.1.0-dev`, and a test fails without one. After a release `main` moves to the next patch version. `.github/changelog-version.sh` (tested by `changelog-version_test.sh`) runs in the `checks` job, for `ergo.rego` and for the Rust engine: when the top heading of the changelog is already released, the version must be its next patch, and when it isn't, the version must equal the heading and be a new minor (a new major from 1.0) if the heading has a `### Changed` or `### Removed` part. So the first change after a release adds the heading and moves the version to match. The version of `ergo.rego` is `version` in `engines/rego/src/shared/basics.rego`, and the spec has its own version, `_spec` in the same file. `.github/spec-version.sh` fails when `_spec` and the `$id` of both schemas disagree, when a file that defines the spec (`spec/syntax.md`, `spec/semantics.md`, both schemas, `spec/sentences.abnf` and `spec/cases/`) differs from the latest `spec-v*` tag and `_spec` still equals that tag, and when `_spec` is not the tag's version or one minor above it (with `-dev`, or without it for a release being prepared), or is above it without a heading in `spec/CHANGELOG.md`. The spec cases, the Rust regressions and the Rego tests in `engines/rego/tests` write `{{spec}}` (`ergo._spec` in the Rego tests), and `.github/spec-placeholder.sh` fails when one of them writes the current version, or when `SPEC` in `engines/rust/engine/src/policy.rs` differs from `_spec`. The Rust tests use `SPEC` from `ergo_policy_engine`, and the script also fails when a Rust file under `engines/rust` other than `policy.rs` writes the current version. So the first change to the spec runs `.github/spec-version.sh set vX.(Y+1)-dev` (tested by `spec-version_test.sh`), which moves `_spec`, `SPEC` in `policy.rs`, both `$id`s and the version `const` of both schemas, and the versions written in `REFERENCE.md`, `OPA.md`, `spec/`, `engines/rust/engine/README.md`, `packages/`, `site/assets/js/tutorial`, `.github/wasm-js.cjs` and `examples/` in one run and prints the files it changed. It leaves `README.md`, `CLI.md`, every changelog and the engine versions alone, and `spec/CHANGELOG.md` still needs its `## X.(Y+1)` heading. The same script, with no argument, also fails and names each of those files that still writes `vX.Y-dev`, the previous dev version. `README.md` goes with the latest release and is moved by hand in the pull request that releases the spec. The same goes for the `engine` versions in the reports `OPA.md` (for `ergo.rego`) and `CLI.md` (for the CLI) show, for the spec in the `"ergo"` of `OPA.md`'s report and of `README.md`'s, and for the CLI download in `CLI.md`: they are what the latest releases give, the pull request that prepares each release moves them by hand, `release.sh` refuses the tag until it has, and the release workflow's bump pull request and `.github/changelog-version.sh` leave `README.md` and `CLI.md` alone. `REFERENCE.md` and `OPA.md` follow `main`, so the bump pull request moves the `ergo.rego` version in both (the `-dev` one, like `expected ergo-rego 0.4.0-dev` in `OPA.md`), and the sweep to `vX.(Y+1)-dev` moves their `ergo_spec` too. The site needs no change: it follows the latest published release on its own. `release.sh` and the release workflow refuse a `rego-v*` or `spec-v*` tag on a commit whose `_spec` says `-dev`. A release is a tag, which `.github/release.sh` checks and pushes, and `.github/workflows/release.yml` does the rest, with the steps in `CONTRIBUTING.md`. A `rust-v*` tag does the same for the three Rust crates that go to crates.io, and their version has no `-dev` on the tagged commit, unlike `ergo.rego`'s. The site build runs `site/prepare.sh` before Hugo, which takes the schemas of every published `spec-v*` release, so nothing is committed. The `site` job of `test` builds the site from the commit only. Building it from the latest published releases is the `site-released` workflow (`.github/workflows/site-released.yml`), which isn't a required check, so a mix of releases that doesn't fit never stops a release. `release.sh` refuses a tag whose version is already out, on GitHub or, for `rust-v*`, on crates.io.

CI also fails when a line of Rego isn't reached by any test. It runs the tests on `dist/ergo.rego` and names each line by the part it comes from, with `.github/build-ergo.sh where`. To list those lines yourself:

```sh
.github/build-ergo.sh && opa test engines/rego dist spec:spec examples:examples --ignore src --timeout 240s --coverage | jq -r '.files | to_entries[] | .key as $f | .value.not_covered[]? | "\($f):\(.start.row)"' | .github/build-ergo.sh where | sort -u
```

When a change touches how a message or a cause is worked out, run `python3 spec/sweep.py` too, as `spec/README.md` says, on `main` and on your branch, and compare the cells that differ. It isn't a required check, and it never fails on a difference, but review has found message differences in odd shapes that nobody had probed.

### Differences between the engines

Sort every difference between the Rego engine and the Rust engine by what differs, as `.github/diff-types.py` does.

- A **type 1** difference changes a verdict, so a check passes in one engine and fails in the other. It is never accepted: fix it in the same change, and a pull request doesn't merge with one.
- A **type 2** difference leaves every verdict as it is and changes a row's `cause` or `inputs`: a name, a value, a location or an outcome. Tools read both, so it ranks above wording. Fix it as soon as you can, in the same change when it's small.
- A **type 3** difference changes only the wording of a message, the entries under `failures` or where a piece sits. Fix it when that's cheap, and otherwise defer it.

A type 1 difference found, whether the engines agree on it or not, also gets a spec case with the right verdict, written by hand from the rule, in the same change that records it in `spec/OPEN.md`. The case fails in each engine that gets it wrong, and is listed as a known failure there (`engines/rust/known-failures.txt`, `known_differences` in `engines/rego/tests/spec_test.rego`), so the nightly shows it.

A deferred difference is one entry in `spec/OPEN.md`, with what differs, an example, its type and the step that fixes it. `spec/OPEN.md` is the one list. We don't open an issue for a difference we find ourselves. An issue someone else reports is handled as `CONTRIBUTING.md` says: fix it, or list it in `spec/OPEN.md`, then link the fix or the entry in the issue. Issue #573 is a status page that a nightly workflow rewrites, so don't edit it by hand.

A review looks for type 1 first. A type 1 found, whether both engines agree or not, gets a spec case with the right verdict, so it fails. A type 3 finding goes on the list and doesn't block the change.

## Tests

Every change needs tests: new behaviour, bug fixes and changes to existing behaviour alike. A bug fix starts with a test that fails because of the bug. A change without tests isn't finished.

Rust tests never live inline in a source file. Tests that need private items go in `<file>/tests.rs`, and tests of the public API in the crate's `tests/` folder. A test attribute like `#[test]` anywhere outside `tests.rs` or a `tests/` folder is an inline test, and CI fails on it, and on an inline test module.

### Test-driven changes

Every change to what Ergo does starts with a unit test that fails. That covers new behaviour, a fix and a removal alike, in the Rego engine and in the Rust engine.

1. Find the unit. Pick the smallest rule or function that decides what you're changing: given a few values (a subject, a check, a path's read, an item, a key's outcome), it gives a record, an entry, an input or a clause. The test goes beside it: for Rust in that file's `tests.rs`, for Rego in `engines/rego/tests/<area>/<topic>_test.rego`.
2. Write the test first, with a name that says the behaviour, and run only it. It must fail, and fail for the reason you expect: read the assertion. A test that passes at once means the engine already does it, or the test is wrong.
3. Make it pass with the smallest change. Then run the file's or folder's tests, and every unit test.
4. Refactor. With the tests green, zoom out on the unit and its neighbours. Does it recompute something its caller already has, or copy something it could borrow? Fix it in its own commit with no change in behaviour, or name it in the round's report. Prefer pure functions: compute the value once and pass it down, and don't add a cache, a shared variable or a value that mutates to remember a result.
5. Repeat for the next behaviour. Commit each red test and its fix.
6. At the end of a round, and only then, run the spec cases of the topics you touched, and then everything. A case that fails there is a missing unit test: write it, see it fail, then fix. Don't fix straight from a case, and don't change a case to match the engine without a decision. When they are green, refactor at this level too: follow one run, one `ergo test` or one `report`, through several units, and list what it does per row, per call and per variation. Work that a run repeats and could do once is fixed in its own commit with no change in behaviour, or named in the round's report with its size. Waste like this shows only across units, so no unit test catches it.

Rego commands, from the repo root. The parts load as one package, so there's no build while you work:

```sh
opa test engines/rego/src engines/rego/tests/<area>/<topic>_test.rego --run <name> --var-values
opa test engines/rego/src engines/rego/tests/support_test.rego engines/rego/tests/<area>
opa test engines/rego/src engines/rego/tests/support_test.rego engines/rego/tests/{checks,lines,messages,policy,reading,report,sentences,shared} --timeout 120s
```

The first takes under a second, the second about a second and the third, every unit test, a few seconds. Don't name `engines/rego` as the folder for a unit test: it compiles every test file and costs several times as much. A test that reads `$params` or a parent sets them with `with data.ergo_params as {...}` or `with data.ergo_parent as {...}`. A feature file (`tests/<feature>_test.rego`) takes 10 to 60 seconds and runs at the end of a round with `--timeout 120s`. The full run in "Checks" takes minutes and runs once.

Rust commands, from `engines/rust`. A native `cargo` with the toolchain pinned in `rust-toolchain.toml` is fastest, with one target directory shared by every worktree, so a build isn't repeated and no volume piles up:

```sh
export CARGO_TARGET_DIR=$HOME/.cache/ergo-cargo-target
cargo test -j 4 -p ergo-policy-engine --lib <test name>
cargo test -j 4 -p ergo-policy-engine --lib <module>::
cargo test -j 4 -p ergo-policy-engine --lib
cargo test -j 4 -p ergo-policy-engine --test cases
cargo test -j 4 --workspace --no-fail-fast
```

One test takes about two seconds with the rebuild, the whole `--lib` under a second, the spec cases a few seconds and the workspace about half a minute. Don't create a Docker image or a volume per task: use the Docker command in `engines/rust/README.md` only for the CI checks.

When there's no seam, because the decision is mixed with building text or with the whole report:

- Don't test through `ergo.report` or the whole report as a way around it.
- Make the smallest refactor that pulls the decision into its own rule or function, with no change in behaviour. The tests that pass before it must pass after it.
- Then write the failing test against the new rule.
- If that refactor is more than a few dozen lines, stop and say so in the round's report, with the rule you'd pull out. Don't start a large refactor in a round.

A red test for a decision that a round won't build stays: `#[ignore = "<decision>"]` in Rust, and `todo_test_<name>` in Rego. OPA skips a `todo_` test and `opa test` exits 2, so a todo test can't land on `main`: turn it on or remove it before the pull request is ready.

When an acceptance test is red, whether a spec case, a pin or a shape a review found, add a smaller unit test first that fails for the same reason, so there is a fast loop, then fix. A new spec case for a fixed shape is red on the old code before the fix is made.

## No comments

There are no comments in the code or the tests, and it should stay that way.

There are two exceptions, both above `package ergo` in `engines/rego/src/package.rego`, which the build puts at the top of `ergo.rego`. The first is the license header. Users copy that file on its own, so the header keeps the license with it. The second is the `METADATA` annotation that declares `input["ergo/names"]` as an object. While Ergo checks, `input` holds Ergo's names, and a host that type-checks `input` against a closed JSON Schema, like Kosli does when a policy is published, would otherwise refuse every read of them. OPA only reads a schema from an annotation, and annotations are comments.

The built `ergo.rego` also starts with a header the build writes: a "do not edit" note for a local build, and the version, spec, commit and build time for a release. It isn't a comment in the code, because it's generated, `dist/` isn't tracked and the check below only reads tracked files.

There's one more exception, for code meant for others to call: API doc comments on public items, `///` (and `//!` for a crate) in the Rust crates under `engines/rust`, and JSDoc `/** */` on exported functions and types in `packages/`. They say what the item is, what it takes and what it returns, with an example where it helps, and never why the code is written the way it is. Every other comment stays out, and the Rego files get none.

CI fails on any other comment in a `.rego` file. It asks `opa parse` for each file's comments, so a `#` inside a string doesn't count. To list them yourself:

```sh
git ls-files '*.rego' | while read -r f; do opa parse "$f" --format json --json-include comments,locations | jq -r --arg f "$f" '.package.location.row as $p | .comments[]? | .Location.row as $r | select(($f == "engines/rego/src/package.rego" and $r < $p) | not) | "\($f):\($r)"'; done
```

When something in the code looks like it could be simplified but mustn't be, a test says so instead of a comment. Give the test a name that explains the reason, like `test_out_of_scope_subject_is_recorded_as_evidence`. If you're about to write a comment, write a test.

Before removing or simplifying code, run the tests. Many of them exist to stop "obvious" simplifications that would let a check pass when it should fail.

## Failing closed

When Ergo can't read something or isn't sure, the check fails. It never passes by accident and never disappears from the report. Every change must keep this true, and every new operator needs tests for missing, `null` and wrong-typed input.

The report must stay byte-identical for the same policy and input, whatever order the policy was written in. Sort anything that ends up in the report.

## Code rules

- Names that JavaScript sees, like Wasm exports and npm APIs, are camelCase (`#[wasm_bindgen(js_name = parseCheck)]`). JSON keys the spec defines, like `failed_items`, stay as they are.
- `$` marks Ergo's own names. Only `$input` and `$params` can also be read, and a label inside `inputs` or a message is plain words.
- A line that coverage lists isn't dead code. Check every caller and try a real policy before deleting it. If it can be reached, add a test.
- In Rego, `not f(x.y)` is undefined when `x.y` is missing. Put the test in a small rule and negate that.
- The `ergo` command (`engines/rust/cli`), with `--engine rego` too, never makes assumptions about the version of `ergo.rego`. `ergo.rego` is released on its own tags (`rego-v*`), apart from the CLI (`rust-v*`), so someone who updates `ergo.rego` must be allowed to, even when the CLI is older and doesn't know that version.
  1. It never compares or checks versions of `ergo.rego`. Whether `ergo.rego` supports a policy's `ergo_spec` is `ergo.rego`'s own call, and the CLI only shows its refusal.
  2. It uses only the public API `OPA.md` describes, `ergo.report` and `ergo.violations`, and no rule whose name starts with `_`. Where it must use something `OPA.md` says may change, like `ergo.compile` for `ergo test`, the code says so in one place, and a failure names the missing piece.
  3. It reads only the report fields it needs and passes everything else through untouched, so new fields, causes and statuses from a newer `ergo.rego` are never dropped or rewritten.
  4. When it can't tell, it fails closed: it exits 2 and names what it couldn't find or understand, like "`ergo.rego` has no `ergo.report`". It never guesses a verdict and never prints a result that looks like a good one.
  5. A version number in a message is a hint and never a check, like the pinned release in the `curl` line of the message for a missing `ergo.rego`.
- Don't cut a message as text. Today messages are built from finished text and then split again on `; `, `, and ` and `item `, which is why a quoted `; ` or a name that looks like an item gives a wrong reading (#694 moves messages to parts). `.github/message-cuts.sh` counts those cuts in `engines/rust/engine/src` and `engines/rego/src`, per named pattern and per file. CI runs `.github/message-cuts.sh --against origin/main` on pull requests, which counts the same cuts in the base branch's tree and fails when any pattern, or the total, is higher in your tree, and prints the lines you added. Your own net change decides, so two pull requests that each remove a cut never conflict. When a cut is truly needed, list its pattern name in `.github/message-cuts.allow` (empty by default) and say why in the pull request. `.github/message-cuts_test.sh` tests it.

## Leave it better than you found it

A change that touches code listed in a clean-up issue does that clean-up for what it touched, so the work is spread over the useful changes and never needs a stretch of its own. Today that means two issues. When a change touches a function that still cuts finished message text (#694), it builds that message from clauses. When it touches a file, function or area that the Epic #644 lists, it does that task for it.

- The clean-up is its own commit, before the failing test of the change, with no change in behaviour: every report stays byte-identical and the spec cases pass before and after.
- If converting what the change touches is more than a few dozen lines, leave it and say so in the pull request.
- Say what the pull request left behind, like `cuts: Rust 27 to 25, Rego 82 to 80`, and tick the box in #644 for a task it did. `.github/message-cuts.sh --against origin/main` already fails a pull request that adds a cut.
- Measure Wasm memory for anything that runs on every row, as for any change.

## Spec rules

- Ergo must be easy to reimplement outside Rego. Prefer rules that a TypeScript or Python version can follow to the same report over OPA behaviour.
- Ergo reports every failure. Name every failed root and every problem, not only the first one.
- `.github/rules.sh WORDS` finds the rules for a shape, like `.github/rules.sh item alias`, with how many cases cite each. It reads a rule's text up to the next rule, heading, examples block, table or code block, and the rows of its examples table. Run it before you ask whether a rule exists. When it prints `no rule contains: ...`, that output is your evidence that no rule decides the shape.
- Before you take an engine difference, or a question about a message or a cause, to a decision, check it against the four general rules under "Which problems a message says" in `spec/semantics.md`: `problems.same_path`, `problems.where_said`, `problems.all_said` and `problems.item_order`. They often answer it. A shape that breaks one of them and isn't fixed in the same change goes under "Differs from the general rules" in `spec/OPEN.md`.

## Docs

When behaviour changes, update its rule in `spec/` and add or change cases for it, so `spec_test.rego` fails when one no longer matches. When a policy or a report changes shape, update `spec/policy/schema.json` or `spec/report/schema.json` too. Update `REFERENCE.md` in the same change. When it affects the first policy or its report, update `README.md` too, when it changes how `ergo.rego` runs, `OPA.md`, and when it changes the `ergo` command, `CLI.md`.

Every output shown in the docs must come from actually running it, not from memory. To have CI run an example, put an `<!-- ergo-run: ... -->` marker before its code block and run `.github/docs-run.sh` after `.github/build-ergo.sh`. [`.github/SCRIPTS.md`](.github/SCRIPTS.md) has the markers.

## Writing

This applies to everything you write: docs, test names, commits, pull requests, issues and replies.

- Plain English that a non-native speaker can follow. No jargon, buzzwords, filler, idioms or names of your own for things.
- Say what the reader needs to act, and no more. Short list, one example, and the input next to every policy or report example.
- Vary sentence length and join related ideas with "and", "but", "so" and "because".
- Write "Ergo" in prose. Code names like `ergo.rego` and `ergo.report` stay lowercase. Say "Rego engine" and "Rust engine", never "Rust port".
- Pad markdown tables so the columns line up in the source.
- Words in the check sentences are plain English, like `it`. Don't add `$` names or code-looking words. A field that clashes with one is written with a leading dot, like `.empty`.

When talking to people: lead with the answer, no flattery or ceremony, say it plainly when something is wrong, and say what you ran, what it showed and what you didn't check.

## Commits

The first line says what the change does, in the imperative and in lowercase, like `fail compare when either side is missing`. An area prefix (`rego:`, `rust:`, `docs:`, `site:`, `ci:`, `examples:`, `spec:`, `playground:`) is optional: add one when a single area clearly fits.

One pull request carries a fix for both engines, with the spec cases, `REFERENCE.md` and the changelogs. A case Rust can't pass yet goes in `engines/rust/known-failures.txt`, and the pull request that makes it pass deletes the line. Two or three small related fixes can share one pull request.

Every commit needs a `Signed-off-by` line that matches the author's email (the DCO, see `CONTRIBUTING.md`).

When a change alters the report for an existing policy, say so in the body, on a line starting with `Changes the report:`.

Add a body when the reason isn't obvious from the first line. A pull request is squashed into one commit, so its title is what lands on `main`, and issue titles follow the same rules. CI only checks that a PR title isn't empty.
