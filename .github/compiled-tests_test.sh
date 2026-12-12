#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
real=$(command -v opa)

fake() {
  cat >"$dir/$1" <<FAKE
#!/usr/bin/env bash
if [ "\$1" = parse ]; then
  exec "$real" "\$@"
fi
$2
FAKE
  chmod +x "$dir/$1"
}

fake counting 'pattern=${@: -1}
echo "${#pattern}" >>"'"$dir"'/lengths"
count=$(tr "|" "\n" <<<"$pattern" | wc -l | tr -d " ")
echo "PASS: $count/$count"'
fake skipping 'echo "PASS: 1/1"'
fake failing 'echo "FAIL: 1/2"; exit 2'

.github/tests.sh >"$dir/tests"
fake ordered 'pattern=${@: -1}
first=$(sed -E "s/^\^\(//; s/[|)].*//; s/\\\\//g" <<<"$pattern")
k=$(($(grep -nxF "$first" "'"$dir"'/tests" | head -1 | cut -d: -f1) - 1))
sleep "$(awk -v k="$k" "BEGIN { print (3 - k) * 0.4 }")"
count=$(tr "|" "\n" <<<"$pattern" | wc -l | tr -d " ")
echo "BATCH $k"
if [ "$k" = "${FAIL_BATCH:-}" ]; then echo "FAIL: 1/2"; exit 2; fi
echo "PASS: $count/$count"'

total=$(.github/tests.sh | wc -l | tr -d ' ')
expected=$(((total + 39) / 40))
[ "$expected" -gt 1 ] || { echo "expected more than one batch"; exit 1; }

out=$(BATCH_SIZE=40 .github/compiled-tests.sh "$dir/counting")
[ "$(wc -l <"$dir/lengths" | tr -d ' ')" -eq "$expected" ] || { echo "expected $expected batches"; exit 1; }
grep -qx "Ran $total of $total tests compiled" <<<"$out" || { tail -3 <<<"$out"; exit 1; }
longest=$(sort -n "$dir/lengths" | tail -1)
[ "$longest" -lt 8000 ] || { echo "a pattern is $longest characters"; exit 1; }

if BATCH_SIZE=40 .github/compiled-tests.sh "$dir/skipping" >/dev/null 2>&1; then
  echo "a skipped test went unnoticed"
  exit 1
fi

if BATCH_SIZE=40 .github/compiled-tests.sh "$dir/failing" >/dev/null 2>&1; then
  echo "a failing batch went unnoticed"
  exit 1
fi

for jobs in 1 3; do
  if FAIL_BATCH=1 PARALLEL=$jobs BATCH_SIZE=1000 .github/compiled-tests.sh "$dir/ordered" >"$dir/p$jobs.txt" 2>&1; then
    echo "one failing batch among passing ones went unnoticed"
    exit 1
  fi
done
cmp -s "$dir/p1.txt" "$dir/p3.txt" || { echo "PARALLEL=1 and PARALLEL=3 differ"; exit 1; }
grep '^BATCH ' "$dir/p3.txt" | cut -d' ' -f2 >"$dir/order"
seq 0 2 | cmp -s - "$dir/order" || { echo "the other batches were not printed in order"; exit 1; }

echo "ok"
