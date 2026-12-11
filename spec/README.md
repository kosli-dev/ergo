# The Ergo spec

Draft 0.3. Ergo's spec is in these files, and `ergo.rego` is an implementation of it:

- [`semantics.md`](semantics.md) says what a check means, as named rules about a model of checks that doesn't depend on how they're written.
- [`syntax.md`](syntax.md) says how a policy is written: its sections and fields, its parts, and its checks and `from` lines as one-line sentences like `approved_by is not empty`, how it can be written wrong, and how the report names paths and shows the checks Ergo adds. [`sentences.abnf`](sentences.abnf) is the grammar of the sentences, [`sentences-corpus.md`](sentences-corpus.md) every real check written that way, and [`sentences-findings.md`](sentences-findings.md) what writing them found. `ergo.rego` runs checks written as sentences, apart from the forms [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet) lists as not run yet. Both files also hold an Examples section (experimental): what a policy can carry for testing, and what a runner checks.
- [`policy/schema.json`](policy/schema.json) describes a policy as a JSON Schema.
- [`report/schema.json`](report/schema.json) says what a report looks like, as a JSON Schema.
- [`cases/`](cases) holds the cases that pin the rules down, one folder per topic.
- [`CHANGELOG.md`](CHANGELOG.md) says what each version of the spec changed.

When an implementation and the spec disagree, the implementation is wrong. A change to Ergo's behaviour starts here, with the rule and its cases, and then goes into each implementation.

The spec covers reading values, causes, expressions, every operator of the model, requirements, scope, statuses, row order and violations. Params passed in and values JSON can't hold are still described only in [REFERENCE.md](../REFERENCE.md). [OPEN.md](OPEN.md) lists the questions the spec hasn't settled. The spec will change while it's 0.x.

## Two kinds of rules

The spec holds two kinds of rules. Engine rules decide the report, like `present.missing`, and every engine must follow them: the Rego engine, the Rust engine, or one written in another language. Runner rules decide how the examples of a policy run and what a runner prints for them. They are the rules named `examples.*` (all but `examples.ignored`), `when.*`, `vary.*` and `outcome.*` in the Examples sections of `semantics.md` and `syntax.md`, like `when.limit`, and most of them say "a runner ...". A tool that runs examples must follow them, and an engine that only builds reports doesn't need them. Anything else, like `ergo test --watch`, belongs to one tool and isn't in the spec.

## Versions

The spec has one version, for the policy, the report and what one means for the other. A change that turns a cause from `absent` into `null` touches neither schema, but it changes the report, so it needs a version too. A policy names the version it's written for in `ergo_spec` ([policy.version](syntax.md#policies)), and a report the version it follows ([report.version](semantics.md#statuses)).

The spec stays `0.x` until 1.0, and any minor version may break policies and reports written for the one before. A released version is tagged `spec-v0.1`, its schemas are published at `https://ergo.finos.org/spec/0.1/`, and it doesn't change after that. The site serves the schemas of every published spec release. After a release, `main` keeps saying the released version, like `v0.1`, until something that defines the spec changes. The first pull request that does moves it to the next one with `-dev`, like `v0.2-dev`, by running `.github/spec-version.sh set v0.2-dev`. It moves `_spec` in `ergo.rego`, the `$id` and the version `const` of both schemas, `SPEC` in `engines/rust/engine/src/policy.rs`, and the versions written in the docs, `packages/`, `site/`, `.github/wasm-js.cjs` and `examples/` (the files that write `{{spec}}` or use `SPEC` need no change, see [Cases](#cases)). The pull request adds the `## 0.2` heading to the changelog by hand. `README.md` is the exception: it goes with the latest release, which is what it tells people to download, so it keeps the released version until the spec is released, and the pull request that releases the spec moves it by hand. The site follows the latest published release on its own. CI fails when the spec changed since the latest `spec-v*` tag and the version didn't move. To release, a pull request drops `-dev` everywhere, then the tag goes on. Nothing moves the version on its own, and a release of `ergo.rego` in between follows the version `main` says. [CHANGELOG.md](CHANGELOG.md) says what each version changed, and whether reports changed with it.

