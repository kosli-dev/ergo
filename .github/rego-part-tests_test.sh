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
$2
FAKE
  chmod +x "$dir/$1"
}

fake parse-fails 'if [ "$1" = parse ]; then echo "parse failed" >&2; exit 1; fi
echo "{}"'
fake no-tests 'if [ "$1" = parse ]; then echo "{\"package\":{\"path\":[{\"value\":\"data\"},{\"value\":\"x\"}]},\"rules\":[]}"; exit 0; fi
echo "{}"'
fake recording 'if [ "$1" = parse ]; then exec "'"$real"'" "$@"; fi
echo "${@: -1}" >"'"$dir"'/pattern"
echo "{}"'
fake test-fails 'if [ "$1" = parse ]; then exec "'"$real"'" "$@"; fi
echo "{\"failed\": true}"; exit 2'

if PART=1 PARTS=5 .github/rego-part-tests.sh "$dir/out" "$dir/parse-fails" >/dev/null 2>&1; then
  echo "a tests.sh failure went unnoticed"
  exit 1
fi
if [ -s "$dir/out" ]; then
  echo "opa ran although the list of tests failed"
  exit 1
fi

if PART=1 PARTS=5 .github/rego-part-tests.sh "$dir/out" "$dir/no-tests" >/dev/null 2>&1; then
  echo "an empty list of tests went unnoticed"
  exit 1
fi

PART=1 PARTS=5 .github/rego-part-tests.sh "$dir/out" "$dir/recording"
grep -q '^\^(data\.' "$dir/pattern" || { echo "the pattern is $(cat "$dir/pattern")"; exit 1; }

if PART=1 PARTS=5 .github/rego-part-tests.sh "$dir/out" "$dir/test-fails" >/dev/null 2>&1; then
  echo "a failing opa test went unnoticed"
  exit 1
fi

echo "ok"
