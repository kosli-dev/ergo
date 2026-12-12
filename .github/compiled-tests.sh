#!/usr/bin/env bash
set -euo pipefail

opa=("$@")
[ ${#opa[@]} -eq 0 ] && opa=(opa)
size=${BATCH_SIZE:-50}

root=$PWD
tests=$(.github/tests.sh "${opa[@]}")
total=$(wc -l <<<"$tests" | tr -d ' ')
batches=$(((total + size - 1) / size))
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
git ls-files | grep -v -E '^(\.github|site|packages)/' | tar -cf - -T - | tar -xf - -C "$dir"

part="$dir/engines/rego/src/report/entry.rego"
plain='} else := _run(doc, policy, _read(policy), params)'
if [ "$(grep -cxF "$plain" "$part")" -ne 1 ]; then
  echo "engines/rego/src/report/entry.rego no longer has the line this script changes: $plain"
  exit 1
fi
python3 - "$part" "$plain" <<'PY'
import sys
path, plain = sys.argv[1], sys.argv[2]
text = open(path).read()
compiled = "} else := _run(doc, c.policy, _from_compiled(c), params) if {\n\tc := _compiled(compile(policy))\n" + plain + "\n"
open(path, "w").write(text.replace(plain + "\n", compiled))
PY
"$root/.github/build-ergo.sh" "$dir"

cd "$dir"
jobs=${PARALLEL:-3}
mkdir -p "$dir/out"
printf '%s\n' "${opa[@]}" >"$dir/out/opa"
for batch in $(seq 0 $((batches - 1))); do
  awk -v b="$batches" -v k="$batch" '(NR - 1) % b == k' <<<"$tests" | "$root/.github/test-pattern.sh" >"$dir/out/$batch.pattern"
done
export dir
seq 0 $((batches - 1)) | xargs -P "$jobs" -n 1 bash -c '
  batch=$1
  opa=()
  while IFS= read -r word; do opa+=("$word"); done <"$dir/out/opa"
  if "${opa[@]}" test engines/rego dist spec:spec examples:examples --ignore src --timeout 240s -r "$(cat "$dir/out/$batch.pattern")" >"$dir/out/$batch.txt" 2>&1; then
    echo ok >"$dir/out/$batch.status"
  else
    echo failed >"$dir/out/$batch.status"
  fi
' _ || true

ran=0
failed=0
for batch in $(seq 0 $((batches - 1))); do
  out=$(cat "$dir/out/$batch.txt" 2>/dev/null || true)
  echo "$out"
  if [ "$(cat "$dir/out/$batch.status" 2>/dev/null || echo failed)" != ok ]; then
    failed=1
    continue
  fi
  ran=$((ran + $(sed -nE 's/^PASS: ([0-9]+)\/[0-9]+$/\1/p' <<<"$out")))
done
[ "$failed" -eq 0 ] || exit 1

echo "Ran $ran of $total tests compiled"
[ "$ran" -eq "$total" ]
