#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
script=$here/rules.sh
dir=$(mktemp -d)
trap '/bin/rm -rf "$dir"' EXIT
mkdir -p "$dir/spec/cases/one" "$dir/spec/cases/two"
cat > "$dir/spec/semantics.md" <<'DOC'
# Title

## Alpha section

**[alpha.first]** An item alias names the item. It is read once. A third sentence.

**[alpha.second]** A message says every problem.

## Beta section

**[beta.third]** A member of a list is an item. Aliases are not members.
DOC
cat > "$dir/spec/syntax.md" <<'DOC'
# Syntax

## Names

**[names.key]** A key is named by text.
DOC
cat > "$dir/spec/cases/one/cases.json" <<'DOC'
[{"description": "g1", "cases": [
  {"description": "c1", "rules": ["alpha.first", "alpha.second"]},
  {"description": "c2", "rules": ["alpha.first"]}]}]
DOC
cat > "$dir/spec/cases/two/cases.json" <<'DOC'
[{"description": "g2", "cases": [{"description": "c3", "rules": ["alpha.first"]}]}]
DOC
run() { RULES_SPEC_DIR=$dir/spec sh "$script" "$@"; }

echo "rules.sh prints the rules that contain every word, with section, two sentences and the cases that cite it"
out=$(run item alias)
case $out in
  *"alpha.first"*"Alpha section"*"An item alias names the item. It is read once."*"cited by 3 cases"*"one"*"two"*) ;;
  *) echo "unexpected: $out" >&2; exit 1 ;;
esac
case $out in
  *"A third sentence"* | *"beta.third"*) echo "too much: $out" >&2; exit 1 ;;
esac

echo "rules.sh matches a word in a rule name"
out=$(run first)
case $out in *"alpha.first"*) ;; *) echo "unexpected: $out" >&2; exit 1 ;; esac

echo "rules.sh matches whole words only, so alias does not match aliases"
out=$(run members aliases)
case $out in *"beta.third"*) ;; *) echo "unexpected: $out" >&2; exit 1 ;; esac
if out=$(run alias member 2>&1); then
  echo "alias member should match nothing: $out" >&2
  exit 1
fi

echo "rules.sh --any matches one word, and lists the rule with more matched words first"
out=$(run --any item message)
first=$(printf '%s\n' "$out" | grep 'alpha.first\|alpha.second\|beta.third' | head -1)
case $first in *"alpha.first"*) ;; *) echo "alpha.first should come first: $out" >&2; exit 1 ;; esac
case $out in *"alpha.second"*"beta.third"*) ;; *) echo "unexpected: $out" >&2; exit 1 ;; esac

echo "rules.sh reads the syntax file too"
out=$(run named key)
case $out in *"names.key"*"Names"*) ;; *) echo "unexpected: $out" >&2; exit 1 ;; esac

echo "rules.sh says no rule contains the words and exits 1 when nothing matches"
set +e
out=$(run zzzz qqqq 2>&1)
status=$?
set -e
[ "$status" = 1 ] || { echo "exit $status, wanted 1" >&2; exit 1; }
[ "$out" = "no rule contains: zzzz qqqq" ] || { echo "unexpected: $out" >&2; exit 1; }

echo "rules.sh --name prints one rule in full and the titles of the cases that cite it"
out=$(run --name alpha.first)
case $out in
  *"A third sentence."*"g1 / c1"*"g1 / c2"*"g2 / c3"*) ;;
  *) echo "unexpected: $out" >&2; exit 1 ;;
esac
if run --name nope >/dev/null 2>&1; then
  echo "--name nope should fail" >&2
  exit 1
fi

echo "rules.sh with no words prints the usage and fails"
if out=$(run 2>&1); then
  echo "should fail" >&2
  exit 1
fi
case $out in *"check the spec rules first"*) ;; *) echo "usage should say so: $out" >&2; exit 1 ;; esac

echo "rules.sh treats a hyphen like a space, so named-by finds what named by finds"
out=$(run named-by)
case $out in *"names.key"*) ;; *) echo "named-by should find names.key: $out" >&2; exit 1 ;; esac
[ "$out" = "$(run named by)" ] || { echo "named-by and named by differ" >&2; exit 1; }

