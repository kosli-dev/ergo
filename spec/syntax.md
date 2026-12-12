# How a policy is written

Draft 0.3. This file says how a policy is written: its sections and fields, its parts, the sentences its checks and `from` lines are written as, what counts as written wrong, and how the report names paths and shows the checks Ergo adds. What a check means once it's read is in [semantics.md](semantics.md).

[`policy/schema.json`](policy/schema.json) describes a policy as a JSON Schema, [`sentences.abnf`](sentences.abnf) is the grammar of the sentences, [`sentences-corpus.md`](sentences-corpus.md) has every real check written as one, and [`sentences-findings.md`](sentences-findings.md) what writing them found. The forms of a sentence no implementation runs yet are listed in [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet).

## Policies

**[policy.shape]** A policy is an object with two sections. `subjects` maps each subject's name to its definition, with `from`, a `from` line, `identified_by`, a path in a string or `its location`, `its position` or `its value`, `has` and `description`. A subject that reads its own items needs `identified_by` ([ids.source](semantics.md#ids)), so a definition that is `null` is written wrong (see [subjects.no_from](semantics.md#requirements)). `requirements` maps each requirement's name to its definition, with `subject`, `checks`, `require`, `min_subjects`, `description` and `meta`. `subject` is the name of an entry in `subjects`, and each check in `checks` is a sentence, a list of them under `assert`, or an `any_of` of them (see [The shape of a sentence](#the-shape-of-a-sentence)). The policy also has `ergo_spec`, the version of the spec it's written for (see [policy.version](#policies)), and can have a `description`, a `meta` and `tests` ([examples.shape](#examples)) of its own, next to its sections, and no other field ([policy.unknown_fields](#policies)).

**[policy.version]** A policy says which version of the spec it's written for in `ergo_spec`, at its top, like `ergo_spec: v0.10-dev`. YAML reads `v0.10-dev` as text, so it needs no quotes, but `ergo_spec: 0.1` is a number. It isn't called `ergo`, because OPA loads a policy written in YAML as data next to `ergo.rego`, and `data.ergo` is where `package ergo` lives, so `ergo: v0.10-dev` would stop `ergo.rego` from compiling. A policy without `ergo_spec`, or with `null`, is written wrong, and so is one whose `ergo_spec` isn't a string or isn't the version the implementation follows. An implementation follows one version. That makes the `$well_formed` row of every requirement fail, with an input named `policy ergo_spec` holding `missing: write the spec version, like "v0.10-dev"` when it's missing or `null`, `["not a string"]`, `["not a version V0.1"]` for a string that isn't a version (a `v`, a number, a dot and a number, and optionally `-dev`, like `v0.5` or `v0.10-dev`), or `["unsupported version v0.1, expected v0.10-dev"]` for a version the implementation doesn't follow. The spec has one version for the policy, the report and what one means for the other, see [Versions](README.md#versions).

**[policy.no_requirements]** A policy with no requirement to hold the `$well_formed` row, because `requirements` is missing, `null`, not an object or empty, gets a requirement of Ergo's own, `$policy`, so the report says what is wrong. The requirement has no `description` or `meta` of its own (`""` and `{}`), `require` `every`, `subject` `"$policy"`, `status` `not_met`, `subjects` with `total` and `matching` 0, `causes` of `[{"cause": "value", "rows": 1}]`, and one check, `$well_formed`, with the description `The policy is written correctly` and the expression `count(problems) == 0`. Its one row has the subject `{"type": "$policy", "id": "$policy"}`, fails with `value`, and its `inputs` hold `requirements`, with `missing: write at least one requirement, with its subject and its checks` when it's missing or `null`, `not an object: write each requirement's name, with its subject and checks under it`, or `empty: write at least one requirement, with its subject and its checks`, and the policy's own problems, like `policy ergo_spec` ([policy.version](#policy-version)), all sorted by name. A policy that isn't an object has `policy` with `not an object: write "ergo_spec", "subjects" and "requirements" in it` in place of `requirements`. A `requirements` that isn't an object has no requirement, a list with items included. The report's `subjects` stays empty, and its `compliant` is `false`. A policy with a requirement is reported as before, and its policy problems stay on each requirement's `$well_formed` row. The violations list the row, as they list any row that failed.

**[policy.old_fields]** A requirement that has `from`, `identified_by`, `applies_to` or `subject_type`, or any other field it doesn't take, is written wrong, and the `$well_formed` row lists the field with `["unknown field"]`. A subject definition with a field it doesn't take is written wrong the same way, `applies_to` and `of` included, and so is one with `id`, the old name for `identified_by`. A `from` or an `identified_by` that isn't a string, like a list of steps, is written wrong with `["not a string"]`. A check written as an object with `op`, the syntax before 0.1, is written wrong too: an object with neither `assert` nor `any_of` is `missing assert: write a sentence`, and each field it doesn't take is an `unknown field`, like `unknown field op`. Its `expression` in the report is `<missing assert>`.

**[policy.requirement_shape]** A requirement with nothing at all, `null` in YAML, is read as one with no fields, and any other requirement that isn't an object is listed as `requirement` with `not an object: write "subject" and "checks" under it`. So `approved:` alone is written wrong with `subject` and `checks` missing, and `approved: deployments` with `requirement: not an object`. A `checks` or a `has` that is `null` isn't read this way.

**[policy.unknown_fields]** Every level of a policy refuses a field it doesn't take. The top level takes `ergo_spec`, `subjects`, `requirements`, `description`, `meta` and `tests`, and a policy with any other field, like `test` in place of `tests` or `Requirements` in place of `requirements`, is written wrong. The `$well_formed` row of every requirement lists each such field as its own input, named `policy` and the field's name, with `["unknown field"]`, like `{"name": "policy test", "value": ["unknown field"], "locations": []}`, the way [policy.old_fields](#policies) lists a requirement's field. The field's name is written as [written_wrong.row](#written-wrong) writes a requirement's unknown field, so a name that isn't a plain key is quoted, like `policy "a; b"` or `policy ""`, and one with a `$` in it, like `$schema`, is not, so it reads `policy $schema`. These inputs come after the requirement's own problems, sorted by name with the policy's other problems, like `policy ergo_spec`. A policy with no requirement lists them on the row of `$policy` ([policy.no_requirements](#policies)). So a typo is never skipped without a word, and anything extra an author wants to keep goes under `meta`. `examples` and `example_params`, what `tests.examples` and `tests.params` were called before, are unknown fields like any other.

## Parts

A subject can have parts, named paths inside itself. What a part means is in [semantics.md](semantics.md#parts), and how a sentence reads one in [Paths](#paths). A subject `round` with two parts, one written as a path and one with its own id:

```yaml
subjects:
  round:
    from: trail
    identified_by: name
    has:
      findings: compliance_status.attestations_statuses.findings.attestation_data
      coverage:
        from: compliance_status.attestations_statuses.coverage-verification
        identified_by: attestation_id
```

**[parts.syntax]** A subject definition MAY have `has`, an object whose keys are the aliases of its parts and whose values are the parts, also when its `from` line narrows another subject. A part is a path in a string, or an object with `from`, a path in a string, and optionally `identified_by`, a path in a string that is read inside the part, and one written another way is written wrong as [parts.written_wrong](#parts) says. A part is written the same way whichever syntax the subject's checks use.

Follows from:

- [parts.written_wrong](#parts): what a `has` or a part written another way gives.
- [report.subjects.parts](semantics.md#statuses): the report shows each part's `from` and `identified_by`.
- [parts.tag](semantics.md#parts): the inputs read through a part are tagged with the id its `identified_by` leads to.

**[parts.path]** A part's path is written as a path in a `from` line is: keys joined by `.`, keys in double quotes, positions, and `named by` a key of `$params` or `$input`. It is a path inside the subject, so a path that starts at `$params` or `$input`, or has `every`, `distinct`, `member of`, `that`, `some`, `sum of`, `count of`, `whose` or `named by each of`, MUST make the part written wrong, as [parts.written_wrong](#parts) says. A part is as often a path to one value as to a whole attestation.

Follows from:

- [sentence.path.string](#paths): how keys are written in a path.
- [parts.written_wrong](#parts): what a path written another way gives.

**[parts.alias]** An alias is a bare word that starts with an ASCII letter or `_` and goes on with ASCII letters, digits, `_` or `-`, and that isn't a word of the grammar, `params` or `input`. Any other alias MUST make the part written wrong with `invalid alias`, but an empty one gives the problem of [names.empty.part](semantics.md#requirements), one with a space or an invisible character at its edge that of [names.edge.problem](semantics.md#requirements), and one that starts with `$` that of [names.dollar](semantics.md#requirements), in place of `invalid alias`. A name always means one thing, so a part's alias MUST NOT be named like:

- a subject of the policy, its own, its parent or any other, which is written wrong with `<alias> can't be an alias: it's a subject's name`.
- a part of a parent or grandparent subject, or a part the subject keeps from a subject it narrows, which is written wrong with `<alias> can't be an alias: it's a part of <subject>`. The part MUST get one problem for each subject that declares it, which names that subject and puts a name that isn't a bare word in double quotes.

A `for` alias in a check follows the same rule.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [names.dollar](semantics.md#requirements), [names.empty.part](semantics.md#requirements), [names.edge.problem](semantics.md#requirements): the problem of a name that starts with `$`, is empty, or starts or ends with a space or an invisible character.
- [names.edge.both](semantics.md#requirements): an alias with the problem about `$` and the one about its edge lists both, the edge one first, in place of `invalid alias`.
- [sentence.for.alias](#the-for-line): the same rule for a `for` alias.

**[parts.written_wrong]** A part written wrong MUST make its subject written wrong, so the `$well_formed` row of every requirement that uses the subject fails. The row MUST list each problem under the part's alias, like `subjects.<subject>.has.<alias>`, or under `subjects.<subject>.has` when `has` isn't an object:

- a `has` that isn't an object: `not an object: write each part's name, with its path after it`
- a part that's neither a string nor an object: `not a string or an object`
- an object without `from`: `missing "from": write a path, like "build.number"`
- a field other than `from` and `identified_by`: `unknown field <name>`
- a `from` or `identified_by` that isn't a string: `invalid from` or `invalid identified_by`
- a path that can't be read: `from: <problem>` or `identified_by: <problem>`, with the problems of a path in a `from` line, or `a part is a path: "whose" and "named by each of" can't go in it` and `a part reads inside its subject, so it can't start at $params or $input`
- an alias that isn't one: the problem [parts.alias](#parts) gives

A part written wrong MUST NOT be read as an alias, and the report still lists it.

Follows from:

- [parts.syntax](#parts), [parts.path](#parts), [parts.alias](#parts): how a part is written.
- [written_wrong.row](#written-wrong): how the `$well_formed` row lists a subject's problems.
- [report.subjects.parts](semantics.md#statuses): how the report lists a part written wrong.

## The shape of a sentence

**[sentence.check]** A check in a requirement's `checks` can be a sentence, or an object with the sentence under `assert` and optionally `description` and `meta`, which the report copies as it does for any check:

```yaml
checks:
  approved: approved_by is not empty
  signed:
    description: Every commit is signed
    assert: every commits.signed is true
```

An object with `assert` and any other field is written wrong, with `unknown field <name>`, and an `assert` that isn't a string or a list of strings is written wrong, with `invalid assert`, or with `empty assert: write at least one sentence` for an empty list. A problem with one line of a list of two or more starts with the line's number, like `line 2: unclosed quote at column 6`. An object with neither `assert` nor `any_of` is written wrong with `missing assert: write a sentence`, see [policy.old_fields](#policies). The report's entry for a sentence check has its `description`, its `meta` and its `expression`, and `$refs` for each `$params` or `$input` path it reads after `named by`, after a phrase that takes a list, or after `contains` or `does not contain`. The `$applies` check of a requirement has `$refs` for each `$params` or `$input` path the conditions of its subject's `from` line read.

**[sentence.line]** A check, a filter, or one condition of a `whose`, is one line. It holds one assertion: a thing, then a phrase, then the phrase's arguments.

```
approved_by is not empty
environment is "prod"
every commits.verified is true
every review.incidents.action_ticket, if any, is not empty
some approvers whose state is "APPROVED" exists
count of findings whose source is "claude" is claude_found
sum of stages.usd equals total_usd within 0.01
```

**[sentence.forms]** The thing is one of:

- a path, as in `approved_by is not empty`
- `every <path>` or `some <path>`, optionally with `whose`, and the assertion is about each item the path ends at
- `count of <path>` or `sum of <path>`, optionally with `whose`, and the assertion is about the number
- a path, a `count of` or a `sum of` joined to more terms with `plus`, as in `count of records plus capped is findings_in`
- `<unit> elapsed from <path> to <path>`, alone, and the assertion is about the number of units between the two times

A check that walks two lists, or compares an item with its subject, puts the walking on a [`for` line](#the-for-line) and keeps the assertion flat.

**[sentence.flat]** The grammar is flat, because Rego can't recurse. So:

- one assertion per sentence
- one `every`, `some`, `count of` or `sum of` per assertion, and only at its start. A second one in the same assertion goes on a `for` line
- `whose` holds one or more conditions joined by `and`, and each condition starts with its own `whose` or `that` (see [sentence.condition.word](#every-some-and-whose)): a path and a phrase after `whose`, a phrase after `that`, never another `every` or `whose`. The `whose` of a subject's `from` line is the one exception: its conditions can also be a one-line `every` or `some`, see [sentence.subject.condition](#subjects). A condition can start with `count of` or `sum of`, like `whose count of findings is at least 1`, because that's still one condition with a phrase. Its path has no `whose` of its own
- `and` does two jobs and nothing else: it joins conditions, each with its own `whose` or `that`, and it joins whole assertions, see [sentence.assert.list](#the-shape-of-a-sentence). Each side of an `and` is a whole condition or a whole assertion, so the result is a flat list, not a tree. An `and` followed by a path starts a new assertion, and an `and` followed by `whose` or `that` adds a condition. An `and` never joins a `whose` to its assertion
- no `or`, and no brackets except the lookups in [sentence.path.brackets](#paths)

"Or" is an `any_of` in the policy around the sentences, see [sentence.any_of](#the-shape-of-a-sentence), because each option has a name the report can show. Every expression language gets asked for `or` and brackets, and the answer here is no.

**[sentence.any_of]** A check can be an object with `any_of` and optionally `description` and `meta`. `any_of` holds named options, and each option is a sentence or a list of sentences:

```yaml
licence_allowed:
  description: The licence is allowed
  any_of:
    declared: some licenses.license.id is in $params.allowed_licenses
    known:
      - licenses does not exist
      - $params.known_package_licenses named by name is in $params.allowed_licenses
```

It reads into an [`any_of`](semantics.md#any_of) whose options hold what their sentences read into, one check for each assertion, so an option written `x is 1 and y is 2` holds two. It passes as [any_of.pass](semantics.md#any_of) says, and its cause, as [any_of.cause](semantics.md#any_of) says, takes each assertion's own cause, whether it walks a list with `every` or `some` or works out a `count of`. Its row shows every path its assertions read, once each, sorted by name, and has no `failed_items` and no `failed_assertions`. A ref works as [any_of.refs](semantics.md#any_of) says: one of the wrong type fails the row as `unusable`, even when another option passes, while a missing one only fails the options that read it.

**[sentence.any_of.written_wrong]** An `any_of` that isn't an object is written wrong with `invalid any_of`, an empty one with `empty any_of: write at least one option, a name and then its sentences`, an empty option with `empty option <name>: write at least one sentence`, and an option that isn't a string or a list of strings with `invalid option <name>`. Any field besides `any_of`, `description` and `meta`, `for` included, is written wrong with `unknown field <name>`, and an object with both `assert` and `any_of` is a check with `assert` and an `unknown field any_of`. Every problem with a sentence, one that doesn't parse or one like `values of mixed types`, is listed under the check and starts with its option's name, then with the line's number, from 1, when the option has more than one line: `option known: line 2: doesn't parse`, `option fast: values of mixed types`.

**[sentence.any_of.expression]** Its `expression` is `one of: ` and the options, sorted by name as text and joined with ` | `, each written `<name>(<assertion> and <assertion>)`, like `one of: declared(some licenses.license.id is in $params.allowed_licenses) | known(licenses does not exist and $params.known_package_licenses named by name is in $params.allowed_licenses)`.

**[sentence.assert.list]** `assert` can be a list, or one line with `and` between assertions. Both mean the same: each assertion starts from the subject, or from the `for` names, whether it's on its own line or after an `and`, see [sentence.assert.and](#the-shape-of-a-sentence). The report shows the list form whichever was written, and its `expression` joins the lines with `and`, so a failed row can say which line failed. Its row is one row for the check, and says which ones failed in `failed_assertions`, see [all_of.failed_assertions](semantics.md#all_of):

```yaml
peer_approval:
  description: A peer approved the pull request after its last commit
  for: some approvers whose state is "APPROVED" as approver, every commits as commit
  assert:
    - approver.username does not equal author
    - approver.timestamp is after commit.timestamp
```

**[sentence.assert.and]** An `and` between assertions means exactly what a new line under `assert` means. A one-line `every` or `some` ends at the `and`, and the assertion after it starts from the subject again, or from the `for` names. So in `every items.price is at least 2 and owner is "x"`, `price` is read on each item and `owner` on the subject. Any assertion can start with `every`, `some`, `count of` or `sum of`, so `state is "MERGED" and every commits.verified is true` is two assertions on one line. A list and the joined line never read differently, so the report's `expression`, which joins the list with `and`, is always a sentence the policy could have written. The `and` between assertions can't be confused with the `and` of `whose` or of `between`: the tokenizer reads `every items.price whose kind is "a" and qty is 1 is at least 2 and owner is "x"` one way.

## Paths

**[path.steps]** A path is written as a sentence writes it (see [sentence.path.string](#paths)). A bare first key starts at the subject, `$input` starts the path at the input and `$params` at the params.

**[sentence.path.string]** A path is keys joined by `.`, and an engine MUST read it so. A key is written bare when it starts with an ASCII letter or `_` and the rest is ASCII letters, digits, `_` and `-`. Any other key, and any key with a `$` in it, is written as a JSON string in double quotes, which MUST be read as one key, dots included. A row's `inputs` MUST print each key by the same rule, and a message SHOULD, so `$` only ever starts `$params` or `$input`, and a path from a row can be pasted into a policy.

Follows from:

- [sentence.path.start](#paths): what the first key reads.

<!-- examples: sentence.path.string -->

**Examples**

Examples leave out the subject when it is the default one: one subject for each item of a list, identified by `id`. Each example is one check. Only under the rules about a subject, a part, a `for` line, a walk, an `any_of`, list items or messages does it show the subject's `from`, `identified_by` and `has` lines, when the subject isn't the default one, the `has` line of a parent its `from` line names, its `for` line and the names of its `any_of` options.

| Check                                        | Input                                                           | Result                                               |
|----------------------------------------------|-----------------------------------------------------------------|------------------------------------------------------|
| `metadata."app.kubernetes.io/name" is "web"` | `{"things": [{"id": "t1", "metadata": {"app": "web"}}]}`        | absent, metadata."app.kubernetes.io/name" is missing |
| `pull-request.state is "OPEN"`               | `{"things": [{"id": "t1", "pull-request": {"state": "OPEN"}}]}` | satisfied                                            |
| `"$schema" is "v1"`                          | `{"things": [{"id": "t1", "$schema": "v1"}]}`                   | satisfied                                            |

<!-- end examples -->

**[sentence.path.start]** The first key of a path MUST be read as the first of these that fits it:

1. `$params` is the params, and `$input` the input.
2. A key written with a dot in front is a field, read where [sentence.resolve.dot](#where-a-name-resolves) says. It is never a word of the grammar, the subject's own name or an alias, whether a `for` alias, a part's or a parent subject's name.
3. Inside a relative clause, a key is what [sentence.resolve.clause](#where-a-name-resolves) says, and a name in double quotes there is a field of the focus, even a word of the grammar.
4. The subject's own name is the subject.
5. An alias given by `as` on a `for` line, a part's alias or a parent subject's name is what it stands for, and shadows a field with the same name, the subject's or an item's.
6. Any other key is a field of the subject.

Any other `$<word>` MUST be read as a start is, after `named by` and in brackets too, and MUST make the line written wrong with `unknown name $<word>`, next to any other problem the line has. A line that doesn't parse MUST say so, and not `unknown name`.

Follows from:

- [sentence.path.subject](#paths): what the subject's own name reads.
- [sentence.for.scope](#the-for-line), [parts.shadow](semantics.md#parts), [parts.where](semantics.md#parts): where a `for` alias and a part's alias are read.
- [subjects.chain.parent](semantics.md#requirements): a parent subject's name reads the parent.
- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.

<!-- examples: sentence.path.start -->

**Examples**

| Check                 | Input                                                | Result                         |
|-----------------------|------------------------------------------------------|--------------------------------|
| `$input.flag is true` | `{"things": [{"id": "t1"}], "flag": true}`           | satisfied                      |
| `$input.flag is true` | `{"things": [{"id": "t1"}]}`                         | absent, $input.flag is missing |
| `$params.k is "a"`    | `{"things": [{"id": "t1"}]}`<br>params: `{"k": "a"}` | satisfied                      |

<!-- end examples -->

**[sentence.path.subject]** The subject's name, as the requirement's `subject` gives it, MUST read the subject itself, whatever the subject holds, `null` included, where an assertion starts: on the left of a check, after an `and` between assertions, at the start of an `any_of` option, and after `every`, `some`, `count of` and `sum of`, on the lines under a `for` line too. A check on the name MUST read the subject as a check on a field reads the value there. A row's `inputs`, an `$applies` row's included, MUST name the subject by its name, and an item of it as an item of a field's list is named, with the subject's name in place of the path, and a message SHOULD do the same. A name with a space, or one that is a word of the grammar, is written in double quotes there and MUST still read the subject. The name MUST win over a field of the same name, which is written with a dot in front, and a row's `inputs` MUST print the dot. On the left of a `whose` and after `sorted by`, the name is the item's field, as [sentence.resolve.clause](#where-a-name-resolves) says.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar, and the dot in front of a field.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: sentence.path.subject -->

**Examples**

| Check                 | Input                                | Result                                                             |
|-----------------------|--------------------------------------|--------------------------------------------------------------------|
| `region is an object` | `{"xs": [{"id": "a", "region": 1}]}` | satisfied                                                          |
| `"region" is 1`       | `{"xs": [{"id": "a", "region": 1}]}` | unusable, region is {"id": "a", "region": 1}, which isn't a number |

<!-- end examples -->

**[sentence.path.subject.name]** A subject MAY have any name. A subject called `it`, `It` or `items` MUST be read as any other subject, and `it` is an ordinary word: a field, an alias, a part and a `for` alias MAY all be called `it`.

<!-- examples: sentence.path.subject.name -->

**Examples**

| Check               | Input                                                                              | Result                                                                                                   |
|---------------------|------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------|
| `"item" is ."item"` | `{"releases": [{"id": "a", "item": 1, "name": "b", "xs": [{"item": 1, "v": 1}]}]}` | unusable, item is {"id": "a", "item": 1, "name": "b", "xs": [{"item": 1, "v": 1}]}, which isn't a number |

<!-- end examples -->

**[sentence.path.subject.step]** The subject's name followed by a step, a position in brackets or `named by` MUST read the subject inside a relative clause, except where the path is a field of the focus there. Anywhere else, the path MUST make the line written wrong with `<path>: nothing can follow <name>, which means the subject: for a field called <name>, write ".<field>"`, where `<path>` is the path as written and `<field>` the name, written as a key, with the steps after it. `named by <name>` MUST be written wrong with `named by <name>: <name> is the whole subject, so it can't name a key`. Inside a relative clause:

1. The key of `<name> named by <key>` is the focus's, as a bare name is. A focus without the key, or a key that names no field of the subject, MUST fail as `absent`, and the message SHOULD name the item.
2. A key written `<name>.<key>`, after any path, MUST read the subject's field, and a step after it belongs to the path. A key that is missing, `null` or not text MUST fail the row as in a plain check.

A position in words before the name, like `first of <name>`, MUST read one item of a subject that is a list as on a field's list, wherever a field takes a position.

Follows from:

- [sentence.resolve.clause](#where-a-name-resolves): where a relative clause makes the name a field of the focus.
- [sentence.path.index](#paths): what a position gives on a list.
- [sentence.path.dynamic](#paths): how a `named by` key is read.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: sentence.path.subject.step -->

**Examples**

| Check                                                             | Input                                                        | Result                       |
|-------------------------------------------------------------------|--------------------------------------------------------------|------------------------------|
| `count of tests whose m named by pr.key is 1 is 0`                | `{"prs": [{"id": "p", "tests": []}]}`                        | absent, pr.key is missing    |
| `count of approvers whose username does not equal pr.author is 1` | `{"prs": [{"id": "p", "approvers": [{"username": "bob"}]}]}` | absent, pr.author is missing |

<!-- end examples -->

**[sentence.path.subject.right]** The subject's name MUST read the subject on the right side of a phrase too, as a term of `plus`, after a `count of` or a `sum of` there, and on the right of a `whose`, where a name written with a dot is the item's own field. A name in double quotes on the right side is a value, as any quoted string is, and MUST NOT read the subject. As the key of a `named by`, the name is written wrong, as [sentence.path.subject.step](#paths) says.

Follows from:

- [sentence.path.argument](#paths): a quoted string on the right side is text.
- [sentence.resolve.clause](#where-a-name-resolves): what the right of a `whose` reads.

**[sentence.path.part]** A part's alias, declared with `has`, MUST be read as a bare first key wherever a bare first key reads the subject, and MUST give the rows of the path it stands for. Inside a relative clause, the alias MUST read the part on the right side, and on the left only in its subject's own `from` line. `named by` a bare word that is a part's alias MUST be written wrong, with `"named by <alias>" reads a part, which isn't supported yet`. A part's own path is written as a `from` line's path is, so it never starts with an alias.

Follows from:

- [parts.syntax](#parts), [parts.path](#parts): how a part and its path are written.
- [parts.where](semantics.md#parts): where an alias reads its part.
- [parts.swap](semantics.md#parts): the rows of a path read through a part.
- [sentence.resolve.clause](#where-a-name-resolves): the two sides of a relative clause.

**[sentence.path.index]** A position MUST read one item of the list the rest of the path ends at, counting from 1: `item <n> of` the nth item, `item <n> from last of` the nth from the end, and `first of` and `last of` the ends. The path after `of` is the whole rest of the path, so a field of the picked item has no word form: name the item on a `for` line, or write the path with brackets. `item 0 of` MUST be written wrong. A row's `inputs` MUST print a position that ends the path in the word form, and one a key follows in brackets, and a message SHOULD do the same.

Follows from:

- [sentence.for.pick](#the-for-line): a position on a `for` line.
- [sentence.path.brackets](#paths): brackets count from 0.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: sentence.path.index -->

**Examples**

| Check                 | Input                                                 | Result                                   |
|-----------------------|-------------------------------------------------------|------------------------------------------|
| `item 2 of xs is "b"` | `{"things": [{"id": "t1", "xs": ["obj", "b", "c"]}]}` | satisfied                                |
| `item 2 of xs is "b"` | `{"things": [{"id": "t1", "xs": "ab"}]}`              | unusable, xs is "ab", which isn't a list |
| `first of xs is "a"`  | `{"things": [{"id": "t1", "xs": []}]}`                | absent, item 1 of xs is missing          |

<!-- end examples -->

**[sentence.path.argument]** The left side of a sentence MUST be read as a path. The right side MUST be read as a value or a path by these rules:

1. A quoted string is text, never a field.
2. A word of the grammar is never a field name: it is read as part of the phrase or as a value.
3. A field with one of those names is written with a dot in front, and so is a key that has to be quoted.
4. The dot MAY go on any field, and means the same as the bare name unless the bare name reads something else, like an alias or the subject's name, where the dot reads the field. A row's `inputs` MUST print the dot only where it's needed, and the check's `expression` SHOULD do the same.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [sentence.for.alias](#the-for-line): a field named like an alias.
- [sentence.value.path](#values): an argument that isn't a value is a path.

<!-- examples: sentence.path.argument -->

**Examples**

| Check             | Input                                                    | Result                         |
|-------------------|----------------------------------------------------------|--------------------------------|
| `x is .empty`     | `{"things": [{"id": "t1", "x": 1, "empty": 2}]}`         | value, x is 1, and .empty is 2 |
| `x is "y"`        | `{"things": [{"id": "t1", "x": "y", "y": "z"}]}`         | satisfied                      |
| `x is ."$schema"` | `{"things": [{"id": "t1", "x": "v1", "$schema": "v1"}]}` | satisfied                      |

<!-- end examples -->

**[sentence.path.dynamic]** `<path> named by <reference>` MUST read the key that the reference holds, and the path MAY go on after it. The reference is `$params` or `$input` and one key, or one bare key, or, inside a relative clause, the subject's name and one key ([sentence.path.subject.step](#paths)), and any key after it goes on the path. A bare key is an alias from a `for` line, or else a field, read where a bare first key would be read: the subject's, and inside a relative clause the focus's.

Follows from:

- [path.ref_step](semantics.md#reading-a-path), [path.field_step](semantics.md#reading-a-path): how a key held by a reference or a field is read.
- [sentence.path.start](#paths): where a bare first key is read.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: sentence.path.dynamic -->

**Examples**

| Check                           | Input                                                                        | Result                                                   |
|---------------------------------|------------------------------------------------------------------------------|----------------------------------------------------------|
| `obj named by $params.k is 1`   | `{"things": [{"id": "t1", "obj": {"b": 2}}]}`<br>params: `{"k": "b"}`        | value, obj named by $params.k is 2, and $params.k is "b" |
| `obj named by $params.k.v is 1` | `{"things": [{"id": "t1", "obj": {"b": {"v": 1}}}]}`<br>params: `{"k": "b"}` | satisfied                                                |
| `obj named by $params.k is 1`   | `{"things": [{"id": "t1", "obj": {"b": 1}}]}`<br>params: `{"k": ["b"]}`      | unusable, $params.k is ["b"], which isn't text           |

<!-- end examples -->

**[sentence.path.brackets]** Brackets are the other spelling of a position and of `named by`. A written number in brackets MUST pick a position, counting from 0, and a written string MUST pick a key. A reference in brackets MUST read a key as `named by` does, so it has to hold a string, and a number it holds MUST NOT pick a position. A row's `inputs` MUST print a path with brackets in the word form, apart from a position a key follows, and a message SHOULD do the same. A position above 9007199254740991, the largest whole number a 64-bit float holds exactly, MUST be written wrong, in brackets or after `item`, with `<number> can't be a list position`.

Follows from:

- [sentence.path.index](#paths): the word form of a position.
- [sentence.path.dynamic](#paths): how `named by` reads a key.

<!-- examples: sentence.path.brackets -->

**Examples**

| Check                 | Input                                                                 | Result                          |
|-----------------------|-----------------------------------------------------------------------|---------------------------------|
| `obj[$params.k] is 1` | `{"things": [{"id": "t1", "obj": {"b": 1}}]}`<br>params: `{"k": "b"}` | satisfied                       |
| `xs[1] is "b"`        | `{"things": [{"id": "t1", "xs": ["a"]}]}`                             | absent, item 2 of xs is missing |
| `xs[1].k is 1`        | `{"things": [{"id": "t1", "xs": [{"k": 2}, {"k": 1}]}]}`              | satisfied                       |

<!-- end examples -->

**[sentence.path.keys]** In `from`, `<path> named by each of <list>` MUST make each listed key a subject. The list MUST be read from `$params` or `$input`, and a path that starts anywhere else is written wrong. Brackets are never this form, because a reference in brackets reads one key. A `from` line gives its subjects no name, so a check that needs a name for an item puts the walk on a `for` line, and the subject's fields are bare.

Follows from:

- [subjects.keyed.list](semantics.md#requirements): where the list is read from, and what a path that starts elsewhere gives.
- [sentence.path.brackets](#paths): a reference in brackets reads one key.

## Where a name resolves

A sentence decides what each name reads, never the data. These rules use four words. The **root** is where a path starts. The **focus** is what a name resolves against inside a relative clause, like each approver. A **relative clause** starts at `whose` or `that` and ends where its condition ends, and each `and whose …` or `and that …` starts a new one about the same focus. To **resolve** a name is to work out what it reads.

The words that put something in focus:

| word                                       | example                            | in focus                                    |
| ------------------------------------------ | ---------------------------------- | ------------------------------------------- |
| `every`, `some`                            | `every approvers.username …`       | each username                               |
| `count of`, `sum of`                       | `count of approvers …`             | each approver                               |
| `distinct` after one of those              | `every distinct xs.b …`            | each different `b`                          |
| a `for` item (`every`, `some`, a position) | `for: every approvers as approver` | each approver, named `approver`             |
| a `from` line                              | `from: deployments whose …`        | each deployment (each candidate subject)    |
| one of these inside a relative clause      | `xs whose count of ys.k is 1`      | each `k` of each x's `ys`, inside the focus |

Relative clauses, where names resolve against the focus:

| word                                | example                                             | resolves                          |
| ----------------------------------- | --------------------------------------------------- | --------------------------------- |
| `whose`                             | `approvers whose state is "APPROVED"`               | `state`: each approver's          |
| its right side                      | `deployments whose finished_at is after started_at` | `started_at`: each deployment's   |
| `that`                              | `ws that starts with "b"`                           | each w itself                     |
| `and whose`, `and that`             | `… and whose username …`                            | a new relative clause, same focus |
| `named by <key>` inside one         | `xs whose t named by k is 1`                        | `k`: each x's                     |
| `sorted by` (not a relative clause) | `last of commits sorted by timestamp`               | `timestamp`: each commit's        |

Everywhere else, names resolve from their root:

| place                                                     | example                                          | resolves                                                                                   |
| --------------------------------------------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| the start of an assertion                                 | `author is "ann"`                                | the subject's `author`                                                                     |
| the phrase after `every`, `count of` …                    | `every approvers.username does not equal author` | `author`: the subject's                                                                    |
| `and` followed by a path or `every` …                     | `… and author is "ann"`                          | a new assertion from the root                                                              |
| lines under a `for`                                       | `approver.username is in $params.staff`          | `approver`: the alias; bare names: the subject's                                           |
| `plus` terms, `followed by` pieces, `elapsed from … to …` | `x is "v" followed by tag`                       | wherever they stand: from the root outside a relative clause, against the focus inside one |

Names that choose their own root, anywhere but where [sentence.resolve.clause](#where-a-name-resolves) makes them a field of the focus:

| name                    | set up by                                                                     | example                                                                    | root                                                                           |
| ----------------------- | ----------------------------------------------------------------------------- | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `$input`, `$params`     | nothing: always there                                                         | `author is in $params.staff`                                               | the input, the params                                                          |
| a `for` alias           | `for: every approvers as approver`                                            | `approver.username is in $params.staff`                                    | each approver of the subject                                                   |
| a part                  | subject `pr` with `has: {coverage: attestations.coverage}`                    | `coverage.pct is at least 80`                                              | the subject's `attestations.coverage`, so it reads `attestations.coverage.pct` |
| a parent subject's name | subject `pr` with `from: artifact.pull_requests`, so `artifact` is its parent | `base equals artifact.branch`                                              | the artifact this pull request was read from                                   |
| the subject's name      | the requirement's `subject: pr`                                               | `pr is an object`, and `approvers whose username does not equal pr.author` | the subject itself. `pr.author` only inside a relative clause                  |
| a leading dot           | a field named like a grammar word or the subject, like `empty` or `pr`        | `.empty is true`, `.pr is "x"`                                             | no new root: escapes the clash and resolves where the bare name would          |

**[sentence.resolve.root]** Every path MUST start at a root: the subject, unless its first name is `$input`, `$params`, a `for` alias, a part, a parent subject's name or the subject's own name, which choose their own root. Outside a relative clause, a name MUST resolve from its root: at the start of an assertion, in the path after `every`, `some`, `count of` and `sum of`, on the right side of their phrase, after an `and` that starts a new assertion, in an `any_of` option, and on the lines under a `for` line. So a bare name there is the subject's field: `every approvers.username does not equal author` compares each username with the subject's `author`, and `every rows.n is at least m named by k` reads the subject's `m` and `k`. Comparing two fields of one item takes a `for` line, with the item's alias in front of each field.

Follows from:

- [sentence.path.start](#paths): what each first name reads.

Known gaps: [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet)

<!-- examples: sentence.resolve.root -->

**Examples**

| Check                                   | Input                                                                              | Result    |
|-----------------------------------------|------------------------------------------------------------------------------------|-----------|
| `every distinct items.b is at least lo` | `{"prs": [{"id": "p", "lo": 3, "items": [{"b": 5, "lo": 1}, {"b": 5, "lo": 9}]}]}` | satisfied |

<!-- end examples -->

**[sentence.resolve.focus]** `every`, `some`, `count of` and `sum of` MUST put in focus each value their path ends at, and so does an item of a `for` line and of a `from` line. The path is taken as written, so in `count of approvers.username whose …`, the focus is each username. A condition that reads a field of a focus that isn't an object, `null` included, MUST fail as `not_an_object`, and its message SHOULD name the value after its item. A focus that is missing MUST fail a condition that reads it as `absent`, and one the path couldn't reach MUST fail as the path does.

Follows from:

- [walk.lists](semantics.md#every-and-some): how a path is walked and how it fails.

<!-- examples: sentence.resolve.focus -->

**Examples**

| Check                                                        | Input                                                                              | Result                                                                                                                |
|--------------------------------------------------------------|------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------|
| `count of approvers.username whose state is "APPROVED" is 1` | `{"prs": [{"id": "p", "approvers": [{"state": "APPROVED"}, {"username": null}]}]}` | not_an_object, item 1 of approvers: username is missing; item 2 of approvers: username is null, which isn't an object |

<!-- end examples -->

**[sentence.resolve.clause]** A relative clause MUST resolve both sides of its condition against the focus, and `that` is the focus itself. On the left of the condition, every path MUST be a field of the focus, even when its first name is an alias, a part, a parent's name or the subject's own name. The left is the path after `whose`, the path after a `some`, `every`, `count of` or `sum of` there, and both paths of `<unit> elapsed from … to …` there. Only `$input` and `$params` keep their root there, and so does a part in its subject's own `from` line, read on each candidate. The field after `sorted by` is the item's too, and one named like a `for` alias takes a dot. Elsewhere, on the right side and as the key after `named by`, a name that chooses its own root MUST read that root. The conditions of a `from` line are relative clauses about each candidate, and so is a `for` item's `whose`.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): the names that choose their own root.
- [parts.where](semantics.md#parts): a part read on each candidate of its subject's own `from` line.
- [sentence.for.pick](#the-for-line): the field after `sorted by`.

<!-- examples: sentence.resolve.clause -->

**Examples**

| Check                                                                  | Input                                                                                        | Result                                                                    |
|------------------------------------------------------------------------|----------------------------------------------------------------------------------------------|---------------------------------------------------------------------------|
| `every status that is not k of tests whose kind is "unit" is "passed"` | `{"builds": [{"id": "b", "tests": [{"kind": "unit", "status": "passed", "k": "skipped"}]}]}` | not_an_object, item 1 of tests: status is "passed", which isn't an object |
| `count of approvers whose username does not equal pr.author is 1`      | `{"prs": [{"id": "p", "author": null, "approvers": [{"username": "bob"}]}]}`                 | null, pr.author is null                                                   |

<!-- end examples -->

**[sentence.resolve.nested]** Inside a relative clause, the clause's focus MUST take the place of the root: a nested `every`, `some`, `count of` or `sum of` reads its path and its right side against that focus, and its own `whose` against its own new focus. So in `xs whose count of ys.k is 1`, `ys` is each x's, and the focus of the `count of` is each `k`.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): outside a relative clause, a name resolves from its root.
- [sentence.resolve.clause](#where-a-name-resolves): the conditions of a `from` line are about each candidate.

**[sentence.resolve.dot]** A leading dot only escapes a first name that clashes with a word of the grammar, an alias, a part, a parent's name or the subject's own name, and the name MUST resolve exactly where the bare name would: with the subject `pr`, `.pr` on the right of a one-line `every` is the subject's field `pr`, and on the right of a `whose` each item's.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [sentence.path.start](#paths): a first key written with a dot is a field.

## Subjects

**[sentence.subject.from]** A subject's `from` takes the shape of a `for` item without `as`, and with `every` when its path has more than one name and reads a list ([sentence.subject.every](#subjects)): a path, optionally `named by each of` a list, optionally conditions joined by `and`, each starting with `whose` or `that`. The conditions read the subject, as a `whose` reads its item:

```yaml
subjects:
  emergency change:
    from: deployments whose environment is "prod" and whose change_type is "emergency"
    identified_by: id
```

**[sentence.subject.every]** A `from` line can start with `every`, in front of its path, and then reads its path as [subjects.every](semantics.md#requirements) says.

Follows from:

- [subjects.every](semantics.md#requirements): what it reads, and that each value it ends at is a subject, with no `in`.
- [subjects.every.count](semantics.md#requirements): those subjects are counted once.
- [subjects.from](semantics.md#requirements), [subjects.from.list](semantics.md#requirements): a line with one name reads the items of a list without `every`, and a line with more than one name needs `every` to read one.
- [subjects.every.broken.no_list](semantics.md#requirements): with `every`, a path where no list is read fails.
- [subjects.every.child](semantics.md#requirements): a line that starts at another subject's name reads one parent at a time, with the parent under `in`.
- [subjects.every.subject_name](semantics.md#requirements): `every` never applies to a subject's name itself, and the message that says so.
- [subjects.chain.dot](semantics.md#requirements): a path that starts with a dot reads the input field, never a parent.
- [sentence.walk.steps](#every-some-and-whose): the path takes ten steps at most, and the message for an eleventh.

**[sentence.subject.every.keys]** `every` with `named by each of` is written wrong, with `every can't go with named by each of: start the from line at a subject to read its names one subject at a time`. The names would be read under every list item, with no `in` to tell them apart. A child subject reads them one parent at a time.

Follows from:

- [subjects.keyed.list_before](semantics.md#requirements): the way to read the keys in each item is a child subject.

**[sentence.subject.member]** `every member of` in front of a `from` line's path reads each member of the object the path ends at, whatever its key, as [subjects.every.member](semantics.md#requirements) says. `member` isn't a word of the grammar, but `of` is, so `every member of` can't start a path, and a field called `member` is still written bare, like `every member.x` or `every member of member`.

Follows from:

- [subjects.every.member](semantics.md#requirements): the path is read as after `every`, and no list is read at its end.

**[sentence.subject.member.place]** On a `from` line, `member of` goes right after `every`. These are written wrong:

| Line                                     | Problem                                                                              |
| ---------------------------------------- | ------------------------------------------------------------------------------------ |
| `member of` without `every`              | `on a from line, member of goes after every, like "every member of record.evidence"` |
| `distinct` with `member of`              | `distinct can't go with every member of`                                             |
| `every member of` and `named by each of` | the problem of [sentence.subject.every.keys](#subjects)                              |

**[sentence.subject.member.elsewhere]** `member of` also goes after `every`, `some`, `count of` and `sum of` everywhere they go: in a check, in a `whose`, on the right side, after `plus` and on a `for` line. `distinct` with it is written wrong everywhere, with `distinct can't go with every member of`.

Follows from:

- [walk.member](semantics.md#every-and-some), [tally.member](semantics.md#counts-and-sums-in-sentences): what it reads there.

**[sentence.subject.condition]** A condition of a `from` line comes after `whose` or after `that`, and is one line with no `whose` of its own. It is one of:

- `whose`, a path and a phrase
- `that` and a phrase, about the item itself
- `whose`, a `count of` or a `sum of`, and a comparison
- `whose` and a one-line `some` or `every`, which asks about the items of a list

Follows from:

- [sentence.flat](#the-shape-of-a-sentence): a `whose` in a check or on a `for` line takes no `some` or `every` condition.
- [sentence.resolve.clause](#where-a-name-resolves): the condition is a relative clause, so both its sides resolve against the candidate, and a parent subject's name on the right side reads the parent.
- [sentence.resolve.nested](#where-a-name-resolves): a `some` or `every` condition reads the candidate's list, and a bare name in its phrase is the candidate's field.
- [sentence.every.if_any](#every-some-and-whose): `every` takes `, if any,` and `some` doesn't, with the message that says so.

**[sentence.subject.condition.whose]** A `some`, `every`, `count of` or `sum of` condition with a `whose` of its own is written wrong, with `a condition after whose can't have a whose of its own`.

**[sentence.subject.applies]** A subject gets an `$applies` row when its definition has filters: the conditions of its `from` line, and those of the subjects it narrows. Its `expression` prints each condition without its `whose` or `that`.

Follows from:

- [scope.filters](semantics.md#scope): each subject gets one `$applies` row when the definition has filters.
- [subjects.sentence.narrow](semantics.md#requirements): a subject that narrows another keeps the filters of the one it narrows, so a line with no conditions of its own still gets the row.
- [subjects.sentence.whose](semantics.md#requirements): the `expression` has the conditions in the order written, each in the report's spelling, joined with ` and `.
- [applies.inputs](semantics.md#present): the row lists each path the conditions read, once, sorted by name.
- [scope.out](semantics.md#scope): a subject whose row passes is in scope, and one whose row fails with `value` is out of scope.
- [scope.unreadable](semantics.md#scope): a subject a condition can't decide fails the requirement as `absent`, `null` or `unusable`, and doesn't drop out of it.
- [scope.failures](semantics.md#scope): the row has the `failures` that a check row of the same conditions has.

**[sentence.subject.applies.that]** A `that` condition is about the item the subject is, so the row names the item by the subject's name:

| Where                                 | The name is written                                                                                                |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| the entry in `inputs` and its message | plain, never quoted and never with a dot, because they are labels, and the message starts with `<name> is`         |
| the `expression`                      | as a check has to write it: in double quotes when the name has a space or is a word of the grammar, bare otherwise |

**[sentence.subject.applies.walk]** A `some`, `every`, `count of` or `sum of` condition gives the cause that the same sentence gives as a check row, and the same entries in `inputs`, sorted as [applies.inputs](semantics.md#present) says, a path it reads outside its list included, like `artifact.owner` in `some files.owner is artifact.owner`.

Follows from:

- [walk.inputs](semantics.md#every-and-some), [tally.inputs](semantics.md#counts-and-sums-in-sentences): the entries in `inputs` of that check row.
- [sentence.every.empty](#every-some-and-whose), [sentence.every.if_any](#every-some-and-whose): an `every` over an empty list gives `value`, so the subject is out of scope, unless it has `, if any,`.

**[sentence.subject.chain]** A `from` line whose path starts at another subject's name makes a child subject of it, as [subjects.chain](semantics.md#requirements) says, like `from: artifact.attestations_statuses named by $params.pr_attestation_name.pull_requests` with `artifact` a subject of the same policy. [sentences-findings.md](sentences-findings.md) lists the chains of the corpus.

Follows from:

- [subjects.chain.in](semantics.md#requirements): the child's rows carry the parent's id under `in`.
- [subjects.chain.count](semantics.md#requirements): `min_subjects` counts per parent.
- [subjects.chain.dot](semantics.md#requirements): a first key written with a dot is the input field, never the parent.

**[sentence.subject.chain.parent]** The parent's name reads the parent in a condition of the child's own `from` line, as it does in a check, like `from: artifact.pull_requests whose base is artifact.branch`. On the left of a condition there it is the candidate's field, as [sentence.resolve.clause](#where-a-name-resolves) says, so the `from` line `every artifact.releases whose some artifact.files is "C"` reads each release's own `artifact.files`, and a `named by artifact` there reads the parent. A grandchild's `from` line reads every ancestor by its name the same way.

Follows from:

- [sentence.resolve.clause](#where-a-name-resolves): on the left of a condition, a path is a field of the focus, but the key after `named by` reads its own root.
- [subjects.chain.parent](semantics.md#requirements), [subjects.chain.levels.read](semantics.md#requirements): a sentence reads the parent, and any ancestor, by its name, except where it is a field of the focus.
- [subjects.chain.dot](semantics.md#requirements): `.artifact` is always the field.

**[sentence.subject.quoted]** A subject whose name has a space starts a chain with the name quoted, like any key with a space: `from: "production deployment".pull_requests`. YAML won't take a plain value that starts with a quote and goes on after it, so the whole line goes in single quotes: `from: '"production deployment".pull_requests'`. The same goes for any sentence that starts with a quoted key. A subject named like a word of the grammar (see [sentence.words](#words-a-field-cant-be-called)) starts a chain quoted the same way, like `from: '"empty".items'`, because bare it would read a field, and the report prints it so, `"empty".items`, and so does a sentence that starts with it. A subject can't be named `$input` or `$params`, because those start a path at the input and at the params, so a requirement that uses one, directly or through a chain, is written wrong and `$well_formed` says `a subject can't be named $input` (or `$params`) under `subjects.$input` (or `subjects.$params`). No policy in the corpus needs it, though 19 of its subject names have a space. The tokenizer reads `"production deployment".pull_requests` one way, as a chain from that subject.

**[sentence.subject.narrow]** A chain can narrow instead of descending: `from: defect whose severity is "critical" and whose status is one of "open", "in_progress"` is a `defect` with two more conditions. Its rows are rows of the subject it narrows, with that subject's id and `in`, so a subject that narrows a child subject keeps the child's parent under `in`. DEV-0409 and DEV-0410 use it.

**[sentence.subject.depth]** A chain can be three subjects deep, one more than the corpus needs, see [subjects.chain.levels](semantics.md#requirements). No chain in the corpus is more than two subjects deep.

**[sentence.subject.own]** A subject's own name at the start of its own `from` path is the input field, so sdlc-policies 0004's `lockfile` subject can have `from: lockfile whose status is "COMPLETE"`. On the left of a condition there it is the candidate's field, as [sentence.resolve.clause](#where-a-name-resolves) says. Anywhere else on that line, like the right side of a `whose`, it is the candidate itself, as it is in a check: with subject `d`, `from: every ds whose x equals d` compares each candidate's `x` with the whole candidate, and `from: every ds whose x equals .d` with its field `d`. Any other subject's name starts a chain. `$input.artifact` reaches the input field `artifact` even when a subject named `artifact` exists. The tokenizer applied these two rules to every `from` line in the corpus and found exactly the six chains it has.

**[sentence.id.forms]** An `identified_by` that is `its`, one or more spaces and `location`, `position` or `value` is that form ([ids.forms](semantics.md#ids)). Anything else is read as a path, so `its` and `its.value` are paths, and a form written in double quotes is the field with that name. An `identified_by` that is neither is written wrong with `identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`. `its position` needs a `from` line that can read a list or members as written, with `every` or with at most one name ([subjects.from.names](semantics.md#requirements)). A line with more than one name and no `every` can't ([subjects.from.list](semantics.md#requirements)), so `its position` there is written wrong, with `"its position" needs a from line that reads a list: write "its location"` under `subjects.<name>.identified_by`. A line that can read a list but reaches its subject through none gives the position `[]`. On a subject listed by `named by each of`, or on one that narrows another, a form has only that subject's own problem ([subjects.keyed.id](semantics.md#requirements), [subjects.narrow.id](semantics.md#requirements)).

Follows from:

- [sentence.ends](#the-grammar): the whitespace at either end of an `identified_by` is dropped first.
- [report.subjects.identified_by](semantics.md#statuses): the report prints a form with one space between its words.
- [parts.syntax](#parts): a part's `identified_by` is a path, so a form there is written wrong.

**[sentence.subject.short]** A subject with no `from` reads the input field of its own name. It still needs `identified_by`:

```yaml
subjects:
  artifact:
    identified_by: artifact_fingerprint
  lockfile:
    from: lockfile whose status exists and whose status is "COMPLETE"
    identified_by: name
```

The map is the only way to write `subjects`.

## Values

**[sentence.value.scalar]** A value MUST be read as JSON reads a scalar: a string in double quotes, a number, `true`, `false` or `null`. A string MAY also be in single quotes, which keep every backslash as written apart from `\'`, a quote, and `\\`, a backslash, so a regular expression doesn't need them doubled. A number MUST be `0` or have a magnitude between `2.2250738585072014e-308` and `1.7976931348623157e308`, as a number in a policy does, and MUST have at most 15 significant digits, counted on the value without leading or trailing zeros. Any other number MUST make the line written wrong, and one with too many digits with `number with more than 15 significant digits: <number>`. A longer number can only come from the input or the params.

Follows from:

- [value.number](semantics.md#values): a longer number is compared on every digit.

<!-- examples: sentence.value.scalar -->

**Examples**

| Check                  | Input                                              | Result                                   |
|------------------------|----------------------------------------------------|------------------------------------------|
| `x is 1`               | `{"things": [{"id": "t1", "x": "1"}]}`             | unusable, x is "1", which isn't a number |
| `x matches '^\s*FROM'` | `{"things": [{"id": "t1", "x": "  FROM alpine"}]}` | satisfied                                |
| `x is 'a"b'`           | `{"things": [{"id": "t1", "x": "a\"b"}]}`          | satisfied                                |

<!-- end examples -->

**[sentence.value.list]** A list of values MUST be read as the values separated by `, `, with no brackets. A comma inside quotes MUST NOT separate values.

<!-- examples: sentence.value.list -->

**Examples**

| Check                      | Input                                       | Result          |
|----------------------------|---------------------------------------------|-----------------|
| `x is one of "a", "b"`     | `{"things": [{"id": "t1", "x": "c"}]}`      | value, x is "c" |
| `x matches "^a", "^b"`     | `{"things": [{"id": "t1", "x": "bcd"}]}`    | satisfied       |
| `x matches "^fix(, \|: )"` | `{"things": [{"id": "t1", "x": "fix, y"}]}` | satisfied       |

<!-- end examples -->

**[sentence.value.path]** An argument that isn't a value MUST be read as a path, so a quoted string compares with text and a bare name with a field, which is what the model's `equals` and `compare` split is for. `is` before a field MUST be read as `equals`, and the check's `expression` SHOULD print it as `equals`.

<!-- examples: sentence.value.path -->

**Examples**

| Check        | Input                                            | Result                        |
|--------------|--------------------------------------------------|-------------------------------|
| `x equals y` | `{"things": [{"id": "t1", "x": "a", "y": "b"}]}` | value, x is "a", and y is "b" |
| `x is y`     | `{"things": [{"id": "t1", "x": 1, "y": 1}]}`     | satisfied                     |

<!-- end examples -->

## Words a field can't be called

**[sentence.words]** These words are read as part of a phrase, a quantifier, a position or a value, never as the first key of a path written bare: `a`, `after`, `alphabetically`, `an`, `and`, `as`, `at`, `before`, `between`, `count`, `days`, `distinct`, `each`, `empty`, `equal`, `every`, `false`, `first`, `hours`, `ignoring`, `in`, `item`, `last`, `less`, `minutes`, `more`, `named`, `not`, `null`, `of`, `on`, `one`, `or`, `plus`, `seconds`, `some`, `sorted`, `sum`, `that`, `to`, `true`, `weeks`, `whose`, `within`. Without this, `x is empty` could also compare `x` with a field called `empty`, `x is true` with a field called `true`, and `count of x is 1` could start from a field called `count`. `that` is the word for a condition about the item itself (see [sentence.condition.word](#every-some-and-whose)), so a field called `that` is written `.that`, and `distinct` drops copies of an item (see [sentence.distinct](#every-some-and-whose)), so a field called `distinct` is written `.distinct`. A field with one of these names is written `.empty`, on either side of the sentence. The rule is the same on both sides so that it's one rule, and so that a parser never has to know which side it's on to read a key. Keys after the first are never words of the grammar, so `review.count` needs no dot.

## `every`, `some` and `whose`

**[sentence.every.walk]** `every <path>` walks into every list along the path, the first and the last included, and the assertion applies to each value it ends at. The first is the value the path starts at, so on a subject that is a list, `every name is "a"` reads the `name` of each item ([walk.start](semantics.md#every-and-some)). `every pull_requests.commits.author` reads the author of every commit of every pull request, and `every branches matches "^release/"` reads each branch of a list of strings. It passes when every value passes. Because the last list is walked too, `every pull_requests.labels is not empty` checks each label, not that each pull request has labels. So `contains`, `does not contain`, `contains all of` and `contains none of` after `every` or `some` would ask each label whether it holds a value, which a string never does, and they're written wrong, with a message that says to put the walk on a `for` line. No policy in the corpus puts them there. A bare name on the right of the phrase is the subject's field ([sentence.resolve.root](#where-a-name-resolves)), so `every $input.artifact.developers does not equal tested_by` compares each developer with the subject's `tested_by`. `$input.artifact.developers does not contain tested_by` looks like the same check, but it isn't: it passes an empty list, which `every` fails.

**[sentence.every.empty]** `every` over an empty list fails with cause `value`, because no commits isn't proof that every commit is signed. Over nested lists, each inner list must have an item too.

**[sentence.every.if_any]** `every <path>, if any, <assertion>` passes over empty lists, at every level it walks. A list that's missing, `null` or not a list still fails as `absent`, `null` or `unusable`. `if any` goes after the path and its `whose`, between commas, right before the phrase: `every items whose kind is "a", if any, is at least 2`. That's where it reads as "every item, if there are any left", and a parser can't take it for a value, because a value is never `if any`. On a `for` line it goes before `as`: `every commits, if any, as commit`. With `some`, it's written wrong, with `"if any" can't go with "some"`, since "some approver, if any" would let an empty list pass a check that asks for at least one.

**[sentence.some.walk]** `some <path>` walks the same way, and passes when at least one value passes. An empty list fails with `value`.

**[sentence.distinct]** `distinct` goes right after `every`, `some`, `count of` or `sum of`, before the path, wherever they stand: in a check, in a `whose`, on the right side, after `plus`, on a `for` line and on a `from` line. `every distinct commits.author is "ann"`, `count of distinct commits.author is at least 2`, `for: every distinct deployments as d` and `from: every distinct sbom.components` each drop the items that are exactly the same as an earlier one, see [walk.distinct](semantics.md#every-and-some), [tally.distinct](semantics.md#counts-and-sums-in-sentences), [for.distinct](semantics.md#for) and [subjects.distinct](semantics.md#requirements). A row names the check by its text, as for any walk, so `count of distinct commits.author` lists `count of distinct commits.author` and `commits[].author` in its `inputs`. There is no `distinct by` a field: items that share an id but differ in anything else are evidence that disagrees, and Ergo keeps them all.

**[sentence.distinct.place]** `distinct` anywhere else is written wrong. After a position or in the middle of a sentence, like `for: every xs as x, distinct first of ys as y` or `every xs whose distinct y is 1`, the message is `"distinct" goes after "every", "some", "count of" or "sum of"`. On a `from` line it goes after `every`, so `from: distinct sbom.components` is written wrong with `on a from line, "distinct" goes after "every", like "every distinct sbom.components"`. A sentence that starts with `distinct`, like `distinct commits.author is "ann"`, doesn't parse, and a `for` line that starts with it says that an item starts with `every`, `some` or a position. `distinct` has a scope: the value its path points at. A phrase after `every distinct` or `some distinct` can read anything: a bare name or a name written with a dot resolves from the subject ([sentence.resolve.root](#where-a-name-resolves)), so it reads the same for every copy. With `{"lo": 3, "items": [{"b": 5, "lo": 1}, {"b": 5, "lo": 9}]}`, `every distinct items.b is at least lo` passes, with `lo` read as the subject's 3. `distinct` being a word of the grammar, a bare field called `distinct`, like `distinct is 1`, `x is distinct`, `distinct.a is 1` or `from: every xs whose distinct is 1`, is written wrong too, as [sentence.words](#words-a-field-cant-be-called) says.

**[sentence.walk.steps]** The path after `every`, `some`, `count of` or `sum of` takes ten steps at most, and an eleventh is written wrong. The limit holds wherever the path stands: in a check, on a `for` line, in a `whose`, in an `any_of` option, on either side of a phrase (`n is count of <path>` as much as `count of <path> is n`), after `plus`, and in a `from` line's `every` and `whose`, see [sentence.subject.every](#subjects). The message is `"every" and "some" over more than ten steps aren't supported yet`, or `"every" over more than ten steps isn't supported yet` for a `from` line's `every`. Each name in the path is a step, whether or not it walks a list, and so is a `for` alias it starts at, so with `for: every pull_requests as pr`, `every pr.commits.author` is three steps. A position like `first of` or `item 2 of` is a step too, so `every first of k1.k2.k3.k4.k5.k6.k7.k8.k9` reads and `every first of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10` is written wrong. `$input` and `$params` aren't steps, in a check or in a `from` line, so `from: every $input.k1.k2.k3.k4.k5.k6.k7.k8.k9.k10` reads. A walk that starts at a part counts the part's own path in place of its alias ([sentence.path.part](#paths)): with the part `x` set to `k1.k2.k3.k4.k5.k6.k7.k8.k9`, `every x.z is 1` is ten steps and reads, and with a part of ten names it is eleven and is written wrong. A part's position counts as a step of its path, and a part of a parent subject counts in place of the parent's name and the alias. A part counts only where the path reads the part: on the left side of a `whose`, a name like `b.x.z` in `count of xs whose count of b.x.z is 1` is read on the item, so no part is counted there, and a name written with a dot is read on the item too. On the right side the part counts, a parent's part included, as it does in a `whose` of `every` and `some`. A part that isn't walked, like `x.z is 1`, has no limit. An item picked on a `for` line, like `first of reviews as review`, isn't a walk: its path takes ten names at most, and its position isn't counted.

**[sentence.condition.word]** Every condition of a `whose` chain starts with its own word, and the word is required after each `and`. After `whose` comes the path of a field and a phrase, like `whose state is "APPROVED"`. After `that` comes only a phrase, and it is about the item itself, whatever the item holds, like `every ws that starts with "b"` for a list of strings. The two mix: `every ws that starts with "b" and that ends with "y"`, and `deployments whose environment is "prod" and whose change_type is "emergency"`. An `and` followed by `whose` or `that` adds a condition, and an `and` followed by a path starts a new assertion. An `and` followed by a bare phrase, like `whose a is 1 and b is 2`, is written wrong, and so is a `whose` or `that` that has no phrase after it. A `that` goes everywhere a `whose` goes: a `from` line, a check with `every`, `some`, `count of` or `sum of`, and a `for` line.

**[sentence.that.name]** In a check, a list walked with a `that` MUST be named in the row's `inputs` as one walked with a `whose` is: `count of ws that starts with "b" is 2` lists `count of ws that starts with "b"` and `ws[]`.

Follows from:

- [walk.inputs](semantics.md#every-and-some), [tally.inputs](semantics.md#counts-and-sums-in-sentences): how the row's `inputs` name a walked list.

**[sentence.whose.item]** `whose` keeps the items that pass every one of its conditions. Its paths start at the focus, the value the quantified path ends at ([sentence.resolve.focus](#where-a-name-resolves)), and the assertion is about that value too. In `some approvers whose state is "APPROVED" is in $params.staff`, `state` is read on each approver and the approver is what's checked. To filter on one field and check another, put the item on a `for` line: `for: some approvers whose state is "APPROVED" as approver` with `assert: approver.username is in $params.internal_staff`.

**[sentence.whose.undecided]** An item that a condition can't decide, because a field it reads is missing, `null` or the wrong type, isn't left out. Under `every`, `count of` and `sum of`, the check fails with that item's cause. Under `some`, it counts as an item that failed: another item can still pass the check, and if none does, the check fails with the first cause among the items. `exists` and `does not exist` are the exception, because a missing field is their answer. An `exists` that finds its field missing or `null` leaves the item out, even when another condition can't decide it.

**[sentence.whose.every]** Under `every`, an item that `whose` leaves out isn't checked. When `whose` leaves no items, the check fails with `value`, unless it has `if any`. No policy in the corpus uses `every ... whose` yet.

**[sentence.argument.subject]** After `count of` and `sum of`, the assertion is about one number for the subject, so a path in the argument starts at the subject: in `sum of stages.usd equals total_usd`, `total_usd` is the subject's.

## A field in front of a list

**[sentence.of.form]** `<field> of <list> whose <conditions>` MUST read the field on each item of the list that the `whose` keeps. It goes right after `every` or `some` at the start of an assertion, or after a `count of` or a `sum of` that is alone on the left of an assertion, with `distinct` before the field when it's written. The field is a path that starts with a field name, bare, with a dot or in double quotes, and the list is a path with no position. A `whose` or a `that` belongs to the name right before it: the `whose` and every `and whose` after the list keep the list's items, and a `that` written between the field and `of` keeps the field's values. Anywhere else, like on the right side of a phrase, in a condition, after `plus`, on a `for` line or a `from` line, the form MUST NOT read, and nor does a sentence with the field or the list missing, a second `of`, or a `whose` between the field and `of`. After a pick it is written wrong, as [sentence.of.pick](#a-field-in-front-of-a-list) says.

Follows from:

- [sentence.of.kept](#a-field-in-front-of-a-list): what the `whose` and the `that` keep.

<!-- examples: sentence.of.form -->

**Examples**

| Check                                                         | Input                                                                                     | Result                                                             |
|---------------------------------------------------------------|-------------------------------------------------------------------------------------------|--------------------------------------------------------------------|
| `every commits.sha of prs whose state is "merged" is "ok"`    | `{"builds": [{"id": "b1", "prs": [{"commits": {"sha": "bad"}, "state": "merged"}]}]}`     | value, item 1 of prs: commits.sha is "bad"                         |
| `count of distinct status of tests whose kind is "unit" is 2` | `{"builds": [{"id": "b1", "tests": [{"kind": "e2e", "status": "a"}]}]}`                   | value, count of distinct status of tests whose kind is "unit" is 0 |
| `sum of duration of tests whose kind is "unit" is at most 15` | `{"builds": [{"id": "b1", "tests": [{"kind": "e2e"}, {"duration": 4, "kind": "unit"}]}]}` | satisfied                                                          |

<!-- end examples -->

**[sentence.of.dot]** `<field> of <list>` with no `whose` after the list MUST be read as the dot path `<list>.<field>`, and a row's `inputs` MUST name it as the dot path. The check's `expression` and its messages SHOULD print the dot path too. A `that` between the field and `of` then belongs to the walk, as it would after the dot path.

<!-- examples: sentence.of.dot -->

**Examples**

| Check                           | Input                                                                                                | Result                                     |
|---------------------------------|------------------------------------------------------------------------------------------------------|--------------------------------------------|
| `every "member" of tests is 1`  | `{"builds": [{"id": "b1", "tests": [{"kind": "unit", "member": 1}, {"kind": "e2e", "member": 2}]}]}` | value, item 2 of tests: member is 2        |
| `count of status of tests is 2` | `{"builds": [{"id": "b1", "tests": [{"kind": "unit", "status": "a"}, {"kind": "unit"}]}]}`           | absent, item 2 of tests: status is missing |

<!-- end examples -->

**[sentence.of.that]** A `that` between the field and `of` MUST NOT have `of` on its right side, as in a position, a `count of` or a `sum of`, so that no sentence has two `of` to tell apart. Such a line MUST be written wrong with `a "that" in front of the list can't have "of" on its right side: put the list on a for line`, with a `whose` after the list or without one. A phrase with `of` in its own words, like `is one of`, is fine.

<!-- examples: sentence.of.that -->

**Examples**

| Check                                                                          | Input                                                                                         | Result    |
|--------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------|-----------|
| `every status that is not "skipped" of tests whose kind is "unit" is "passed"` | `{"builds": [{"id": "b", "tests": [{"kind": "unit", "status": "passed"}, {"kind": "e2e"}]}]}` | satisfied |

<!-- end examples -->

**[sentence.of.pick]** A pick, which is `first of`, `last of`, `item <n> of` or `item <n> from last of`, in front of `<field> of <list> whose <conditions>`, with a `that` between the field and `of` or without one, MUST make the line written wrong with `a pick goes on a for line, like "for: first of items whose ok is true as x"`, whatever the pick word and the field. A pick with no `whose` after the list, a pick of a list with a `whose` and no field, and `item 0 of` MUST NOT get this problem.

Follows from:

- [sentence.for.pick](#the-for-line): the pick on a `for` line.

**[sentence.of.words]** A field named like a word that takes `of`, which are `count`, `sum`, `first`, `last` and `member`, is written with a dot in front: `every .count of tests whose kind is "unit" is at least 1` MUST read each test's `count`. Without the dot, the word of the grammar MUST win, so `count of tests whose kind is "unit" is at least 1` counts the unit tests, and `every member of xs` walks the members of `xs`. The field is a path, so [sentence.words](#words-a-field-cant-be-called) holds for its first key too, with a `whose` after the list or without one.

**[sentence.of.steps]** The list and the field of a `<field> of <list> whose <conditions>` MUST take ten steps together at most, as [sentence.walk.steps](#every-some-and-whose) counts them, and an eleventh MUST make the line written wrong, after `every`, `some`, `count of`, `sum of` and `distinct`.

**[sentence.of.kept]** With a `whose` after the list, after `every` or `some`, the `whose` and every `and whose` MUST keep the list's items as they do in `every <list> whose <conditions>`, a `that` between the field and `of` MUST keep them by the field's value, and the assertion MUST be read on the field of each item they keep.

Follows from:

- [walk.kept](semantics.md#every-and-some): how it is checked.
- [sentence.whose.item](#every-some-and-whose): what a `whose` keeps.

<!-- examples: sentence.of.kept -->

**Examples**

| Check                                                      | Input                                                                                      | Result                                                   |
|------------------------------------------------------------|--------------------------------------------------------------------------------------------|----------------------------------------------------------|
| `every status of tests whose kind is "unit" is "passed"`   | `{"builds": [{"id": "b", "tests": [{"kind": "e2e"}, {"kind": "unit", "status": "no"}]}]}`  | value, item 2 of tests: status is "no"                   |
| `every commits.sha of prs whose state is "merged" is "ok"` | `{"builds": [{"id": "b1", "prs": [{"commits": [{"sha": "ok"}, {}], "state": "merged"}]}]}` | absent, item 1 of prs: item 2 of commits: sha is missing |

<!-- end examples -->

## Derived values

**[sentence.derived.count]** `count of <path>` walks the path as `every` does and counts the values it ends at, so `count of findings` is the number of findings. With `whose`, it counts the items that pass.

**[sentence.derived.sum]** `sum of <list>.<field>` adds the field up across the items. With `whose` or `that`, only the values that pass. The value in focus is the number it adds, which has no fields, so a `whose` that reads a name against the focus, on either side, is written wrong, naming the first such name: `sum of xs.v whose k is 1 is 3` and `sum of xs whose k is 1 is 3` say `whose k: "sum of" adds up numbers, which have no fields: to keep numbers by their value, write "that" instead of "whose"`. A `whose` that reads only roots, like `$params`, an alias, a part or a parent, is fine. `that` compares the number itself, so a name on its right that would be read against the focus, a `named by` key included, is written wrong in the same way: with subject `pr`, `sum of xs.n that equals k is 1` says `that k: "sum of" adds up numbers, which have no fields, so k can't be read from one: to read the subject's k, write "pr.k"`. When the subject's name would need double quotes, or the requirement has no subject, the message stops before `: to read`. `sum of xs.n that equals $params.m named by k is 1` says the same, naming `k`, and so does a `whose` with such a key, with the message above. A `that` with a written value or a root on its right is fine: `sum of xs.v that is at least 2 is 3`, `sum of xs.v that is at least $params.lo is 3`, and `pr.lo` in place of `lo`. `count of` is left alone, because its focus can be an object. A sum over no items is 0. Numbers are added as decimals, so `0.1 plus 0.2` is `0.3`.

**[sentence.derived.plus]** `<term> plus <term>` adds numbers. A term is a path, a number, a `count of` or a `sum of`. A `whose` ends the terms, so `count of x whose n is m plus k is t` reads one way: `m plus k` is the condition's right side, and nothing is added to the count. To add to a count that has a `whose`, put the `count of` last: `k plus count of x whose n is m is t`. On the right side of a phrase, a `count of` or `sum of` takes no `whose` at all, because `x is count of y whose a is 1 and b is 2` could be one assertion with two conditions or two assertions. Count on the left and compare on the right.

**[sentence.derived.elapsed]** `<unit> elapsed from <path> to <path>` is a number: the time from the first path to the second, in `seconds`, `minutes`, `hours`, `days` or `weeks`, which are 1, 60, 3600, 86400 and 604800 seconds. It's rounded down to 6 decimal places, so 36 hours is `1.5` days and one second is `0.000011` days, and every runtime prints the same digits. Each path is read as any other path in the sentence is, and `to` between them is a word of the grammar, so a field called `to` is written `.to`. Both values must be times as [time.format](semantics.md#compare_time) says, both RFC 3339 strings, both dates, which are whole days apart, or both numbers, read as seconds to the nearest microsecond. A number must be from -9000000000 to 9000000000, about the years 1684 to 2255, so a time in milliseconds fails instead of being read as seconds. Anything else, and one string with one number, fails as `unusable`, a missing path as `absent` and a `null` one as `null`, and the worst of the two wins, as for `is before`. If the second time is before the first there is no sensible number, so the check fails as `value`. Two equal times are 0. The phrases that follow are the ones [sentence.derived.compare](#derived-values) lists:

```yaml
within_limit: days elapsed from first_seen_ts to now_ts is less than $params.max_days named by severity
```

It's a number like a `count of`, so it goes where one does: at the start of an assertion, on its own line of a list under `assert` or after the `for` line, as a term of `plus`, as the right side of a phrase, in the `whose` of a `count of`, a `sum of` or an `every`, and before `is between`. In a `whose`, an item whose end is before its start has no number, so it's left out, as any item whose condition fails with `value` is. After `every` or `some` and in a `from` line, the spec doesn't say yet, see [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet). Months and years have no fixed length, so `months elapsed from` and `years elapsed from` don't read as this phrase.

**[sentence.derived.compare]** A derived value only goes with `is`, `equals`, `is not`, `does not equal`, `is ... within`, `equals ... within`, `is not ... within`, `does not equal ... within`, `is at least`, `is at most`, `is more than`, `is less than`, `is between` and `is not between`. `count of approvers is empty` is written wrong, and so is `days elapsed from a to b is empty`.

## The `for` line

**[sentence.for.line]** A check can have a `for` line before its `assert`. It holds one or two items separated by `, `, and each item is `every` or `some`, a path, an optional `whose` with `and`, and `as` an alias, or picks one item as [sentence.for.pick](#the-for-line) says:

```yaml
peer_approved:
  description: Someone other than the author approved every pull request
  for: every pull_requests as pr, some pr.approvers whose state is "APPROVED" as approver
  assert: approver.username does not equal pr.author
```

Items nest left to right, so a later one can use an earlier alias, as `pr.approvers` does. A third item is written wrong, because two is the one level of nesting Rego gives. A problem with the `for` line, its `whose` included, is listed under the check with `for: ` in front, like `for: doesn't parse` or `for: values of mixed types`.

**[sentence.for.scope]** In `assert` and in a later item, a bare first key is the subject's field and an item is reached by its alias. Inside an item's own `whose`, a bare key is that item's field. So in `for: some approvals whose role is "qa" as approval` with `assert: approval.approved_at is before started_at`, `role` is the approval's and `started_at` the subject's.

The first name on the left of a `whose` is the item's field even when an alias has the same name ([sentence.resolve.clause](#where-a-name-resolves)), because "deployments whose env is prod" can only mean the deployment's `env`. On the right side of a `whose`, and on the right side after a one-line `every` or `some`, a bare name that's an alias is the alias, and a field with that name is written with a dot: the item's in a `whose`, and the subject's after `every` or `some` ([sentence.resolve.dot](#where-a-name-resolves)). With `for: every environments as env, …`:

| sentence                                             | reads                                              |
| ---------------------------------------------------- | -------------------------------------------------- |
| `some deployments whose env is "prod"`               | the deployment's `env`                             |
| `some deployments whose environment equals env.name` | the deployment's `environment`, the alias's `name` |
| `every deployments.region does not equal env`        | each deployment's `region`, the alias `env`        |
| `every deployments.region does not equal .env`       | each deployment's `region`, the subject's `env`    |

**[sentence.for.alias]** An alias is a bare word that isn't `params`, `input` or a word of the grammar, like `every`, `as` or `empty`. For the rest of the check it shadows a field with the same name, the subject's or an item's, everywhere but on the left side of a `whose` ([sentence.for.scope](#the-for-line)). A dot in front, like `.env`, reads the field. The same alias on two items of the line is written wrong with `for: <x> is given twice`. An alias named like a subject, the check's own, a parent or any other in the policy, is written wrong with `<alias> can't be an alias: it's a subject's name`, and one named like a part of the check's own subject, of a parent or grandparent subject, or of a subject they narrow, with `<alias> can't be an alias: it's a part of <subject>`, naming the subject that declares the part. A name always means one thing, so nobody has to wonder whether it reads the subject or the alias, and a bare name never reads the parent when the item lacks the field. A bare word after `named by` that no `for` line gives is also written wrong, with `unknown alias <word>`.

**[sentence.for.fail]** Each item fails closed as a one-line `every` or `some` does: `some` over an empty list fails, `every` over one fails unless the item says `if any`, a missing or non-list path fails as `absent`, `null` or `unusable`, and an item a `whose` can't decide fails the try with its cause.

**[sentence.for.pick]** An item can start with a position instead of `every` or `some`, as [sentence.path.index](#paths) writes it, and then its alias stands for one item: `for: last of commits as last_commit`. An index in brackets doesn't pick, so `t[0] as i` is written wrong: write `first of t as i`. After the path and an optional `whose`, `sorted by` and a field counts the position in the order of that field instead of the list's:

```yaml
not_last_author:
  for: last of commits sorted by timestamp as last_commit, some approvers as approver
  assert: approver.username does not equal last_commit.author_username
```

`first of commits sorted by timestamp` is the earliest commit, `last of` the latest, and `item 2 from last of` the second latest. The field can hold numbers, RFC 3339 times or dates. `alphabetically` after the field orders strings instead, code point by code point as [sentence.phrase.alphabetical](#phrases) says, so `first of owners sorted by name alphabetically` is the first name and `last of` the last. There's no word for the reverse order, because `last of` and `item 2 from last of` count from the other end. The field is the item's, even when it's named like the subject, a parent subject or a part, so with a parent `s`, `sorted by s` sorts by each item's `s`. It can't start with `$params`, `$input` or a position, and brackets after it pick a position in the field, as in `sorted by ts[0]`. A field with the same name as a `for` alias is written with a dot, `sorted by .c`, and without one it's written wrong, with `"sorted by" reads a field of the item, not c: write ".c"`, so that it can't be read as the alias. `sorted by` after `every` or `some` is written wrong, since they read every item, and so is `, if any,` with a position, since an empty list has nothing to pick. A field of the picked item is read through its alias, `last_commit.author_username`. SDLC-CTRL-0007 needs it: the approver can't be whoever pushed the last commit, though they may have pushed earlier ones while pairing. When the picked item is the second, its `whose` can read the first item's alias, and the pick is made again for each item of the first list: with `every xs as p, first of ys whose k is p.k as q`, each `p` gets the first `y` whose `k` is its own. `sorted` is the word spreadsheets use, so control owners know it, and no field in the corpus has that name. `latest` and `earliest` could come later as shorter words for times, if control owners ask for them.

**[sentence.for.comma]** The `, ` between items can't be confused with the `, ` between values, because the next item starts with `every`, `some` or a position and a value can't. The tokenizer reads `for: some approvals whose role is one of "qa", "dev" as approval, every commits as commit` one way.

**[sentence.for.assert]** A `for` line can have several assertions under `assert`, as [sentence.assert.list](#the-shape-of-a-sentence) says. sdlc-policies 0007's peer approval needs that: an approver who approved, isn't the author and approved after every commit.

## The grammar

**[sentence.grammar]** [`sentences.abnf`](sentences.abnf) is the grammar, in ABNF as RFC 5234 writes it. It says which strings are a check (`check`), a `for` line (`for-line`), a `from` line (`from-line`), and an example's `when` line (`when-line`) and `for` line (`example-for-line`, see [when.for](#examples)), and it's what an implementation parses. The phrases below say what each form means. When the two disagree, the grammar is the syntax and the phrase is wrong.

Some rules can't be said in ABNF, so they're here:

- A bare first key is never a word of the grammar, see [sentence.words](#words-a-field-cant-be-called). A `for` alias isn't one either, nor `params` or `input`. The subject's name is a bare key like any other, so the grammar can't tell it from a field, and [sentence.path.subject](#paths) says what follows it.
- Which bare first key is a subject's field, an item's field, a `for` alias or a subject's name depends on where the sentence is, see [sentence.path.start](#paths), [sentence.for.scope](#the-for-line) and [sentence.subject.own](#subjects).
- A `for` line has two items at most, see [sentence.for.line](#the-for-line).
- `is`, `equals` and `is equal to` read the same, as do `is one of` and `is in`, and the report picks the spelling, see [sentence.print.canonical](#printing-the-sentence).
- A run of spaces between two words reads as one, and a list of values can be written with or without a space after each comma. The report prints one space and `, `.

**[sentence.ends]** Whitespace at either end of a sentence, a `for` line, a `from` line, or the path of an `identified_by` or a part, is dropped before it's read, so a YAML block like `assert: |`, which ends in a newline, reads as the sentence it holds. Whitespace is every character Unicode gives the `White_Space` property: tab, line feed, vertical tab, form feed, carriage return and space (U+0009 to U+000D and U+0020), next line (U+0085), no-break space (U+00A0), ogham space mark (U+1680), the spaces from en quad to hair space (U+2000 to U+200A), line separator (U+2028), paragraph separator (U+2029), narrow no-break space (U+202F), medium mathematical space (U+205F) and ideographic space (U+3000). A byte order mark (U+FEFF) and a zero-width space (U+200B) aren't whitespace, so a sentence that starts with one doesn't read. Inside a sentence only spaces separate words, so `x\tis 1`, with a tab after `x`, doesn't read either.
- The bounds of `is between` are in order, a string in `matches` is a valid regular expression, and a `for` alias is given once, or the sentence is written wrong.

A grammar word only needs quoting or a dot when it's the first key, so `a`, `an`, `in`, `on` and `of` cost nothing in ordinary paths.

## Phrases

Each phrase is a plain pattern: fixed words with gaps. One line is one form, and a negated form is a line of its own. An implementation matches them its own way. In Rego that's one regular expression per line, matched with `regex.find_all_string_submatch_n`, as `ergo.rego` does. No library or notation is needed.

The gaps:

| gap                | holds                                                                                                          |
| ------------------ | -------------------------------------------------------------------------------------------------------------- |
| `<path>`           | a path. On the left of a comparison, also a `count of`, a `sum of` or terms joined with `plus`                 |
| `<value>`          | one value: text in quotes, a number, `true`, `false` or `null`                                                 |
| `<values>`         | one or more values separated by `, `                                                                           |
| `<value or field>` | a value, or a path, or terms joined with `plus`. See [sentence.value.path](#values) for how to tell them apart |
| `<list>`           | values separated by `, `, or a path to a list                                                                  |
| `<number>`         | a number                                                                                                       |
| `<type>`           | `list`, `string`, `number`, `boolean` or `object`                                                              |

"Missing", "`null`" and "wrong type" say what a check does when a value it reads is in that state. Everything a phrase reads fails that way, the path on the right and any reference included. Every failure that isn't `value` makes a filter fail the requirement instead of ruling the subject out.

**[sentence.phrase.is]**
```
<path> is <value>
<path> equals <field>
<path> is not <value>
<path> does not equal <field>
```

The field equals, or doesn't equal, what's on the right, as [value.equal](semantics.md#values) says. `is not null` is written wrong, with `"is not null" is written "exists"`, because it could only fail: a field that's there and isn't `null` is a different type from `null`. `is`, `equals` and `is equal to` mean the same, and so do `is not` and `does not equal`. The report prints `is` and `is not` before a value, and `equals` and `does not equal` before a field, so a field on the right side shows as one: `environment is "prod"`, `subject_digest equals fingerprint`, `approver.username does not equal author`. Missing: `absent`. `null`: passes `is null`, otherwise fails as `null`. Wrong type: `unusable`, whatever is on the right, so a `whose` can't rule a subject out on a field of the wrong type. `is null` on a field that's there fails as `value`, because nothing else has the type of `null`.

**[sentence.phrase.within]**
```
<path> is <value> within <number>
<path> equals <field> within <number>
<path> is not <value> within <number>
<path> does not equal <field> within <number>
```

Two numbers at most that far apart, or, with `is not` and `does not equal`, more than that far apart. The gap is worked out exactly on the decimals, at any number of digits, so `0.3` and `0.1` are within `0.2`, and `1234567890.1209567990` and `1234567889.1209567890` aren't within `1`, as [value.number](semantics.md#values) says. An implementation that can't compare the numbers exactly fails the check as `unusable`, as [Values](semantics.md#values) says. `ergo.rego` and the Rust engine do when the exponents of the two sides and the number after `within` are more than 4096 apart, counted on the value, so `1e5000` and `1` within `1` fails as `unusable`. The number is 0 or more. A value before `within` that isn't a number is written wrong, with `"within" only compares numbers`, because the check could only fail. Missing: `absent`. `null`: `null`. Wrong type: `unusable`, for both forms, so `is not 3 within 1` never passes on a string or on a field that isn't there.

**[sentence.phrase.ignoring]**
```
<path> is <value> ignoring case
<path> equals <field> ignoring surrounding spaces
<path> is not one of <values> ignoring case and surrounding spaces
<path> is in <path> ignoring case
```

`is`, `equals`, `is equal to`, `is not`, `does not equal`, `is one of`, `is not one of`, `is in` and `is not in` can end with `ignoring case`, `ignoring surrounding spaces` or `ignoring case and surrounding spaces`, in that order only, and compare text as [text.ignoring](semantics.md#text-ignoring-case-and-surrounding-spaces) says. The values can be written out or read from a path, like `type is in $params.states ignoring case` or `type is one of states ignoring case`. For now that path is written with one step at most, where each name, key, position and `named by` step counts, `it` and a part's name included, and `$input` and `$params` don't. So `x is in $params.states ignoring case`, `x is in states ignoring case` and `x is in $input[0] ignoring case` read, and `x is in pl.name ignoring case`, `x is in xs[0] ignoring case`, `x is in it.x ignoring case` and `x is in $input.cs named by k ignoring case` are written wrong, with `"is in" can't take "ignoring case" yet`, or `"is not in" can't take "ignoring case" yet` for the `not` forms, because the report prints both as `is in`. This depends only on what is written, never on the input. `ignoring surrounding spaces and case` is written wrong, with `"ignoring surrounding spaces and case" is written "ignoring case and surrounding spaces"`. Another phrase with the words, like `is at least`, `matches`, `is between`, `is before`, `is empty`, `exists`, `is a string` or `is 1 within 2`, is written wrong, with `"is at least" can't take "ignoring case"` or `"within" can't take "ignoring case"`. A written value that isn't text is written wrong, with `"ignoring case" takes text`, because the check could only fail, and so is a `plus`, `count of` or `sum of` on the right, with `"ignoring case" can't take a "count of", a "sum of" or a "plus"`, and a `count of`, `sum of` or `plus` on the left, with `"ignoring case" can't follow a "count of", a "sum of" or a "plus"`. `contains`, `starts with`, `ends with` and `is alphabetically ...` don't take the words yet, so a sentence that ends with them after one of those doesn't read. The report prints the words after the phrase: `status is one of "in progress", "done" ignoring case and surrounding spaces`. Missing: `absent`. `null`: `null`. Wrong type: `unusable`, on either side.

**[sentence.phrase.one_of]**
```
<path> is one of <values>
<path> is not one of <values>
<path> is in <path>
<path> is not in <path>
```

The field equals one of the values, or none of them. `is one of` and `is in` mean the same, and so do their negated forms, so either can take written values or a path. The report prints `is one of` before written values and `is in` before a path, usually `$params`: `type is one of "development", "test"`, `author is in $params.external_contributors`. Missing: `absent`. `null`: `null`, even when the values include `null`. Wrong type: `unusable`, for both. The values have one type, leaving `null` aside, so values of more than one type are written wrong, with `values of mixed types`, and a list read from a path whose values have more than one type fails as `unusable`. An empty list can't be written. A list read from a path that isn't a list fails as `unusable`, and an empty one fails `is in` as `value` and passes `is not in`.

**[sentence.phrase.exists]**
```
<path> exists
<path> does not exist
```

These are [`present`](semantics.md#present) and [`missing`](semantics.md#missing), and fail as those rules say. Mostly, a field that's missing or `null` fails `exists` with `value` and passes `does not exist`, and any value that's there passes `exists`, whatever its type. A path into params that weren't given fails both as `absent`, and a parent that can't hold the field fails both with the cause the path gives, like `unusable`.

**[sentence.phrase.empty]**
```
<path> is empty
<path> is not empty
```

`is empty` passes on `[]` and `""`. `is not empty` passes on a list with an item or a string with a character. Missing: `absent`. `null`: `null`. Wrong type, a number, a boolean or an object: `unusable`. It reads into `empty_string_or_list` (see [semantics.md](semantics.md#empty_string_or_list-and-not_empty_string_or_list)), which takes both types. When the type matters, say it with [sentence.phrase.type](#phrases): `is a non-empty string`, or `is a list` as a second check.

**[sentence.phrase.type]**
```
<path> is a <type>
<path> is an <type>
<path> is a non-empty string
<path> is not a <type>
<path> is not an <type>
<path> is not a non-empty string
```

The field has that JSON type, or, after `is not`, has another one. Either article is accepted, and the report prints `an` before `object` and `a` before the rest. `is a non-empty string` reads into [`non_empty_string`](semantics.md#non_empty_string): a string with at least one character. `is not a <type>` reads into [`lacks_type`](semantics.md#lacks_type) and `is not a non-empty string` into [`not_non_empty_string`](semantics.md#not_non_empty_string), which passes on `""` and on any other value that isn't a string with a character in it. Missing: `absent`. `null`: `null`, for both forms, so `x is not a string` doesn't pass on a field that isn't there or is `null`. Wrong type: `value`, because checking the type is the phrase's job.

**[sentence.phrase.contains]**
```
<path> contains <value or field>
<path> does not contain <value or field>
```

The field is a list that holds the value, or doesn't. The value is one value and a path to it never walks a list, so a list it reads is looked for as one item: `pairs contains pair` passes when `pair` is `["a", "b"]` and `pairs` holds `["a", "b"]` ([contains.value](semantics.md#includes-and-excludes)). To look for each value of a list, write `contains all of`, `contains some of` or `contains none of`. Missing: `absent`. `null`: `null`. Not a list: `unusable`. Wrong type: `unusable`, when the list's items and the value have more than one type, leaving `null` aside, so `labels contains 1` on `["1"]` can't rule a subject out. `does not contain` passes on an empty list.

**[sentence.phrase.contains_all]**
```
<path> contains all of <list>
<path> contains none of <list>
<path> contains some of <list>
<path> does not contain all of <list>
```

The field is a list that holds every value, or none of them, or at least one of them, or lacks at least one of them. `contains some of` is the opposite of `contains none of`, and `does not contain all of` of `contains all of`, but each fails as the others do, so a missing, `null` or wrong-typed field never passes one by being the opposite of another. Missing, `null`, not a list and wrong type as `contains`. Values of more than one type are written wrong, with `values of mixed types`, and a list read from a path whose values have more than one type fails as `unusable`. An empty list written in the sentence can't be written, and one read from a path fails as `unusable`, because it would pass every list. `contains "a", "b"` on its own is written wrong, because it could mean all of them or any of them, so a list always takes `all of`, `none of` or `some of`.

**[sentence.phrase.matches]**
```
<path> matches <list>
<path> does not match <list>
```

The field is a string that matches at least one of the regular expressions, or none of them. They aren't anchored. Missing: `absent`. `null`: `null`. Not a string: `unusable`. A pattern that isn't a valid regular expression is written wrong when it's in the sentence, with `invalid pattern <pattern>`, and fails as `unusable` when it's read from a path.

**[sentence.phrase.field]** The thing after `is one of`, `is in`, `contains`, `does not contain`, `contains all of`, `contains none of`, `contains some of`, `does not contain all of`, `matches` and `does not match` can be a field as well as written values or a `$params` or `$input` path: `files contains all of gap_files`, `tested_by is in reviewers`, `$input.artifact.developers does not contain tested_by`. A field here is read like any field on the right of `is at least`: from the subject, from a name of a `for` line, or from the item in a one-line `every` or `some` and in a `whose`. The row's `passed` and `cause` are what the same sentence gives with the list read from `$params` holding the same value, whatever that value and the field are, and [compare.list](semantics.md#compare) says how. The field is read for each row, so it's in the row's `inputs` after the left side, as the right side of a `compare` is, and not in `$refs`.

**[sentence.operand.followed_by]**
```
<path> is <piece> followed by <piece>
<path> starts with <piece> followed by <piece> followed by <piece>
```

Text can be joined from pieces on the right side. A piece is a written string or a field, and `followed by` goes between two of them, as many times as needed: `rego.version is tag.version followed by "-dev"` and `rego.spec is "v" followed by tag.version`. The pieces are joined in the order written, with nothing between them, and the sentence asks what the phrase asks of the joined text, so `x is "a" followed by y` equals the string `"a"` and the value of `y` put together. A right side of one piece is what it was, and there is no `preceded by`, because `"v" followed by x` says it already. The phrases that take it are `is`, `equals`, `is not`, `does not equal`, `starts with`, `ends with`, `does not start with`, `does not end with`, `contains`, `does not contain`, `is alphabetically before`, `is alphabetically after`, `is alphabetically on or before` and `is alphabetically on or after`. A written piece that isn't a string is written wrong, with `"followed by" takes text`, because the check could only fail. After `within`, the order phrases and the time phrases it is written wrong, with `"within" can't take "followed by"` or `"<phrase>" can't take "followed by"`, and after a `count of`, a `sum of`, a `plus` or an elapsed time with `"followed by" can't follow a "count of", a "sum of" or a "plus"`. A piece can't hold a `plus` or a `count of`, which is written wrong with `"followed by" can't take a "count of", a "sum of" or a "plus"`. Where `plus` isn't run yet, after `every` or `some`, in a `whose` and in a `from` line, `followed by` is written wrong with `"followed by" isn't supported yet after "every" or "some", or in a "whose"`. It runs in an assertion and in an assertion under a `for` line, where a piece can be the alias. Text that spells the words, like `"a followed by b"`, is one string. What each piece reads is in [compare.join](semantics.md#compare). Every piece is in the row's `inputs` after the left side, in order, and the joined text isn't, as the written pieces aren't. The report prints it as written: `rego.spec is "v" followed by tag.version`.

**[sentence.phrase.starts]**
```
<path> starts with <value or field>
<path> ends with <value or field>
<path> does not start with <value or field>
<path> does not end with <value or field>
```

New, and unused in the corpus. Both sides are strings, and a written value that isn't one is written wrong, with `"starts with" takes text`, because the check could only fail. Missing: `absent`. `null`: `null`. Not a string: `unusable`. The negative forms fail the same way, so `x does not start with "a"` doesn't pass on a number or on a field that isn't there, and fails with `value` only when `x` is a string that starts with it.

**[sentence.phrase.order]**
```
<path> is at least <value or field>
<path> is at most <value or field>
<path> is more than <value or field>
<path> is less than <value or field>
```

Both sides are numbers. Two strings fail as `unusable`, even when they hold numbers, because `"9"` would come after `"80"` as text: [sentence.phrase.alphabetical](#phrases) compares text, and [sentence.phrase.time](#phrases) compares times. A written value that isn't a number is written wrong, with `"is at least" takes a number`, because the check could only fail. Missing: `absent`. `null`: `null`. Anything else: `unusable`.

**[sentence.phrase.alphabetical]**
```
<path> is alphabetically before <value or field>
<path> is alphabetically after <value or field>
<path> is alphabetically on or before <value or field>
<path> is alphabetically on or after <value or field>
```

New, and unused in the corpus. Both sides are strings, compared code point by code point, so every uppercase letter comes before every lowercase one: `"Zoe"` is alphabetically before `"adam"`. A string isn't alphabetically before or after itself, and it is on or before and on or after itself. A written value that isn't a string is written wrong, with `"is alphabetically before" takes text`. Missing: `absent`. `null`: `null`. Not a string: `unusable`. A locale's order, where `"adam"` comes first, isn't the same in every runtime, so it isn't offered.

**[sentence.phrase.between]**
```
<path> is between <value> and <value>
<path> is not between <value> and <value>
```

A number from the first to the second, both included. The bounds are numbers, and the first isn't above the second, or it's written wrong. `is not between` passes on a number below the first or above the second. Missing: `absent`. `null`: `null`. Not a number: `unusable`, for both. After a `count of`, a `sum of`, a `plus` or an elapsed time, it reads the number they work out, as [tally.between](semantics.md#counts-and-sums-in-sentences) says. Its `and` belongs to `between`, so `whose qty is between 1 and 5 and kind is "a"` has two conditions. An implementation that splits `whose` on ` and ` has to skip the one after `between <value>`.

**[sentence.phrase.time]**
```
<path> is before <value or field>
<path> is after <value or field>
<path> is on or after <value or field>
<path> is on or before <value or field>
```

Both sides are timestamps in the same format, both RFC 3339 strings, both dates like `"2026-10-01"` or both numbers, as [`compare_time`](semantics.md#compare_time) does. A date and an RFC 3339 string fail as `unusable`, because a date doesn't say in which time zone it starts. A timestamp that isn't RFC 3339 fails the check rather than being compared as text. Missing: `absent`. `null`: `null`. Wrong type or format: `unusable`. A written value that isn't a time as [time.format](semantics.md#compare_time) says, like `"yesterday"` or `null`, is written wrong, with `"is before" takes a time or a number`, because the check could only fail. `is on or after` replaces `is not before`, a double negative the corpus used six times.

**[sentence.phrase.aliases]**
```
<path> is equal to <value or field>
```

Read as `is` or `equals`, and printed as one of them. With it in the grammar, every sentence in the corpus still has exactly one reading.

**[sentence.derived.fail]** `count of` and `sum of` over a list that's missing, `null` or not a list fail as `absent`, `null` or `unusable`. A number to add that's missing fails as `absent`, `null` as `null`, and anything else that isn't a number as `unusable`. `every` and `some` fail the same way on the list they walk.

## Written wrong

**[sentence.written_wrong.slot]** A sentence that doesn't parse is written wrong, as any check that can't be read into the model is (see [written_wrong](semantics.md#the-model-of-a-check)). `$well_formed` lists it, and the requirement gets no other row. Because the grammar is flat, the message can name the slot, what it expected and the column:

| sentence                                                 | `$well_formed` says                                                             |
| -------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `environment is "prod`                                   | `unclosed quote at column 16`                                                   |
| `every commits.signed`                                   | `nothing after the path at column 21: expected a phrase, like "is" or "exists"` |
| `sum of stages.usd equals total within`                  | `"within" needs a number after it`                                              |
| `some approvers, if any, is not empty`                   | `"if any" can't go with "some"`                                                 |
| `every pull_requests some approvers.state is "APPROVED"` | `two quantifiers in one sentence: put them on a for line`                       |
| `x is at least 1e400`                                    | `number out of range: 1e400`                                                    |
| `l equals 1234567890.1209567890`                         | `number with more than 15 significant digits: 1234567890.1209567890`            |
| `items[9007199254740992] does not exist`                 | `9007199254740992 can't be a list position`                                     |

**[sentence.written_wrong.self]** A sentence that compares a path with itself is written wrong, because it could only pass or only fail. That's `is`, `equals`, `is not` or `does not equal` a field, with or without `within`, the order and time phrases, `starts with`, `ends with`, `does not start with`, `does not end with` and the alphabetical phrases, when the field on the right is read from the same place as the path:

- the same path, in an assertion or a `whose`, like `x is at least x` or `whose type equals type`

After `every` or `some`, the right side resolves from the subject ([sentence.resolve.root](#where-a-name-resolves)), so `every conditions.type equals type` compares each condition's `type` with the subject's, and isn't written wrong, and neither is `every conditions.type equals .type`.

The sentence lists this problem when it has no other, or when its other problems are all `unknown name $<word>`, like `x is x and y is $foo`. With any other problem, this one is left out.

Most often the writer meant the subject's field. In a `whose` the message says how to read it, with the subject's name followed by the whole path: `to read the subject's m.b, write "pr.m.b"`. It says the same after `every`, `some`, `count of` and `sum of`, in an `any_of` option and on a `for` item. When the subject's name would need double quotes, like `my pr` or `empty`, or the requirement has no subject, there's no way to write it, so the message ends after `because in a "whose" it's read from the item`. In a `from` line's conditions it says `whose: x is compared with itself` and nothing more:

| sentence                                                   | `$well_formed` says                                                                                                            |
| ---------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `x is at least x`                                          | `x is compared with itself`                                                                                                    |
| `for: some conditions whose type equals type as condition` | `for: type is compared with itself, because in a "whose" it's read from the item: to read the subject's type, write "pr.type"` |
| `count of xs whose x equals x is 2`                        | `x is compared with itself, because in a "whose" it's read from the item: to read the subject's x, write "pr.x"`               |
| `count of xs whose x equals x is 2`, subject `my pr`       | `x is compared with itself, because in a "whose" it's read from the item`                                                      |

`contains`, `is in` and a right side with `plus` can go either way, so they're left alone.

`environment is prod` and `approved_by is empy` parse, as comparisons with a field called `prod` or `empy`, unless the subject has no such field. That's the one mistake the grammar can't catch, so the message for a missing field in an `is` argument should suggest quotes.

**[written_wrong.row]** A check [written wrong](semantics.md#the-model-of-a-check) makes the `$well_formed` row list it in its `inputs`, after `count(checks)` and `require`, in three groups: the requirement's own fields first, then the fields of its subjects, named `subjects.<subject>.<field>` like `subjects.deployment.from`, then its checks, named `checks.<name>`. Each group is sorted by name as the report writes it, quotes and escapes included, by code point, with the list of what's wrong, sorted. An `ergo_spec`, `description` or `meta` of the policy that's written wrong, and each top-level field the policy doesn't take ([policy.unknown_fields](#policies)), come last, named `policy ergo_spec`, `policy description`, `policy meta` or `policy` and the field's name, like `policy test`, and sorted by name, in words and not as a path, because a name that starts with `$` is one a check can read.

**[written_wrong.quotes]** A problem SHOULD put in double quotes each word of the grammar it names and each example of what to write, like `expected a phrase, like "is" or "exists"`. So an `identified_by` written wrong says `identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`, and `some approvers, if any, is not empty` says `"if any" can't go with "some"`.

**[written_wrong.what_to_write]** A problem that says a field is missing, empty or not an object SHOULD go on to say what to write there. An example, in quotes, comes only from the policy or the engine, like a subject's name or the spec version, or shows only the shape of what to write, like "build.number" for a path. So a requirement with no `checks` says `checks: missing: write at least one check, a name and then a sentence`, and a subject written `loan: loans` says `subjects.loan: not an object: write "from" and "identified_by" under it, like "from: loans"`, with the text written put back as a `from` line, in double quotes and escaped as [message.print](semantics.md#messages) escapes text, never cut. When the subject is a number, a boolean or a list, the problem ends before `, like`.

**[written_wrong.subject]** A requirement whose `subject` isn't in `subjects` lists `subject` with `not in subjects`, then what to write: `write "loan", or define "load" under subjects` for `subject: load` when the policy defines `loan` alone, `write one of "borrower" or "loan", or define "load" under subjects` when it defines two, with `, ` between all but the last two names, and `define "load" under subjects` when it defines none. It names every subject the policy defines, sorted by name by code point as [written_wrong.row](#written-wrong) sorts, and puts each name in double quotes, escaped as [message.print](semantics.md#messages) escapes text and never cut, so the right one is there however far it is from what was written.

## Printing the sentence

**[sentence.print.canonical]** The report's `expression` is the sentence printed from its parse in one spelling: single spaces, `is` and `is not` before a value and `equals` and `does not equal` before a field, `is one of` before written values and `is in` before a path, no alias, a string in single quotes when it holds a backslash but no single quote, no two backslashes in a row, no backslash at the end and no control character, and in double quotes with JSON escapes otherwise, a dot in front of a field only where [sentence.path.argument](#paths) needs one or where an alias has the same name, and the same where the name of another subject of the policy starts a `from` line written with a dot, like `.artifact.p` (the line without the dot is a child subject of `artifact`), numbers in their plain form ([sentence.print.numbers](#printing-the-sentence)), and values separated by `, `. Parsing the printed sentence reads the same check.

**[sentence.print.order]** `whose` conditions and assertions joined with `and` print in the order the author wrote them. The report stays byte for byte the same when the same policy runs again on the same input. That rule is for the same policy, not for two policies that mean the same: `A and B` and `B and A` print differently, because the order changes neither what passes nor the cause, and sorting would have to reach `assert` lists too, and could never reach `for` items, whose order is their nesting. A row's `inputs` stay sorted by name, because they're values that were read, not a sentence.

**[sentence.print.same]** For a sentence written that way, the printed form is byte for byte what the author wrote. Every line in the corpus prints back unchanged, the regular expression `entry does not match '^[A-Za-z0-9._-]+\s*(>=|<=|~=|!=|<|>)'` included, because its single quotes are the canonical spelling.

**[sentence.print.numbers]** A number prints as its exact value in decimal, with every digit, no exponent, no zero at the end of a fraction and no `.` when it's whole. A `-` is only printed for a value below zero. So `1e-7` prints `0.0000001`, `0.10e1` and `1.0` print `1`, `-1.2500E+2` prints `-125`, `-0` prints `0`, and `900719925474099` stays as written.

**[sentence.print.written_wrong]** A check that isn't a string or an object, or whose `assert`, `any_of`, `for` line or sentences are [written wrong](#written-wrong), still has an `expression`. It's printed from what was written instead of from a parse, so the reader sees the mistake. Each sentence and the `for` line are printed as written, with the whitespace at either end dropped ([sentence.ends](#the-grammar)), in the shape a check written right has: `for <line>: ` in front, lines joined with ` and `, and an `any_of` as [sentence.any_of.expression](#the-shape-of-a-sentence) says. A `description` or `meta` written wrong doesn't change it, so a check that's right apart from those prints from its parse. What can't be printed that way is written in angle brackets:

- a check that's neither a string nor an object: `<invalid check>`
- an object with neither `assert` nor `any_of`: `<missing assert>`, without its `for` line
- a line of `assert` that isn't a string: `<invalid assert>`, in the line's place
- an `any_of` that isn't an object: `<invalid any_of>`, and an empty one: `one of: <empty options>`
- an option that's an empty list: `<name>(<empty option>)`, and an option that isn't a string or a list of strings: `<name>(<invalid option>)`

A `for` that isn't a string, or that sits next to `any_of`, is left out, and an empty `assert` list prints as `""`. So `{"for": " every  xs ", "assert": [" x  is ", 3]}` prints `for every  xs: x  is and <invalid assert>`. One case is [still open](OPEN.md#where-ergorego-and-the-rust-engine-differ): sentences that read next to a field the check doesn't take or a `for` that isn't a string.

## Naming a path

A row's `inputs`, a ref's entry in `$refs`, an input of an entry in `failures` and a path in an `expression` name the paths they read the way a sentence writes them (see [Paths](#paths)). A name made of keys, positions and `named by` one key, starting at the subject, `$params` or `$input`, can be pasted into a sentence. The `[]` of a list's items has no sentence spelling yet, so a name with it can't. The names `$well_formed` gives the policy's own fields, like `checks.c` or `subjects.deployment.from`, follow [written_wrong.row](#written-wrong) instead.

**[name.keys]** Keys are joined with `.`. A key is written as it is when it starts with an ASCII letter or `_` and the rest is ASCII letters, digits, `_` or `-`, and in double quotes otherwise, so a key with a `$` in it is quoted, like `"$schema".x` or `x."$b"`. A first key that's a word of the sentence grammar (see [sentence.words](#words-a-field-cant-be-called)) has a `.` in front, like `.empty` or `.a`, and so does a field called like the subject, like `.region` (see [sentence.path.subject](#paths)). The subject itself is named by its name, and a name that starts at it follows the rules below as a field's does, so with subject `region`, `first of region` is `item 1 of region`, as `first of xs` is `item 1 of xs`. A path that starts at the input or the params starts with `$input` or `$params`, and one that starts at an alias keeps it, like `pr.author`.

**[name.dot]** Where a check, a `for` line or the `whose` of a `from` line reads the item's own field and the field is named like the subject, a parent subject, a part of the subject or an alias of a `for` line, the name has a `.` in front of the path, like `.s`, `.art.k`, `.cov.pct`, or `."$x".k` for a parent called `$x`, so it isn't taken for the subject, the parent, the part or the alias that `s`, `art.k` or `cov.pct` would read. That holds in a row's `inputs`, in its message, in the `item` and `path` of its `failed_items`, and in the `from` the report gives for the subject. It holds whether the line wrote the `.` or, on the left of a `whose`, left it out, because that side reads the item's own field anyway, but a `from` the report gives is written as it was, so there only a `.` that was written stays. A position goes after the dot: `item 1 of .art.xs`, for `.art.xs[0]`, `item 1 of .art.xs` or `first of .art.xs`. The name of the list a `count of` or `sum of` reads, and of a list a walk names with `[]`, keeps the dot too, like `.art.xs[]`. A path to a field that no subject, parent, part or alias is called has none, and neither has the read of the subject, the parent, the part or the alias itself. A name that a subject declares as a part but that is refused, like `cov` in a child subject when its parent has a part `cov`, or a part whose value isn't a path, still counts as one, so a `.cov` written in that subject's `whose` or checks is printed with its dot. A part of the parent alone doesn't: in a child with no part of its own, `.cov` is printed `cov`. The failed items nested in the failed assertions of a `for` line keep the dot as well. A check whose `for` isn't a string is printed as it was written, with the dots it had.

**[name.index]** An index at the end of a path is written `item <n> of <path>`, counting from 1, so `["xs", 1]` is `item 2 of xs`, and so is a position in a list check's `failures` whose path is empty: `item 2 of xss[]`. An index with more steps after it, or with nothing before it, is written in brackets, counting from 0: `xs[1].k`, `[0]`. For a subject that is a list, `it` is the thing before, so an item of it is `item 1 of it`.

**[name.ref_step]** A ref step whose ref reads one string key of the input or the params is written ` named by $params.key`, like `obj named by $params.k.v`. Any other ref step, and one that starts the path, is written in brackets, like `k[$params.a.b]` or `[$params.key]`.

**[name.part]** A path that starts with a part's alias is named with the alias, and the steps the alias stands for aren't named, so the full path `compliance_status.attestations_statuses.coverage-verification.attestation_data.hunks_total` is `coverage.attestation_data.hunks_total` when it was written with the alias. A path read through a child subject's parent, like `artifact.pr_attestation.approvers`, is named the same way, and a list the alias stands for is `coverage[]` when it's walked. A path written in full is named in full, whether or not a part stands for it. A position is never hidden: when a walk (`every`, `some`, `count of`, `sum of`, a `for` line) goes through a list inside a part's path, not at its end, every name from that walk uses the full path, like `pull_requests[2].reviews[0].state` for a part `reviews` that stands for `pull_requests.reviews`. Only the names differ: a row's `expression`, `inputs` and the paths of its `failed_items` use the alias, and the values in them are the same.

## Expressions

Each check's definition in the report has an `expression` that says what it checks.

## Checks Ergo adds

**[added.text]** The checks Ergo adds have these descriptions and expressions, where `<type>` is the name of the requirement's subject, and `<from>` is the name of the subject's `from`, or `$input` when it has no steps. When `from` starts with a position on the input, `<from>` starts at `$input`, like `item 1 of $input` for `$input[0]` or `every $input[1].commits`. A `from` that starts at the input with a `named by` step, like `every $input named by $params.k`, is `<from>` as written, whatever steps follow: `count(matching(every $input named by $params.k)) >= 1`, `every $input named by $params.k named by $params.j`, `every $input named by $params.k.x` and `item 1 of $input named by $params.k` for `$input named by $params.k[0]`. For a subject that goes on into another subject, `<from>` is its `from` as written, starting with that subject's name: `artifact.pull_requests`, or, read from a part of it, `artifact.pr_attestation.pull_requests`.

| Check                  | Description                                                                                                             | Expression                                                                                                                                      |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `$well_formed`         | `The requirement is written correctly`                                                                                  | `count(problems) == 0`                                                                                                                          |
| `$min_subjects`        | `The in-scope <type> count is at least <n>`, or with `min_subjects: 0`, `The <type> list can be read`                   | `count(matching(<from>)) >= <n>`, or `<from> can be read`                                                                                       |
| `$unique_ids`          | `Every <type> has a unique id`                                                                                          | `count(missing(ids(<from>))) + count(repeated(ids(<from>))) == 0`                                                                               |
| `$unique_ancestor_ids` | `Every <ancestor> has a unique id` for each ancestor, outermost first, joined with ` and `, and `every` after the first | `count(missing(ids(<ancestor's from>))) + count(repeated(ids(<ancestor's from>))) == 0` for each ancestor, outermost first, joined with ` and ` |
| `$applies`             | `The <type> is in scope`                                                                                                | the `from` line's filters in the order written, joined with ` and `                                                                             |

**[added.inputs]** `$min_subjects` names its input `in-scope <type> count`, `$unique_ids` names its input `repeated <type> ids`, and `$unique_ancestor_ids` names its input `repeated <ancestor> ids`, where `<ancestor>` is the subject's parent or grandparent, outermost first ([unique_ids.ancestors](semantics.md#requirements)). `$well_formed` names its first two `count(checks)` and `require`, and when `require` is written wrong, its value is `["neither every nor some"]`. A field Ergo doesn't know is listed with `["unknown field"]`, and `checks: {}` with `empty: write at least one check, a name and then a sentence`. A requirement without a `subject` has `subject` with `missing: write the name of a subject`, followed by `, like` and the policy's first subject by name, in quotes, when it defines one, and one whose `subject` isn't in `subjects` has the problem [written_wrong.subject](#written-wrong) gives.

**[added.causes]** The `causes` of a requirement entry is a list of `{"cause": <cause>, "rows": <number>}`, as in `[{"cause": "value", "rows": 2}]`.

## Examples

Experimental. A policy can carry examples: inputs, each with the outcome its report must have. Each engine's own tool runs them, like `ergo test` in the [CLI](../CLI.md), which also shows outcomes written in YAML. What an outcome means, what each change of a `when` line makes and how the outcome is checked on it, is in [semantics.md](semantics.md#examples).

Apart from [examples.ignored](#examples), the rules here are runner rules ([README.md](README.md#two-kinds-of-rules)): a tool that runs examples follows them, and an engine that only builds reports doesn't need them.

**[examples.shape]** Everything for testing sits under one top-level field, `tests`, an object. It MUST have no field but these:

- `examples`, a list of examples.
- `params`, the params every example runs with.
- `inputs`, an object that maps a name to an input, so each name is unique and their order doesn't count.
- `values`, an object that maps a name to any value, for a `when` line to name ([when.value](#examples)).

Each example is an object, and MUST have no field but these:

- `name`, any non-empty text, unique among the examples.
- `description`, optional, text for people.
- `meta`, optional, an object or `null`, that Ergo never reads.
- `input`, and optional `params`, as [examples.input](#examples) says.
- `outcome`, as [outcome.lines](#examples) says.
- `when`, optional, a line or a list of lines ([when.line](#examples)), and `for`, an optional line next to it ([when.for](#examples)).

**[examples.input]** An `input` written as text is the name of an input in `tests.inputs`, and the example MUST run on that input whole, with nothing merged into it. Any other `input`, an object, a list, a number, a boolean or `null`, is the input itself. So an input that is text needs a name under `tests.inputs`. An example's own `params`, any value, MUST replace `tests.params` completely, with no merge, and with neither the example runs with `{}`.

**[examples.refused]** A runner MUST refuse a policy where:

- `tests` isn't an object, or has a field other than `examples`, `params`, `inputs` and `values`, so a mistyped name isn't skipped without a word.
- `tests.examples` isn't a list or is empty, or `tests.inputs` or `tests.values` isn't an object.
- a name in `tests.values` can't be written in a `when` line ([when.value](#examples)).
- a top-level `examples` or `example_params` is written, what `tests.examples` and `tests.params` were called before.
- an example isn't an object, has no `name`, no `input` or no `outcome`, has a `description` that isn't text, a `meta` that is neither an object nor `null`, any other field, or the same `name` as another.
- an example's `input` is text that names no input in `tests.inputs`. The message SHOULD be `no input named <name> in tests.inputs`.
- an example's `outcome` isn't written as [outcome.lines](#examples) says: not a list, an empty list, an item that is neither a line nor a heading with a list of lines, a heading without a status and with no lines, or a heading that could name two requirements.

Follows from:

- [policy.unknown_fields](#policies): the report lists a top-level `examples` or `example_params` as unknown fields.

**[examples.ignored]** A report ignores `tests`, whether it is written correctly or not. It gives no `$well_formed` problem and changes nothing in the report, so a mistake in an example never fails a policy. Only a runner of the examples reads it.

**[when.line]** An example's `when` is a line, as text, or a non-empty list of lines, that says how the example's input changes. It changes the input: it isn't a condition on running the example. A line holds one change, in one of these forms, each with a path first, as [sentence.path.argument](#paths) asks of a sentence:

| Form                           | Can start with `every` or `one of` |
| ------------------------------ | ---------------------------------- |
| `<path> becomes <value>`       | yes                                |
| `<path> goes missing`          | yes                                |
| `<path> gets <value>`          | no                                 |
| `<path> goes in reverse order` | no                                 |
| `<path> appears as <value>`    | no                                 |

`goes in reverse order` puts the items of a list in another order, and `appears as` adds a field that isn't there, so it is the opposite of `goes missing`, and `becomes` stays for a field that is there. An example with several changes lists one line for each, and its lines change the input together ([when.variations](semantics.md#examples)).

**[when.line.path]** `member of` can follow `every` and `one of`, as it follows `every` in a check. `gets`, `goes in reverse order` and `appears as` take neither, because [walk.lists](semantics.md#every-and-some) would walk into the list they change, and each makes one change. So a line with them MUST be written wrong ([when.refused_words](#examples)), and lists inside lists go on the `for` line.

A path can start with a position, as [sentence.path.index](#paths) writes it, which picks that one item and takes the place of `every` and `one of`. A line with both is written wrong, and SHOULD say `in a when line, a position takes the place of every and one of`. A number in brackets isn't a position here: it is one more step of the path, so the line reads and changes that one item, and it reads after `every` or `one of` too, with no problem.

`goes missing` and `goes in reverse order` are fixed phrases, so `missing`, `reverse` and `order` never stand where a path or a value is read. `becomes`, `gets`, `goes`, `missing`, `reverse`, `order` and `appears` aren't words of the grammar ([sentence.words](#words-a-field-cant-be-called)), so a field with one of those names needs no dot.

Follows from:

- [sentence.for.pick](#the-for-line): a number in brackets picks nothing there either.

**[when.reading]** A `when` line and an example's `for` line MUST be read with the rules of a check's paths, walks and aliases, and SHOULD give the messages a check gives for the same rule. Their paths start at the input, so a bare name is a field of the input, as in a `from` line. In every `when` line of the example, a bare name that is an alias of the example's `for` line is the alias, and the same name after a dot is the input's field. With no `for` line there is no alias.

The path after `every` or `one of`, and the path of a position on the `for` line, MUST take ten steps at most, and SHOULD say `every and one of over more than ten steps aren't supported yet`. A line that is only a path SHOULD say `nothing after the path at column <n>: expected a change, like "becomes", "gets" or "goes missing"`.

Follows from:

- [sentence.path.string](#paths), [sentence.path.start](#paths), [sentence.walk.steps](#every-some-and-whose), [sentence.for.alias](#the-for-line): the rules of a check's paths, walks and aliases, and their messages.

**[when.reading.input]** The path a `when` line changes, and the path of each item of the `for` line, MUST go into the input, because an example's `input` is the whole input, and a different one belongs to another example. These are written wrong:

- A path that starts at `$params`. It SHOULD say `a when line changes the input, never $params`, or on the `for` line `an example's for line reads the input, never $params`.
- `$input` on its own. It SHOULD say `a when line changes a part of the input, not the whole of it`, or on the `for` line `an example's for line takes a list inside the input, not the whole of it`.

A position on `$input` on the `for` line is read as a `from` line reads it ([subjects.from](semantics.md#requirements)), so it isn't refused. A value can still read `$params` or `$input`.

**[when.reading.refused]** A runner MUST refuse an example whose `for` line isn't text, whose `when` is neither text nor a non-empty list of text, or with a line that doesn't read or is written wrong. It MUST NOT run the example without the line. The message SHOULD name a line by its number when `when` is a list, in `when line <n>: <problem>`, and say `when lists no lines` or `when line <n> isn't text` when `when` isn't written as a list of text.

**[when.value]** The value after `becomes`, `gets` or `appears as` MUST be read as the right side of a check is ([sentence.path.argument](#paths)), with no exception: a quoted string is text, `null`, `true`, `false` and a number are values, and a bare name, a name written with a dot, `$params` or `$input` is a path. A `plus`, a `count of`, a `sum of`, an elapsed time, `followed by` and a list of values don't read there.

Any other value, like an object or a list, is named in `tests.values` and written `the value <name>`. The value MUST be used as it is written there, `null` included, and is never read as a path. The name is written as an alias is, a bare word that isn't `params`, `input` or a word of the grammar, or the line is written wrong, and SHOULD say `<name> can't name a value`. A runner MUST refuse a name that isn't in `tests.values`, saying `no value named <name> in tests.values`, and a name in `tests.values` that can't be written that way, saying `tests.values: "<name>" can't name a value: a name is a bare word, not params, input or a word of the grammar`. A value no line names is fine. `the` and `value` aren't words of the grammar, so a line can read a field named `the`.

Follows from:

- [sentence.for.alias](#the-for-line): how an alias is written.
- [examples.shape](#examples): `tests.values`.

**[when.for]** An example can have a `for` line next to its `when` line. It holds one or two items separated by `, `. Each item is `every` or `one of`, an optional `member of`, a path and `as` an alias, or a position, as [sentence.for.pick](#the-for-line) writes it, a path and `as` an alias. A second item can start at the first item's alias. These are written wrong, and SHOULD say:

- `every` or `one of` with a position: `in an example's for line, a position takes the place of every and one of`.
- a third item: `a for line holds two items at most`.
- an item that starts with anything else: `an item starts with "every", "one of" or a position, like "last of"`.
- an item without an alias: `an item ends with "as" and a name, like "every deployments as d"`.

A runner MUST refuse an example with a `for` line and no `when` line, and one whose `for` line gives an alias that neither a later item nor any `when` line reads, saying `nothing reads the alias <alias>`, because a word is never ignored ([when.refused_words](#examples)). An alias follows [sentence.for.alias](#the-for-line), and SHOULD say `params can't be an alias` and `<alias> is given twice`.

**[when.refused_words]** A word that a check takes but that means nothing for a change MUST be refused, and never ignored or read as another word. Every word a line refuses SHOULD be named, in the order written, with these messages, where `<line>` is `a when line` or `an example's for line`:

- `some`: `in <line>, write one of instead of some`.
- `whose` or `that`: `<line> takes no <word>: to change only some items, write another input`.
- `distinct` or `sorted by`: `<line> takes no <word>`.
- `, if any,`: `<line> takes no if any`.

In a `when` line, `every` or `one of` before `gets`, `goes in reverse order` or `appears as` ([when.line.path](#examples)) SHOULD say `<change> takes no every or one of: to <what> inside lists, put them on the for line`, where `<what>` is `add to lists`, `reverse lists` or `add a field to objects`.

`some` means at least one in a check, and a change takes one item at a time, which `one of` says. The input is written above the example, so one that needs other items uses another input, and items that are the same are told apart by their position, so `whose`, `that` and `distinct` aren't needed. Order belongs to the policy, so `sorted by` isn't either.

**[outcome.lines]** An outcome MUST be a non-empty list. Each item MUST be a string or an object with one key:

- `compliant` or `not compliant`.
- a requirement line, `<requirement> is met`, `<requirement> is not met` or `<requirement> is not applicable`, with the requirement's name as the policy writes it.
- an object whose key is a heading and whose value is the list of check lines under it. The heading is a requirement line, or a requirement's name on its own. A heading with a status can have `null` or an empty list, and a heading without one needs at least one line.

A heading that is the name of one requirement and also another requirement's name with a status MUST be refused. So with requirements `<name>` and `<name> is met`, the heading `<name> is met` is refused, `<name> is met is met` is the status of the second, and the line `<name> is met` with the heading `<name>` gives the status of the first with its lines.

Follows from:

- [examples.refused](#examples): a runner refuses a policy whose outcome isn't written as this rule says.

**[outcome.lines.check]** A check line MUST be `<subject> <id> passes <check>` or `<subject> <id> fails <check>`, optionally followed by ` with cause <cause>` and then by ` because <message>`:

- `<subject>` is the subject's name as the policy writes it, spaces included and without quotes.
- `<check>` is the name of a check of the heading's requirement.
- `<cause>` is a cause a failed row can have, `not_an_object`, `ambiguous`, `unusable`, `absent`, `null` or `value`.
- `<message>` runs to the end of the line.

A child subject's id MUST be followed by ` in <parent> <id>` for its parent, and one more ` in <subject> <id>` for each subject above it, outermost last, every time, even when the id is unique, as its row's `in` names them. The order is the one the `from` lines give, and a subject that narrows another takes that subject's parents.

A line with ` with cause ` or ` because ` after `passes <check>` can't be read, as a `passes` line ends at its check, and nor can a word after ` with cause ` that isn't a cause: its example MUST fail. When more than one check name fits, the line names the longest check that the rest of the line is, or that ` with cause ` or ` because ` follows.

Follows from:

- [Causes](semantics.md#causes): the causes a failed row can have.
- [outcome.ids](#examples): how an id is written.

**[outcome.lines.unread]** A check line whose rest, after `passes` or `fails`, starts with a check name and a space, and can't be read, and that [outcome.lines.check](#examples) doesn't already refuse with its own message (` with cause ` after `passes`, or no cause after ` with cause `), SHOULD say `after <check>, expected "with cause" or "because", found "<word>"`, or `expected the end of the line` after `passes`, naming the longest such check, and `it has nothing after because` when `because` ends a `fails` line.

**[outcome.lines.scope]** A subject's `$applies` row MUST have a scope line instead of a check line: `<subject> <id> is in scope`, `<subject> <id> is out of scope`, or `<subject> <id> is out of scope because <message>`, with ` in <subject> <id>` for each parent after the id, as for a check line. `passes $applies` and `fails $applies` can't be read, and their example MUST fail.

Follows from:

- [outcome.lines.check](#examples): the subjects and ids after ` in `.

**[outcome.lines.added]** A line for one of the checks Ergo adds whose rows have no id, `$min_subjects`, `$unique_ids`, `$unique_ancestor_ids` and `$well_formed`, MUST be a check line with that name as `<check>` and no id. When its row is for the heading's requirement's own subject and has no `in`, the line has no subject either, and starts with `passes` or `fails`. Otherwise it names the row's subject and each subject of its `in`, as a child subject's line does. These can't be read, and their example MUST fail: a line with an id and one of these names, a line that names the requirement's own subject with no `in`, and a line whose subjects after `in` are neither all the ones the subject is read inside nor none.

Follows from:

- [outcome.lines.check](#examples): how a child subject's line names its subjects after ` in `.

**[outcome.ids]** An id in a check line MUST be written as a JSON value, and a plain word needs no quotes. A word that reads as a JSON number, `true`, `false` or `null` is that value, and any other word is a string. A string goes in double quotes, as JSON writes it, when it would read as one of those values, when it's empty, starts with a double quote or holds whitespace of any kind, like a space, a tab, a line break or U+2028, or a control character.

An id that is an object or a list can't be written yet, apart from the id of a subject identified by its position, its own or the one of the subject it narrows:

- A position of two or more parts is written as the parts joined by `.`, a number as it is and a key as a path writes a key.
- A one-part id that holds a `.` goes in quotes.
- For such a subject, after its name or after ` in `, a runner reads a word with a `.` outside quotes as a list of parts, and any other word as above.
- Each part of such a list is a number when it reads as a JSON number and a key otherwise, quoted or not. So a part that reads as `true`, `false` or `null` is a key, where a one-part id would be that value.

Follows from:

- [ids.printed](semantics.md#ids): the id of a subject identified by its position.
- [name.keys](#naming-a-path): how a path writes a key.

**[outcome.ids.reading]** A runner MUST read the subject's name first, trying the policy's subject names longest first, every name in its `subjects` whether a requirement uses it or not. After the id, each ` in ` is followed by a subject's name, read the same way, longest first, and an id. The runner MUST NOT try a shorter name when the line then fails to read, so an id that starts with the rest of a longer name is written in quotes.

These lines can't be read, and their example MUST fail: a line whose subjects after `in` aren't the ones its row's `in` names, in that order, a line with no `in` for a child subject, apart from a line for a check Ergo adds whose row has no `in`, and a line with an `in` for a subject read from the input.
