#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

.github/build-ergo.sh

fails() {
  sed "$1" site/data/tests_example.yaml > "$dir/tests_example.yaml"
  if cmp -s site/data/tests_example.yaml "$dir/tests_example.yaml"; then
    echo "the change $1 doesn't apply to site/data/tests_example.yaml" >&2
    exit 1
  fi
  if out=$(python3 site/check_tests_example.py site/data/examples.yaml "$dir/tests_example.yaml" dist/ergo.rego); then
    echo "check_tests_example.py should fail with \"$2\", and passed" >&2
    exit 1
  fi
  case $out in
    *"$2"*) ;;
    *)
      echo "check_tests_example.py should fail with \"$2\", and said: $out" >&2
      exit 1
      ;;
  esac
}

python3 site/check_tests_example.py > /dev/null
fails 's/1 check without an example$/2 checks without an example/' 'and the page shows'
fails 's/^exit: 1$/exit: 0/' 'ergo test exits 1, and the page shows 0'
fails 's/deployment d-2 fails approved/deployment d-2 passes approved/' 'ergo test prints'
echo "check_tests_example.py fails when the page shows something ergo test doesn't print"