echo "rules.sh reads a rule with steps and a follows from list in full, up to the next rule, heading or examples"
mkdir -p "$dir/steps/cases"
cat > "$dir/steps/semantics.md" <<'DOC'
# Steps

## Reading

**[steps.read]** To read a thing:

1. Read the first part.
2. Read the second part.

Follows from:

- [other](#other): the keeper rule.

<!-- examples: steps.read -->

**Examples**

| Policy | Input | Result |
|--------|-------|--------|
| `{}` | `{}` | widget |

<!-- end examples -->

**[steps.next]** A next rule.

## Later

A paragraph about a gadget.
DOC
out=$(RULES_SPEC_DIR=$dir/steps sh "$script" keeper)
case $out in *"steps.read"*) ;; *) echo "a word in the follows from list should find steps.read: $out" >&2; exit 1 ;; esac
out=$(RULES_SPEC_DIR=$dir/steps sh "$script" --name steps.read)
case $out in *"Read the second part."*"the keeper rule."*) ;; *) echo "--name should print the whole rule: $out" >&2; exit 1 ;; esac
case $out in *"widget"* | *"next rule"*) echo "--name should stop at the examples and the next rule: $out" >&2; exit 1 ;; esac
if out=$(RULES_SPEC_DIR=$dir/steps sh "$script" gadget); then
  echo "a paragraph after a heading is not a rule: $out" >&2
  exit 1
fi

echo "rules.sh finds a rule by a word in the rows of its examples table, but not by the table's header or note"
out=$(RULES_SPEC_DIR=$dir/steps sh "$script" widget)
case $out in *"steps.read"*) ;; *) echo "a word in an example row should find steps.read: $out" >&2; exit 1 ;; esac
case $out in *"widget"*) echo "the example rows should not be printed: $out" >&2; exit 1 ;; esac
if out=$(RULES_SPEC_DIR=$dir/steps sh "$script" Policy); then
  echo "the header of an examples table is not searched: $out" >&2
  exit 1
fi

echo "rules.sh stops a rule at a code block or a table, so the words of a yaml block or of a section's table don't find it"
mkdir -p "$dir/blocks/cases"
cat > "$dir/blocks/semantics.md" <<'DOC'
# Blocks

## Reading

**[blocks.code]** A rule with a code block.

```yaml
sprocket: 1
```

A paragraph about a gizmo.

**[blocks.table]** A rule before a section table.

The words of the section:

| word    | meaning |
| ------- | ------- |
| doohick | a thing |
DOC
for word in yaml sprocket gizmo doohick; do
  if out=$(RULES_SPEC_DIR=$dir/blocks sh "$script" "$word"); then
    echo "$word should find no rule: $out" >&2
    exit 1
  fi
done
out=$(RULES_SPEC_DIR=$dir/blocks sh "$script" section)
case $out in *"blocks.table"*) ;; *) echo "the paragraph before a table is still the rule's: $out" >&2; exit 1 ;; esac

echo "rules.sh prints no traceback when its output is cut short by head"
mkdir -p "$dir/big/cases"
awk 'BEGIN {
  print "# Big"
  for (i = 0; i < 3000; i++) {
    n = ""
    k = i
    do { n = n sprintf("%c", 97 + k % 26); k = int(k / 26) } while (k > 0)
    printf "**[big.%s]** The item has a long text so the output is large enough to fill a pipe. Second sentence.\n\n", n
  }
}' > "$dir/big/semantics.md"
err=$( { RULES_SPEC_DIR=$dir/big sh "$script" item | head -n 1 > /dev/null; } 2>&1 )
[ -z "$err" ] || { echo "unexpected stderr: $err" >&2; exit 1; }

echo "rules.sh runs from another folder against the real spec and finds problems.all_said with a case"
cd "$dir"
out=$(sh "$script" all said)
case $out in *"problems.all_said"*) ;; *) echo "problems.all_said missing: $out" >&2; exit 1 ;; esac
cited=$(printf '%s\n' "$out" | grep -A8 'problems.all_said' | grep 'cited by' | head -1)
case $cited in
  *"cited by 0 "* | "") echo "no case cites problems.all_said: $out" >&2; exit 1 ;;
esac
