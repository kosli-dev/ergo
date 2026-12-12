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

fake recording 'cat >>"'"$dir"'/queries"
echo >>"'"$dir"'/queries"
echo true'
fake wrong 'cat >/dev/null
echo false'

total=$(.github/tests.sh | wc -l | tr -d ' ')
for part in 1 2 3; do
  PART=$part PARTS=3 .github/strict-part-tests.sh "$dir/recording" >/dev/null
done
repeated=$(grep -o 'data\.[A-Za-z0-9_.]*' "$dir/queries" | sort | uniq -d | wc -l | tr -d ' ')
[ "$repeated" -eq 0 ] || { echo "a test is in two parts"; exit 1; }
count=$(grep -o 'data\.[A-Za-z0-9_.]*' "$dir/queries" | sort -u | wc -l | tr -d ' ')
[ "$count" -eq "$total" ] || { echo "the parts name $count of $total tests"; exit 1; }

if PART=1 PARTS=3 .github/strict-part-tests.sh "$dir/wrong" >/dev/null 2>&1; then
  echo "a false answer went unnoticed"
  exit 1
fi

if PART=99999 PARTS=100000 .github/strict-part-tests.sh "$dir/recording" >/dev/null 2>&1; then
  echo "an empty part went unnoticed"
  exit 1
fi

echo "ok"
