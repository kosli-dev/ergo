# Ergo with OPA

`ergo.rego` is Ergo for [Open Policy Agent](https://www.openpolicyagent.org/). It is one file with no dependencies, and it gives the report that [REFERENCE.md](REFERENCE.md) describes. This page is for running it: how to install it, how to hand it a policy, and what is particular to it, like the OPA version, Wasm and numbers. What a policy can say, and what a report holds, is the same for both engines, so it is in the [README](README.md) and the [reference](REFERENCE.md). To run Ergo without OPA, see [Ergo CLI](CLI.md).

This page follows the latest release of `ergo.rego`.

- [Install](#install)
- [Run a policy](#run-a-policy)
- [Calling ergo.rego from Rego](#calling-ergorego-from-rego)
- [Numbers](#numbers)
- [Compiling to Wasm](#compiling-to-wasm)
- [A sentence that doesn't parse](#a-sentence-that-doesnt-parse)
- [Compiling a policy](#compiling-a-policy)
- [Failing closed](#failing-closed)
- [Policies written before 0.1](#policies-written-before-01)
- [Updating](#updating)

## Install

`ergo.rego` is a single file. Download it into your project and write a policy next to it.

You'll need [OPA](https://www.openpolicyagent.org/docs/#1-download-opa) 1.20.1 or later to run it, and we test Ergo with OPA 1.22.0. Older versions give wrong results or don't load it: OPA 1.19 says `1 >= 100.0` is true, so a check can pass when it should fail, OPA 1.20.0 stops with `panic: illegal value` on `0.0 == 1.5`, and OPA 1.2 stops with `rego_parse_error: unexpected as keyword`. Run `opa version` to see which one you have. YAML reads differently before OPA 1.21: there `yes`, `no`, `on` and `off` are booleans, so `ergo.rego` and the `ergo` CLI read a YAML policy, input or params the same way only from OPA 1.21.

Download `ergo.rego` from the [latest release](https://github.com/finos-labs/ergo/releases/latest) into the directory that holds your policies:

```sh
curl -L --create-dirs -o policy/ergo.rego https://github.com/finos-labs/ergo/releases/latest/download/ergo.rego
```

```
policy/
  ergo.rego
```

Each release has a version, like `0.2.0`, and the file says which one it is. To stay on one, download it from that release instead of the latest, like `https://github.com/finos-labs/ergo/releases/download/rego-v0.2.0/ergo.rego`.

## Run a policy

Write the policy of the [README](README.md#a-first-policy) in `policy/policy.yaml`, and its input in `deployments.json`. `ergo.rego` is a function, so a Rego file hands it the policy. OPA reads every YAML and JSON file in the directory you pass with `-d`, so the YAML file becomes `data.ergo_spec`, `data.subjects` and `data.requirements`.

`policy/deploy.rego`:

```rego
package deploy

import data.ergo

default ergo_spec := null

ergo_spec := data.ergo_spec

default subjects := {}

subjects := data.subjects

default requirements := {}

requirements := data.requirements

report := ergo.report(input, {"ergo_spec": ergo_spec, "subjects": subjects, "requirements": requirements}, {})

violations := ergo.violations(report)
```

`ergo.report` takes the input, the policy and the params. The policy holds its version, the subjects and the requirements, and this one has no params, so they're `{}`. The version comes from the YAML file and isn't written in the Rego, so that it always says what the file was written for.

The defaults keep the report defined when the file leaves out `ergo_spec:`, `subjects:` or `requirements:`, or spells one wrong. That report still fails: without `ergo_spec` every requirement is written wrong, with no requirements it isn't compliant, and with no subjects the requirement names one that isn't there.

Ask for the report:

```sh
opa eval -d policy -i deployments.json --format=pretty 'data.deploy.report'
```

The report is the one the [README](README.md#the-report) shows, and its `engine` says that `ergo.rego` made it:

```json
{
  "compliant": false,
  "engine": {
    "name": "ergo-rego",
    "version": "0.9.0"
  },
  "ergo": "v0.10-dev",
  ...
}
```

> **Multi-document YAML isn't supported.** A YAML file can hold several documents, split by `---`, as the output of `helm template` and many other tools does. OPA, and so `ergo.rego`, reads only the first document, and nothing in the report says there was another. Checks on the later documents give no result, and the report can say `compliant` because of it. With this `input.yaml`:
>
> ```yaml
> kind: ServiceAccount
> ---
> kind: Deployment
> replicas: 0
> ```
>
> Ergo reads `{"kind": "ServiceAccount"}`. The `Deployment` is never checked, so a policy that requires every deployment to have replicas passes. Split the file before Ergo reads it, or put the documents in one list, and write the policy's `from` to match. A host that loads YAML into OPA has the same limit, because `ergo.rego` only gets the parsed `input`.

To get only what went wrong, ask for the violations:

```sh
opa eval -d policy -i deployments.json --format=pretty 'data.deploy.violations'
```

They are the violations the README shows.

## Calling ergo.rego from Rego

You pass the policy to `ergo.report` along with the input and the [params](#params):

```rego
default ergo_spec := null

ergo_spec := data.ergo_spec

default subjects := {}

subjects := data.subjects

default requirements := {}

requirements := data.requirements

default params := {}

params := data.params

report := ergo.report(input, {"ergo_spec": ergo_spec, "subjects": subjects, "requirements": requirements}, params)
```

`ergo.report` reads only its three arguments, so the same arguments always give the same report. The policy can also be written in Rego, like `subjects := {"deployment": {"from": "deployments", "identified_by": "id"}}`.

The report's `engine` says that `ergo.rego` made it and which version, and a policy can read that version as `ergo.version`. It doesn't say which OPA ran it, because that would make the report depend on the machine and not only on the policy, the input and the params. If you need to know, record it next to the report.

Give each argument a default like this when it comes from `data`. Rego doesn't call a function with an argument that isn't defined, so a file without `requirements:`, or a run without params, would make the whole report undefined, with no rows to say why. The defaults still fail closed: without `ergo_spec` every requirement is written wrong, with no subjects every requirement fails, because the subject it names isn't there, with no requirements the policy isn't compliant, and with no params every `$params` read fails as `absent`. The same goes for the input: if it can be missing, give it a default too.

From your own policies, call only `ergo.report` and `ergo.violations`. Rules whose names start with `_`, like `ergo._row_cause`, are Ergo's own and can change or disappear in any release. If you lint with [Regal](https://www.openpolicyagent.org/projects/regal), its `leaked-internal-reference` rule flags a call to one.

### Describing a policy

A policy can have a `description` and a `meta` of its own, as [Describing a policy](REFERENCE.md#describing-a-policy) says. OPA reads them as `data.description` and `data.meta`, so pass them in with the sections:

```rego
default description := null

description := data.description

default meta := null

meta := data.meta

report := ergo.report(input, {"ergo_spec": ergo_spec, "description": description, "meta": meta, "subjects": subjects, "requirements": requirements}, params)
```

### Params

Params are the third argument to `ergo.report`. Ergo doesn't look for them anywhere else, so the policy that calls it picks where they come from. Reading them from `data.params`, as above, means `opa eval -d params.json` passes them in when the file holds `{"params": ...}`, and a test can write `with data.params as {...}`.

## Numbers

`ergo.rego` compares numbers in the input and the params on every digit, however many they have. OPA on its own treats some decimals as the same when they only differ after the 15th significant digit, like `1234567890.1209567890` and `1234567890.1209567990`, so Ergo checks the digits itself whenever OPA says two numbers are equal. With this policy and these params:

```yaml
ergo_spec: v0.10-dev
subjects:
  row:
    from: rows
    identified_by: id
requirements:
  r:
    subject: row
    checks:
      most: l is at most $params.limit
      within: l equals r within 1
```

```json
{"limit": 1234567890.1209567890}
```

and this input:

```json
{"rows": [{"id": "a", "l": 1234567890.1209567890, "r": 1234567889.1209567890}, {"id": "b", "l": 1234567890.1209567990, "r": 1234567889.1209567890}]}
```

both checks pass on `a` and fail on `b`, whatever order the rows come in, with the messages `l is 1234567890.120956799, and $params.limit is 1234567890.120956789` and `l is 1234567890.120956799, and r is 1234567889.120956789`. A number written in the policy has at most 15 significant digits, so `l is at most 1234567890.1209567890` is written wrong.

Give the input and the params to OPA as JSON when they hold such numbers. OPA keeps every digit of a number in a JSON file, but it reads a decimal in a YAML file as a 64-bit float, so `1234567890.1209567890` in YAML reaches Ergo as `1234567890.120957`. Whole numbers keep every digit either way.

## Compiling to Wasm

Ergo runs in a policy compiled with `opa build -t wasm` and run with OPA's JavaScript runtime, `@open-policy-agent/opa-wasm`. One built-in is missing from that runtime: `time.parse_rfc3339_ns`, which `compare_time` uses on RFC 3339 strings. A policy with such a check fails with `not implemented: built-in function`, unless you pass the built-in in yourself, as the third argument to `loadPolicy`.

Ergo only passes it a time it has already checked: an uppercase `T` and `Z`, a date that exists and a year from 1678 to 2261. So it only has to turn that into nanoseconds since 1970, exactly. A JavaScript number can't hold that: today's are about 1.76×10¹⁸, where a number can only step by 256. So return the digits with `JSON.rawJSON` (Node 21 and later). This is the version Ergo's CI uses, and it gives the same nanoseconds as OPA on 16,922 generated timestamps, before and after 1970:

```js
const parseTime = (v) => {
  const [, time, fraction = "", zone] = /^(.{19})(?:\.(\d+))?(.*)$/.exec(v);
  return JSON.rawJSON(String(BigInt(Date.parse(time + zone)) / 1000n * 1000000000n + BigInt(fraction.padEnd(9, "0").slice(0, 9))));
};

const policy = await loadPolicy(wasm, { initial: 16 }, { "time.parse_rfc3339_ns": parseTime });
```

The module needs about 330 KB of memory before it starts, for the data `ergo.rego` compiles to. `@open-policy-agent/opa-wasm` gives a module 5 pages of 64 KB, 320 KB, when `loadPolicy` gets no memory argument, and that is too little: loading fails before anything is evaluated, with an error like `WebAssembly.instantiate(): data segment 4 is out of bounds`. Give it more, as the example above does with `{ initial: 16 }` (1 MB), which leaves room. The number can change between releases.

A policy that reads the patterns of `matches` or `does not match` from the data can stop the Wasm module. OPA's Wasm runtime keeps 100 compiled patterns, and once that cache is full it can free a pattern that is still in use. With about 120 subjects that each hold a different pattern, the evaluation stops with `memory access out of bounds` and gives no report, never a wrong one. With 50 subjects it works. Native OPA isn't affected. If your policy reads such patterns from data, test it under Wasm with as many different patterns as the real data has. See [spec/OPEN.md](spec/OPEN.md#many-different-patterns-under-wasm).

## A sentence that doesn't parse

A sentence that `ergo.rego` can't read gives `doesn't parse` in the `$well_formed` row, like `checks.approved: doesn't parse`, and nothing more. A host that runs only OPA sees that and no column.

The Rust sentence parser also says where its reading stopped and which words it expected there, beside the report and never in it. For `approved_by is a non empty string`, it stops at column 18, `non`, and expects `boolean`, `list`, `non-empty`, `number`, `object` or `string`. The expected words are the next words the parser could have taken at that point, and that is not always what the author meant: `deployed_at is at most 7 days after built_at` stops at `days` and expects `and`, `followed`, `ignoring` or `plus`, but the author wants `days elapsed from built_at to deployed_at is at most 7`.

The `ergo` command prints that as a `hint:` line, with either engine. The hint comes from the command's own sentence parser, not from `ergo.rego`, so it shows only under a sentence that the report itself names as `doesn't parse`. When two sentences would read the same in the report, like the second line of option `x` and an option named `x: line 2`, none of them gets a hint. A browser page that runs `ergo.rego` can load the parser's Wasm build, `ergo-policy-sentences-wasm`, to show the hint: see [Where a sentence stops reading](engines/rust/README.md#where-a-sentence-stops-reading). It should show no hint when the parser and `ergo.rego` don't follow the same spec version, because then they may not read a sentence the same way.

## Compiling a policy

The output of `ergo.compile` only works with the exact `ergo.rego` that made it, and it can change between versions, so don't keep it across an upgrade. The function itself stays.

`ergo.report` reads every sentence of the policy each time it runs. When the same policy runs many times, like in a test suite, you can do that once with `ergo.compile(policy)`, save what it returns as JSON, and pass that to `ergo.report` in place of the policy. The report is the same. This is Ergo's own step, not OPA's: OPA still compiles `ergo.rego` as usual.

Treat a compiled policy like a compiler's object file. Make it in the build that uses it, don't commit it, and make it again whenever the policy or your copy of `ergo.rego` changes. Its shape is Ergo's own and changes between versions. A compiled policy holds the `engine` that compiled it, the same name and version a report gives. When it's missing or isn't the one running, `ergo.report` reads the policy the compiled one came from and fails every requirement's `$well_formed` row with an input like:

```json
{"name": "ergo/compiled engine", "value": ["compiled by another engine, expected ergo-rego 0.10.0-dev"], "locations": []}
```

or `["missing"]` when the compiled policy has no `engine`. That only tells released versions apart: every copy of `ergo.rego` between two releases has the same `-dev` version, so a compiled policy from an older copy of the same version still runs and can give a wrong report. Ergo reads a compiled policy as written and trusts it. One with a top-level field missing, except `engine`, fails like a policy Ergo can't read: `ergo/compiled` is then a top-level field a policy doesn't take, so the row lists `policy "ergo/compiled"` with `["unknown field"]`, next to `policy ergo_spec` and `requirements`, both `["missing"]`. One that was edited by hand or by a tool gives no guarantee, and the only protection is outside Ergo, like a hash of the file that the build checks. Compiling a compiled policy gives it back unchanged, even one from another engine.

A `make` rule keeps it fresh, since it runs again when either file changes. With this `policy.yaml`:

```yaml
ergo_spec: v0.10-dev
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved_deploy:
    subject: deployment
    checks:
      approved: approved_by is not empty
```

this `Makefile` compiles it:

```make
compiled_policy.json: policy.yaml ergo.rego
	opa eval -d ergo.rego -d policy.yaml --format raw \
	  'json.marshal({"compiled_policy": data.ergo.compile({"ergo_spec": data.ergo_spec, "subjects": data.subjects, "requirements": data.requirements})})' > $@
```

and `policy.rego` runs it:

```rego
package policy

import data.ergo

report := ergo.report(input, data.compiled_policy, {})
```

On this `input.json`:

```json
{"deployments": [{"id": "d-1", "approved_by": "alice"}, {"id": "d-2", "approved_by": ""}]}
```

`make` and then `opa eval -d ergo.rego -d policy.rego -d compiled_policy.json -i input.json --format pretty 'data.ergo.violations(data.policy.report)'` give the same violation as the policy itself:

```json
[
  {
    "cause": "value",
    "check": "approved",
    "description": "",
    "expression": "approved_by is not empty",
    "inputs": [{ "name": "approved_by", "value": "", "locations": ["/deployments/1/approved_by"] }],
    "message": "approved_by is \"\"",
    "requirement": "approved_deploy",
    "subject": { "id": "d-2", "type": "deployment" }
  }
]
```

The input and the params are read on each run, so a compiled policy works with any of them. Put `compiled_policy.json` in `.gitignore`: a fresh clone gives files the time of checkout, so a committed one can look newer than an `ergo.rego` it doesn't match.

Compiling is part of `ergo.rego`, not of the [spec](spec/README.md), so other implementations of Ergo don't have it.

## Failing closed

Besides what the [reference](REFERENCE.md#failing-closed) lists, which both engines do:

- Running OPA with `--strict-builtin-errors` gives the same report as running without it, because Ergo checks a value's type before it passes it to a built-in like `object.get` or `count`.

## Policies written before 0.1

The [reference](REFERENCE.md#policies-written-before-01) says what spec 0.1 stopped reading. `ergo.rego` has a function that rewrites what it can.

### Moving a policy to sentences

`ergo.as_sentences(policy)` rewrites a policy written the old way into sentences, wherever a sentence reads back as exactly what was written. It always sets `ergo_spec: v0.10-dev` on what it returns. Anything it can't rewrite stays as it was, and under 0.1 that is written wrong, so you rewrite those parts by hand. With this `policy.yaml`:

<!-- ergo-run: as-sentences role=file path=policy.yaml -->
```yaml
subjects:
  deployment:
    from: [deployments]
    identified_by: [id]
    applies_to:
      is_prod: {op: equals, path: [environment], value: prod}
requirements:
  approved:
    subject: deployment
    checks:
      approved:
        description: Someone approved the deployment
        op: non_empty_string
        path: [approved_by]
      region: {op: in, path: [region], values: [eu-west-1, us-east-1]}
      signed: {op: all, path: [commits], check: {op: equals, path: [signed], value: true}}
```

this command:

<!-- ergo-run: as-sentences role=command -->
```sh
opa eval -d ergo.rego -d policy.yaml --format raw \
  'yaml.marshal(data.ergo.as_sentences({"subjects": data.subjects, "requirements": data.requirements}))'
```

prints:

<!-- ergo-run: as-sentences role=output -->
```yaml
ergo_spec: v0.10-dev
requirements:
  approved:
    checks:
      approved:
        assert: approved_by is a non-empty string
        description: Someone approved the deployment
      region: region is one of "eu-west-1", "us-east-1"
      signed:
        check:
          op: equals
          path:
            - signed
          value: true
        op: all
        path:
          - commits
    subject: deployment
subjects:
  deployment:
    from: deployments whose environment is "prod"
    identified_by: id
```

`signed` is still in the old form, so it is written wrong, with `["missing assert: write a sentence", "unknown field check", "unknown field op", "unknown field path"]`. To fix it, write `every commits.signed is true`.

These have no sentence form, so `as_sentences` leaves them as they are:

- `all` and `any`. They read one list, or two with `each`, where `every` and `some` walk every list along their path, so a policy could pass where it failed. Write the check with `every` or `some`, or with a `for` line.
- `any_of` options written with `op`. Write each option as a sentence, under `any_of`.
- A selector, like `{"where": {...}}`, in a path. Pick the item with a `for` line.
- A literal list of keys after `each_as`. `named by each of $params.x` reads the keys from the params.
- `inputs` on a check. A row shows the fields its sentence reads.
- A name, a `description` or a `meta` on an `applies_to` filter. A `whose` condition has none of them, so a subject with one keeps its `applies_to`, which is written wrong.
- A check with an empty path, `[]`, which reads the whole subject. Write it with the subject's name, like `region is "x"`.
- A side written as `count`, `sum`, `add` or `literal`. Write it as `count of`, `sum of` or `plus`.
- A check that compares a field with itself, because that sentence is written wrong.
- A check of a subject read from or built on another subject, like `from: every artifact.pull_requests` or an old `of`. A sentence there reads `artifact` as that subject.

The comments of a YAML file are lost, since OPA reads it as data.

## Updating

Download the new file over the old one and run your policy's tests. [`CHANGELOG.md`](CHANGELOG.md) says what each release changed, and which spec version it follows.