Each implementation has a version of its own, which the report gives in `engine` ([report.engine](semantics.md#statuses)), and its changelog says which version of the spec it follows.

## Cases

A topic's `cases.json` holds a list of groups. A group has a `description`, a `policy` with its `ergo_spec`, `subjects` and `requirements`, `params` when the policy takes any, and its `cases`. Each case has:

- `description`: what should happen and why
- `rules`: the rules in `semantics.md` and `syntax.md` it tests
- `input`: the input to check
- `results`: the rows the report must have
- `status` (optional): the `status` some requirements must have, like `{"s": "not_applicable"}`
- `compliant` (optional): what `compliant` must be
- `expressions` (optional): the `expression` some checks must have, like `{"s": {"c": "x is present"}}`
- `refs` (optional): the `$refs` some checks must have, `[]` for none
- `requirements` (optional): fields some requirement entries must have, like `{"s": {"subjects": {"matching": 1, "total": 2}}}`. Only the fields listed are compared, and under `checks`, only the listed fields of the listed checks.
- `violations` (optional): the violations the report must give, all of them, in order
- `report` (optional): fields the report must have at its top, like `{"description": "", "meta": {}}`

Here is one case, from `cases/present`. Its group's policy has a `thing` subject read from `things`, and a requirement `s` that checks `x exists`:

```json
{
  "ergo_spec": "{{spec}}",
  "subjects": {"thing": {"from": "things", "identified_by": "id"}},
  "requirements": {"s": {"subject": "thing", "checks": {"c": "x exists"}}}
}
```

`{{spec}}` stands for the spec version the engine reads. Write it wherever a case needs the current version, in a policy's `ergo_spec`, in a report's `ergo` and inside text like `unsupported version v0.1, expected {{spec}}`, and every reader of the cases fills it in, so moving the spec version edits no case, and no file that writes it. A case that means another version, like `v0.1` for one the spec rejects, writes it out. `.github/spec-placeholder.sh` fails when the cases, the Rust regression files or the Rego tests in `engines/rego/tests` write the current version, or when `SPEC` in the Rust engine differs from `_spec`. The same script fails when a Rust file under `engines/rust` other than `policy.rs` writes the current version: Rust tests use `SPEC` from `ergo_policy_engine`.

This is the case:

```json
{
  "description": "fails as value, not absent, when the field is missing",
  "rules": ["present.missing", "path.absent"],
  "input": {"things": [{"id": "t1"}]},
  "results": [
    {"requirement": "s", "subject": {"type": "thing", "id": "t1"}, "check": "c", "passed": false, "cause": "value", "inputs": [{"name": "x", "value": null, "locations": ["/things/0"]}]}
  ]
}
```

`results` doesn't list every row, so a case only says what it's about. It's compared with the report's rows for the policy's own checks and `$applies`. The rows of `$well_formed`, `$min_subjects`, `$unique_ids` and `$unique_ancestor_ids` are only compared when `results` has a row for that check. Order matters, and key order in an object doesn't.

## Checking the rules

`python3 spec/check_rules.py` fails when a case cites a rule that doesn't exist, or when no case cites a rule. A rule can go without cases only while it's listed under [Rules without cases](OPEN.md#rules-without-cases) in `OPEN.md`, and the script also fails when a rule on that list has a case or doesn't exist.

The script also fails on a rule that is longer than 1,200 characters or has an example value in its text, that is, a backticked JSON-looking literal like `{"a": 1}`, `[1, 2]`, `"text"` or `"k": 1` (the empty `[]` and `{}` are fine). A rule's text is its lines from `**[name]**` to the next rule, heading or examples block. Its "Follows from" list and its "Known gaps" line don't count toward the 1,200 characters, because they only link to other text. A rule that fails today is listed in [`rules-long-allowed.txt`](rules-long-allowed.txt), one name per line, and the script fails when a rule that isn't listed fails and when a listed rule passes, so the list only shrinks: when you shorten a rule, remove its line. `python3 spec/check_rules_test.py` tests the check.

It also checks that each rule is in the format [How to read this spec](semantics.md#how-to-read-this-spec) describes. A rule is in it when:

1. its `**[name]**` starts a line;
2. its text, without its "Follows from" list and its "Known gaps" line, has MUST, MUST NOT, SHOULD, SHOULD NOT or MAY in capitals;
3. it has no code block;
4. a "Follows from" list, when it has one, comes after a blank line, each line of it is one or more links, a colon and what they give, and nothing but a "Known gaps" line comes after it.

A rule that isn't in the format yet is listed in [`rules-unconverted.txt`](rules-unconverted.txt), and the script fails on a rule out of the format that isn't listed and on a listed rule in the format, so this list only shrinks too: when you convert a rule, remove its line. The script also fails on MUST, SHOULD or MAY in capitals anywhere else in `semantics.md` and `syntax.md`, in a "Follows from" list, a "Known gaps" line or the examples too, apart from the section "How to read this spec". Whether a rule needs a "Follows from" list, and whether MUST or SHOULD is the right word, is left to review.

Examples under a rule are written by a script, never typed. A case that carries `"shown": ["path.start"]` next to its `rules` is an example of the rules the list names, and only of those, which must be ones the case cites. Each of those rules gets a table of its shown cases, between `<!-- examples: RULE -->` and `<!-- end examples -->` lines, with the sentence of the checked requirement, the input and params, and the cause and message of the row, with the names of the row's `inputs` under a rule whose name ends in `inputs`. The `for`, `from`, `identified_by` and `has` lines (and the `has` line of a parent that the `from` line names) and the `any_of` lines show only under a rule that starts with `subjects`, `parts`, `for`, `walk`, `any_of`, `list_items` or `message`, and the default subject (one for each item of a list, identified by `id`) never shows. A rule has at most 3 shown cases, a shown case is one row of one checked requirement, and its Check cell and its Input cell (with params) are at most 100 characters each, so an example that needs a big policy can't be marked. Every engine and script that reads cases ignores the mark. `python3 spec/rule_examples.py` writes the tables into `semantics.md` and `syntax.md`, and `python3 spec/rule_examples.py --check` fails when a file isn't what it would write. `python3 spec/rule_examples_test.py` tests it.

`spec/sentences-corpus.json` holds every sentence, `for` line and `from` line of `sentences-corpus.md` as a list, so that the Rego tests in [`engines/rego/tests`](../engines/rego/tests) can parse each one. `python3 spec/sentences_corpus.py` writes it from the markdown, and `python3 spec/sentences_corpus.py --check` fails when it's out of date.

`spec/check_grammar.py` reads every sentence of the corpus and the cases, and a few thousand more generated from [`sentences.abnf`](sentences.abnf), with `ergo.rego` and with a parser built from the ABNF (`abnf` on PyPI). It fails when one reads a sentence and the other rejects it as a matter of syntax, apart from the ones listed under [Sentences the ABNF and ergo.rego read differently](OPEN.md#sentences-the-abnf-and-ergorego-read-differently) in `OPEN.md`. `ergo.rego` doesn't read an example's `when` and `for` lines (`when-line` and `example-for-line`), so with `--rust` the script generates them too and compares them with the Rust engine's reader only.

## Running the cases

[`spec_test.rego`](../engines/rego/tests/spec_test.rego) runs every case against `ergo.rego`, with one test for each folder of cases, so no test runs long enough to hit the timeout. A new folder needs its test added there too, and a test fails until it is. Its `known_differences` lists the cases an implementation is known to fail, which is where it still differs from the spec. A folder's test fails when another case in it fails, and also when a listed case passes, so the list stays true.

To list the cases `ergo.rego` fails:

```sh
.github/build-ergo.sh
opa eval -d engines/rego -d dist -d spec:spec --ignore src --format pretty 'data.spec_test.failures'
```

To run one folder of cases, give `opa test` its test: `opa test engines/rego dist spec:spec --ignore src --run 'test_the_present_cases_pass$'`, after `.github/build-ergo.sh`. When a case fails, the test prints its name, the case as written (`expected`) and the report `ergo.rego` gave (`actual`). The Rust engine runs every case in one test: `cargo test -p ergo-policy-engine --test cases every_case`. It prints the same three things for each case that fails and isn't in `known-failures.txt`. Neither engine can run a single case by itself.

## Sweeping both engines

`spec/sweep.py` builds the same policy for a grid of inputs, runs it through `ergo.rego` and the Rust `ergo` command, and prints only the cells where the two reports differ, with the fields that differ and both values. It reports and never fails on a difference, so it's not a check and CI doesn't run it. Run it before sending a change to how a message or a cause is worked out, and run it on `main` and on your branch and compare the two outputs.

`spec/sweep-shapes.json` lists the shapes: a check or a `from` line with `{key}` and `{key2}` standing for a `named by` key read from `$input` or `$params`. Each shape runs over a key `k` that is missing, `null`, `"a"`, `3`, `true`, `[]` or `{}`, and in a shape with two keys, a second key `j` with the same values (with `k` set to `"a"`), a list `es` that is empty, has one or two items, is missing, `null` or text, an input that is an object or a list, and params that are the ones the shape needs or `3`. To add a shape, add a line there.

By default it runs 500 cells at most, and 12 from each shape and key, so adding a shape never drops the cells of another. With more than 40 of those groups it takes fewer from each. The 12 are taken in turn from each value of `k` and `j`, with `input` an object and the params `3` first, and the same cells come on every run. When a key is read from `$input` and the input is a list, or from `$params` and the params are `3`, `k`, `j` and `es` can't change the message, so those cells run once, as `any`. Each cell is named by its values, like `every-whose-one-key [$input.k] k=null es=two input=object params=3`, and its folder under `dist/sweep/c` by a short hash of that name, so a name and its folder stay the same when shapes change. `--shape NAME` runs one shape in full (`--list` shows the names), and `--limit N` changes the cap. `--opa` takes the command that runs OPA. `--rust` takes a command that reads a shell script on its input and runs it from the root of the repo with `ergo` on the `PATH`. The script stops at the first `ergo` call that exits with a code other than 0, and the sweep then says which command failed and with what code.

Without `--rust` the command is `sh -s`, which uses whatever `ergo` is on your `PATH`, so use it only when you built that `ergo` from the code you are testing. An old `ergo` there gives differences that aren't in the code, so the first line of the output says the version of the `ergo` it ran. To build the CLI and run it every time, give `--rust` the Docker command, with the `ergo-rust` image from [`engines/rust/README.md`](../engines/rust/README.md):

```sh
python3 spec/sweep.py --rust 'docker run --rm -i -v "$PWD":/src -w /src -v ergo-rust-target:/target -v ergo-cargo-registry:/usr/local/cargo/registry ergo-rust sh -c "find engines/rust -name \"*.rs\" -exec touch {} + && cargo build -j 4 --locked --release --manifest-path engines/rust/Cargo.toml -p ergo-policy-cli >&2 && PATH=/target/release:\$PATH exec sh -s"'
```

`--pairs FILE` runs a fixed list instead of the grid. `.github/sweep-pairs.json` holds one for key roots: each pair has a `name`, a `policy` (the sweep adds `ergo_spec`), an `input`, `params` and, when the rule's answer is decided, a `want` message, and the sweep prints each pair where the engines differ and whether each engine says the `want` message in a failed row. To run it without Docker, build the CLI (`cargo build -j 4 -p ergo-policy-cli` in `engines/rust`) and run `PATH=<target dir>/debug:$PATH python3 spec/sweep.py --pairs .github/sweep-pairs.json` from the root of the repo. `python3 spec/sweep_test.py` tests the option. To see what a change did to the Rust output of those pairs, run `.github/pairs-facts.sh [BASE]` (`origin/main` by default): it builds both CLIs, with BASE in a temporary worktree and no Docker, and prints how many pairs differ between the engines, how many say their `want`, and each pair whose Rust output changed. The `pairs-facts` job runs it on pull requests and writes the result in the job summary.

`.github/matrix/` holds generators that write bigger lists of pairs for `--pairs`, and `.github/matrix-facts.sh` prints what a change did to one of them. Its README says how to run each by hand.

It builds `dist/ergo.rego` first and keeps the cells under `dist/sweep`, which Git ignores. The last lines say how many cells differ for each shape, and how many of the policies each engine reads as written wrong, like `written wrong: rego 0, rust 0`. A cell where only one engine reads the policy as written wrong counts as a difference. It also sorts the cells (and the pairs of `--pairs`) that differ by what differs: type 1 when the verdict differs (one engine errors alone, `compliant` or a requirement's `status` differs, a row is in one report only, or a row's `passed` differs), type 2 when the verdicts agree and a row's `cause` or `inputs` differ (a name, a value or a `locations` list), and type 3 for anything else. It prints the three counts and names the cells of types 1 and 2, and `--require-no-type-1` exits with 1 when a type 1 is left.
