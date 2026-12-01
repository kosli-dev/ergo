# Matrix generators

Each file here writes a JSON list of pairs for `python3 spec/sweep.py --pairs FILE`. A pair is a `name`, a `policy`, an `input` and `params`. Every generator is deterministic: the same command writes the same file, so nothing it makes is kept in the repo.

The pairs run through `ergo.rego` and the Rust engine, and a pair is interesting where they differ, or where a change moves one of them.

| Generator     | What it makes                                                                                                                                                                                       |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `matrix-a.py` | One `count of xs whose ... is 1` or `count of xs.f that ... is 1` check for each operator, with the other side read from `$params` or `$input`, on the left or the right, and with items that are missing, `null`, of the wrong type or not objects. About 590 pairs. |
| `matrix-b.py` | Many check forms (`count of ... whose`, `that`, `sum of`, `every`, `some`, `plus`, `for` lines, `named by` keys, lists that are missing or the wrong type) with each operator, a random but fixed mix of root and item states, and parts of the subject. About 570 pairs. |
| `walk.py`     | `every` and `some` on a list with each operator, with a keyed read (`m named by $params.k`) and with `whose`, on lists of 0 to 5 items. About 180 pairs.                                              |
| `for.py`      | `for` lines: one sentence of six kinds (a comparison, `is in`, `starts with`, `every`, `count of ... whose`, a keyed `count of ... that is m named by`) with the other side read from `$params`, from `$input`, from a field of the item or written in the sentence, in each of the states fine, wrong type, missing and `null`, with items that are fine, wrong, missing, `null` or hold `; `, on 2 or 5 items, plain and with `whose`, and lines with two sentences. It also has families for two lists (the second reading the first alias or not), `some` and `first of`, `sum of`, the same list walked twice, the root on the left, a `whose` whose root fails, items that aren't objects, lists with no item, and `every member of` (`for/member`). About 800 pairs. |
| `roots.py`    | A sentence under a `for` line whose `count of`, `count of member of`, `that`, `plus`, `every` or `some` walks a root from outside the item with a `whose` that reads a literal, the alias, an item field, `$input` or `$params`, on either side, with the root fine, holding an item the `whose` can't decide, missing, `null` or text, on 0, 1 or 2 items, plus a second line whose `whose` walks such a root. The `outside` part counts or sums a root from `$params`, `$input`, a part, a parent, a `named by` key or an earlier line's alias, with an item that is fine, text, `null`, missing or not an object, and the `phrase` part tries each phrase of the `whose` (`is`, `is not`, `is in`, `is not in`, `is before`, `is on or after`, `is at least`, `is one of`) with the root in `$params` fine, missing, `null` or of the wrong type, and two sentences that count the same root or roots beside a `plus`. Each pair of those two parts also runs the sentence alone, as the `alone` check. `python3 .github/matrix/roots.py FILE whose`, `that`, `outside` or `phrase` writes only that part. About 1900 pairs, so run them in parts of about 500. |

## The `for` generator

`for.py` writes the shapes of a `for` line that the report builds from clauses (issue #694): the kind of sentence, where the other side is read, the state of that side, and the state of the items. It adds 60 lines with two sentences, picked with a fixed seed, so the order of their roots shows, and nine small families (`for/lists`, `for/pick`, `for/sum`, `for/twice`, `for/left`, `for/lineroot`, `for/items`, `for/empty`, `for/member`) for the shapes the first part doesn't reach. `for/member` (97 pairs) walks the members of an object, as in `every member of ms as m`, `every ws as w, every member of w.ms as m`, `every member of ms is at least $params.r` and `count of member of ms whose v is at least $params.r is 0`, with the other side from `$params` in each of the states fine, wrong type, missing and `null`, members that are fine, wrong, missing or `null`, on 2 or 5 members, and with `ms` itself missing, `null`, a list, text or empty. The pairs with a `want` for members are in `.github/sweep-pairs.json`, and their names start with `member r5/`. A keyed read has no written-out key and a written-out list is written `is one of "a", "b"`, because the other forms don't parse. `.github/matrix/for_test.sh` fails when `ergo.rego`, or the Rust engine when `ergo` is on the `PATH`, reads a pair as written wrong. It has no `want`: it shows where the engines differ and, with `matrix-facts.sh`, what a change moved. The pairs with a `want` for `for` lines are in `.github/sweep-pairs.json`, and their names start with `for r5/`. A name that says `decided, not yet in rule text` is a decision that the spec doesn't state yet, so it isn't spec.

## Run one by hand

Build the Rust command once, without Docker, from the root of the repo:

```sh
(cd engines/rust && cargo build -j 4 -p ergo-policy-cli)
```

Then write the pairs and run them:

```sh
python3 .github/matrix/matrix-a.py /tmp/pairs.json
PATH=engines/rust/target/debug:$PATH python3 spec/sweep.py --pairs /tmp/pairs.json
```

`sweep.py` runs `ergo.rego` with `opa` and the `ergo` on `PATH`, and prints each pair where they differ. If your target folder is somewhere else, put its `debug` folder in `PATH`.

## See what a change did to one generator

`.github/matrix-facts.sh BASE NAME...` runs each generator `NAME` (`matrix-a`, `matrix-b`, `walk`, `for`) on `BASE` (a ref, like `origin/main`) and on the working tree, and prints a Markdown summary with one heading per generator and three lists. Each list is about the pairs where the working tree's Rust row differs from `BASE`'s Rust row, one pair on each line with the pair's name and the values:

- Cause went down (usually a bug): the cause comes later in the order of [Causes](../../REFERENCE.md#causes) than on `BASE`, or than the one `ergo.rego` gives on the working tree. A pair that was already lower than Rego's on `BASE` says `already on base`.
- Says less than `BASE` (usually a bug): the `BASE` row failed and a problem it said is gone from the whole report. It splits every message of the row and of its `failures`, at every depth, into its problems, at `; ` and at `, and ` (leaving out `and N more`), and drops the `item N of x: ` prefix to know which item a problem is about. A problem counts as gone when no message of the working tree's row says it for that item, or once for all items, or for no item. When the working tree's row cuts a message with `and N more` and has no entry for any item, nothing is listed, because the problem may be in the part that was cut. A row that has no `failures` is read from its message alone. A row that is gone, or a report that now gives an error, counts too. A message that is cut at another place is not a problem that is gone.
- Cause went up (usually the rule `problems.all_said`; list for the Rego steps): the cause comes earlier in the order than on `BASE`, or than the one `ergo.rego` gives.

The order is `not_an_object`, `ambiguous`, `unusable`, `absent`, `null`, `value`, and a passed row comes after all of them. The rule `problems.all_said` takes the worst cause of all, so a cause that goes up is usually the rule and one that goes down is usually a bug. Rows are compared by requirement, check and subject. A list with nothing in it says `None.`

It builds both Rust commands with `cargo`, so it needs Rust and `opa` on your machine, and it only informs: it fails only when a tool fails. The `matrix-facts` job runs it on pull requests for all four generators, `matrix-a`, `matrix-b`, `walk` and `for`, in one run that builds `BASE` and the working tree once, with one heading for each generator in the job summary.
