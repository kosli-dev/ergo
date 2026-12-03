#!/usr/bin/env bash
set -euo pipefail

out=${1:?usage: rego-part-tests.sh COVERAGE_FILE [opa command]}
shift
opa=("$@")
[ ${#opa[@]} -eq 0 ] && opa=(opa)

tests=$(.github/tests.sh "${opa[@]}")
pattern=$(.github/test-pattern.sh <<<"$tests")
if [ -z "$tests" ] || [ -z "$pattern" ] || [ "$pattern" = '^()$' ]; then
  echo "rego-part-tests.sh found no tests for this part, so it would run none" >&2
  exit 1
fi

if ! "${opa[@]}" test engines/rego dist spec:spec examples:examples --ignore src --timeout 240s --coverage -r "$pattern" >"$out"; then
  cat "$out"
  exit 1
fi
