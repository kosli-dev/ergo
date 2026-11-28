# The four general message rules, in plain words

When a check fails, its row has a cause and a message that says what went wrong. Four rules in [semantics.md](semantics.md#which-problems-a-message-says) hold for every row, whatever sentence it comes from: which problems the message says, where it says them, in what order, and which cause the row takes. This page explains each rule with one example. It only explains them, and when the two differ, the rule text in `semantics.md` is right.

Two words come up often. A problem here is anything wrong with a value Ergo reads, like a field that is missing, `null` or of the wrong kind. ([GLOSSARY.md](../GLOSSARY.md) uses the word for a mistake in the policy, but these rules use it for the data.) A root is a value a sentence reads that doesn't depend on the item it is looking at: a field of the subject, `$params`, `$input`, a part or a parent. [for.roots](semantics.md#for) also counts the alias of an earlier `for` line as a root, but it is said with that line's item in front, so this page leaves it out of the list.

Each example has a policy, an input, the params, and what `ergo.rego` reports for the rows that fail, with only the subject, the check, the cause and the message of each row. The causes, worst first, are `not_an_object`, `ambiguous`, `unusable`, `absent`, `null` and `value` ([Causes](semantics.md#causes)).

## A value gives the same result in every sentence

Rule: [problems.same_path](semantics.md#which-problems-a-message-says).

A path gives the same result wherever it is read: a value that is missing in one sentence is missing in every sentence. So a plain check, an `every`, a `count of` and a `for` line that read the same missing param all fail as `absent`, with the same message. This holds for a child subject's checks, a `from` line and its `$applies` row too.

With this `policy.yaml`:

<!-- ergo-run: same-path role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.7
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  region:
    subject: deployment
    checks:
      plain: region is $params.region
      every: every hosts.region is $params.region
      count: count of hosts whose region is $params.region is 1
      for:
        for: every hosts as h
        assert: h.region is $params.region
```

this `input.json`:

<!-- ergo-run: same-path role=file path=input.json -->
```json
{"deployments": [{"id": "d1", "region": "eu", "hosts": [{"region": "eu"}, {"region": "us"}]}]}
```

and this `params.json`, with no `region`:

<!-- ergo-run: same-path role=file path=params.json -->
```json
{"params": {}}
```

this command:

<!-- ergo-run: same-path role=command -->
```sh
opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format pretty \
  '[{"subject": r.subject.id, "check": r.check, "cause": r.cause, "message": r.message} |
    some r in data.ergo.report(input, {"ergo_spec": data.ergo_spec, "subjects": data.subjects, "requirements": data.requirements}, data.params).results
    not r.passed]'
```

prints:

<!-- ergo-run: same-path role=output -->
```json
[
  {
    "cause": "absent",
    "check": "count",
    "message": "$params.region is missing",
    "subject": "d1"
  },
  {
    "cause": "absent",
    "check": "every",
    "message": "$params.region is missing",
    "subject": "d1"
  },
  {
    "cause": "absent",
    "check": "for",
    "message": "$params.region is missing",
    "subject": "d1"
  },
  {
    "cause": "absent",
    "check": "plain",
    "message": "$params.region is missing",
    "subject": "d1"
  }
]
```

All four checks fail as `absent` with `$params.region is missing`, though each sentence reads `$params.region` in its own way.

Cases:

- [`cases/messages`](cases/messages/cases.json): "a path gives the same outcome in every sentence it is in"
- [`cases/messages`](cases/messages/cases.json): "a part that is null gives the same outcome in every sentence it is in"
- [`cases/walks`](cases/walks/cases.json): "a from line whose whose walks a list from outside the item on the right fails $applies as the same check does, on an empty list"

## A problem is said where its value starts

Rule: [problems.where_said](semantics.md#which-problems-a-message-says).

A problem in a root is said once, before any item, with no item in front. A problem inside an item is said for each item it is about, after `item N of <list>:`. A field read through the alias of an earlier `for` line belongs to that line's item, so it is said for each item too.

With this `policy.yaml`:

<!-- ergo-run: where-said role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.7
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  reviewed:
    subject: deployment
    checks:
      enough_reviews:
        for: every changes as c
        assert: c.reviews is at least $params.min_reviews
      team_minimum:
        for: every teams as t, every t.changes as c
        assert: c.reviews is at least t.min_reviews
```

this `input.json`:

<!-- ergo-run: where-said role=file path=input.json -->
```json
{"deployments": [{"id": "d1",
  "changes": [{"reviews": 1}, {}, {"reviews": 2}],
  "teams": [
    {"min_reviews": 1, "changes": [{"reviews": 2}]},
    {"changes": [{"reviews": 1}]},
    {"changes": [{"reviews": 3}]}
  ]}]}
```

and this `params.json`:

<!-- ergo-run: where-said role=file path=params.json -->
```json
{"params": {"min_reviews": "two"}}
```

the same command as above prints:

<!-- ergo-run: where-said role=command run=`opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format pretty '[{"subject": r.subject.id, "check": r.check, "cause": r.cause, "message": r.message} | some r in data.ergo.report(input, {"ergo_spec": data.ergo_spec, "subjects": data.subjects, "requirements": data.requirements}, data.params).results; not r.passed]'` -->
<!-- ergo-run: where-said role=output -->
```json
[
  {
    "cause": "unusable",
    "check": "enough_reviews",
    "message": "$params.min_reviews is \"two\", which isn't a number; item 2 of changes: c.reviews is missing",
    "subject": "d1"
  },
  {
    "cause": "absent",
    "check": "team_minimum",
    "message": "item 2 of teams: t.min_reviews is missing; item 3 of teams: t.min_reviews is missing",
    "subject": "d1"
  }
]
```

In `enough_reviews`, `$params.min_reviews` is a root, so it is said once, first, with no item. Item 2 of `changes` has no `reviews`, and that is said for item 2 only. In `team_minimum`, `t.min_reviews` is read through the alias `t` of the first line, so it is said for each team that lacks it, items 2 and 3.

Cases:

- [`cases/messages`](cases/messages/cases.json): "a problem is said where its path starts"
- [`cases/for`](cases/for/cases.json): "a second for list whose whose reads a root from the params that can't be read, and a field its items lack, says the root once, then each item, wherever the root is in the whose"
- [`cases/in`](cases/in/cases.json): "an empty list on the right of a phrase in a whose or a that fails the row as value, said once, whatever the items"

## Every problem is said, and the worst one gives the cause

Rule: [problems.all_said](semantics.md#which-problems-a-message-says).

Ergo says every problem it finds, once each: the roots first, then the problem of the list itself, like `changes is []`, then what each item says on its own. The row takes the worst cause of all the problems it says, and only of those, so a value the check doesn't read can't change the cause.

With this `policy.yaml`:

<!-- ergo-run: all-said role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.7
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  reviewed:
    subject: deployment
    checks:
      enough_reviews:
        for: every changes as c
        assert: c.reviews is at least $params.min_reviews
```

this `input.json`:

<!-- ergo-run: all-said role=file path=input.json -->
```json
{"deployments": [
  {"id": "d1", "changes": [{"reviews": null}, {}]},
  {"id": "d2", "changes": []}
]}
```

and this `params.json`:

<!-- ergo-run: all-said role=file path=params.json -->
```json
{"params": {"min_reviews": "two"}}
```

the same command prints:

<!-- ergo-run: all-said role=command run=`opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format pretty '[{"subject": r.subject.id, "check": r.check, "cause": r.cause, "message": r.message} | some r in data.ergo.report(input, {"ergo_spec": data.ergo_spec, "subjects": data.subjects, "requirements": data.requirements}, data.params).results; not r.passed]'` -->
<!-- ergo-run: all-said role=output -->
```json
[
  {
    "cause": "unusable",
    "check": "enough_reviews",
    "message": "$params.min_reviews is \"two\", which isn't a number; item 1 of changes: c.reviews is null; item 2 of changes: c.reviews is missing",
    "subject": "d1"
  },
  {
    "cause": "unusable",
    "check": "enough_reviews",
    "message": "$params.min_reviews is \"two\", which isn't a number; changes is []",
    "subject": "d2"
  }
]
```

For `d1`, the message says the root and then both items. Item 1 alone would fail as `null` and item 2 as `absent`, but the root fails as `unusable`, which is worse than both, so the row fails as `unusable`. For `d2`, the list is empty, and the message says `changes is []` after the root.

Cases:

- [`cases/messages`](cases/messages/cases.json): "a param that isn't a list and the list it is read beside that can't be read are both said, the param first"
- [`cases/messages`](cases/messages/cases.json): "two roots in a whose that fail in different ways, beside a list that can be read, take the worst cause"
- [`cases/walks`](cases/walks/cases.json): "a root after the phrase of a type the phrase can't use is said first, beside items that fail on their own, and the walk takes the worst cause"

## Items keep the order of their list

Rule: [problems.item_order](semantics.md#which-problems-a-message-says).

Items are said in the order of their list, never sorted by cause. After three items of a list, the message ends with `; and N more` ([message.items](semantics.md#messages)). Only the roots of one sentence are sorted: the worst cause first, then by name, whichever side of the phrase they are on. The list a sentence walks isn't a root, so its own problem comes after the roots.

With this `policy.yaml`:

<!-- ergo-run: item-order role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.7
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  owned:
    subject: deployment
    checks:
      owner: owner is teams named by $params.team
      every_commit: every commits.signed is true
```

this `input.json`:

<!-- ergo-run: item-order role=file path=input.json -->
```json
{"deployments": [
  {"id": "d1", "owner": "ann", "teams": null, "commits": [{"signed": false}, {"signed": null}, {}]},
  {"id": "d2", "owner": "ann", "teams": "ops", "commits": [{}, {"signed": null}, {"signed": false}]}
]}
```

and this `params.json`, with no `team`:

<!-- ergo-run: item-order role=file path=params.json -->
```json
{"params": {}}
```

the same command prints:

<!-- ergo-run: item-order role=command run=`opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format pretty '[{"subject": r.subject.id, "check": r.check, "cause": r.cause, "message": r.message} | some r in data.ergo.report(input, {"ergo_spec": data.ergo_spec, "subjects": data.subjects, "requirements": data.requirements}, data.params).results; not r.passed]'` -->
<!-- ergo-run: item-order role=output -->
```json
[
  {
    "cause": "absent",
    "check": "every_commit",
    "message": "item 1 of commits: signed is false; item 2 of commits: signed is null; item 3 of commits: signed is missing",
    "subject": "d1"
  },
  {
    "cause": "absent",
    "check": "owner",
    "message": "$params.team is missing; teams is null",
    "subject": "d1"
  },
  {
    "cause": "absent",
    "check": "every_commit",
    "message": "item 1 of commits: signed is missing; item 2 of commits: signed is null; item 3 of commits: signed is false",
    "subject": "d2"
  },
  {
    "cause": "unusable",
    "check": "owner",
    "message": "teams is \"ops\", which isn't an object; $params.team is missing",
    "subject": "d2"
  }
]
```

In `every_commit`, the items of both subjects come as 1, 2, 3. Sorted by cause, item 3 of `d1`, the missing `signed`, would come first. In `owner`, the key `$params.team` and the value `teams` are both roots. For `d1` the missing key (`absent`) comes before the `null` value, and for `d2` the value that isn't an object (`unusable`) comes before the missing key, so the cause decides the order, not where the name is in the sentence.

The example on this page gives the same report in both engines, but the Rust engine doesn't sort the roots of every sentence this way yet: see "The roots of a row come in the order their producers give in the Rust engine" under [Where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ).

Cases:

- [`cases/messages`](cases/messages/cases.json): "items stay in list order"
- [`cases/messages`](cases/messages/cases.json): "a row that walks two lists says up to three items of each list"
- [`cases/messages`](cases/messages/cases.json): "the roots of one sentence, keys and sides alike, are said worst cause first and then by name"
- [`cases/ignoring`](cases/ignoring/cases.json): "a root that isn't text before a list read from each item of a subject that is a list, after is in ignoring case"
