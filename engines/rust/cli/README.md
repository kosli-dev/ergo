# ergo-policy-cli

Part of [Ergo](https://github.com/finos-labs/ergo), which turns policy evaluation into a report that says what was checked, what failed and why. This crate installs the `ergo` command, which runs the Rust engine, [`ergo-policy-engine`](https://crates.io/crates/ergo-policy-engine).

```sh
cargo install --locked ergo-policy-cli
ergo report --policy policy.yaml --input deployments.json
ergo violations --policy policy.yaml --input deployments.json
```

The policy, the input and the optional `--params` file are each `.json`, `.yaml` or `.yml`. A value of `-` for `--policy`, `--input` or `--params` (one per run) reads standard input, and `--stdin-format json|yaml` says how it is written. `report` prints the whole report as JSON and `violations` prints only what failed. The command exits 2 when the command line is wrong, a file can't be read or the output couldn't be written. Otherwise it exits 0, unless `--fail` is given: then it prints the output in full and exits 1 when a check failed, or 2 when the policy is written wrong or has no requirements. Every `ergo` command exits 0, 1 or 2 only: see the [exit codes](../../../CLI.md#exit-codes).

`ergo test policy.yaml` runs the examples a policy carries under `tests`, and `ergo report --format outcome` prints a report in the form an example's outcome takes. `ergo test --engine rego --ergo-rego ergo.rego policy.yaml` builds the examples' reports with `ergo.rego` through `opa` instead of the Rust engine. `ergo report` and `ergo violations` take the same `--engine rego --ergo-rego ergo.rego` to print what `ergo.rego` builds. `ergo report --format pretty`, with `--show` and `--color`, prints the report for a person at a terminal, and `ergo test` marks its lines the same way there. `test` and `--format outcome` are experimental. [CLI.md](https://github.com/finos-labs/ergo/blob/main/CLI.md#test-a-policy-with-examples-experimental) shows `test` and `--format outcome`, and [CLI.md](https://github.com/finos-labs/ergo/blob/main/CLI.md#run-a-policy-on-ergorego) shows `report` and `violations` with `--engine rego`.
