# Ergo CLI

The `ergo` command runs the Rust engine of Ergo. It reads a policy, an input and params from files, or from standard input, and prints the report or the violations as JSON. It aims at the same report as [`ergo.rego`](OPA.md), apart from `engine`, which says which one made it. On every spec case the verdicts agree. In some cases the `cause`, the `inputs` or the entries under `failures` differ, and in more the message differs: see [#573](https://github.com/finos-labs/ergo/issues/573), [`known-failures.txt`](engines/rust/known-failures.txt) and [`spec/OPEN.md`](spec/OPEN.md). What a policy can say, and what a report holds, is the same for both engines, so it is in the [README](README.md) and the [reference](REFERENCE.md).

This page follows the latest release of the CLI.

## Install

Install the `ergo` CLI from crates.io. You need Rust, which [rustup](https://rustup.rs/) installs:

```sh
cargo install --locked ergo-policy-cli
```

Or download it, without Rust, for Linux (x86_64) or macOS (arm64) from the [latest release of the CLI](https://github.com/finos-labs/ergo/releases?q=rust&expanded=true), unpack it and put `ergo` on your `PATH`:

```sh
curl -L https://github.com/finos-labs/ergo/releases/download/rust-v0.7.0/ergo-0.7.0-macos-arm64.tar.gz | tar xz
mkdir -p ~/.local/bin && mv ergo ~/.local/bin/
ergo --version
```

Make sure `~/.local/bin` is on your `PATH`. If `which ergo` doesn't print `~/.local/bin/ergo`, another `ergo` comes first on your `PATH`, and that one runs.

On Linux, the file is `ergo-0.7.0-linux-x86_64.tar.gz`.

To build it from this repo with Docker instead, see [`engines/rust/README.md`](engines/rust/README.md#building-the-cli).

## Exit codes

Every `ergo` command exits with 0, 1 or 2 and no other code. 0 means the answer is yes. 1 means Ergo gave an answer and it is "no". 2 means Ergo couldn't give an answer, because what it was given can't be read, like a policy or an example written wrong, a file or the command line, or because the run broke, like `opa` or `ergo.rego` failing or the output being cut short.

| Code | `ergo report` and `ergo violations`                                                                                                                                                                                                                             | `ergo test`                                                                                                                                                                                 |
| ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0    | The output was printed, and the policy is met or `--fail` isn't given.                                                                                                                                                                                          | Every example passed and no check is missing.                                                                                                                                               |
| 1    | With `--fail`: a check failed. Input Ergo can't read, like a missing field, counts as a failed check.                                                                                                                                                           | An example failed, including one whose outcome has a line that can't be read, a check is missing, or a `--vary` change made a finding.                                                      |
| 2    | The command line is wrong, a file can't be read or parsed, or the output couldn't be written, so it may be cut short. With `--fail`: the policy is written wrong, so a `$well_formed` row failed, or it has no requirements, so no check ran. This wins over 1. | The command line is wrong, a file can't be read or parsed, the policy is written wrong, or its examples are written wrong. With `--engine rego`, `opa` or `ergo.rego` can't be run or read. |

Without `--fail`, `ergo report` and `ergo violations` exit 0 whenever they printed the output. When the command line or a file is wrong, the command says why on one line of stderr.

## Run a policy

Write the policy of the [README](README.md#a-first-policy) in `approvals.ergo.yaml`, and its input in `deployments.json`. Any file name works. Name a policy after what it checks, like `approvals.ergo.yaml`, not after the word policy, and end it with `.ergo.yaml` so that a person or a tool can tell it is an Ergo policy. `ergo` reads the policy, the input and the params from files, each one `.json`, `.yaml` or `.yml`, or from standard input with `-` (see [Read from standard input](#read-from-standard-input)). Ask for the report, or only for what went wrong:

```sh
ergo report --policy approvals.ergo.yaml --input deployments.json
ergo violations --policy approvals.ergo.yaml --input deployments.json
```

The report is the one the [README](README.md#the-report) shows, apart from `engine`, which says `{"name": "ergo-rust", "version": "0.7.0"}`. The violations are the same too.

> **Multi-document YAML isn't supported.** A YAML file can hold several documents, split by `---`, as the output of `helm template` and many other tools does. `ergo` reads only the first document, and nothing in the report says there was another. Checks on the later documents give no result, and the report can say `compliant` because of it. With this `input.yaml`:
>
> ```yaml
> kind: ServiceAccount
> ---
> kind: Deployment
> replicas: 0
> ```
>
> Ergo reads `{"kind": "ServiceAccount"}`. The `Deployment` is never checked, so a policy that requires every deployment to have replicas passes. Split the file before Ergo reads it, or put the documents in one list, and write the policy's `from` to match.

`--params <file>` gives the policy its params. The file holds the params themselves, like `limit: 9`, without a `params:` key around them, and without `--params` they are `{}`. The output has sorted keys and two-space indents, like `opa eval --format=pretty`, and `--compact` prints one line. From 0.5.0, `ergo --version` prints the version and the commit it was built from, like `ergo 0.5.0 (commit 7b39b221e1aa1561de19403eee85f19e8e87161b)`, and a build made outside a git checkout of this repo, like one from `cargo install`, has no commit and prints just `ergo <version>`. Before 0.5.0 it prints only the version.

`--max-count <N|all>` says how many items of a list the output of `ergo` shows before `and N more`. It is 3 when it isn't given, the same 3 that a row's message shows before `and N more`, and `all` shows every item. For now the only list it caps is the variations under an example with a `when` line in [`ergo test`](#test-a-policy-with-examples-experimental), so every other output refuses it and exits 2 with `--max-count only goes with test`: `ergo report` as JSON, with `--format outcome` and with `--format pretty`, and `ergo violations`. `0`, a negative number and anything that isn't a whole number or `all` are refused with `--max-count must be a whole number of at least 1, or all`. It never changes a report or a message: the JSON report stays the same, and the `and N more` inside a row's message comes from the spec, not from this option.

Without `--fail`, the command exits 0 whenever it printed the output, even when `compliant` is `false`. With `--fail` it still prints all of it, then exits with a code that says how the policy did, so a CI job can stop on it, as [the exit codes](#exit-codes) say.

YAML is read the way OPA 1.21 and later read it. OPA 1.20 reads some of it differently, `yes`, `no`, `on` and `off` as booleans for one, so with OPA 1.20 `ergo.rego` can give another report on the same YAML file. Only `true` and `false` are booleans, so `yes`, `no`, `on` and `off` are strings: with `approved: yes`, `approved is true` fails, so write `approved: true`. `010` is 8, `0x10` is 16, dates stay strings, and a date tagged `!!timestamp` is written out in full, like `2001-12-14T00:00:00Z`. `<<` merges, and a key written in the mapping wins over a merged one, wherever the `<<` is. A tag YAML doesn't define, like `!custom 5`, keeps the text, `"5"`, and a bare `!` reads a plain value as if it had no tag, so `! 5` is 5. Only the first document counts, but the others must still be valid YAML (see the warning under [Run a policy](#run-a-policy)). `ergo` also refuses most files OPA refuses, like one with a control character, a directive other than `%YAML 1.1` and `%TAG`, a tag that doesn't fit its value like `!!int 1.5` or `!!bool yes`, the same alias twice as a key of one mapping, more than 10,000 levels of nesting, or too many aliases.

These differences are known:

- `ergo` keeps a number as it was written, and OPA turns it into a 64-bit float, so `1.10` stays `1.10` where OPA reads 1.1. Outside the range of a float this changes more than the digits: OPA reads `1e400` as the string `"1e400"` and `1e-400` as 0, and `ergo` reads both as the numbers written. So with `size: 1e400`, `size is at least 5` passes in `ergo` and fails in `ergo.rego`, and with `size: 1e-400`, `size is more than 0` does the same.
- `ergo` reads some malformed files that OPA refuses, so a check can pass on a file `ergo.rego` never reads. These are a line that starts with a tab, or a blank line holding one, a tab after the dash of a list item, like `-<tab>a`, which `ergo` reads as `["a"]`, a file of only `...`, an escape YAML 1.1 doesn't have like `\/`, a plain key over two lines or longer than 1,024 characters inside `{}`, like `{a` and ` b: 1}` on two lines, which `ergo` reads as `{"a b": 1}` (written as a `key: value` line, both refuse it), `{a` and `: 1}` on separate lines, `&x:` written without a space, an anchor name with a character other than a letter, a digit, `-` and `_`, like `&a.b`, `&a/b`, `&é` or an emoji, in any document, and a byte order mark at the start of a line after `...`, like `a: 1`, `...` and `<BOM>b: 2`, which `ergo` reads as `{"a": 1}`. That last one includes a byte order mark before `---`, `%YAML 1.2`, `%TAG` or `%FOO`, so `ergo` doesn't check the directive after it.
- `ergo` refuses some files OPA reads. These are a tab after a colon, UTF-16, a byte order mark inside a value or right after `---` at the start of a later document, flow collections nested more than 255 levels, in the first document or a later one, a quoted value whose next line starts with a tab, `*a: v` with no space before the colon, `%YAML 1.1#c` with no space before the comment, and a directive inside a document with no `...` before it, like `a: 1`, `%YAML 1.1`, `---` and `b: 2` on four lines, which OPA reads as `{"a": 1}`. The same goes for `%TAG` there, and for a list as the first document.
- `ergo` reads LS and PS (U+2028 and U+2029) as ordinary characters, and OPA reads them as line breaks. So `a: 1<LS>b: 2` is `{"a": 1, "b": 2}` in OPA and refused by `ergo`, `a: x<LS>y` is refused by OPA and read by `ergo` as text that holds the LS, and in quoted text OPA drops the spaces around one, so `"x <LS> y"` is `"x<LS>y"` in OPA and keeps the spaces in `ergo`.
- The U+FFFD characters for bad UTF-8 in a `!!binary` differ.

### Run a policy on `ergo.rego`

`ergo report` and `ergo violations` build the report with the Rust engine. To get the one `ergo.rego` makes, the one you use in production, add `--engine rego` and the path of `ergo.rego`:

```sh
ergo report --policy approvals.ergo.yaml --input deployments.json --engine rego --ergo-rego ergo.rego
ergo violations --policy approvals.ergo.yaml --input deployments.json --engine rego --ergo-rego ergo.rego
```

It needs [`opa`](https://www.openpolicyagent.org/docs/#1-download-opa) and `ergo.rego`. `ergo` runs `opa eval` once, calling only `ergo.report` and, for `violations`, `ergo.violations`, and prints what `ergo.rego` built: the `engine` of the report says `ergo-rego` and its version, and `violations` are the ones `ergo.rego` builds. `--compact`, `--fail`, the exit codes, and `--format outcome` for `report` work as they do on the Rust engine. The rules for `--ergo-rego`, `ERGO_REGO`, `ERGO_OPA` and the temporary folder are the ones [for `ergo test --engine rego`](#run-the-examples-on-ergorego), including that `ergo` never looks for `ergo.rego` on its own and never downloads it. It exits 2, and never falls back to the Rust engine, when it can't read `ergo.rego`, can't run `opa`, `opa` fails or prints something that isn't one report, `ergo.rego` has no entry point that `ergo` calls, or `ergo.rego` doesn't support the policy's `ergo_spec`. The policy's `ergo_spec` must be one that the `ergo.rego` you pass supports, so a policy written for a newer spec than the release you downloaded is refused. It finds that out from the problem `ergo.rego` gives in the `$well_formed` row, which has the words `unsupported version `: an `ergo.rego` that words it another way isn't recognised, and `ergo` then prints its report as it is, with exit 0, or with `--fail` the code its failed `$well_formed` row gives, in place of exiting 2 with its own message.

When `ergo.rego` can't be found, because there is no `--ergo-rego` and no `ERGO_REGO`, or the path can't be read, `ergo` says how to get the release. Without a path, `ergo report --policy approvals.ergo.yaml --input deployments.json --engine rego` exits 2 and prints:

```
ergo: --engine rego needs ergo.rego, and it was not found in --ergo-rego or ERGO_REGO.
Get the release you run in production and pass its path. For ergo.rego 0.9.0, the latest release when this ergo was built:
  curl -fsSL -o ergo.rego https://github.com/finos-labs/ergo/releases/download/rego-v0.9.0/ergo.rego
  ergo report --engine rego --ergo-rego ergo.rego ...
```

The `curl` line names the latest release of `ergo.rego` when this version of `ergo` was released. If you run an older one in production, change the version in the URL.

A newer `ergo.rego` works with an older `ergo`. `ergo` never decides which versions of `ergo.rego` are allowed, and it passes on the fields of the report that it doesn't read, so a field a newer release adds is printed as it is. When `ergo` can't use what `opa` printed, it exits 2 and says so, and it never guesses.

A policy written for a newer spec than the `ergo.rego` you pass is refused. For `ok.yaml` with `ergo_spec: v0.9` and the `ergo.rego` of release `rego-v0.6.0` in `../rel`, `ergo report --policy ok.yaml --input input.json --engine rego --ergo-rego ../rel/ergo.rego` exits 2 and prints:

```
ergo: the ergo.rego at ../rel/ergo.rego refuses the policy file ok.yaml: policy ergo_spec: unsupported version v0.9, expected v0.6
```

An `ergo.rego` that has no `ergo.report`, or for `violations` no `ergo.violations`, is refused with the name of the entry point that is missing, and `ergo test` does the same for `ergo.compile`. With the release's `ergo.rego` copied to `ergo.rego` and its `report` renamed, `ergo report --policy approvals.ergo.yaml --input input.json --engine rego --ergo-rego ergo.rego` exits 2 and prints:

```
ergo: the ergo.rego at ergo.rego has no ergo.report
```

The report that `ergo` prints with `--engine rego` is the one `opa` gave, with any field a newer `ergo.rego` adds, and the keys sorted, as `opa eval` prints them. Numbers keep their digits, with one change: an exponent is printed with a lowercase `e` and a sign, so `1e400` and `1E5` are printed `1e+400` and `1e+5`, which are the same numbers.

### Read from standard input

A value of `-` for `--policy`, `--input` or `--params`, or for the policy of `ergo test`, reads standard input, so the output of another tool can be piped in. Standard input has no file extension, so `--stdin-format json` or `--stdin-format yaml` says how it is written. `ergo` never guesses, because JSON is also valid YAML but the two read some values differently: `010` is 8 in YAML and a syntax error in JSON.

Take this `approvals.ergo.yaml`:

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments whose environment is "prod"
    identified_by: id
requirements:
  prod_deploy:
    description: Every production deployment is approved
    subject: deployment
    checks:
      approved:
        description: Someone approved the deployment
        assert: approved_by is a non-empty string
```

and this `input.yaml`, whose second document `ergo` reads but doesn't check (see the warning under [Run a policy](#run-a-policy)):

```yaml
deployments:
  - id: d1
    environment: prod
    approved_by: bob
  - id: d2
    environment: prod
  - id: d3
    environment: staging
---
kind: Other
```

```sh
cat input.yaml | ergo report --format pretty --color never --policy approvals.ergo.yaml --input - --stdin-format yaml
```

```
✗ prod_deploy is not met
    ✗ deployment d2 fails approved
      because approved_by is missing

  8 rows: 6 passed, 1 failed, 1 out of scope

∴ not compliant
```

Standard input is read once, so only one of `--policy`, `--input` and `--params` can be `-`. The rules for a file are the rules for standard input: the same reader, only the first YAML document counts and the others must still be valid YAML, the same errors and the same exit codes, and the messages say `standard input` where they say a file. It works with `--engine rego` too. Nothing changes for a path that is a file. `ergo` reads standard input last, after it has checked the command line and read every file, so a mistake that needs no input is reported at once, even when the tool that feeds standard input hasn't finished. Each of these exits 2, prints no report and says why on one line of stderr:

| What                                            | Message                                                                                        |
| ----------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| A `-` with no `--stdin-format`                  | `--stdin-format json or yaml is needed when a value is -`                                      |
| A `--stdin-format` other than `json` and `yaml` | `--stdin-format must be json or yaml`                                                          |
| A `--stdin-format` with no value of `-`         | `--stdin-format only goes with a value of -`                                                   |
| Two or more values of `-`                       | `only one of --policy, --input and --params can be read from standard input`                   |
| Standard input that is a terminal               | `standard input is a terminal; pipe the input in`                                              |
| Standard input that isn't UTF-8                 | `can't read the input on standard input: stream did not contain valid UTF-8`                   |
| Standard input that isn't valid JSON or YAML    | `the input on standard input isn't valid JSON: EOF while parsing an object at line 2 column 0` |

Empty standard input is read as an empty file is: it is an error for `json`, and `null` for `yaml`.

### A view for a terminal

`ergo report --format pretty` prints the report for a person to read, and the default stays JSON. With the policy of [step 6 of the next section](#6-cover-a-policy-you-already-have) in `approvals.ergo.yaml`, and the `deployments.json` of that step, which holds two deployments, `d1` approved by `bob` for `ann`, and `d2` approved by `cat` for `cat`, `ergo report --format pretty --policy approvals.ergo.yaml --input deployments.json` prints:

<!-- ergo-run: cli-pretty role=command run=`ergo report --format pretty --policy approvals.ergo.yaml --input deployments.json` -->

<!-- ergo-run: cli-pretty role=output -->

```
✗ approved is not met
    ✗ deployment d2 fails not_self_approved
      because approver is "cat", and author is "cat"

  7 rows: 6 passed, 1 failed, 0 out of scope

∴ not compliant
```

It works on a report from either engine, so `--engine rego --ergo-rego ergo.rego` gives the same text. The requirements that are not met come first, each with its failed rows and the report's own `message` after `because`, then the requirements that are met or not applicable, one line each. The rows that passed and the subjects out of scope are only counted. The last line says `compliant` or `not compliant`, from the report's `compliant`, after the therefore sign (∴, U+2234), which Ergo uses for what follows from the evidence. A row names its subject by type and id, like `deployment d2`, and by type alone for a row with no id, like `deployment fails $min_subjects`. A requirement whose `status` this version doesn't know is listed among the ones that are not met, as `has status "x"`.

`--show all` lists every row under its requirement, in the order of the report. For the same policy and input it prints:

<!-- ergo-run: cli-pretty-all role=command run=`ergo report --format pretty --show all --policy approvals.ergo.yaml --input deployments.json` -->

<!-- ergo-run: cli-pretty-all role=output -->

```
✗ approved is not met
    ✓ deployment passes $well_formed
    ✓ deployment passes $min_subjects
    ✓ deployment passes $unique_ids
    ✓ deployment d1 passes approver_set
    ✓ deployment d1 passes not_self_approved
    ✓ deployment d2 passes approver_set
    ✗ deployment d2 fails not_self_approved
      because approver is "cat", and author is "cat"

  7 rows: 6 passed, 1 failed, 0 out of scope

∴ not compliant
```

A row for a child subject names its parents, like `✗ artifact web in deployment d1 fails tests_passed`, the way [`--format outcome`](#test-a-policy-with-examples-experimental) writes its lines. `--show failed` is the default. `--format pretty` can't go with `--compact`, or with `violations`, and `--show` and `--color` only go with `--format pretty` and `ergo test`.

**Scope.** A policy with a `whose` filter has an `$applies` row for each subject. A subject in scope is `✓ deployment d1 is in scope`, shown with `--show all`. Only a subject whose `$applies` row fails with the cause `value` is out of scope: it is dim, `– deployment d3 is out of scope (environment is "staging")`, shown only with `--show all` and counted as out of scope. A `$applies` row that fails with any other cause, like `absent` for a deployment with no `environment`, means Ergo can't tell whether the subject is in scope, so the requirement is not met and the row is a failed row like any other, listed and counted as failed. With `from: deployments whose environment is "prod"`, `approver_set: approver is a non-empty string` and `{"deployments": [{"id": "d1", "environment": "prod", "approver": "bob"}, {"id": "d2", "approver": ""}]}`, the view is:

```
✗ approved is not met
    ✗ deployment d2 fails $applies
      because environment is missing

  6 rows: 5 passed, 1 failed, 0 out of scope

∴ not compliant
```

**Control characters.** A name, an id or a message that comes from the policy, the input or the engine can hold control characters, like an escape code that clears the screen. The view writes every control character (U+0000 to U+001F, U+007F and U+0080 to U+009F, so a newline too), the line and paragraph separators (U+2028, U+2029) and the characters that change the direction of text (U+061C, U+200E, U+200F, U+202A to U+202E and U+2066 to U+2069) as a visible `\u{1b}`, with the code in hexadecimal, and only then adds its own colour codes. `ergo test` on a terminal does the same, and so does the engine line of `ergo test` when it is piped. Error messages on stderr are escaped the same way, except that their own line breaks stay.

**Colour.** Colour is written only when stdout is a terminal. It is off when the `NO_COLOR` environment variable is set and not empty, and `--color auto|always|never` overrides both: `always` writes the codes even into a pipe or a file, and `never` writes none. The colours are plain ANSI codes: red for a failed requirement or row, whole line, green for the `✓` of a requirement or row that passed, dim for `–` lines, which are out of scope or not applicable, and bold for the last line, which also takes the colour of the verdict: green for `∴ compliant` and red for `∴ not compliant`.

**Glyphs.** The marks `✓`, `✗`, `–` and `∴` are written when the first of `LC_ALL`, `LC_CTYPE` and `LANG` that is set and not empty contains `UTF-8` or `utf8`, in any case. Without one, or with no variable set, the plain words stand in for them: `ok`, `FAIL`, `-` and `->`. With `LC_ALL=C`, the same report prints:

```
FAIL approved is not met
    FAIL deployment d2 fails not_self_approved
      because approver is "cat", and author is "cat"

  7 rows: 6 passed, 1 failed, 0 out of scope

-> not compliant
```

The glyphs don't depend on colour, and colour doesn't depend on them. Nothing here changes an exit code: `--fail` gives the [exit codes](#exit-codes) for `--format pretty` too, and the view is printed before the command exits.

`--format pretty` shows only the fields it needs: `compliant`, each requirement's `status`, and each row's `requirement`, `check`, `passed`, `subject` and `message`, and the `cause` of a row of `$applies` that failed. When it can't read one of them, like a report with no `results`, a row that names a requirement that isn't in `requirements`, or a `compliant` that isn't `true` or `false`, it exits 2 and names what it couldn't read, and prints no verdict. It never checks the version of `ergo.rego` that made the report.

A sentence that doesn't parse gives only `doesn't parse` in the report, from both engines. `--format pretty` and `ergo test` add a `hint:` line for each such sentence the report names, with where the reading stopped and the words it expected there. They read the policy's sentences with the Rust sentence parser, so they do this with `--engine rego` too. A sentence the parser can read but the report calls `doesn't parse`, like one that only a newer `ergo.rego` reads, gets no hint, and neither do two sentences that would read the same in the report. The JSON of `report` and `violations` doesn't change, and a hint never changes an exit code. With `approved: approved_by is a non empty string` and `fresh: {assert: deployed_at is at most 7 days after built_at}` under a requirement `prod_deploy` of a `deployment` subject, `ergo report --format pretty --color never` prints:

<!-- ergo-run: cli-hints role=command run=`printf 'ergo_spec: %s\nsubjects:\n  deployment:\n    from: deployments\n    identified_by: id\nrequirements:\n  prod_deploy:\n    subject: deployment\n    checks:\n      approved: approved_by is a non empty string\n      fresh: {assert: deployed_at is at most 7 days after built_at}\n' "$(sed -n 's/^_spec := "\(.*\)"$/\1/p' ergo.rego)" > approvals.ergo.yaml && echo '{"deployments": []}' > input.json && ergo report --format pretty --color never --policy approvals.ergo.yaml --input input.json` -->

<!-- ergo-run: cli-hints role=output -->

```
✗ prod_deploy is not met
    ✗ deployment fails $well_formed
      because checks.approved: doesn't parse; checks.fresh: doesn't parse
      hint: /requirements/prod_deploy/checks/approved stops reading at column 18 ("non"), where it expected boolean, list, non-empty, number, object or string
      hint: /requirements/prod_deploy/checks/fresh/assert stops reading at column 26 ("days"), where it expected and, followed, ignoring or plus

  1 row: 0 passed, 1 failed, 0 out of scope

∴ not compliant
```

The first line of `ergo --help` and of the usage printed for a call with no arguments has the therefore sign, or `->` when the locale isn't UTF-8. The JSON and the outcome lines and the violations never do, and have no colour.

The banner is the one place with the Ergo mark, `[∴]`. On a terminal, `ergo --version` prints `[∴] ergo <version> (commit ...)` and `ergo --help` starts with `[∴] ergo: what follows from the evidence`, in place of the plain therefore sign. The brackets are cream (`#F7F7F0`, white in 256 colours), the square behind the ∴ is lime (`#DEFE6D`, colour 191 in 256 colours) and the dots are dark (`#090F19`, black in 256 colours). It uses these 24-bit values when `COLORTERM` is `truecolor` or `24bit`, and the 256-colour ones otherwise. It follows the colour and glyph rules above: `--color never`, `NO_COLOR` without `--color always`, a pipe without `--color always` and a locale that isn't UTF-8 all give the plain text, `ergo <version> (commit ...)` and the plain first line of the usage. The mark is never in `ergo test`, in a report or in `--format outcome`, and the therefore sign of the `ergo test` summary has the colour of the summary, so the lime is never read as a pass.

## Test a policy with examples (experimental)

**Experimental, from 0.5.0.** A policy can carry examples: inputs, each with the outcome its report must have, written in the words the report uses. `ergo test` runs them. The form of an outcome, and what it checks, is in the [reference](REFERENCE.md#examples).

A policy is easiest to get right when the examples come first. You write what the report must say, see the examples fail, and then write the checks until they pass. The steps below do that on one input, two deployments: `d1` was approved by someone else, and `d2` by its own author.

The examples are written together. The control owner says the rules and the examples in words, and reads the outcome lines and the `when` lines back to check they say what was meant. The engineer writes the inputs, which are usually machine JSON, and the sentences.

### 1. Write the examples first

Start with the requirement and no checks, and an example whose outcome names the check you want. For a check that fails, write only that it fails, like `deployment d2 fails not_self_approved`: you know it should fail, but not yet why.

<!-- ergo-run: cli-first-red role=file path=approvals.ergo.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved:
    subject: deployment
    checks: {}

tests:
  examples:
    - name: someone else approves
      input:
        deployments:
          - {id: d1, author: ann, approver: bob}
          - {id: d2, author: cat, approver: cat}
      outcome:
        - approved:
            - deployment d1 passes not_self_approved
            - deployment d2 fails not_self_approved
```

### 2. Run `ergo test` and see it fail

With no check in the policy, there is no report to compare. `ergo test` says once that the policy is written wrong and runs no example:

<!-- ergo-run: cli-first-red role=command run=`code=0; ergo test approvals.ergo.yaml || code=$?; test $code -eq 2` -->

`ergo test approvals.ergo.yaml` prints, and exits 2:

<!-- ergo-run: cli-first-red role=output -->

```
the policy is written wrong: approved: checks: empty: write at least one check, a name and then a sentence
1 example: not run
```

Once the policy has a check, the examples run and `ergo test` says which outcome line it can't find or read.

### 3. Write the check

Add `not_self_approved: approver does not equal author` and run it again:

<!-- ergo-run: cli-first-green role=file path=approvals.ergo.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved:
    subject: deployment
    checks:
      not_self_approved: approver does not equal author

tests:
  examples:
    - name: someone else approves
      input:
        deployments:
          - {id: d1, author: ann, approver: bob}
          - {id: d2, author: cat, approver: cat}
      outcome:
        - approved:
            - deployment d1 passes not_self_approved
            - deployment d2 fails not_self_approved
```

<!-- ergo-run: cli-first-green role=command run=`ergo test approvals.ergo.yaml` -->

`ergo test approvals.ergo.yaml` prints, and exits 0:

<!-- ergo-run: cli-first-green role=output -->

```
passed: someone else approves
1 example: 1 passed, 0 failed
```

### 4. Add an example with a `when` line

A `when` line changes the input of the example, and the outcome must hold on the changed input. This one makes the approver of `d1` the same person as its author, so the outcome says it fails. `for: every deployments as d` writes the example once for each deployment, and the `when` line changes that deployment:

<!-- ergo-run: cli-first-when role=file path=approvals.ergo.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved:
    subject: deployment
    checks:
      not_self_approved: approver does not equal author

tests:
  examples:
    - name: someone else approves
      input:
        deployments:
          - {id: d1, author: ann, approver: bob}
          - {id: d2, author: cat, approver: cat}
      outcome:
        - approved:
            - deployment d1 passes not_self_approved
            - deployment d2 fails not_self_approved

    - name: self approval with a when
      input:
        deployments:
          - {id: d1, author: ann, approver: bob}
      for: every deployments as d
      when: d.approver becomes d.author
      outcome:
        - approved:
            - deployment d1 fails not_self_approved
```

<!-- ergo-run: cli-first-when role=command run=`ergo test approvals.ergo.yaml` -->

`ergo test approvals.ergo.yaml` prints, and exits 0:

<!-- ergo-run: cli-first-when role=output -->

```
passed: someone else approves
passed: self approval with a when
2 examples: 2 passed, 0 failed
```

### 5. Show each option and each sentence deciding its row

A check with options or several sentences needs an example where each one decides it: each option of an `any_of` passing alone, and each sentence failing alone. Otherwise an option could stop working and every example would still pass, because another option holds in each of them. With this policy in `approvals.ergo.yaml`:

<!-- ergo-run: cli-parts-missing role=file path=approvals.ergo.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  pull_request:
    from: pull_requests
    identified_by: id
requirements:
  four_eyes:
    subject: pull_request
    checks:
      reviewed:
        any_of:
          authors: every authors is a non-empty string
          approvers: count of approvers is at least 1

tests:
  examples:
    - name: known authors and an approver
      input:
        pull_requests:
          - {id: 7, authors: [ann], approvers: [bob]}
          - {id: 8, authors: [""], approvers: []}
      outcome:
        - four_eyes:
            - pull_request 7 passes reviewed
            - pull_request 8 fails reviewed
```

<!-- ergo-run: cli-parts-missing role=command run=`code=0; ergo test approvals.ergo.yaml || code=$?; test $code -eq 1` -->

`ergo test approvals.ergo.yaml` prints, and exits 1:

<!-- ergo-run: cli-parts-missing role=output -->

```
passed: known authors and an approver
missing: no example shows option approvers of reviewed of four_eyes passing alone
missing: no example shows option authors of reviewed of four_eyes passing alone
1 example: 1 passed, 0 failed, 2 checks without an example
```

`ergo test` builds the report again with each option left out of the policy. An option is shown when, without it, a check line of an example that passed no longer agrees on whether its row passed, or a row it covers fails with no line naming it. What `because` and `with cause` say doesn't count. Here `7` holds both options and `8` neither, so leaving out one option changes nothing. Add a pull request where only the authors hold and one where only the approvers do:

<!-- ergo-run: cli-parts-green role=file path=approvals.ergo.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  pull_request:
    from: pull_requests
    identified_by: id
requirements:
  four_eyes:
    subject: pull_request
    checks:
      reviewed:
        any_of:
          authors: every authors is a non-empty string
          approvers: count of approvers is at least 1

tests:
  examples:
    - name: known authors and an approver
      input:
        pull_requests:
          - {id: 7, authors: [ann], approvers: [bob]}
          - {id: 8, authors: [""], approvers: []}
          - {id: 9, authors: [cat], approvers: []}
          - {id: 10, authors: [""], approvers: [dan]}
      outcome:
        - four_eyes:
            - pull_request 7 passes reviewed
            - pull_request 8 fails reviewed
            - pull_request 9 passes reviewed
            - pull_request 10 passes reviewed
```

<!-- ergo-run: cli-parts-green role=command run=`ergo test approvals.ergo.yaml` -->

`ergo test approvals.ergo.yaml` prints, and exits 0:

<!-- ergo-run: cli-parts-green role=output -->

```
passed: known authors and an approver
1 example: 1 passed, 0 failed
```

A sentence is one assertion, so `a and b` on one line counts as two, like two lines of an `assert` list. Each one needs an example where it fails and the others hold, like `missing: no example shows sentence 2 of signed of trusted failing alone`, and a sentence inside an option is named as `sentence 1 of option authors`.

Step 6 and the sections after it show what `ergo test` prints for a policy that already exists, and for examples that fail. [The reference](REFERENCE.md#examples) has the form of every line.

### 6. Cover a policy you already have

When the policy exists and has no examples, run it on an input and paste what it prints under `outcome:`. `ergo report --format outcome` prints a report as outcome lines in YAML. A pasted `because` pins the exact wording of the message, so a change of wording fails the example. Write `with cause` in its place to pin only the reason. With the policy below in `approvals.ergo.yaml`, and `deployments.json` holding:

<!-- ergo-run: cli-pretty,cli-pretty-all,cli-outcome,cli-test,cli-test-all role=file path=deployments.json -->

```json
{
  "deployments": [
    {"id": "d1", "author": "ann", "approver": "bob"},
    {"id": "d2", "author": "cat", "approver": "cat"}
  ]
}
```

<!-- ergo-run: cli-outcome role=command run=`ergo report --policy approvals.ergo.yaml --input deployments.json --format outcome` -->

`ergo report --policy approvals.ergo.yaml --input deployments.json --format outcome` prints:

<!-- ergo-run: cli-outcome role=output -->

```yaml
- not compliant
- approved is not met:
    - deployment d1 passes approver_set
    - deployment d1 passes not_self_approved
    - deployment d2 passes approver_set
    - deployment d2 fails not_self_approved because approver is "cat", and author is "cat"
```

Each example keeps only the lines it is about. Here is the policy with two examples:

<!-- ergo-run: cli-pretty,cli-pretty-all,cli-outcome,cli-test,cli-test-all role=file path=approvals.ergo.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved:
    subject: deployment
    checks:
      approver_set: approver is a non-empty string
      not_self_approved: approver does not equal author

tests:
  examples:
    - name: a deployment needs an approver
      input:
        deployments:
          - {id: d1, author: ann}
          - {id: d2, author: ann, approver: bob}
      outcome:
        - approved:
            - deployment d1 fails approver_set because approver is missing
            - deployment d2 passes approver_set

    - name: nobody approves their own deployment
      input:
        deployments:
          - {id: d1, author: ann, approver: bob}
          - {id: d2, author: cat, approver: cat}
      outcome:
        - approved:
            - deployment d1 passes not_self_approved
            - deployment d2 fails not_self_approved
```

<!-- ergo-run: cli-test role=command run=`ergo test approvals.ergo.yaml` -->

`ergo test approvals.ergo.yaml` prints:

<!-- ergo-run: cli-test role=output -->

```
passed: a deployment needs an approver
passed: nobody approves their own deployment
2 examples: 2 passed, 0 failed
```

On a terminal, or with `--color always`, `ergo test` marks its lines as [`--format pretty`](#a-view-for-a-terminal) does, with the same colour and glyph rules. It lists the failed examples and the missing checks, each marked as failed, then an empty line and a summary that starts with the therefore sign, and `--show all` lists every example, with the name of its input in brackets when it uses one from `tests.inputs`, and under a passed example the lines of the report that its outcome covers. The summary is red when an example failed, yellow when every example passed but a check has no example, and green when every example passed and nothing is missing, so the exit code and the colour say the same. With `--show all`, `ergo test approvals.ergo.yaml` on a terminal prints the lines below, which are from a real run with `--color always` and the colour codes taken out:

<!-- ergo-run: cli-test-all role=command run=`LC_ALL=C.UTF-8 ergo test approvals.ergo.yaml --show all --color always | perl -pe 's/\e\[[0-9;]*m//g'` -->

<!-- ergo-run: cli-test-all role=output -->

```
✓ a deployment needs an approver
  deployment d1 fails approver_set because approver is missing
  deployment d2 passes approver_set
✓ nobody approves their own deployment
  deployment d1 passes not_self_approved
  deployment d2 fails not_self_approved

∴ 2 examples: 2 passed, 0 failed
```

`--color always` gives the marked form even when stdout isn't a terminal. On a terminal, `--color never` keeps the glyph marks and only drops the colour, since the glyphs depend on the locale and the colour on `--color` and `NO_COLOR`. When stdout isn't a terminal and `--color always` isn't given, which is a pipe, a file or a CI log, the output is the plain lines above, `passed:`, `failed:`, `missing:` and `2 examples: 2 passed, 0 failed`, word for word. With `--show all`, it also lists each variation of a passing example under it, as it does for a failed one, and [`--max-count`](#run-a-policy) caps them. The exit codes don't change.

A line covers its check, so every failure of that check must be listed. If the first example's `d2` had `approver: ""` and the example listed only `d1`, it would fail, and `ergo test` shows its lines next to the report's:

```
failed: a deployment needs an approver
  no line says deployment d2 fails approver_set because approver is ""
  expected:
    - approved:
        - deployment d1 fails approver_set because approver is missing
  actual:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 fails approver_set because approver is ""
passed: nobody approves their own deployment
2 examples: 1 passed, 1 failed
```

When an expected line says `fails` and the row passed, the report's line has no message to show, so `ergo test` adds a line under it with what the row read, named as the report names it and written as a failed row's message writes its values, in the order of the row's `inputs`, with `is missing` for a field the row found missing. An `is out of scope` line on an in-scope row gets it too. With `d2` set to `approver: cat` and `author: ann`, and `deployment d2 fails not_self_approved` expected, it prints:

<!-- ergo-run: cli-test-read role=file path=read.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved:
    subject: deployment
    checks:
      approver_set: approver is a non-empty string
      not_self_approved: approver does not equal author

tests:
  examples:
    - name: nobody approves their own deployment
      input:
        deployments:
          - {id: d1, author: ann, approver: ann}
          - {id: d2, author: ann, approver: cat}
      outcome:
        - approved:
            - deployment d1 fails not_self_approved
            - deployment d2 fails not_self_approved
```

<!-- ergo-run: cli-test-read role=command run=`code=0; ergo test read.yaml || code=$?; test $code -eq 1` -->

<!-- ergo-run: cli-test-read role=output -->

```
failed: nobody approves their own deployment
  the report says deployment d2 passes not_self_approved
    approver is "cat", and author is "ann"
  expected:
    - approved:
        - deployment d1 fails not_self_approved
        - deployment d2 fails not_self_approved
  actual:
    - approved:
        - deployment d1 fails not_self_approved
        - deployment d2 passes not_self_approved
1 example: 0 passed, 1 failed
```

A row with no `inputs` gets no extra line, and a row that failed under a `passes` line already says its values after `because`. Under a `when` variation the line sits one level below the `the report says` line. In the `actual:` block, the lines stay outcome lines.

A policy with a sentence that doesn't parse is written wrong, and `ergo test` shows a `hint:` line under it, as [`--format pretty`](#a-view-for-a-terminal) does. With `approver_set: approver is a non empty string` and one example, `ergo test` prints, and exits 2:

```
the policy is written wrong: approved: checks.approver_set: doesn't parse
  hint: /requirements/approved/checks/approver_set stops reading at column 15 ("non"), where it expected boolean, list, non-empty, number, object or string
1 example: not run
```

When the policy is written wrong, its report has a failed `$well_formed` row, so `ergo test` says so once, for the policy, with a hint where it has one, runs no example and counts them all as `not run`, as [step 2](#2-run-ergo-test-and-see-it-fail) shows. While it is, the lines that can't be read, like `can't read the line ...` and `no requirement is called ...`, aren't listed, and they appear once the policy is fixed. It exits 2, as it does for examples written wrong, so it never looks like a pass.

An example whose `when` or `for` line doesn't read, or is written wrong, is refused, and the other examples still run. `ergo test` lists it after `refused:`, or with `✗` on a terminal, with each problem, and the summary counts it. Under a line that doesn't parse, a `hint:` says where the reading stopped and the words it expected there, as for a sentence, with `when line 2` in front for a line of a list. An outcome line that names a check and then a word it can't read says what it expected after the check and what it found, or `expected the end of the line` after `passes`, because a `passes` line ends at its check. A line that names no check of its requirement still says `it names no check of <requirement>`. With this policy in `loans.yaml`, `ergo test loans.yaml` prints, and exits 2:

<!-- ergo-run: cli-when-refused role=file path=loans.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  loan:
    from: loans
    identified_by: id
requirements:
  due:
    subject: loan
    checks:
      due_date_set: due exists

tests:
  examples:
    - name: a due date that isn't a date
      input:
        loans:
          - {id: L1, due: "2026-12-21"}
      when: loans[0].due becomes 202612-21
      outcome:
        - due is met
    - name: a loan needs a due date
      input:
        loans:
          - {id: L1}
      outcome:
        - due:
            - loan L1 fails due_date_set becuase due is missing
```

<!-- ergo-run: cli-when-refused role=command run=`code=0; ergo test loans.yaml || code=$?; test $code -eq 2` -->

<!-- ergo-run: cli-when-refused role=output -->

```
refused: a due date that isn't a date
  when: doesn't parse
  hint: stops reading at column 22 ("202612-21"), where it expected a number, a path, a string, false, first, item, last, null, the or true
failed: a loan needs a due date
  can't read the line 'loan L1 fails due_date_set becuase due is missing': after due_date_set, expected "with cause" or "because", found "becuase"
  expected:
    - due:
        - loan L1 fails due_date_set becuase due is missing
  actual:
    - due:
        - loan L1 fails due_date_set because due is missing
2 examples: 0 passed, 1 failed, 1 refused
```

In the `actual:` block, a failed row that an expected `fails` line names is written the way that line is written: with `with cause` when the line has it, with `because` when the line has it, and with neither when it has neither. A heading that names a check its requirement doesn't have, like a typo in a check name, lists every row of its requirement under `actual:`. Any other heading shows only the rows its lines cover, as before.

When a line names a row the report doesn't have, and the `$min_subjects` row of the line's subject failed, `ergo test` says why with that row's message. A subject with no `from` reads the input's field named like it, so a `hint:` line says to write `from`. With this policy in `loan.yaml`, `ergo test loan.yaml` prints, and exits 1:

<!-- ergo-run: cli-no-row role=file path=loan.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  loan:
    identified_by: id
requirements:
  due:
    subject: loan
    checks:
      due_date_set: due exists

tests:
  examples:
    - name: a loan needs a due date
      input:
        loans:
          - {id: L1}
      outcome:
        - due:
            - loan L1 fails due_date_set
```

<!-- ergo-run: cli-no-row role=command run=`code=0; ergo test loan.yaml || code=$?; test $code -eq 1` -->

<!-- ergo-run: cli-no-row role=output -->

```
failed: a loan needs a due date
  the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing
  hint: loan has no "from", so it reads the input's field "loan": write "from" to name the list its subjects are in
  expected:
    - due:
        - loan L1 fails due_date_set
  actual:
    - due:
1 example: 0 passed, 1 failed
```

When every example passed, the last lines name each check that no example shows failing, or none shows passing, like `missing: no example shows approver_set of approved failing`, then each option and each sentence that no example shows deciding its row, like `missing: no example shows option authors of reviewed of four_eyes passing alone` ([step 5](#5-show-each-option-and-each-sentence-deciding-its-row)), and the summary counts them, like `2 examples: 2 passed, 0 failed, 2 checks without an example`. Each one fails the run, because a check no example shows failing may be one that can't fail, like `approver does not equal approver` written by mistake. While an example fails, `ergo test` lists none of them, because it counts only the examples that passed, and a check can look missing just because the example that shows it failed. `ergo test` exits 0 when every example passed and no check is missing, 1 when an example failed or a check is missing, and 2 when the policy file can't be read, the policy is written wrong, an example is refused, or its examples are written wrong as a whole, like two examples with the same name, a field under `tests` it doesn't know, an `input` written as text that names no input in `tests.inputs`, a name in `tests.values` that a line can't write, `examples` or `example_params` still at the top level of the policy (they are `tests.examples` and `tests.params` now), no examples at all, where the Rust engine also names each top-level field it doesn't take, like `test` written in place of `tests`, and `--engine rego` doesn't, or an outcome that is empty, isn't a list, or has a heading with no status and no lines. It reads an example's `when`, a line or a list of lines, and its `for` line ([REFERENCE.md](REFERENCE.md#examples)), and refuses only that example when they are written wrong, as the `loans.yaml` example above shows: for a `when` that is not a line or a list of lines, an empty list, like `when lists no lines`, a line that isn't text, doesn't read or is written wrong, with its message after `when: `, `when line 2: ` for a line of a list, or `for: `, like `when: in a when line, write one of instead of some`, a `for` line with no `when` line, `it has for but no when`, a `for` line alias that nothing reads, like `for: nothing reads the alias d`, and a line that names no value in `tests.values` after `the value`, like `no value named author_aproval in tests.values`. An example with a `when` line runs once for each variation of its input that its lines make, and never on the input as written. It passes when its outcome agrees on every one of them. When it doesn't, the example fails with how many variations disagree, like `the outcome doesn't agree on 2 of 3 variations`, or `the outcome doesn't agree on the variation` when it has only one, then the variations that broke it, in the order they are made, each on its own line as what changed, like `deployments[0].approvers is now ["ann", "bob", "cat"]`, where a list over 5 items after a `gets` shows the added item between its neighbours and counts the others, like `[2 items, "dan", "ann", "eve", "fay"]`, a list put in reverse order as `pull_requests[0].commits is now in reverse order`, after every other change of its variation, and a field that appears as `pull_requests[0].approved_at is now added as "2026-01-01"`, with each thing that didn't agree on a line under it, like `the report says deployment d1 fails not_by_author with cause value because ...` or `no line says deployment d2 fails has_ticket because ticket is missing`, and last the example's expected lines ([REFERENCE.md](REFERENCE.md#examples) shows one). It lists the first three, and `and N more` counts the others that broke it. [`--max-count`](#run-a-policy) says how many, like `--max-count 10` or `--max-count all`. What the report says names the row's cause after `with cause`, and an outcome line can name it too, like `deployment d1 fails not_by_author with cause value`, which `ergo report --format outcome` doesn't print. In an example with a `when` line, name the cause and leave out `because`: the message usually changes from one variation to the next, and a `because` must match it whole on each. The variations that agree aren't listed, but `--show all` lists every variation of every example, in the order they are made, and `--max-count` caps those too, with `and N more` counting the rest. On a terminal each is marked `✓` or `✗`. Piped, each is a plain line under its example, like `  deployments[0].approvers is now ["ann", "bob", "cat"]`, and without `--show all` the output lists only the variations that broke an example. An example whose change doesn't fit its input, changes nothing, or makes more than 100 variations fails with that message, like `the change doesn't fit the input: deployments[0].aprovers is missing`, and the run exits 1, not 2, because that depends on the input. With `--engine rego`, every variation's report comes from `ergo.rego`, in the same single run of `opa`. When every example fails on its change, no report is built, so the `engine:` line isn't printed. It also refuses a YAML policy file that writes a key twice in the same mapping anywhere inside `tests`, like two `outcome` keys in one example, because the second would replace the first and the example would lose its lines without a word. A JSON policy file isn't checked for that yet, and neither is a mapping that writes a key twice outside `tests` and that an alias brings into it. `ergo report --format outcome` exits 2 for a report it can't show yet, and with `--fail` it exits 2 for a policy written wrong, as it does without `--format`.

`ergo test approvals.ergo.yaml --watch` runs every example, and again each time a file it read changes: the policy file it was given and, with `--engine rego`, the `ergo.rego` file. It keeps going until you press Ctrl-C, and has no exit code of its own while it runs. On a terminal it clears the screen before each run, and piped it prints an empty line between runs. Each run ends with a line that names the files, like `watching approvals.ergo.yaml, Ctrl-C to stop`, or `watching approvals.ergo.yaml and ergo.rego, Ctrl-C to stop`. A file that doesn't read, like a YAML file saved half way, prints the error `ergo test` prints without `--watch` and the watch goes on, so the next save is read as usual. A run starts a fraction of a second after the save. It reads the policy again on every run, so a file that goes missing for a moment, as it does when an editor saves by replacing it, only costs one error line. A policy on standard input can't be watched, so `--watch` with `-` exits 2 with `--watch can't watch the policy on standard input`, and `--watch` is refused with `report` and `violations`. A watch never exits by itself, so `.github/docs-run.sh` can't run it and this output is from a real run, piped, with the `approvals.ergo.yaml` above. The file was saved three times after the start: with `deployment d2 passes approver_set` written `fails`, with only the text `tests: [`, and as it was at first.

```
passed: a deployment needs an approver
passed: nobody approves their own deployment
2 examples: 2 passed, 0 failed
watching approvals.ergo.yaml, Ctrl-C to stop

failed: a deployment needs an approver
  the report says deployment d2 passes approver_set
    approver is "bob"
  expected:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 fails approver_set
  actual:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 passes approver_set
passed: nobody approves their own deployment
2 examples: 1 passed, 1 failed
watching approvals.ergo.yaml, Ctrl-C to stop

ergo: the policy file approvals.ergo.yaml isn't valid YAML: while parsing a node, did not find expected node content at byte 8 line 2 column 1
watching approvals.ergo.yaml, Ctrl-C to stop

passed: a deployment needs an approver
passed: nobody approves their own deployment
2 examples: 2 passed, 0 failed
watching approvals.ergo.yaml, Ctrl-C to stop
```

A child subject's line names its parent after its id, with `in`, every time, and a grandchild's names its grandparent after that. With this policy in `artifacts.yaml`:

<!-- ergo-run: cli-artifacts-outcome,cli-artifacts-test role=file path=artifacts.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments
    identified_by: id
  artifact:
    from: every deployment.artifacts
    identified_by: name
requirements:
  tested:
    subject: artifact
    checks:
      tests_passed: tests is "passed"

tests:
  examples:
    - name: every artifact's tests pass
      input:
        deployments:
          - {id: d1, artifacts: [{name: web, tests: failed}]}
          - {id: d2, artifacts: [{name: web, tests: passed}]}
      outcome:
        - tested:
            - artifact web in deployment d1 fails tests_passed
            - artifact web in deployment d2 passes tests_passed
```

and `artifacts.json` holding:

<!-- ergo-run: cli-artifacts-outcome,cli-artifacts-test role=file path=artifacts.json -->

```json
{
  "deployments": [
    {"id": "d1", "artifacts": [{"name": "web", "tests": "failed"}, {"name": "api", "tests": "passed"}]},
    {"id": "d2", "artifacts": [{"name": "web", "tests": "passed"}]}
  ]
}
```

<!-- ergo-run: cli-artifacts-outcome role=command run=`ergo report --policy artifacts.yaml --input artifacts.json --format outcome` -->

`ergo report --policy artifacts.yaml --input artifacts.json --format outcome` prints:

<!-- ergo-run: cli-artifacts-outcome role=output -->

```yaml
- not compliant
- tested is not met:
    - artifact web in deployment d1 fails tests_passed because tests is "failed"
    - artifact api in deployment d1 passes tests_passed
    - artifact web in deployment d2 passes tests_passed
```

<!-- ergo-run: cli-artifacts-test role=command run=`ergo test artifacts.yaml` -->

So the two artifacts called `web` are two lines, and `ergo test artifacts.yaml` prints:

<!-- ergo-run: cli-artifacts-test role=output -->

```
passed: every artifact's tests pass
1 example: 1 passed, 0 failed
```

A line for a child subject that leaves out its `in`, like `artifact web passes tests_passed`, fails its example with `can't read the line 'artifact web passes tests_passed': artifact is read inside deployment, so its id is followed by in deployment <id>`.

The checks Ergo adds, `$min_subjects`, `$unique_ids`, `$unique_ancestor_ids` and `$well_formed`, have lines too, under their own names. Their rows have no id, so their lines have none. A row for the requirement's own subject names no subject at all, like `fails $min_subjects because in-scope deployment count is 0`, and a row with an `in` names the subject and its parents, like `artifact in deployment d4 fails $min_subjects because in-scope artifact count is 0`. A subject out of scope isn't a failure, so its line says `is out of scope`, like `deployment d3 is out of scope because environment is "dev"`, and `is in scope` says the opposite. With this policy in `production.yaml`:

<!-- ergo-run: cli-production-outcome,cli-production-test role=file path=production.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  deployment:
    from: deployments whose environment is "prod"
    identified_by: id
  artifact:
    from: every deployment.artifacts
    identified_by: name
requirements:
  approved:
    subject: deployment
    checks:
      approver_set: approver is a non-empty string
  tested:
    subject: artifact
    checks:
      tests_passed: tests is "passed"

tests:
  examples:
    - name: only production deployments need an approver
      input:
        deployments:
          - {id: d1, environment: prod, approver: bob}
          - {id: d3, environment: dev}
      outcome:
        - approved is met:
            - deployment d3 is out of scope because environment is "dev"

    - name: a production deployment with no artifacts fails
      input:
        deployments:
          - {id: d4, environment: prod, approver: bob, artifacts: []}
      outcome:
        - tested is not met:
            - artifact in deployment d4 fails $min_subjects because in-scope artifact count is 0
```

and `production.json` holding:

<!-- ergo-run: cli-production-outcome,cli-production-test role=file path=production.json -->

```json
{
  "deployments": [
    {"id": "d1", "environment": "prod", "approver": "bob", "artifacts": [{"name": "web", "tests": "passed"}]},
    {"id": "d3", "environment": "dev"},
    {"id": "d4", "environment": "prod", "approver": "bob", "artifacts": []}
  ]
}
```

<!-- ergo-run: cli-production-outcome role=command run=`ergo report --policy production.yaml --input production.json --format outcome` -->

`ergo report --policy production.yaml --input production.json --format outcome` prints:

<!-- ergo-run: cli-production-outcome role=output -->

```yaml
- not compliant
- approved is met:
    - deployment d3 is out of scope because environment is "dev"
    - deployment d1 passes approver_set
    - deployment d4 passes approver_set
- tested is not met:
    - artifact in deployment d4 fails $min_subjects because in-scope artifact count is 0
    - artifact web in deployment d1 passes tests_passed
```

`--format outcome` prints a check Ergo adds only when it fails, and a subject's scope only when it is out of scope. `ergo test production.yaml` prints, and exits 1, because no example shows `approver_set` or `tests_passed`:

<!-- ergo-run: cli-production-test role=command run=`code=0; ergo test production.yaml || code=$?; test $code -eq 1` -->

<!-- ergo-run: cli-production-test role=output -->

```
passed: only production deployments need an approver
passed: a production deployment with no artifacts fails
missing: no example shows approver_set of approved failing
missing: no example shows approver_set of approved passing
missing: no example shows tests_passed of tested failing
missing: no example shows tests_passed of tested passing
2 examples: 2 passed, 0 failed, 4 checks without an example
```

The lines of Ergo's own checks and of scope count for no check, and Ergo's own checks are never missing. A line that says a subject is out of scope only agrees when Ergo read its condition and the value didn't match. When Ergo can't tell, like for a deployment with no `environment`, the row is a failure that no line can name yet, so `ergo report --policy production.yaml --input unknown.json --format outcome`, with `unknown.json` holding `{"deployments": [{"id": "d5", "approver": "bob", "artifacts": []}]}`, exits 2 with:

```
ergo: lines for an $applies row that failed with absent, not value, aren't supported yet, as for deployment d5 in approved
```

A subject identified by `its position` has a list as its id when its `from` line reads two lists or more, and a line writes it as its parts joined by `.`, as `--format pretty` does. With this policy in `positions.yaml`:

```yaml
ergo_spec: v0.9
subjects:
  build:
    from: every groups.builds
    identified_by: its position
  test:
    from: every build.tests
    identified_by: its position
requirements:
  tests_pass:
    subject: test
    checks:
      ok: ok is true
```

and `builds.json` holding `{"groups": [{"builds": [{"tests": [{"ok": true}]}, {"tests": [{"ok": true}, {"ok": false}]}]}]}`, `ergo report --policy positions.yaml --input builds.json --format outcome` prints:

```yaml
- not compliant
- tests_pass is not met:
    - test 1 in build 1.1 passes ok
    - test 1 in build 1.2 passes ok
    - test 2 in build 1.2 fails ok because ok is false
```

A key in a position is written as a path writes it, so a key with a `.` or a space, or one that reads as a number, goes in quotes, like `evidence 1."2"`. `ergo test` reads a word with a `.` outside quotes as a list only for a subject identified by its position, so for any other subject `1.2` is the number 1.2.

`--format outcome` also refuses a report with a row whose id is an object, or a list that isn't a position, a policy written wrong, two rows of one check and one subject that say different things, like two deployments `d1` where one passes and one fails, and a report whose heading could name two requirements, like `x is met:` for `x` when the policy also has a requirement called `x is met`, because `ergo test` would refuse that heading or no line would agree with both rows. An example whose lines cover a row that can't be written fails and says it can't check it yet. It also refuses a `$min_subjects` row with only some of its parents in `in`, like a test run inside an artifact inside a deployment that has no `artifacts` field, a row of a check Ergo adds whose subject name a longer one of the policy starts the same way as, like subjects `sign` and `sign in`, and two out-of-scope rows for one id with different `because` messages, though `deployment d3 is out of scope` with no `because` passes in `ergo test`.

### Run each input with changes that must not matter (`--vary`)

**Experimental.** `ergo test` runs each input your examples use again, once for each change that must not matter to a policy: a list turned so its first items go to the end, or in reverse order, a copy of its first or last item, and a copy of an object's first field. Lists that subjects identified by a field are read from get no copied item, and objects whose members are such subjects get no copied field, because the copy would repeat an id. `--vary read`, the default, changes only the lists and objects the report of the input read, `--vary all` changes every one, and `--vary none` changes nothing. An input of an example with a `when` line is run too, and so is each of its variations, changed only on the path to what the `when` line changed.

A row that a change moves is a finding: a row that passes and then fails, or the other way round, or fails with another cause, or fails on other items, a new row that fails, or a row that disappears. The message isn't compared, so `item 2 of approvers` becoming `item 1 of approvers` after a turn isn't a finding. A finding fails the run, with exit code 1, and `ergo test` lists the findings only when every example passed, as it does the missing checks. With this policy in `vary.yaml`:

<!-- ergo-run: cli-vary,cli-vary-none role=file path=vary.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  pr:
    from: pull_requests
    identified_by: number
requirements:
  approved:
    subject: pr
    checks:
      two: count of approvers is 2
tests:
  inputs:
    two_approvers:
      pull_requests:
        - number: 7
          approvers: [ann, bob]
    one_approver:
      pull_requests:
        - number: 8
          approvers: [ann]
  examples:
    - name: two approvers are enough
      input: two_approvers
      outcome:
        - approved:
            - pr 7 passes two
    - name: one approver is not
      input: one_approver
      outcome:
        - approved:
            - pr 8 fails two
```

`ergo test vary.yaml` exits 1 and prints:

<!-- ergo-run: cli-vary role=command run=`code=0; ergo test vary.yaml || code=$?; test $code -eq 1` -->

<!-- ergo-run: cli-vary role=output -->

```
passed: two approvers are enough
passed: one approver is not
finding: on input two_approvers, pr 7 passes two of approved, but fails it
  when pull_requests[0].approvers gets a copy of its last item at the end
  when pull_requests[0].approvers gets a copy of its first item at the start
finding: on input one_approver, pr 8 fails two of approved, but passes it
  when pull_requests[0].approvers gets a copy of its last item at the end
2 examples: 2 passed, 0 failed, 2 findings
```

The check counts approvers, so one more approver breaks the first example and fixes the second: the author meant `count of approvers is at least 2`. Each change is said once under the row it moved. `--vary` finds only what the inputs show, so with every commit verified it can't show that a check depends on the order of the commits.

`ergo test --vary none vary.yaml` changes nothing, so it finds nothing, exits 0 and prints:

<!-- ergo-run: cli-vary-none role=command run=`ergo test --vary none vary.yaml` -->

<!-- ergo-run: cli-vary-none role=output -->

```
passed: two approvers are enough
passed: one approver is not
2 examples: 2 passed, 0 failed
```

A finding that is right, because the policy is meant to depend on that change, is acknowledged by an example. An example on the same input acknowledges a finding when one of its `when` lines makes the same kind of change at the same place, and its outcome lines cover the row the finding names: `goes in reverse order` for a list in another order, `gets` for one more item in a list, like `pr.approvers gets "dan"` for a copied approver, and `appears as` for one more field in an object. On a variation of an example with a `when` line, the example that acknowledges has the same `for` line and the same `when` lines, and a line of the right kind at that place, among them or one more. With this policy in `signed.yaml`, where only the last commit has to be verified:

<!-- ergo-run: cli-vary-ack-one,cli-vary-ack role=file path=signed.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  pr:
    from: pull_requests
    identified_by: number
requirements:
  signed:
    subject: pr
    checks:
      last:
        for: last of commits as c
        assert: c.verified is true
tests:
  inputs:
    two_commits:
      pull_requests:
        - number: 7
          commits:
            - {sha: a, verified: true}
            - {sha: b, verified: true}
  examples:
    - name: a verified last commit passes
      input: two_commits
      outcome:
        - signed:
            - pr 7 passes last
    - name: an unverified last commit fails
      input: two_commits
      for: every pull_requests as pr, last of pr.commits as c
      when: c.verified becomes false
      outcome:
        - signed:
            - pr 7 fails last
```

`ergo test signed.yaml` exits 1 and prints:

<!-- ergo-run: cli-vary-ack-one role=command run=`code=0; ergo test signed.yaml || code=$?; test $code -eq 1` -->

<!-- ergo-run: cli-vary-ack-one role=output -->

```
passed: a verified last commit passes
passed: an unverified last commit fails
finding: on the variation of example an unverified last commit fails where pull_requests[0].commits[1].verified is now false; pr 7 fails last of signed, but passes it
  when the first item of pull_requests[0].commits moves to the end
2 examples: 2 passed, 0 failed, 1 finding
```

The check reads the last commit, so it depends on the order of the commits. If that is what the policy means, add this example at the end of `examples`. It has the same `for` line and `when` line, and one more that puts the commits in reverse order:

<!-- ergo-run: cli-vary-ack role=file path=turned.yaml -->

```yaml
    - name: the commits in another order
      input: two_commits
      for: every pull_requests as pr, last of pr.commits as c
      when:
        - c.verified becomes false
        - pr.commits goes in reverse order
      outcome:
        - signed:
            - pr 7 passes last
```

It acknowledges the finding, and the one on its own variation, where the commits in order again make the row fail, because its own reversal is at that place. `ergo test signed.yaml` then exits 0 and prints:

<!-- ergo-run: cli-vary-ack role=command run=`cat turned.yaml >> signed.yaml && ergo test signed.yaml` -->

<!-- ergo-run: cli-vary-ack role=output -->

```
passed: a verified last commit passes
passed: an unverified last commit fails
passed: the commits in another order
3 examples: 3 passed, 0 failed
```

A reversal of `pr.commits` acknowledges nothing at `pull_requests` or at any other list.

On the inputs as written, `--vary read` and `--vary all` find the same, except that `all` also copies an item a `for` line picks, which can tie the sort. On a variation of an example with a `when` line, `all` changes every list and object, not only those on the path to what the `when` line changed, so it can find more there. A tie fails the check with cause `ambiguous`, on purpose. With this policy in `tie.yaml`:

<!-- ergo-run: cli-vary-tie role=file path=tie.yaml normalise=ergo_spec -->

```yaml
ergo_spec: v0.9
subjects:
  rel:
    from: every rels
    identified_by: id
requirements:
  r:
    subject: rel
    checks:
      c:
        for: first of xs sorted by rel as x
        assert: x.id is "b"
tests:
  inputs:
    b_first:
      rels:
        - id: s1
          xs: [{id: a, rel: 3}, {id: b, rel: 1}]
    a_first:
      rels:
        - id: s2
          xs: [{id: a, rel: 1}, {id: b, rel: 3}]
  examples:
    - name: b sorts first
      input: b_first
      outcome:
        - r:
            - rel s1 passes c
    - name: a sorts first
      input: a_first
      outcome:
        - r:
            - rel s2 fails c
```

`ergo test --vary read tie.yaml` turns `xs` and finds nothing. `ergo test --vary all tie.yaml` also copies the item the `for` line picks, so two items tie on `rel`, and it exits 1 and prints:

<!-- ergo-run: cli-vary-tie role=command run=`code=; ergo test --vary read tie.yaml >/dev/null && code=0 && { ergo test --vary all tie.yaml || code=$?; }; test "$code" = 1` -->

<!-- ergo-run: cli-vary-tie role=output -->

```
passed: b sorts first
passed: a sorts first
finding: on input b_first, rel s1 passes c of r, but fails it
  when rels[0].xs gets a copy of its last item at the end
finding: on input a_first, rel s2 fails c of r with cause value, but fails it with cause ambiguous
  when rels[0].xs gets a copy of its first item at the start
2 examples: 2 passed, 0 failed, 2 findings
```

Anything else `--vary all` finds that `--vary read` doesn't, on an input as written, is a bug: please report it.

### Run the examples on `ergo.rego`

**Experimental, from 0.5.0.** `ergo test` builds each example's report with the Rust engine. A policy that runs on `ergo.rego` can be tested on it instead, with `--engine rego`, so a difference between the two engines shows up as a failing example. It needs [`opa`](https://www.openpolicyagent.org/docs/#1-download-opa) and a copy of `ergo.rego`, like the one you use in production. Only where the reports come from changes: the lines, the missing checks and the exit codes stay the same. With `ergo.rego` and `approvals.ergo.yaml`, the policy with two examples above, in the current folder, `ergo test --engine rego --ergo-rego ergo.rego approvals.ergo.yaml` prints:

```
engine: ergo-rego 0.9.0
passed: a deployment needs an approver
passed: nobody approves their own deployment
2 examples: 2 passed, 0 failed
```

The first line names the engine the reports came from, as their `engine` field gives it, so the run can't be taken for one on the Rust engine. `ergo` runs `opa eval` once for the examples, and once more for the variations (`--vary`) and all the parts together: each time it compiles each policy once with `ergo.compile` and builds each report with `ergo.report`. It gives `opa` the policy and the inputs in a file in a new temporary folder, which it removes afterwards. The folder and the file are private to your user (mode 0700 and 0600). If you stop `ergo` with Ctrl-C while `opa` runs, the folder stays behind and you can delete it: it is called `ergo-test-`, `ergo-report-` or `ergo-violations-`, by the command, and a number, in your temporary folder. It needs `ergo.compile`, which [`OPA.md`](OPA.md) says may change, so a change to it can break `--engine rego`.

- `--ergo-rego` is the path of `ergo.rego`. It can't hold a `:`, which `opa` reads as a prefix, so `ergo` exits 2 and asks you to move the file. Without it, `ergo` reads the path from the `ERGO_REGO` environment variable. It never looks for `ergo.rego` on its own, so a stray copy in the folder can't test another version than the one you meant. `--ergo-rego` and `ERGO_REGO` are refused without `--engine rego`, so a run on the Rust engine can't be taken for one on `ergo.rego`. When there is no path, or it can't be read, `ergo` also says how to get the release, with a `curl` line, as [above](#run-a-policy-on-ergorego).
- `opa` is the one on your `PATH`, or the command in the `ERGO_OPA` environment variable when it's set.
- `ergo` reads the policy file and passes what it read to `opa`, so a YAML policy is read the way the Rust engine reads it. That is the way OPA 1.21 and later read YAML, apart from the differences listed above.

`ergo test --engine rego` exits 2, and never falls back to the Rust engine, when it can't read `ergo.rego`, can't run `opa`, `opa` fails, or `opa` prints something that isn't one report per example. It also exits 2 when `ergo.rego` doesn't support the policy's `ergo_spec`, with the problem `ergo.rego` gives. For `approvals.ergo.yaml` with `ergo_spec: v0.6` saved as `old.yaml`, `ergo test --engine rego --ergo-rego ergo.rego old.yaml` exits 2 with:

```
ergo: the ergo.rego at ergo.rego refuses the policy file old.yaml: policy ergo_spec: unsupported version v0.6, expected v0.9
```

## Updating

Run `cargo install --locked ergo-policy-cli` again, or download the newest release of the CLI. [`engines/rust/CHANGELOG.md`](engines/rust/CHANGELOG.md) says what each release changed, and which spec version it follows.
