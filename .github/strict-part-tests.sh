#!/usr/bin/env bash
set -euo pipefail

opa=("$@")
[ ${#opa[@]} -eq 0 ] && opa=(opa)

tests=$(.github/tests.sh "${opa[@]}")
if [ -z "$tests" ]; then
  echo "strict-part-tests.sh found no tests for this part, so it would run none" >&2
  exit 1
fi
query="count($(sed 's/.*/{1 | &}/' <<<"$tests" | paste -sd'|' - | sed 's/|/ | /g')) >= 0"
out=$(printf '%s' "$query" | "${opa[@]}" eval --strict-builtin-errors -d engines/rego -d dist -d spec:spec -d examples:examples --ignore src --format raw --stdin)
echo "$out"
[ "$out" = true ]
