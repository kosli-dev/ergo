# How Ergo turns a policy and an input into a report

Draft 0.3. This file says what a check means, whatever syntax it's written in. [syntax.md](syntax.md) says how a policy is written, its sentences included, how it can be written wrong, and how the report names paths. It covers reading values, causes, every operator of the model, and how requirements, scope, statuses and violations work. Questions the spec hasn't settled are in [OPEN.md](OPEN.md).

Each rule has a name in brackets, like `[present.missing]`. The cases in [`cases/`](cases) list the rules they test, so you can find the cases for a rule and the rule behind a case. An implementation follows every rule here, and where it does something else, it's wrong, whatever `ergo.rego` does.

## How to read this spec

### Keywords

MUST, MUST NOT, SHOULD, SHOULD NOT and MAY mean what [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) says, and only when they are in capitals. They appear only in the statements of rules and in [Conformance](#conformance). An engine does what a MUST says in every case. It does what a SHOULD says unless it has a reason not to, and each known reason is an entry in [OPEN.md](OPEN.md). Rules not yet written in this style have no keywords, and what they say belongs to the class that [Conformance](#conformance) gives its kind.

### Rules and examples

The text of a rule is normative: it says what an engine does. A rule is a few sentences, with numbered steps where the order matters, and a "Follows from" list of the other rules it relies on, so that nothing is said twice. A "Known gaps" line after it links to the entries of [OPEN.md](OPEN.md) where an engine doesn't do what the rule says, and isn't part of the rule.

Examples are informative: they show a rule at work and carry no weight beyond it. They are the tables under a rule, which `spec/rule_examples.py` writes from the cases marked `"shown": [rules]` ([README.md](README.md#checking-the-rules)). When an example and its rule disagree, the rule decides, and the case is the one to fix.

### Conformance

The spec has two classes. Each compares the report an engine gives for a policy, an input and params with the report the spec gives for them.

| Class       | The same in both reports                                                                                                                                                           |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| verdicts    | Every row, with its `passed`, `cause` and `inputs` in their order, the `status` of each requirement, and `compliant`.                                                              |
| full report | Everything apart from `engine`, byte for byte: every message, every entry under `failures` with its place, cause, inputs and message, every location, and the order of everything. |

An engine MUST meet the verdicts class, and SHOULD meet the full report class.

What a rule decides gives its class, so no rule repeats it:

- A verdict, a cause or a row's `inputs`, with the order of the `inputs`, is in the verdicts class, and its rule says MUST.
- A message, an entry under `failures`, a location outside a row's `inputs` and the order of everything else is in the full report class, and its rule says SHOULD. Everything under `failures` is in it, as a whole. A part that failed still can't go unseen, because it makes its row fail and gives the row its cause, and those are in the verdicts class.
- Anything else, like the subjects a `from` line makes, `$refs` or the violations, is in the verdicts class when a tool that reads the report needs it to tell what passed, why a check failed, or which value it read. Otherwise it is in the full report class.

[AGENTS.md](../AGENTS.md#differences-between-the-engines) sorts the differences between two engines into three types, and its type 2 covers a row's `cause` and `inputs`. A type 1 or type 2 difference is a failure of the verdicts class, and a type 3 difference is a failure of the full report class only.

The text of each problem in a `$well_formed` row's `inputs` is in the verdicts class, so an engine MUST give the text the cases pin for it, like `neither every nor some` under `require` for `require: all`. [written_wrong.quotes](syntax.md#written-wrong) and [written_wrong.what_to_write](syntax.md#written-wrong) say SHOULD, because they say how to word a problem that no case pins, and a text a case pins wins over them. [OPEN.md](OPEN.md) lists, as type 2, each known problem that no case pins whose text differs between the engines.

Neither engine meets both classes in full today. The [nightly status page](https://github.com/finos-labs/ergo/issues/573) says where each one stands against the cases, and [OPEN.md](OPEN.md) lists every known difference.

## Terms

- The **input** is the JSON document being checked.
- The **params** are a second JSON document the policy can read, or nothing.
- A **subject** is one thing a requirement checks, found in the input by the `from` of the subject definition it names.
- A **check** is one named test in a requirement's `checks`. A condition after `whose` or `that` in a subject's `from` line is a check too, called a **filter**.
- A **row** is the result of one check on one subject, or of one check Ergo adds to a requirement.

## The model of a check

A syntax reads each check into this model. Everything below is said in terms of it.

- A **check** has an operator, like `equals` or `every`, and the parameters that operator takes.
- A **path** has a start and a list of steps. It starts at the subject, at the input, at the params, or at an alias given by a subject's `from` or by an enclosing list check.
- A **step** is a key (a string, which reads a key of an object), an index (a whole number from 0 to 9007199254740991, which reads an item of a list), or a ref step (a ref whose value is the key, which has to be a string, so a ref step never reads an item of a list).
- A **value** is a JSON value or a ref.
- A **ref** is a path that starts at the input or the params and whose steps are all keys or indexes.

**[written_wrong]** A check that can't be read into this model is written wrong. The requirement's `$well_formed` row fails with cause `value` and lists what's wrong, and the requirement gets no other row, as [well_formed](#requirements) says. [syntax.md](syntax.md#written-wrong) says what counts as written wrong in a sentence, and [written_wrong.row](syntax.md#written-wrong) how it's reported.

## Reading a path

Reading a path ends in one of these outcomes. Each one except `found` is also a [cause](#causes).

| Outcome         | When                                                                                                                     |
| --------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `found`         | Every step was read, and the value at the end isn't `null`.                                                              |
| `null`          | Every step was read, and the value at the end is `null`.                                                                 |
| `absent`        | A key isn't in its object, an index is past the end of its list, or a step comes after a value that's missing or `null`. |
| `unusable`      | A step comes after a value that can't hold it, or a number can't be read or compared exactly, see [Values](#values).     |
| `not_an_object` | The path reads a field of a subject that isn't an object.                                                                |

**[path.start]** A path starts at the subject, the input, the params or an alias. A path into the params is read this way:

- With no params, or with `null`, it MUST end `absent`, and its message SHOULD say that the path is missing.
- Params that are there but aren't an object fail the whole report, as [REFERENCE.md](../REFERENCE.md#params) says. A path into them that reads a key SHOULD say what they are, or what is at a position before the key when that isn't an object.
- A check that reads them whole, or reads a value at a position in them with no key after it, SHOULD say what it says with params that are an object.
- The `from` line of a subject that isn't a child subject makes no subjects when it reads them with `named by each of` or a `named by` step, and its `$min_subjects` row SHOULD say what they are, in the same way, even when the list of keys at a position in them is there.
- A child subject's `from` line, and a `from` line that reads them in a `whose`, make no subjects either: their `$min_subjects` row MUST fail as `unusable`, and SHOULD say what they are, in the same way.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: path.start -->

**Examples**

Examples leave out the subject when it is the default one: one subject for each item of a list, identified by `id`. Each example is one check. Only under the rules about a subject, a part, a `for` line, a walk, an `any_of`, list items or messages does it show the subject's `from`, `identified_by` and `has` lines, when the subject isn't the default one, the `has` line of a parent its `from` line names, its `for` line and the names of its `any_of` options.

| Check             | Input                                                  | Result                                        |
|-------------------|--------------------------------------------------------|-----------------------------------------------|
| `$params.a is 1`  | `{"things": [{"id": "t"}]}`<br>params: `3`             | unusable, $params is 3, which isn't an object |
| `$params.a is 1`  | `{"things": [{"id": "t"}]}`<br>params: `null`          | absent, $params.a is missing                  |
| `x is in $params` | `{"things": [{"id": "t", "x": 1}]}`<br>params: `[[1]]` | unusable, x is 1, which isn't a list          |

<!-- end examples -->

**[path.not_an_object]** A path with steps MUST end `not_an_object` when the value it starts at isn't an object, `null` included: a subject, a `for` alias or `$input`. That holds with a `named by` after the start, on either side of a phrase, and for `$input` read inside a relative clause. There are three exceptions:

- A path whose first step is a position reads that value as a list, as [path.absent](#reading-a-path), [path.null](#reading-a-path) and [path.unusable](#reading-a-path) say.
- A walk over a value that is a list follows [walk.start](#every-and-some).
- A path whose first step is a field step reads the field first, as [path.field_step](#reading-a-path) says, and ends `not_an_object` only when the field can be read.

The message SHOULD name the value as [message.cause](#messages) says, by the subject's name for a subject.

Follows from:

- [problems.where_said](#which-problems-a-message-says): `$input` read inside a relative clause is said once, with no item in front.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: path.not_an_object -->

**Examples**

| Check                    | Input                | Result                                                        |
|--------------------------|----------------------|---------------------------------------------------------------|
| `$input.id is "a"`       | `[{"id": "a"}]`      | not_an_object, $input is [{"id": "a"}], which isn't an object |
| `every $input.id is "a"` | `[{"id": "a"}]`      | satisfied                                                     |
| `x exists`               | `{"things": [null]}` | not_an_object, thing is null, which isn't an object           |

<!-- end examples -->

**[path.not_an_object.key]** A key read from an input that isn't an object MUST end its path `not_an_object` in every sentence, a `from` line's condition included. A `from` line whose path or `named by each of` list reads it MUST fail its `$min_subjects` row as `not_an_object`, or as `unusable` when the params aren't an object.

A path from such an input whose key comes from elsewhere MUST end `not_an_object` whatever the key holds, whatever the other checks of its requirement are, in a check that isn't a filter or a child subject's check and where no option or sentence goes through a list item by item.

The message SHOULD say what [problems.where_said](#which-problems-a-message-says) says about it. The one exception is an item that isn't an object, `null` included, that a `sum of`, a `count of` or an `add` on a `for` line can't read: the message SHOULD name it by its value.

Follows from:

- [problems.same_path](#which-problems-a-message-says): the key ends the same way in every sentence.
- [problems.where_said](#which-problems-a-message-says): the input is read from outside the item, so the message says it once.
- [message.items.not_an_object](#messages): how an item that isn't an object is named on a `for` line.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: path.not_an_object.key -->

**Examples**

| Check                              | Input                                                            | Result                                                                                   |
|------------------------------------|------------------------------------------------------------------|------------------------------------------------------------------------------------------|
| `k is m named by $input.k`         | `[{"id": "t", "k": "a", "m": {"a": "a"}}]`                       | not_an_object, $input is [{"id": "t", "k": "a", "m": {"a": "a"}}], which isn't an object |
| `k is $input.m named by $params.k` | `[{"id": "t", "k": "a", "m": {"a": "a"}}]`<br>params: `{"k": 3}` | not_an_object, $input is [{"id": "t", "k": "a", "m": {"a": "a"}}], which isn't an object |

<!-- end examples -->

**[path.absent]** A key the object doesn't have MUST end the path `absent`, and so MUST an index past the end of the list. Once a value is missing partway along, the path ends `absent`, however many steps are left.

<!-- examples: path.absent -->

**Examples**

| Check               | Input                                  | Result                          |
|---------------------|----------------------------------------|---------------------------------|
| `x.y is 1`          | `{"things": [{"id": "t", "x": {}}]}`   | absent, x.y is missing          |
| `x.y is 1`          | `{"things": [{"id": "t"}]}`            | absent, x.y is missing          |
| `item 2 of xs is 1` | `{"things": [{"id": "t", "xs": [1]}]}` | absent, item 2 of xs is missing |

<!-- end examples -->

**[path.null]** A path whose last step reads `null` MUST end `null`, whatever it starts at, the subject, a part, `$input`, `$params`, a parent or an alias, and so MUST a path that meets `null` partway along: the read stops there, however many steps are left. The message SHOULD name the step that is `null`, and a key that can't be read after it, in the order of [problems.item_order](#which-problems-a-message-says). The row's `inputs` MUST still name the whole path, with the location of the `null`.

Follows from:

- [path.ref_step](#reading-a-path): a ref step is read first, so a key that can't be read still decides when nothing before it stops the path.
- [path.field_step](#reading-a-path): a key read from a field is read when its step is reached.

<!-- examples: path.null -->

**Examples**

| Check      | Input                                         | Result            |
|------------|-----------------------------------------------|-------------------|
| `x.y is 1` | `{"things": [{"id": "t", "x": null}]}`        | null, x is null   |
| `x.y is 1` | `{"things": [{"id": "t", "x": {"y": null}}]}` | null, x.y is null |

<!-- end examples -->

**[path.unusable]** A key on anything but an object, or an index on anything but a list, MUST end the path `unusable`, and so MUST any step after a string, a number or a boolean.

<!-- examples: path.unusable -->

**Examples**

| Check               | Input                                        | Result                                           |
|---------------------|----------------------------------------------|--------------------------------------------------|
| `x.y is 1`          | `{"things": [{"id": "t", "x": "a"}]}`        | unusable, x is "a", which isn't an object        |
| `x.y is 1`          | `{"things": [{"id": "t", "x": [{"y": 1}]}]}` | unusable, x is [{"y": 1}], which isn't an object |
| `item 2 of xs is 1` | `{"things": [{"id": "t", "xs": {"1": 1}}]}`  | unusable, xs is {"1": 1}, which isn't a list     |

<!-- end examples -->

**[path.ref_step]** A ref step uses the value of a ref as its key. To read it:

1. Read the ref. A value that is there but isn't a string, a whole number included, is `unusable`, and is never read as a position.
2. Read the value before the step, whatever the ref ended. A value that is missing, `null` or not an object can't take the key (not a list or an object where the path is walked), and that is a problem too.
3. The path MUST end with the worse of the two outcomes ([Causes](#causes)), and each keeps its own input and outcome.

A key read from a field follows [path.field_step](#reading-a-path) instead.

Follows from:

- [problems.item_order](#which-problems-a-message-says): the key and the value before it are roots, said worst cause first and then by name.
- [problems.all_said](#which-problems-a-message-says): a list that a walk, a `count of`, a `sum of`, a `for` line or a `from` line walks is said after the roots.
- [walk.lists](#every-and-some), [tally.walk](#counts-and-sums-in-sentences): an empty list after the step fails a walk unless `if_any` is true, and adds nothing to a `count of` or a `sum of`.
- [compare.fail](#compare), [tally.fail](#counts-and-sums-in-sentences): in a check that reads two paths the worse wins, in a one-line `every` or `some` and on a `for` line too.
- [message.cause](#messages): a row names only what is in the state of its cause, so the `$applies` row of a `from` line whose condition reads the key names only that.
- [tally.whose](#counts-and-sums-in-sentences): in the `whose` of a `count of`, the key is read once, before any item, and each item takes the cause of the paths the `whose` reads from it, and one it can't decide takes that cause alone.
- [path.not_an_object.key](#reading-a-path): a ref from an input that isn't an object.

<!-- examples: path.ref_step -->

**Examples**

| Check                       | Input                                                          | Result                                                                         |
|-----------------------------|----------------------------------------------------------------|--------------------------------------------------------------------------------|
| `m named by $params.k is 1` | `{"things": [{"id": "t", "m": [5, 1]}]}`<br>params: `{"k": 1}` | unusable, $params.k is 1, which isn't text; m is [5, 1], which isn't an object |
| `m named by $params.k is 1` | `{"things": [{"id": "t", "m": "s"}]}`<br>params: `{}`          | unusable, m is "s", which isn't an object; $params.k is missing                |
| `m named by $params.k is 1` | `{"things": [{"id": "t", "m": null}]}`<br>params: `{}`         | absent, $params.k is missing; m is null                                        |

<!-- end examples -->

**[path.field_step]** A field step uses a field of the subject or the focus, where a bare name resolves, as its key. Read the path in these steps, and stop at the first that ends it:

1. Read the steps before the field. One that ends `absent`, `unusable` or `not_an_object` MUST end the path that way. A list there is walked in an `every`, `some`, `count of`, `sum of` or `for` line, and is `unusable` elsewhere.
2. A `null` before the last step before the field, or a `null` list a walk meets, MUST end the path `null`.
3. Read the field. A missing one MUST end the path `absent`, a `null` one `null`, and one that isn't a string, a number included, `unusable`.
4. The value before the field takes the key, as for any key.

So once the steps before it are read, the field MUST decide first, even when the value it picks from, like an item or an alias, isn't an object. A field that can't be read MUST NOT let a check pass, `does not exist` included, whatever the steps before it hold.

Follows from:

- [problems.item_order](#which-problems-a-message-says): the order the message names the problems of the path in.
- [sentence.path.dynamic](syntax.md#paths), [sentence.resolve.root](syntax.md#where-a-name-resolves): how it is written and what it reads.
- [problems.where_said](#which-problems-a-message-says): a field of the subject, read on the right of a one-line `every` or `some`, is said once.
- [walk.lists](#every-and-some): a `null` list a walk meets is the `list` entry in `failures`.
- [compare.fail](#compare): another path's cause can come first.

<!-- examples: path.field_step -->

**Examples**

| Check                             | Input                                              | Result                              |
|-----------------------------------|----------------------------------------------------|-------------------------------------|
| `x[0] named by zz does not exist` | `{"things": [{"id": "t", "zz": 3}]}`               | absent, x[0] named by zz is missing |
| `m named by k is 1`               | `{"things": [{"id": "t", "m": {"a": 1}}]}`         | absent, k is missing                |
| `m named by k is 1`               | `{"things": [{"id": "t", "k": 3, "m": {"a": 1}}]}` | unusable, k is 3, which isn't text  |

<!-- end examples -->

**[path.field_step.inputs]** The row's `inputs` MUST show the field too, unless it is read on an item, as the entry right after the one of the path that reads it, wherever that entry goes: after the list of a `count of`, a `sum of`, an `every` or a `some`, and on a `for` line among the entries sorted by name ([for.inputs](#for)).

<!-- examples: path.field_step.inputs -->

**Examples**

| Check                     | Input                                                        | Result                                                                   |
|---------------------------|--------------------------------------------------------------|--------------------------------------------------------------------------|
| `m named by k is n`       | `{"things": [{"id": "t", "k": "a", "m": {"a": 1}, "n": 2}]}` | value, m named by k is 1, and n is 2<br>inputs: `m named by k`, `k`, `n` |
| `n is m named by k`       | `{"things": [{"id": "t", "k": "a", "m": {"a": 1}, "n": 2}]}` | value, n is 2, and m named by k is 1<br>inputs: `n`, `m named by k`, `k` |
| `every m named by k is 1` | `{"things": [{"id": "t", "k": "a", "m": {"a": [2]}}]}`       | value, item 1 of m.a is 2<br>inputs: `m named by k[]`, `k`               |

<!-- end examples -->

## Causes

Every row has a cause. When a check reads several values, the row takes the first cause in this order:

1. `satisfied`
2. `not_an_object`
3. `ambiguous`
4. `unusable`
5. `absent`
6. `null`
7. `value`

`satisfied` means the row passed. Every other cause means it failed. `value` means everything was read and the values didn't pass. `ambiguous` means a position on a `for` line picked items that tie, see [for.pick](#for), and the other causes are the outcomes of reading a path.

## Values

**[value.equal]** Two values MUST be equal when they have the same type and the same content, and MUST NOT be equal otherwise:

- Two numbers are equal when they have the same value, however they are written, with a fraction or an exponent or without.
- Two strings are equal when they hold the same code points.
- Two lists are equal when they have the same length and equal items in the same order.
- Two objects are equal when they have the same keys with equal values.

So a number never equals a string that holds the same digits, and a list never equals the same items in another order. Which cause a check gives when the types differ is its operator's rule.

Follows from:

- [value.number](#values): numbers are compared on every digit.
- [equals.fail](#equals), [in.fail](#in), [compare.fail](#compare): values of different types fail as `unusable`.

<!-- examples: value.equal -->

**Examples**

| Check                | Input                                                        | Result                             |
|----------------------|--------------------------------------------------------------|------------------------------------|
| `.a equals b`        | `{"things": [{"a": {"n": 1}, "b": {"n": 1.0}, "id": "t1"}]}` | satisfied                          |
| `x equals y`         | `{"things": [{"id": "t1", "x": 1, "y": "1"}]}`               | unusable, x is 1, which isn't text |
| `x does not equal y` | `{"things": [{"id": "t1", "x": 1, "y": 1.0}]}`               | value, x is 1, and y is 1          |

<!-- end examples -->

**[value.ref]** A value that's a ref is read from the input or the params, and the check runs with the value it reads. If the ref ends anything but `found`, the check fails with the ref's outcome as its cause, whatever the subject holds. A ref that reads `null` fails it as `null`, even when the field is `null` too. A value read through a ref is data, so nothing inside it is read as a ref.

**[value.refs]** A check that reads a ref MUST have `$refs` in its definition in the report: one entry for each ref, sorted by name. Each entry MUST hold the ref's name, as [syntax.md](syntax.md#naming-a-path) names a path, the value it read or `null` when it read nothing, and an `outcome`, so that [violations](#violations) can copy it. A ref is every path from `$params` or `$input` that the check reads, wherever it is in the sentence:

- on either side of `is`, of a comparison, or of a phrase that takes a list or patterns, like `is in`, `contains` or `matches`;
- after `count of` or `sum of`, and the list that `every` or `some` walks;
- a piece of `followed by`, and a key after `named by`;
- in a `whose`, on a `for` line and in an `any_of` option.

A path written in a check's `meta` or `description` isn't a ref. For now, the `$applies` entry of a `from` line's conditions MUST list only a list or patterns after a phrase like `is in`, `contains all of` or `matches`, a key after `named by` and a piece of `followed by`, so a path that a condition compares with has no entry there.

Follows from:

- [location.refs](#where-a-value-was-read): where each entry was read.
- [row.parts.outcome](#what-a-row-shows): what an `outcome` holds.

**[value.refs.listed]** A ref that walks a list on the way MUST be listed as [walk.right.inputs](#compare) names and fills a walked path, wherever it is walked: after a phrase like `is in`, by `every`, `some`, `count of` or `sum of`, or on a `for` line. It has no entry of its own as written. The same path read elsewhere in the check without a walk has an entry for that read too.

A ref with `named by` MUST be listed as the path before `named by`, with its whole value and where it was read, wherever it is in the sentence, because the part it picks can differ for each subject. The part each subject picks stays in its row's `inputs`. A key after `named by` that is read from `$params` or `$input` is a ref of its own. When the path before `named by` is missing, `null` or of the wrong type, it is listed as any other ref is.

**[value.number]** Numbers MUST be compared and sorted on every digit, however many they have, wherever Ergo does it: in a check, between the items of a list, for a copy that `distinct` drops and between subject ids. A row MUST get the same answer whatever the other rows hold. A number a message quotes SHOULD keep every digit too.

A number in the policy has at most 15 significant digits, or it's written wrong ([sentence.value.scalar](syntax.md#values)), so only the input and the params hold longer ones. An implementation MUST read them without losing digits, like `JSON.parse` in JavaScript with the `source` it passes to a reviver, or `json.loads` in Python with `parse_float=decimal.Decimal`.

This holds for numbers in the input and the params that are 0 or have a magnitude in the range of a 64-bit float, from 2.2250738585072014e-308 to 1.7976931348623157e308. Ergo doesn't control the input or the params, so for any other number an implementation MAY compare it and write it in the report as its runtime does, like JavaScript's `Infinity` above that range, or fail the check as `unusable` when it can't read or compare it exactly. So reports can differ there.

Known gaps: [OPEN.md](OPEN.md#numbers-with-huge-exponents)

## What a row shows

**[path.inputs]** A check that reads one path, like `present`, `missing`, `equals` or `in`, has one entry in its row's `inputs`: the path's name and the value read, or `null` when nothing was.

<!-- examples: path.inputs -->

**Examples**

| Check        | Input                        | Result                                 |
|--------------|------------------------------|----------------------------------------|
| `x.y exists` | `{"things": [{"id": "t1"}]}` | value, x.y is missing<br>inputs: `x.y` |

<!-- end examples -->

**[path.right_inputs]** A check that also reads a list of values or patterns from a path, like `x is in $params.l`, `x contains all of $input.required` or `x matches $params.patterns`, lists that path in its row's `inputs` right after the entry of the path it checks, as [compare.inputs](#compare) lists the right side of a comparison: the path's name, the value it read or `null` when nothing was, and where. It does so whatever the cause, so a list that is missing, `null` or isn't a list is listed too, and the entry is the one the same path has after `is at least`. A path that walks lists is named and holds what [walk.right.inputs](#compare) says. A list written in the sentence, like `x is one of "a", "b"`, isn't read, so it has no entry. The path stays in the check's `$refs` ([value.refs](#values)). The rows of `every`, `some` and `count of` list such a path where they list the right side of `is at least`: one from `$input` is listed, like `$input.l` in `every xs.n is in $input.l`, and one from `$params` isn't, as [walk.inputs](#every-and-some) says. A `for` line's own row lists one from either, like `$params.l` for `x.n is in $params.l`, as [for.inputs](#for) says.

**[row.parts]** A failed row SHOULD list in its `failures` every part that failed, at every level, in the same way wherever the part sits. A part is an option, an assertion, an item of a list that a sentence, a `for` line or a `from` line walks, or that list when it fails while walking. A row that passed MUST have no `failures`, `message` or `outcome`.

Every failed row has `failures`, and so does every entry under it: an `$applies` row, a `$min_subjects` row and a `$unique_ids` or `$unique_ancestor_ids` row too. It replaces the older `failed_items`, `failed_assertions` and `items`.

An entry's `cause` SHOULD be its own: the worst of its own problems and of the entries under it, in the order [Causes](#causes) gives. Only the row takes the worst of all.

Follows from:

- [subjects.failed_items.empty](#requirements): a failed `$min_subjects` row has `failures`, empty when nothing broke, whatever its `from` line.
- [subjects.every.broken.list](#requirements), [subjects.every.broken.item](#requirements), [subjects.every.broken.key](#requirements): the entries and the `inputs` of a `$min_subjects` row whose `from` line has `every`.
- [unique_ids.failures](#requirements), [unique_ids.not_item](#requirements): an `item` entry for each subject without an id that is an item of a list its `from` line reads, or is read from inside one, and none for the others.
- [problems.all_said](#which-problems-a-message-says): the row's cause is the worst of everything it says.

**[row.parts.kinds]** Each entry SHOULD have `kind`, `name`, `cause`, `inputs`, `failures` and `message`. `failures` holds the parts under it that failed, and is `[]` at a leaf. `inputs` is `[]` when the part read nothing itself. There are four kinds:

| `kind`      | The part                             | Its `name`                         |
| ----------- | ------------------------------------ | ---------------------------------- |
| `option`    | An option of an `any_of`.            | The option's name.                 |
| `assertion` | A sentence, even alone in its check. | The sentence as written.           |
| `item`      | An item of a list.                   | `item <n> of <list>`.              |
| `list`      | A list that failed while walking.    | The list, as the message names it. |

A list fails while walking when it is missing, `null` or not a list, or empty where that fails. An `every` or `some` whose `whose` leaves no item, and that fails because of it, has a `list` entry too. Its cause is `value`, its input is the list with the `outcome` `usable`, and the assertion's message is empty.

Follows from:

- [message.items](#messages): how an item and a list are named.
- [walk.lists](#every-and-some): when a list fails while walking.

<!-- examples: row.parts.kinds -->

**Examples**

| Check                                                             | Input                                                                                       | Result                                                             |
|-------------------------------------------------------------------|---------------------------------------------------------------------------------------------|--------------------------------------------------------------------|
| `every pull_requests whose count of reviews is at least 2 exists` | `{"releases": [{"pull_requests": [{"title": "x", "reviews": [{"by": "a"}]}], "id": "r1"}]}` | value, pull_requests is [{"reviews": [{"by": "a"}], "title": "x"}] |
| `every xs whose days elapsed from started to ended is 1 exists`   | `{"vulns": [{"id": "v1", "xs": [{"title": "x", "started": 0, "ended": 172800}]}]}`          | value, xs is [{"ended": 172800, "started": 0, "title": "x"}]       |

<!-- end examples -->

**[row.parts.keys]** A `named by` key that can't be read, because it is missing, `null` or not text, is the key's problem, and SHOULD NOT give a `list` entry.

- In a sentence or a `from` line, it is said once, on the assertion, with the key as its input, in a walked path or not.
- On a `for` line, the line reads the key, so it sits on the row instead. The row's `inputs` MUST hold the key with its `outcome`, and the sentences that read the alias have no entry, as they never ran.

The list before the key is still read. When it fails whatever the key holds, because it is missing, `null`, not a list or an object, or empty where that fails, it is said after the key and has a `list` entry, on the row for a `for` line and under the assertion for a one-line walk. The row MUST take the worse cause. On a second `for` list, each item of the first list whose list fails like that is said after the key. So `failures` is `[]` only when the list itself is fine.

A root that a `for` line reads in its own `whose` is read by the line too, once, before any item. Like a key, it sits on the row's `inputs` with its `outcome`, is said once, and is never a `list` entry.

Follows from:

- [for.roots](#for): a `for` line reads its roots once, before any item.
- [problems.where_said](#which-problems-a-message-says): a key read from outside the item is said once.

<!-- examples: row.parts.keys -->

**Examples**

| Check                                      | Input                                                        | Result                                                                    |
|--------------------------------------------|--------------------------------------------------------------|---------------------------------------------------------------------------|
| `every o named by $params.k is 1`          | `{"things": [{"id": "t", "o": {"a": [1]}}]}`<br>params: `{}` | absent, $params.k is missing                                              |
| `every o named by $params.k is 1`          | `{"things": [{"id": "t", "o": "s"}]}`<br>params: `{}`        | unusable, $params.k is missing; o is "s", which isn't a list or an object |
| `every o named by $params.k, if any, is 1` | `{"things": [{"id": "t", "o": []}]}`<br>params: `{}`         | absent, $params.k is missing                                              |

<!-- end examples -->

**[row.parts.order]** Entries SHOULD come in one order of levels everywhere: the row, then the options or the assertions, then under an option its assertions, then the items, then the items of a second list. Options come by name and assertions as written. Under one assertion the `list` entry comes first, and then the items in list order. A list walked inside an item sits under that item. A `for` line puts its items under each sentence, so an item that fails two sentences is under both. The one exception is what the `for` line's own walk breaks before any sentence is checked: it sits on the row once, after the assertion entries, so an item can sit directly under the row.

A sentence SHOULD have the same entries under its assertion wherever it sits: alone in its check, beside other sentences in an `assert` list, in an option of an `any_of`, as a condition of an `$applies` row with other conditions, or on a `for` line.

Follows from:

- [problems.all_said](#which-problems-a-message-says), [problems.item_order](#which-problems-a-message-says): a list's problem comes before its items, and the items come in list order.
- [for.shared_failures](#for): what a second `for` list breaks for every item of the first list sits on the row too.

**[row.parts.for]** On a `for` line, the items a sentence walks SHOULD sit under the item of the `for` line they belong to, one entry for each list level. The first list under that item is named as written, with the alias, so the entry's name and the lead in the message are the same string. A deeper list is named as in a plain walk, without the alias. An input is named as written too, with the alias kept and the position filled in.

The item of the `for` line holds, as its own `inputs`, only what the sentence read through its alias outside those items, and the value a `count of` or a `sum of` works out on it, as an assertion does in a check of its own.

Follows from:

- [message.items](#messages): how a list in a list is named.
- [for.failure_inputs](#for): what an item of a `for` line lists when no list sits under it.

**[row.parts.inputs]** An entry's `inputs` SHOULD hold only what that part read at its own level, in the order its own row would give them:

- the row: the `for` line's own walk and its keys;
- an assertion: what it read outside its items, like a root or the value of a `count of`;
- an item: what was read inside it, named with its position or through the alias as written, or the item itself when the sentence reads the whole item;
- a `list` entry: the list's own read.

A path read through an earlier list's alias belongs to that list's item. This holds in every form, a plain check, a one-line walk, a `for` line, a second list, a `from` line's condition and `$applies`, whether the list is empty or not. An item that is fine has no entry, so its reads show only in the row's own `inputs`. A key from outside the items in a `whose` sits on the assertion, or on the row for a `for` line, and an item that says the value before the key has that value as its input, cut where the read stopped.

Follows from:

- [problems.where_said](#which-problems-a-message-says): a problem sits at the level that read it.
- [for.failure_inputs](#for), [compare.inputs](#compare), [tally.inputs](#counts-and-sums-in-sentences): the order of a part's own inputs.
- [for.roots](#for): roots are read once, before any item, even on an empty list.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [differs from the general rules](OPEN.md#differs-from-the-general-rules)

**[row.parts.lists]** The list a sentence walks SHOULD NOT be an input of its assertion, in any form. When the list fails, its read is on its `list` entry, and when it reads fine, what was read on its items shows in the row's own `inputs`.

A `count of` or a `sum of` whose list fails before any item is read has a `list` entry under its assertion, as `every` and `some` do. It fails that way when the list is missing, `null`, not a list or an object, or a value before a `named by` key that can't take a key. A `list` entry's input is the list's own read, as an `every` over the same list gives it: the value it read, or `null` when the list is missing, with the locations where the read stopped. The same goes for a list under the item of a `for` line. This holds in a plain check, in a sentence of an `assert` list or of an `any_of` option, and in an `$applies` row.

Follows from:

- [location.read](#where-a-value-was-read): where a read stops.

<!-- examples: row.parts.lists -->

**Examples**

| Check                                 | Input                                      | Result                                        |
|---------------------------------------|--------------------------------------------|-----------------------------------------------|
| `sum of member of costs is at most 3` | `{"things": [{"costs": [1], "id": "t1"}]}` | unusable, costs is [1], which isn't an object |

<!-- end examples -->

**[row.parts.items]** An item that couldn't be read SHOULD be an `item` entry under the assertion, whatever its cause, and so should a list under it that failed while walking, in list order. The row MUST take the worst cause among them, and the assertion SHOULD. An item that a `count of` didn't count, or that made a `sum of` differ, isn't a failed part. An item of a second list that the `whose` can't read is a failed part too, with the read as its input.

Items tied on a sort key, and items whose sort key can't be read or is of mixed kinds, are items like any other, with the sort key, named with its position, as one of their inputs.

Follows from:

- [location.failed_items](#where-a-value-was-read): an item's `value` and `locations`.
- [message.items](#messages): how the row's message says an item of a second list.

<!-- examples: row.parts.items -->

**Examples**

| Check                               | Input                                                   | Result                                                                     |
|-------------------------------------|---------------------------------------------------------|----------------------------------------------------------------------------|
| `sum of xs.v plus sum of ys.v is 0` | `{"things": [{"id": "t", "xs": null, "ys": [{}, {}]}]}` | absent, xs is null; item 1 of ys: v is missing; item 2 of ys: v is missing |

<!-- end examples -->

**[row.parts.locations]** An option and an assertion SHOULD have `locations` in the policy, as [location](#where-a-value-was-read) says. When one string holds several sentences, joined with `and` or on a `from` line, each gets `#` and its number in that string, counted from 1. There are no character positions.

**[row.parts.message]** Each entry's `message` SHOULD be what the row's message says about that part, without the names in front, or the empty string when it says nothing itself. So a part whose text all comes from the entries under it, an option included, has an empty message. It is what that part says on its own, so two sentences that find the same value both say it.

The row's message is built from the entries with the prefixes [message.join](#messages) gives. Every clause of it comes from an entry, and a clause that several entries give is said once. Every entry shows up in it, apart from the items after the third, which it counts in `and N more`, as [message.items](#messages) counts them. `failures` still lists every item.

**[row.parts.outcome]** An input's `outcome` is how reading its path ended, the worst problem along it, as [Reading a path](#reading-a-path) says, with `found` becoming `usable`, or `unusable` when the value was read fine but the check can't use it. So its values are `usable`, `unusable`, `null`, `absent` and `not_an_object`, never `found` or `value`: whether the check passed stays in `cause`. A value the check stopped before comparing still has its own outcome. A root read through a list, like a list after `is in` in a `whose`, ends with the worst problem of its items.

On a failed row, every input that reads a path MUST have `outcome` in the row's `inputs`, and SHOULD have it in the `inputs` of each entry. A value Ergo works out, like a `count of`, a problem list or `require`, has none.

Follows from:

- [location.read](#where-a-value-was-read): an input's `locations` say where its read stopped.
- [value.refs](#values): every entry of a check's `$refs` has an `outcome` too.
- [problems.all_said](#which-problems-a-message-says), [problems.item_order](#which-problems-a-message-says): every problem is said, the roots worst cause first and then by name.

**[row.inputs_once]** A row shows each entry of its `inputs` once. When a check reads the same value twice, like `count of approvals plus count of approvals is 4`, the second read gives no entry of its own when its name, its value and its locations all match the first's, as [location.merged](#where-a-value-was-read) says, and the rest keep their order.

## Messages

**[message.row]** Every failed row SHOULD have a `message`, a line of plain text that says what Ergo found, never what the check expected, so someone who doesn't read policies can follow it. A row that passed MUST have no `message`. The message SHOULD be worked out from the policy, the input and the params only, so the same policy, input and params always give the same messages.

Follows from:

- [row.parts](#what-a-row-shows): a row that passed has no `message`.
- [problems.all_said](#which-problems-a-message-says): what the message says, and in which order.

<!-- examples: message.row -->

**Examples**

| Check    | Input                                | Result        |
|----------|--------------------------------------|---------------|
| `x is 3` | `{"things": [{"id": "t1", "x": 3}]}` | satisfied     |
| `x is 3` | `{"things": [{"id": "t1", "x": 4}]}` | value, x is 4 |

<!-- end examples -->

**[message.value]** A row that failed with cause `value` SHOULD name each value it compared, as `<name> is <value>`, joined with `, and `, in the order of the row's `inputs`. `<name>` is the input's name as the row's `inputs` show it.

Follows from:

- [message.print](#messages): how a value prints.
- [message.worked_out](#messages), [message.followed_by](#messages): how a side that Ergo works out prints.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: message.value -->

**Examples**

| Check                               | Input                                                                                                           | Result                                                                                  |
|-------------------------------------|-----------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------|
| `x is 3`                            | `{"things": [{"id": "t1", "x": 4}]}`                                                                            | value, x is 4                                                                           |
| `approver is not author`            | `{"things": [{"id": "t1", "approver": "ana", "author": "ana"}]}`                                                | value, approver is "ana", and author is "ana"                                           |
| `opened is before $params.deadline` | `{"things": [{"id": "t", "opened": "2026-10-02T10:00:00Z"}]}`<br>params: `{"deadline": "2026-10-01T00:00:00Z"}` | value, opened is "2026-10-02T10:00:00Z", and $params.deadline is "2026-10-01T00:00:00Z" |

<!-- end examples -->

**[message.cause]** A row that failed with any other cause SHOULD name only the inputs in that state, except that a check's own row that fails as `absent` or `null` SHOULD name every input read from the subject or an item that is missing or `null`: `c.z is d.z` with `c` `{}` and `d` `null` says `c.z is missing, and d is null`. Each input SHOULD be named by the state it ended in:

- `absent`: `<name> is missing`.
- `null`: `<name> is null`.
- `unusable`: `<name> is <value>, which isn't <kind>`.
- `not_an_object`: `<name> is <value>, which isn't an object`, where `<name>` for the subject itself is the subject's name, and `the subject` where the report has no name for it.
- `ambiguous`: each item that ties as `item <N>`, joined with ` and `, then ` of <list> tie on <key>`, naming the key they were sorted by. On a `for` line with two items, a tie in the first list names the key of the first item, and a tie in the second list the key of the second item, like `item 1 and item 2 of p.items tie on hi` under `first of ws sorted by w as p, first of p.items sorted by hi as q`.

Follows from:

- [message.print](#messages): how a value prints.
- [message.items](#messages): how an item is named.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: message.cause -->

**Examples**

| Check                                                                | Input                                                                                   | Result                                              |
|----------------------------------------------------------------------|-----------------------------------------------------------------------------------------|-----------------------------------------------------|
| `x is 3`                                                             | `{"things": [{"id": "t1", "x": "3"}]}`                                                  | unusable, x is "3", which isn't a number            |
| `x is 3`                                                             | `{"things": ["t1"]}`                                                                    | not_an_object, thing is "t1", which isn't an object |
| `for: last of commits sorted by ts as commit`<br>`commit.ok is true` | `{"things": [{"id": "t1", "commits": [{"ts": 1, "ok": true}, {"ts": 1, "ok": true}]}]}` | ambiguous, item 1 and item 2 of commits tie on ts   |

<!-- end examples -->

**[message.print]** A message SHOULD print a value as JSON, with `, ` between items, `: ` after keys and the keys sorted, within these limits:

- Text over 60 code points keeps its first 60, and ends with `…` before the closing quote.
- A list over 3 items shows its first 3, and then `and N more` as its last item, where N counts the items after the third.
- An object whose JSON is over 80 characters prints as `an object with N keys`, or `an object with 1 key`.
- A line separator (U+2028, U+2029 or U+0085) inside text, or inside a name, is written as `\u2028`, `\u2029` or `\u0085`, so a message stays on one line.

<!-- examples: message.print -->

**Examples**

| Check    | Input                                                                                                | Result                                                                                               |
|----------|------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------|
| `x is 3` | `{"things": [{"id": "t1", "x": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaébcd"}]}` | unusable, x is "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé…", which isn't a number |
| `x is 3` | `{"things": [{"id": "t1", "x": ["a", "b", "c", "d", "e"]}]}`                                         | unusable, x is ["a", "b", "c", and 2 more], which isn't a number                                     |
| `x is 3` | `{"things": [{"id": "t", "x": "a\u2028b"}]}`                                                         | unusable, x is "a\u2028b", which isn't a number                                                      |

<!-- end examples -->

**[message.worked_out]** A value Ergo works out, like a `count of`, a `sum of`, a `plus` or an elapsed time, SHOULD be printed as the number it gave, under the name of that side, not as the values it came from.

Follows from:

- [tally.inputs](#counts-and-sums-in-sentences): the name and the number of a side Ergo works out.

**[message.followed_by]** A side written with `followed by` SHOULD be printed as the text it joins to, under the name of that side.

Follows from:

- [message.print](#messages): how the text prints.

**[message.items]** An `every` or `some`, and a `for` line, SHOULD list only the items that failed, each as `item N of <list>: ` and then what was found there, counted from 1 and joined with `; `. On a plain walk, what was found is named by the rest of the path after the item, and on a `for` line as [message.alias](#messages) says. After three items, the message SHOULD end with `; and N more`, where N counts the items after the third, or pairs of items on a `for` line with two items, and never sentences. On a `for` line over one list, the part of a sentence that doesn't walk a list goes with its item, whenever the item is shown, and isn't counted.

An item of a list in a list SHOULD name both lists, the outer item first. On a plain walk, which has no alias, the inner list is named by its path from the outer item. On a `for` line it is named as written, with its alias. When no step sits between two positions, the inner list is named `it`. Within an item, what a sentence found in the items of a list under it SHOULD come before a part it couldn't read. How the parts of several sentences of a `for` line are joined is in [message.join.for](#messages).

Follows from:

- [problems.item_order](#which-problems-a-message-says): the items come in list order.
- [row.parts.kinds](#what-a-row-shows), [row.parts.for](#what-a-row-shows): the entries of the items give the same names and messages, and their inputs keep their paths with positions.

<!-- examples: message.items -->

**Examples**

| Check                                                                                 | Input                                                                                 | Result                                                                             |
|---------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------|------------------------------------------------------------------------------------|
| `every tests.ok is true`                                                              | `{"things": [{"id": "t1", "tests": [{"ok": true}, {"ok": false}, {}]}]}`              | absent, item 2 of tests: ok is false; item 3 of tests: ok is missing               |
| `for: every commits as commit, every commit.reviews as review`<br>`review.ok is true` | `{"things": [{"id": "t1", "commits": [{"reviews": [{"ok": true}, {"ok": false}]}]}]}` | value, item 1 of commits: item 2 of commit.reviews: review.ok is false             |
| `count of x[0][0] named by zz is 1`                                                   | `{"things": [{"id": "t", "x": [[[1]]], "zz": "a"}]}`                                  | not_an_object, item 1 of x: item 1 of it: item 1 of it is 1, which isn't an object |

<!-- end examples -->

**[message.items.not_an_object]** An item that isn't an object, `null` included, SHOULD be named with no colon, as `item N of <list> is <value>, which isn't an object`, when a sentence, a `count of`, a `sum of` or a `whose` reads a field of it, and on a `for` line when a `whose` reads a field of it. A `for` line on a subject that isn't an object SHOULD name the subject the same way, by the subject's name. That form is only for a focus that is the item itself. When the focus is past the item, the message SHOULD name the item, then the rest of the path after a colon, then what was found there, on a `for` line too. A `whose` that doesn't read the focus SHOULD name the item alone.

Follows from:

- [walk.items](#every-and-some): what the focus is, and that a focus that isn't an object fails a check that reads a field of it.
- [message.cause](#messages): how `not_an_object` reads.

<!-- examples: message.items.not_an_object -->

**Examples**

| Check                                                                                             | Input                                                                                    | Result                                                                                                         |
|---------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------|
| `from: every xs`<br>`identified_by: its value`<br>`for: every ys whose k is 1 as y`<br>`y.k is 1` | `{"xs": [3]}`                                                                            | not_an_object, thing is 3, which isn't an object                                                               |
| `count of commits whose signed is true is 3`                                                      | `{"things": [{"id": "t", "commits": [null, {"signed": true}, 5]}]}`                      | not_an_object, item 1 of commits is null, which isn't an object; item 3 of commits is 5, which isn't an object |
| `for: last of xs.meta sorted by t as x`<br>`x.v is 1`                                             | `{"prs": [{"id": "p", "xs": [{"meta": {"t": 2, "v": 1}}, {"meta": {"v": 9}, "t": 1}]}]}` | absent, item 2 of xs: meta: t is missing                                                                       |

<!-- end examples -->

**[message.items.tally]** A `count of` or a `sum of` SHOULD name every item it can't read, in list order, whatever its cause, as an `every` does. An item it can't read is one whose `whose` can't read its focus, whose value is missing, whose value is `null` or not a number in a `sum of`, that isn't an object, or whose inner list fails while walking. It SHOULD NOT name an item it left out, or an item whose value only changed the count or the sum.

Follows from:

- [tally.walk](#counts-and-sums-in-sentences), [tally.whose](#counts-and-sums-in-sentences): which items a `count of` or a `sum of` can't read, and which it leaves out.
- [row.parts.items](#what-a-row-shows): an item that couldn't be read is a failed part, and an item that only changed the count or the sum isn't.
- [problems.all_said](#which-problems-a-message-says): the row's cause.

<!-- examples: message.items.tally -->

**Examples**

| Check                                   | Input                                                                         | Result                                                                                                           |
|-----------------------------------------|-------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------|
| `sum of commits.n is 5`                 | `{"things": [{"id": "t", "commits": [{"kind": "code", "n": 2}, "s", null]}]}` | not_an_object, item 2 of commits is "s", which isn't an object; item 3 of commits is null, which isn't an object |
| `count of xs whose v is 1 is $params.n` | `{"things": [{"id": "t", "xs": [{}, {}]}]}`<br>params: `{}`                   | absent, $params.n is missing; item 1 of xs: v is missing; item 2 of xs: v is missing                             |

<!-- end examples -->

**[message.items.roots]** A root here is a name read from a field of the subject, `$params`, `$input`, an alias, a part or a parent. When a root on the right of the phrase after `every` or `some` is missing, `null`, or of a type the phrase can't use whatever the item holds, no item can pass, and its problem SHOULD be said once, first, with no item in front. Each item that fails on its own SHOULD follow, in list order. A root anywhere in a relative clause SHOULD be said the same way, once. Params that aren't an object are a root too, and each item or the list comes after them. When several roots can't be read, each SHOULD be named, whatever its cause, and the list's own problem comes after them.

A root SHOULD be named as the plain check names it: by its whole path as written when it is missing, and a `named by` key that can't be read alone, unless the steps before the key are missing. A root's positions SHOULD be named as items of that root. When a root walks a list of its own and an item of that list can't be read, the message SHOULD name that item of the root's list, with no item of the phrase, three at most, as an `every` does. A problem of the pair SHOULD stay with its item.

Follows from:

- [problems.where_said](#which-problems-a-message-says): a root is said once, with no item in front, and on a `for` line a name keeps in front only the item it depends on, so only a name read against the focus gets the item of the phrase.
- [problems.all_said](#which-problems-a-message-says): the roots, then the list, then the items, and the row's cause.
- [problems.item_order](#which-problems-a-message-says): the roots come worst cause first and then by name.
- [for.roots](#for), [tally.whose](#counts-and-sums-in-sentences), [walk.flaws](#every-and-some): when a root is read, once and before any item.

<!-- examples: message.items.roots -->

**Examples**

| Check                                                                                     | Input                                                                                                 | Result                                                          |
|-------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------|
| `every xs.v, if any, is not in $params.q`                                                 | `{"prs": [{"id": "p", "xs": []}]}`<br>params: `{"q": "s"}`                                            | unusable, $params.q is "s", which isn't a list                  |
| `every xs.n is in $params.envs.name`                                                      | `{"prs": [{"id": "p", "xs": [{"n": "a"}, {"n": "b"}]}]}`<br>params: `{"envs": [{"name": "a"}, null]}` | unusable, item 2 of $params.envs is null, which isn't an object |
| `from: prs`<br>`identified_by: id`<br>`has: {pl: c}`<br>`every xs.v equals pl named by k` | `{"prs": [{"id": "p", "k": "z", "xs": [{"v": 5}]}]}`                                                  | absent, pl named by k is missing                                |

<!-- end examples -->

**[message.items.clause]** When a relative clause compares the item's value with a root, with `is`, `is not`, `is one of`, `is in` or a phrase that orders numbers or times, or with any phrase when the root is read through a key the item holds, the root SHOULD NOT hide the items the clause can't read. The root comes first, and then each item whose own value the clause can't read, in list order, whatever its cause, even when it fails no worse than the root. That holds in a `count of`, a `sum of`, an `every` and a `some` alike, and on a `for` line. An item whose focus isn't an object, so the clause can't read its field, is one of those items. With `starts with`, `matches` or `contains` and a root read without such a key, only the root is said for now.

The root SHOULD be an input of the assertion, once, and each such item an `item` entry under it, with its own read.

Follows from:

- [message.items.roots](#messages): how the root is said.
- [for.roots](#for): the same order on a `for` line.
- [tally.whose](#counts-and-sums-in-sentences), [walk.items](#every-and-some): an item the clause can't decide fails, with its own cause.
- [problems.all_said](#which-problems-a-message-says): the same order, and the row's cause, the worst of the root's and of every such item's, whatever the message leaves out.
- [row.parts.inputs](#what-a-row-shows): what the assertion and an item hold.

Known gaps: [OPEN.md](OPEN.md#left-for-a-later-pr)

<!-- examples: message.items.clause -->

**Examples**

| Check                                                                                              | Input                                                                                                 | Result                                                                                                           |
|----------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------|
| `from: ts`<br>`identified_by: its position`<br>`count of items whose w is at least $params.n is 1` | `{"ts": [{"id": "a", "items": [{"w": {"a": 1}}, {"w": null}]}]}`                                      | unusable, $params.n is missing; item 1 of items: w is {"a": 1}, which isn't a number; item 2 of items: w is null |
| `count of xs whose $input.m named by key is 1 is 0`                                                | `{"m": null, "things": [{"id": "a", "xs": [{"v": 1, "key": "a"}, {"v": 1}, {"v": 1, "key": null}]}]}` | absent, $input.m is null; item 2 of xs: key is missing; item 3 of xs: key is null                                |

<!-- end examples -->

**[message.items.order]** Inside one item, what the item can't read on its own SHOULD be named in the order the sentence reads it. What one relative clause can't read SHOULD be joined with `, and`. When several relative clauses of a `count of` or a `sum of` can't read the item, each SHOULD give its own part, with the item in front, in the order they are written. A root read through a key the item holds is still said once, first, whatever the item holds, and the key SHOULD be said once in the item, even when both sides of the phrase read a root through it. When the sentence also reads a name spelled like the item's, the item's name SHOULD be written as the walked path.

Follows from:

- [message.items.roots](#messages): the root comes first.
- [message.items](#messages): how the parts of the items are joined.

<!-- examples: message.items.order -->

**Examples**

| Check                                                     | Input                                                                                           | Result                                                                                                                                                                       |
|-----------------------------------------------------------|-------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `count of xs whose v is not $input.d.m named by key is 0` | `{"things": [{"id": "t", "xs": [null, {"key": "a", "tags": ["x"]}, {"tags": ["x"]}]}], "d": 3}` | not_an_object, $input.d is 3, which isn't an object; item 1 of xs is null, which isn't an object; item 2 of xs: v is missing; item 3 of xs: v is missing, and key is missing |

<!-- end examples -->

**[message.part]** A path through a part that breaks before the part is reached SHOULD say so, as `<part> can't be read: ` and then the value that stopped the read, named by the state it ended in as [message.cause](#messages) says. When it reads as `unusable`, its `<kind>` is `an object`, or `a list or an object` under an `every`, a `some`, a `count of` or a `sum of`. When the part is reached and what it holds can't take the next step, the message SHOULD name the part as the value, as `<part> is <value>, which isn't an object`.

Follows from:

- [parts.swap](#parts): a path that starts with a part's alias reads the part's path inside the subject.
- [name.part](syntax.md#naming-a-path): a path that starts with a part's alias is named with the alias.
- [message.cause](#messages): how a value that couldn't be used is named.

<!-- examples: message.part -->

**Examples**

| Check                                                                                                           | Input                                                     | Result                                                                          |
|-----------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------|---------------------------------------------------------------------------------|
| `from: things`<br>`identified_by: id`<br>`has: {cov: reports.coverage}`<br>`cov.pct is at least 80`             | `{"things": [{"id": "t", "reports": "none"}]}`            | unusable, cov can't be read: reports is "none", which isn't an object           |
| `from: things`<br>`identified_by: id`<br>`has: {cov: reports.coverage}`<br>`cov.pct is at least 80`             | `{"things": [{"id": "t", "reports": {"coverage": "x"}}]}` | unusable, cov is "x", which isn't an object                                     |
| `from: things`<br>`identified_by: id`<br>`has: {cov: reports.coverage}`<br>`every cov.files.pct is at least 80` | `{"things": [{"id": "t", "reports": "none"}]}`            | unusable, cov can't be read: reports is "none", which isn't a list or an object |

<!-- end examples -->

**[message.alias]** On a `for` line, a name read through an alias SHOULD be written as the policy wrote it, with its alias, wherever it is said: in the row's message, and in the names and messages of `failures`. That holds for an item a `whose` picked too. When the alias alone is all a sentence read, it SHOULD be written as the item, `item N of <list>`. A name not read through the alias, like a field of the subject, a param, `$input`, a name in `named by`, a worked-out value or another item, SHOULD be written as the policy wrote it too.

A path read through an alias SHOULD be cut where the read stopped. A `for` line's second list SHOULD be named as written, with the alias, in the lead of its items. An alias or a part SHOULD be named as the policy calls it, never with a `$` in front, a part on the right of a phrase too, and a name the policy writes with a `$`, like a `$params` or `$input` path, keeps it. A message SHOULD NOT change what the input held, so a value or a key that spells an alias prints as it is.

Follows from:

- [location.read](#where-a-value-was-read): where the read stopped.
- [message.items](#messages): the lead of an item.
- [message.print](#messages): how a value prints.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: message.alias -->

**Examples**

| Check                                                        | Input                                                                                             | Result                                                          |
|--------------------------------------------------------------|---------------------------------------------------------------------------------------------------|-----------------------------------------------------------------|
| `for: every commits as c`<br>`c.signed is true`              | `{"releases": [{"id": "r1", "commits": [{"signed": true}, {"signed": false}]}]}`                  | value, item 2 of commits: c.signed is false                     |
| `for: every commits as c`<br>`c.author does not equal owner` | `{"releases": [{"id": "r1", "owner": "ann", "commits": [{"author": "bob"}, {"author": "ann"}]}]}` | value, item 2 of commits: c.author is "ann", and owner is "ann" |
| `for: every commits as c`<br>`every c.files is a string`     | `{"releases": [{"id": "r1", "commits": [null]}]}`                                                 | null, item 1 of commits is null                                 |

<!-- end examples -->

**[message.join]** A check with several sentences SHOULD give the message of each sentence that failed, in the order of its sentences, joined with `; `. In an `any_of`, each option's message SHOULD start with the option's name and `: `, and the sentences that failed in one option are joined with `, and`. Outside a `for` line, the order of the sentences holds even when two of them walk the same list.

A message that is the same as one before it in the row SHOULD be left out, and so should a clause that repeats one before it in the same message, in any check, one with a single sentence too. A clause that an earlier sentence of the row already gave SHOULD be left out as well, in a check with several sentences, in an `any_of` option, among the sentences of one item on a `for` line, and among the clauses of a `$min_subjects` row, where a clause that [subjects.one_type](#requirements) gives after [subjects.every.same](#requirements) gave it is left out. Each sentence's own entry in `failures` still says its whole message.

Follows from:

- [row.parts.message](#what-a-row-shows): every clause of the row's message comes from an entry.

<!-- examples: message.join -->

**Examples**

| Check                                            | Input                                          | Result                                 |
|--------------------------------------------------|------------------------------------------------|----------------------------------------|
| `x is 1`<br>`y is 2`                             | `{"things": [{"id": "t1", "x": 2}]}`           | absent, x is 2; y is missing           |
| `one: x is 1`<br>`two: y is 2`                   | `{"things": [{"id": "t1", "x": 2}]}`           | absent, one: x is 2; two: y is missing |
| `for: every xs as x`<br>`x.k is 1`<br>`x.k is 2` | `{"things": [{"id": "t1", "xs": [{"k": 5}]}]}` | value, item 1 of xs: x.k is 5          |

<!-- end examples -->

**[message.join.for]** On a `for` line, an item SHOULD be named once, followed by the sentences that failed for it, joined with `, and`. These SHOULD each be a part of their own instead, with the item's lead in front, joined with `; `:

- Each pair of items that a sentence fails for, on a line with two lists. A sentence that doesn't read the second item joins the part of the first pair.
- Each item of another list that a sentence walks, like a list of the subject, under the first list's item.
- On a line with one list, a sentence that walks a list under the item, and a sentence beside it that doesn't.

The pairs SHOULD come in the order of the items, the first list's item and then the second's, not in the order of the sentences. When two sentences walk the same list under the item, their parts SHOULD come in the order of that list's items. When they walk different lists under the item, each list's items SHOULD come in list order, and the lists in the order of the sentences.

Follows from:

- [message.items](#messages): the lead of an item and of an item of a list in it.
- [message.join](#messages): the order of the sentences outside a `for` line.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: message.join.for -->

**Examples**

| Check                                                                                                         | Input                                                                                                | Result                                                                                                                                                  |
|---------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------|
| `for: every cs as c`<br>`every c.reviews.ok is true`<br>`c.a is 1`                                            | `{"things": [{"id": "t", "cs": [{"a": 2, "reviews": [{"ok": true}, {"ok": false}]}]}]}`              | value, item 1 of cs: item 2 of c.reviews: ok is false; item 1 of cs: c.a is 2                                                                           |
| `for: every prs as pr, some pr.approvers as approver`<br>`approver.state is "APPROVED"`<br>`pr.author is "z"` | `{"things": [{"id": "t", "prs": [{"author": "a", "approvers": [{"state": "X"}, {"state": "Y"}]}]}]}` | value, item 1 of prs: item 1 of pr.approvers: approver.state is "X", and pr.author is "a"; item 1 of prs: item 2 of pr.approvers: approver.state is "Y" |

<!-- end examples -->

**[message.applies]** An `$applies` row that rules a subject out SHOULD say what its filter found, as a check would.

Follows from:

- [scope.out](#scope): when a subject is out of scope.
- [message.value](#messages): what a row that failed with `value` says.

**[message.empty]** A `for` line that picks no item, because a `whose` leaves none or the list is empty, SHOULD print each list it read as found, as `<list> is <value>`, naming only the lists that a `whose` or a position narrowed, or that are empty. A `for` line whose sentence can't be checked at all, because a param it reads as a list isn't one, SHOULD print the list it read in the same way. When there's no list to print, it SHOULD print the check as the report writes it, then `is false`.

Follows from:

- [message.print](#messages): how the list prints.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: message.empty -->

**Examples**

| Check                                                                         | Input                                                        | Result                                 |
|-------------------------------------------------------------------------------|--------------------------------------------------------------|----------------------------------------|
| `for: first of commits whose signed is true as commit`<br>`commit.ok is true` | `{"things": [{"id": "t1", "commits": [{"signed": false}]}]}` | absent, commits is [{"signed": false}] |
| `for: first of commits whose signed is true as commit`<br>`commit.ok is true` | `{"things": [{"id": "t1", "commits": []}]}`                  | absent, commits is []                  |

<!-- end examples -->

**[message.from]** A `$min_subjects` row that failed because its `from` line couldn't be read SHOULD say where the read stopped, in the words of [message.cause](#messages). A path that stops at something that isn't a list or an object says what it found there. A subject read under another subject SHOULD name the path as it walks that parent's value, without the parent's name. When the read stops before its first step, the message SHOULD name where it starts: `$input`, or the parent subject's name.

A line that was read but gives too few subjects SHOULD say:

- The count, as [message.value](#messages) says, when it reads the keys of an object with `named by each of`, even when the object doesn't have one of the keys.
- That the object isn't a list, as `<name> is <value>, which isn't a list`, for any other line that ends at an object.
- What [subjects.keyed.list_before](#requirements) says, for a list before `named by each of`.

Follows from:

- [path.start](#reading-a-path): what the row says when the line reads params that aren't an object.

## Which problems a message says

These four rules hold for every row, whatever sentence it comes from. The rules for each sentence add to them. The shapes where an engine or a rule does something else are listed in [OPEN.md](OPEN.md#differs-from-the-general-rules).

**[problems.same_path]** A path MUST end the same way in every sentence it is read in: a plain check, a `count of` or a `sum of`, a `whose`, a one-line `every` or `some`, a `for` line, a child subject's checks, and a `from` line with its `$applies` row. A value that is missing in one of them MUST be missing in all of them.

Follows from:

- [path.absent](#reading-a-path), [path.unusable](#reading-a-path), [path.not_an_object](#reading-a-path): the outcomes a path can end in.

<!-- examples: problems.same_path -->

**Examples**

| Check                                                       | Input                                                               | Result                                                               |
|-------------------------------------------------------------|---------------------------------------------------------------------|----------------------------------------------------------------------|
| `count of fs plus count of es whose v is in $params.x is 0` | `{"things": [{"id": "t", "fs": null, "es": [{}]}]}`<br>params: `{}` | absent, $params.x is missing; fs is null; item 1 of es: v is missing |

<!-- end examples -->

**[problems.where_said]** What a message says about a problem depends on where the path is read:

1. A problem in something read from outside the item, which is the subject, `$input`, `$params`, a part or a parent, SHOULD be said once, before any item, with no item in front.
2. A problem in a path inside the item, or through an earlier `for` line's alias, SHOULD be said for each item it is about, with that item in front.

When a key is read from an input that isn't an object, the message SHOULD say once that the input isn't an object, with no item in front, then the params when they are read and aren't an object, and nothing about the items. See [path.not_an_object.key](#reading-a-path) for the one exception, an item that isn't an object in a `sum of`, a `count of` or an `add` on a `for` line, which the message names by its value.

Follows from:

- [message.items](#messages), [message.alias](#messages): how an item and an alias are named.
- [for.roots](#for): the roots of a `for` line, which an alias of an earlier line is one of.

<!-- examples: problems.where_said -->

**Examples**

| Check                                                                    | Input                                                                          | Result                                                                            |
|--------------------------------------------------------------------------|--------------------------------------------------------------------------------|-----------------------------------------------------------------------------------|
| `count of ys plus count of xs whose v equals $input.m named by key is 1` | `{"things": [{"id": "t", "xs": [], "ys": [1]}]}`                               | absent, $input.m is missing                                                       |
| `count of ys plus count of xs whose v equals $input.m named by key is 1` | `{"things": [{"id": "t", "xs": [], "ys": [1]}], "m": 3}`                       | unusable, $input.m is 3, which isn't an object                                    |
| `every xs.v is at least $params.min`                                     | `{"things": [{"id": "t", "xs": [{"v": 1}, {}]}]}`<br>params: `{"min": "a; b"}` | unusable, $params.min is "a; b", which isn't a number; item 2 of xs: v is missing |

<!-- end examples -->

**[problems.all_said]** A message SHOULD say every problem Ergo finds, once, in this order:

1. The roots, in the order of [problems.item_order](#which-problems-a-message-says).
2. The problem of the list a sentence or a line walks, when the list itself fails it: it is missing, `null`, not a list, or empty where an empty list fails, as [walk.lists](#every-and-some) and [tally.walk](#counts-and-sums-in-sentences) say.
3. What each item says on its own, in the order of the list.

The row's cause MUST be the worst cause of all of them, in the order [Causes](#causes) gives, and of them only: a value the check doesn't read MUST NOT change it.

Params that aren't an object follow the same rule: a check that doesn't read them MUST take the worst cause of what its row says, so a missing value it does read fails as `absent`, not `unusable`.

Follows from:

- [for.roots](#for): which names are roots on a `for` line.
- [message.join](#messages): how the parts of several sentences are joined.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), [differs from the general rules](OPEN.md#differs-from-the-general-rules) and [differs from the decisions](OPEN.md#differs-from-the-decisions)

<!-- examples: problems.all_said -->

**Examples**

| Check                                                       | Input                                                              | Result                                                                                                         |
|-------------------------------------------------------------|--------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------|
| `count of items whose w is at least $params.n is 1`         | `{"ts": [{"id": "a", "items": [{"w": "s"}, {}]}]}`                 | unusable, $params.n is missing; item 1 of items: w is "s", which isn't a number; item 2 of items: w is missing |
| `count of fs plus count of es whose v is in $params.x is 0` | `{"things": [{"id": "t", "fs": "s", "es": [{}]}]}`<br>params: `{}` | unusable, $params.x is missing; fs is "s", which isn't a list or an object; item 1 of es: v is missing         |

<!-- end examples -->

**[problems.item_order]** The message of a row SHOULD put its problems in this order:

1. The roots of one sentence come first, worst cause first and then by name. The roots of several sentences, and of a `for` line's own `whose`, follow the order [for.roots](#for) gives on a `for` line and [message.join](#messages) outside one.
2. The items of a list come after the roots, in the order of the list and never sorted by cause.

A field of the subject, a `$params` or `$input` path, a part, and a key after `named by` read from a ref or from a field are all roots, whichever side of the phrase they are on, so one order holds for all of them. The list a sentence or a line walks isn't a root: its own problem SHOULD come after the roots, as [problems.all_said](#which-problems-a-message-says) says.

<!-- examples: problems.item_order -->

**Examples**

| Check                               | Input                                                       | Result                                                                                                                 |
|-------------------------------------|-------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------|
| `sum of xs.v plus sum of ys.v is 0` | `{"things": [{"id": "t", "xs": [{}, {}], "ys": [{}, {}]}]}` | absent, item 1 of xs: v is missing; item 2 of xs: v is missing; item 1 of ys: v is missing; item 2 of ys: v is missing |
| `m named by $params.k is 1`         | `{"things": [{"id": "t", "m": "s"}]}`<br>params: `{}`       | unusable, m is "s", which isn't an object; $params.k is missing                                                        |
| `m named by $params.k is 1`         | `{"things": [{"id": "t", "m": null}]}`<br>params: `{}`      | absent, $params.k is missing; m is null                                                                                |

<!-- end examples -->

## Where a value was read

**[location]** Every entry in a row's `inputs` MUST have `locations`, and every entry in a check's `$refs`, every entry in the `inputs` of an entry of `failures` and every `item` entry in `failures` SHOULD have them: a list of where Ergo read the value or where the item sits. In a row's `inputs` a location MUST, and in the other places above it SHOULD, be a JSON Pointer ([RFC 6901](https://www.rfc-editor.org/rfc/rfc6901)) from the root of the input, or, for a value read from the params, `$params:` followed by a pointer from the root of the params. List positions count from 0, and a key is escaped as RFC 6901 says, `~` as `~0` and `/` as `~1`. An `option` or an `assertion` entry SHOULD have one location, which points into the policy: `$policy:` followed by a pointer from the root of the policy. Locations MUST NOT change `passed`, `cause` or a value. `[]` means no location could be given, like for a read that starts at a name nothing holds.

Follows from:

- [Conformance](#conformance): a location in a row's `inputs` is in the verdicts class, and one anywhere else in the full report class.
- [row.parts.kinds](#what-a-row-shows): the four kinds of entries in `failures`.

**[location.start]** In a row's `inputs` these locations MUST be as follows, and everywhere else they SHOULD:

- A subject's location points at where it is in the input, whether it is read from a list or from an object's values.
- A subject listed by `named by each of` whose key isn't in the object points at the object.
- A child subject's location starts at its parent's.
- A path starts at the location of the value it starts at: the subject, a part, an alias or a parent's name, the root of the input for `$input`, and the root of the params for `$params`.

Follows from:

- [location](#where-a-value-was-read): what a location is.
- [subjects.distinct.locations](#requirements): a location read through a subject read with `every distinct` is listed once for each copy.

**[location.read]** A path's location goes as far as its read went, and never to a value Ergo didn't read. In a row's `inputs` its location MUST, and everywhere else it SHOULD, point at:

- the value it read, when it ends `found` or `null`;
- the last value it read, when it ends `absent` or `unusable`: the object without the key, the list too short for the index, or the value that couldn't hold the step;
- the subject, when it ends `not_an_object`.

So a position read on an object points at the object, even when the object has a key written like the position. A ref step or a field step adds the key it read, and when that key can't be read, the path stops before the step. A path into params that aren't given points at `$params:`.

Follows from:

- [location.each](#where-a-value-was-read): an entry that holds one value for each item of a list, like a walk or a `count of` on a list that is missing, follows that rule instead, so it can have no location at all.

**[location.one]** An entry that shows the value of one path, like the entry of [path.inputs](#what-a-row-shows) or of a field step, MUST have one location in a row's `inputs`, and SHOULD everywhere else, `failures` included. A path read through a subject read with `every distinct`, and a path read inside an item `distinct` kept, have one location for each copy instead.

Follows from:

- [location.read](#where-a-value-was-read): where that location points.
- [subjects.distinct.locations](#requirements): a location read through a subject read with `every distinct` is listed once for each copy.
- [walk.distinct](#every-and-some): an item `distinct` kept lists the location of every copy.

**[location.refs]** An entry in `$refs` SHOULD have its ref's location, and SHOULD keep it when [violations](#violations) adds the entry to a violation's `inputs`.

Follows from:

- [value.refs](#values): the entries of a check's `$refs`.
- [location.read](#where-a-value-was-read): where a ref's location points.

**[location.merged]** When a row lists an input once though several checks or filters read it, like an `all_of`, an `any_of`, a `for` line, an `$applies` row or a check that reads it twice, two reads MUST give one entry when their name, their value and their locations all match, and MUST each keep an entry otherwise, so two reads that print the same name and value but come from different places, like a parent's `b.x` and a child's own `.b.x`, each keep one. The entries of an `all_of`, an `any_of`, a `for` line and an `$applies` row MUST be sorted by name, then value, then locations.

Follows from:

- [row.inputs_once](#what-a-row-shows): a check that reads the same value twice keeps the order of its other entries.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[location.each]** An entry that holds a value for each item, like a walk's or a list's on a `for` line, MUST have one location per value, in the same order, in a row's `inputs`, and SHOULD everywhere else. A walk that stopped before it walked anything holds `[]` and has no locations.

Follows from:

- [walk.inputs](#every-and-some), [for.inputs](#for): the entries that hold a value for each item.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[location.worked_out]** In a row's `inputs` these entries MUST have these locations, and everywhere else they SHOULD:

- An entry whose value Ergo works out, the number of a `count_of`, `sum_of`, `add` or `elapsed` side, has the locations of the entries shown for that side after it, in their order, once each, leaving out the entry of the field a field step reads, as the path's own entry does: `n named by p plus q` points at `/n/k` and `/q`, not at `/p`.
- The `$min_subjects` entry has the location of each subject it counts, in the order of the rows.
- The `$unique_ids` and `$unique_ancestor_ids` entries have the location of the id of every subject that shares one, in the order the ids are listed, then of the subjects.
- The entries of `$well_formed` read the policy and have no locations, and nor do the entries that list problems with the input or the params.

Follows from:

- [location.read](#where-a-value-was-read): a field step adds the key it read, so the path's own entry doesn't point at the field.
- [tally.inputs](#counts-and-sums-in-sentences): the entries shown for a side Ergo works out.
- [subjects.distinct.copies](#requirements): the `$min_subjects` and `$unique_ids` entries of a subject read with `every distinct`.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[location.failed_items]** An `item` entry in `failures`, of a check's row or of an `$applies` row, SHOULD have `locations`: where the item sits, and for an item `distinct` kept, every copy, in the order the walk reads them. Its `value` SHOULD be the item, or what its alias stands for. What was read inside the item, like the title in `every pull_requests.title as t`, or the sort key that tied in `first of owners sorted by name`, SHOULD be one of its `inputs`, with its own `locations`, which stop where the read stopped. A walk that stopped before it walked anything SHOULD give where it stopped. An alias holds the value it was read as, so a path that starts with an alias starts at that value's location.

Follows from:

- [location.read](#where-a-value-was-read): where a read stopped.
- [walk.distinct](#every-and-some): an item `distinct` kept lists the location of every copy.
- [row.parts.locations](#what-a-row-shows), [location](#where-a-value-was-read): an `option` and an `assertion` entry have `locations` in the policy.

## `present`

`present` takes a path and asks whether the field is there.

**[present.pass]** It MUST pass when its path ends `found`, whatever the value is: the empty string, `false`, `0`, an empty list and an empty object count.

<!-- examples: present.pass -->

**Examples**

| Check      | Input                                    | Result    |
|------------|------------------------------------------|-----------|
| `x exists` | `{"things": [{"id": "t1", "x": ""}]}`    | satisfied |
| `x exists` | `{"things": [{"id": "t1", "x": false}]}` | satisfied |
| `x exists` | `{"things": [{"id": "t1", "x": {}}]}`    | satisfied |

<!-- end examples -->

**[present.missing]** It fails with cause `value` when its path ends `absent` or `null`. Whether the field is there is the question it asks, so "it isn't" is a sound answer, and the cause says so.

**[present.no_params]** On a path into the params, it fails with cause `absent` instead when there are no params. Then the params weren't given at all, so Ergo can't tell whether the field would be there, and a policy run without its params fails instead of ruling every subject out. When the params are an object without the field, it fails with `value` as usual.

**[present.other]** It fails with the outcome as its cause when its path ends any other way: `not_an_object` or `unusable`. A ref step whose ref can't be read keeps the ref's cause too, even `absent` or `null`, because then the field it looks for is unknown, not missing.

**[present.filter]** A `present` filter that fails with cause `value` rules the subject out, whatever the other filters give. Its `$applies` row fails with cause `value`, and the subject gets no other rows. Any other cause fails the requirement, as it does for every filter. **[applies.inputs]** The `$applies` row lists each path its filters read once, sorted by name.

## `missing`

`missing` takes a path and asks whether the field is missing. It's the opposite of `present`.

**[missing.pass]** It passes where `present` would fail with cause `value`: when its path ends `absent` or `null`.

**[missing.fail]** It MUST fail with cause `value` where `present` would pass, so a field that is there fails it whatever it holds, `false` and the empty string included. Everywhere else it MUST fail with the cause `present` would give.

Follows from:

- [present.no_params](#present): with no params, a path into the params fails as `absent`, so a `missing` check on it fails as `absent` instead of passing.

<!-- examples: missing.fail -->

**Examples**

| Check              | Input                                    | Result                                              |
|--------------------|------------------------------------------|-----------------------------------------------------|
| `x does not exist` | `{"things": [{"id": "t1", "x": false}]}` | value, x is false                                   |
| `x does not exist` | `{"things": [{"id": "t1", "x": ""}]}`    | value, x is ""                                      |
| `x does not exist` | `{"things": ["t1"]}`                     | not_an_object, thing is "t1", which isn't an object |

<!-- end examples -->

**[missing.filter]** As a filter, it rules out a subject whose field is there, with cause `value`, as any filter does.

## `equals`

`equals` takes a path and a value, and asks whether the field equals the value.

**[equals.pass]** It passes when its path ends `found` or `null` and the value read [equals](#values) the value. So a `null` value passes on a field that's there and `null`.

**[equals.fail]** It MUST fail with:

- the path's outcome as its cause when the path ends anything but `found` or `null`, a missing field included, even when the value is `null`;
- `null` when the field is `null` and the value isn't;
- `unusable` when the field was read and it and the value have different types, except against a `null` value, so a number held as text can't rule a subject out;
- `value` otherwise.

Against a `null` value, a field that was read and isn't `null` MUST fail with `value`, whatever its type.

<!-- examples: equals.fail -->

**Examples**

| Check      | Input                                   | Result                                   |
|------------|-----------------------------------------|------------------------------------------|
| `x is "a"` | `{"things": [{"id": "t1", "x": "b"}]}`  | value, x is "b"                          |
| `x is "a"` | `{"things": [{"id": "t1", "x": null}]}` | null, x is null                          |
| `x is 1`   | `{"things": [{"id": "t1", "x": "1"}]}`  | unusable, x is "1", which isn't a number |

<!-- end examples -->

## `in`

`in` takes a path and a list of values, and asks whether the field is one of them.

**[in.values]** The values are a list whose items are values, or a ref to a list. The values all have one type, leaving `null` aside. When the ref reads something other than a list, or the values read through refs have more than one type, the check fails as `unusable`. A list read through a ref is data, so an object in it that looks like a ref is compared as an object.

**[in.pass]** It passes when its path ends `found` and the value read [equals](#values) one of the values.

**[in.fail]** It fails with the path's outcome as its cause when the path ends anything but `found`, so a missing or `null` field fails even when the values hold `null`. When the field was read, it fails with `unusable` when its type isn't the type of the values, and with `value` otherwise, an empty list of values included.

## `has_type`

`has_type` takes a path and a `type`, one of `list`, `string`, `number`, `boolean` and `object`, and asks whether the field has that JSON type. It's what the sentence `is a <type>` reads into, see [sentence.phrase.type](syntax.md#phrases).

**[has_type.pass]** It passes when its path ends `found` and the value has the type.

**[has_type.fail]** It fails with the path's outcome as its cause when the path ends anything but `found`. A value of any other type fails with `value`, because checking the type is what it's for.

## `lacks_type`

`lacks_type` takes a path and a `type`, like `has_type`, and asks whether the field has another JSON type. It's what the sentence `is not a <type>` reads into, see [sentence.phrase.type](syntax.md#phrases).

**[lacks_type.pass]** It passes when its path ends `found` and the value doesn't have the type.

**[lacks_type.fail]** It fails with the path's outcome as its cause when the path ends anything but `found`, so a missing or `null` field fails it, as it fails `has_type`. A value of the type fails with `value`.

## `not_in`

`not_in` takes a path and a list of values, written like the values of [`in`](#in), and asks whether the field is none of them. It's what the sentences `is not one of` and `is not in` read into, see [sentence.phrase.one_of](syntax.md#phrases).

**[not_in.pass]** It passes when its path ends `found`, the value read has the type of the values, and it [equals](#values) none of them. Any value passes when the list is empty.

**[not_in.fail]** It fails with the path's outcome as its cause when the path ends anything but `found`, so a missing or `null` field fails even when the values hold `null`. When the values can't be used, as [in.values](#in) says, or the field has another type than the values, it fails as `unusable`, as `in` does. When the field equals one of the values, it fails with `value`.

## `non_empty_string`

`non_empty_string` takes a path and asks whether the field is a string with something in it.

**[non_empty_string.pass]** It MUST pass when its path ends `found` and the value is a string with at least one character. A string of spaces passes.

<!-- examples: non_empty_string.pass -->

**Examples**

| Check                     | Input                                  | Result         |
|---------------------------|----------------------------------------|----------------|
| `x is a non-empty string` | `{"things": [{"id": "t1", "x": " "}]}` | satisfied      |
| `x is a non-empty string` | `{"things": [{"id": "t1", "x": ""}]}`  | value, x is "" |

<!-- end examples -->

**[non_empty_string.fail]** It fails with the path's outcome as its cause when the path ends anything but `found`. When the field was read, it fails with `value`, whatever its type, because checking the type is what it's for.

## `not_non_empty_string`

`not_non_empty_string` takes a path and asks whether the field is anything but a string with something in it. It's what the sentence `is not a non-empty string` reads into.

**[not_non_empty_string.pass]** It MUST pass when its path ends `found` and the value isn't a string with a character in it, so the empty string passes, and so does a value of any other type, like a number, a list or an object.

**[not_non_empty_string.fail]** It MUST fail with the path's outcome as its cause when the path ends anything but `found`. A string with at least one character MUST fail it with `value`.

## `empty_string_or_list` and `not_empty_string_or_list`

`empty_string_or_list` takes a path and asks whether the field is `""` or `[]`. `not_empty_string_or_list` asks whether it's a string or a list with something in it. They're what the sentences `is empty` and `is not empty` read into, see [sentence.phrase.empty](syntax.md#phrases).

**[empty_string_or_list.pass]** `empty_string_or_list` MUST pass when its path ends `found` and the value is the empty string or an empty list. `not_empty_string_or_list` MUST pass when its path ends `found` and the value is a string with at least one character or a list with at least one item.

<!-- examples: empty_string_or_list.pass -->

**Examples**

| Check            | Input                                   | Result    |
|------------------|-----------------------------------------|-----------|
| `x is empty`     | `{"things": [{"id": "t1", "x": []}]}`   | satisfied |
| `x is empty`     | `{"things": [{"id": "t1", "x": ""}]}`   | satisfied |
| `x is not empty` | `{"things": [{"id": "t1", "x": "  "}]}` | satisfied |

<!-- end examples -->

**[empty_string_or_list.fail]** Both fail with the path's outcome as their cause when the path ends anything but `found`. A value that's neither a string nor a list, like a number, a boolean or an object, fails with `unusable`. Otherwise they fail with `value`.

## `range`

`range` takes a path, a `min` and a `max`, and asks whether the field is a number between them, both included.

**[range.pass]** It passes when its path ends `found`, the value is a number, and `min <= value <= max`, compared by value.

**[range.fail]** It fails with the path's outcome as its cause when the path ends anything but `found`, and with `unusable` when the value isn't a number. A number outside the range fails with `value`.

## `outside_range`

`outside_range` takes a path, a `min` and a `max`, like `range`, and asks whether the field is a number below `min` or above `max`. It's what the sentence `is not between` reads into.

**[outside_range.pass]** It passes when its path ends `found`, the value is a number, and `value < min` or `value > max`, compared by value.

**[outside_range.fail]** It fails with the path's outcome as its cause when the path ends anything but `found`, and with `unusable` when the value isn't a number, as `range` does. A number from `min` to `max` fails with `value`.

## `matches_any` and `not_matches_any`

`matches_any` takes a path and a list of patterns, and asks whether the field is a string that at least one of them matches. `not_matches_any` asks whether it's a string that none of them match.

**[patterns.syntax]** A pattern is a regular expression in [RE2 syntax](https://github.com/google/re2/wiki/Syntax), run on code points. So there's no lookahead and no backreference. `.` doesn't match a newline, `$` only matches at the very end of the string, and `(?i)` turns on case-insensitive matching. `\d`, `\w`, `\s` and `\b` only know ASCII, as in RE2: `\d` is `0` to `9`, `\w` is those, `A` to `Z`, `a` to `z` and `_`, `\s` is tab, line feed, form feed, carriage return and space, and `\b` is where a `\w` character meets a character that isn't one, or the start or end of the string. `\D`, `\W`, `\S` and `\B` are the opposites. So `^\d$` doesn't match `٣`, and `^a\b` matches `aé`. `(?i)` still folds case, so `(?i)^\w$` matches `ſ`, a long s. A pattern isn't anchored: `svc_` matches `my_svc_account`.

**[patterns.list]** The patterns are a list whose items are strings or refs, or a ref to a list. When a ref reads something other than a list, or a pattern that isn't a string or isn't valid, the check fails with `unusable`.

**[patterns.pass]** `matches_any` passes when its path ends `found`, the value is a string, and at least one pattern matches it. `not_matches_any` passes when its path ends `found`, the value is a string, and no pattern matches it. So with no patterns, `matches_any` always fails and `not_matches_any` passes on any string.

**[patterns.fail]** Both fail with the path's outcome as their cause when the path ends anything but `found`, and with `unusable` when the value isn't a string. Otherwise they fail with `value`.

## `includes` and `excludes`

`includes` takes a path and either one value or a list of values. With one value, it asks whether the field is a list that contains it, and with a list, whether it contains every one of them. `excludes` asks whether the field is a list that contains none of them. To look for each value of a list, a sentence writes `contains all of`, `contains some of` or `contains none of`.

**[contains.value]** One value is one value, so a list given as the value MUST be looked for as a list inside the field. A path to the value is read as any path is, and never walks a list: a list it ends at is one value, and a list it meets on the way ends it `unusable`. `$input` on its own is the whole input, one value. The path MUST be in the check's `$refs` under the name it is written with, and when it can't be read, with `null` and the location where the read stopped.

A list of values has at least one item, and its items are values. It can be a ref, and when the ref reads something other than a list with at least one item, the check MUST fail as `unusable`, because an empty list would pass every field. The values have one type, leaving `null` aside, and so do the field's items and the values together, so a number is never looked for in a list of text. When the values read through refs have more than one type, the check MUST fail as `unusable`.

Follows from:

- [walk.right](#compare): the path of a phrase that takes one value isn't walked.
- [path.unusable](#reading-a-path): a list met on the way can't take the next step.
- [path.not_an_object](#reading-a-path): a path from `$input` whose first step is a key ends `not_an_object` on an input that is a list, with or without a `named by` after it, and one whose first step is a position reads that item.
- [problems.where_said](#which-problems-a-message-says): inside a relative clause, that `$input` is said once, with no item in front.
- [contains.fail](#includes-and-excludes): the field's items and the values of more than one type.
- [location.read](#where-a-value-was-read): where the read stopped.

<!-- examples: contains.value -->

**Examples**

| Check                               | Input                                                                 | Result                                                                     |
|-------------------------------------|-----------------------------------------------------------------------|----------------------------------------------------------------------------|
| `x contains none of $params.banned` | `{"things": [{"id": "t1", "x": ["a"]}]}`<br>params: `{"banned": []}`  | unusable, $params.banned is [], which isn't a list with at least one value |
| `x contains none of $params.banned` | `{"things": [{"id": "t1", "x": ["a"]}]}`<br>params: `{"banned": "a"}` | unusable, $params.banned is "a", which isn't a list                        |

<!-- end examples -->

**[contains.pass]** `includes` passes when its path ends `found`, the value is a list, and an item [equals](#values) the value, or with a list of values, when each of them equals an item. `excludes` passes when its path ends `found`, the value is a list, and no item equals the value, or any of the values. So an empty list fails `includes` and passes `excludes`.

**[contains.fail]** Both fail with the path's outcome as their cause when the path ends anything but `found`, and with `unusable` when the value isn't a list, a string or an object included, or when its items and the values have more than one type, leaving `null` aside. Otherwise they fail with `value`. An empty list holds no type, so it fails `includes` with `value`.

## `includes_some` and `not_includes_all`

`includes_some` takes a path and a list of values, and asks whether the field is a list that contains at least one of them. `not_includes_all` asks whether it's a list that lacks at least one of them. They're what the sentences `contains some of` and `does not contain all of` read into.

**[contains_some.values]** The values are as [contains.value](#includes-and-excludes) says for a list of values: at least one item, all of one type, and read through a ref when it's a ref.

**[contains_some.pass]** `includes_some` passes when its path ends `found`, the value is a list, and some item [equals](#values) one of the values. `not_includes_all` passes when its path ends `found`, the value is a list, and one of the values equals no item. So an empty list fails `includes_some` and passes `not_includes_all`.

**[contains_some.fail]** Both fail as [contains.fail](#includes-and-excludes) says for `includes` and `excludes`: with the path's outcome as their cause when the path ends anything but `found`, with `unusable` when the value isn't a list or its items and the values have more than one type, leaving `null` aside, and with `value` otherwise.

## `compare`

`compare` takes two sides, `left` and `right`, and a comparison: `eq`, `ne`, `gt`, `gte`, `lt` or `lte`. A side is a path, so it compares two fields of the same subject. [Counts and sums in sentences](#counts-and-sums-in-sentences) says what else a side can be.

**[compare.pass]** It MUST pass when both paths end `found`, the two values have the same type, and `left cmp right` holds. `eq` and `ne` use [equality](#values) and work on any type. `gt`, `gte`, `lt` and `lte` work only on two numbers, compared by value. Two strings aren't ordered, because a number held as text would then be ordered by its characters and not by its value. [compare.alphabetical](#compare) orders strings, and [compare_time](#compare_time) orders times.

<!-- examples: compare.pass -->

**Examples**

| Check               | Input                                                        | Result                                                                         |
|---------------------|--------------------------------------------------------------|--------------------------------------------------------------------------------|
| `.a equals b`       | `{"things": [{"a": 1, "b": 1.0, "id": "t1"}]}`               | satisfied                                                                      |
| `.a equals b`       | `{"things": [{"a": {"n": 1}, "b": {"n": 1.0}, "id": "t1"}]}` | satisfied                                                                      |
| `.a is less than b` | `{"things": [{"a": "80", "b": "9", "id": "t1"}]}`            | unusable, .a is "80", which isn't a number, and b is "9", which isn't a number |

<!-- end examples -->

**[compare.fail]** It fails with the worse of the two paths' outcomes when either ends anything but `found`, so two `null` fields fail as `null`, even with `eq`. When both were read, it fails with `unusable` when their types differ, even with `ne`, and when `gt`, `gte`, `lt` or `lte` is used on anything but two numbers, two strings included. Otherwise it fails with `value`.

**[compare.within]** A `compare` with `ne` can have a `within`, a number of 0 or more. `eq` passes when the two values are numbers and no further apart than `within`, and `ne` when they are numbers and further apart than that, with the gap worked out exactly, as [sentence.phrase.within](syntax.md#phrases) says. `ne` with `within` fails as `eq` with `within` does when a side is missing, `null` or not a number, and as `unusable` when the gap can't be worked out exactly. Otherwise it fails with `value`.

**[compare.join]** A side of `compare` can also be `join`, a list of pieces, each a path or a written value, with `text`, the words that wrote it. It is what `followed by` reads into ([sentence.operand.followed_by](syntax.md#phrases)). The side is the text made by putting the pieces next to each other in the order of the list, and every piece must be text. To work it out:

1. Read the pieces in order. The first that can't be read MUST decide the side, with its outcome, `absent` or `null`, or `unusable` when it was read and isn't text. This order wins over [value.ref](#values), so a piece that is a ref doesn't come first because it is a ref.
2. When the side fails, the row MUST fail with that cause, whatever the left side is.
3. Only when every piece was read does the left side's own outcome count. Then the two sides MUST be compared as [compare.pass](#compare), [compare.text](#compare) and [contains.pass](#includes-and-excludes) say for text on the right, with `includes` and `excludes` reading a list on the left that holds the joined text.

Follows from:

- [path.not_an_object](#reading-a-path): a piece from `$input` whose first step is a key ends `not_an_object` on an input that is a list, as a path on its own does.

**[compare.join.inputs]** The row's `inputs` MUST have the left side's entry, then an entry for each piece that is a path, in order, and none for a written piece or for the joined text. A `for` line's row lists each piece that doesn't start at an alias.

Follows from:

- [path.field_step.inputs](#reading-a-path): a piece with a field step lists the field right after it.
- [value.refs](#values): a piece from `$params` or `$input` is in the check's `$refs` too.
- [for.inputs](#for): the pieces on a `for` line's row.

**[compare.join.message]** The message of a row that fails as `unusable` SHOULD name each piece that stopped the read and each piece that was read and isn't text, and never the joined text. After `includes` and `excludes` it SHOULD name the left side too when the left side was read and isn't a list, or holds items that aren't text, leaving `null` items aside, whether every piece was read or not. A piece whose read stopped SHOULD come before the left side, and a piece that was read and isn't text after it.

Follows from:

- [path.unusable](#reading-a-path), [message.cause](#messages): how a piece that stopped the read is named.

**[compare.inputs]** Its row has two entries in `inputs`, `left` then `right`.

**[compare.text]** Four more comparisons, `starts_with`, `ends_with`, `not_starts_with` and `not_ends_with`, are what the sentences `starts with`, `ends with`, `does not start with` and `does not end with` read into, see [sentence.phrase.starts](syntax.md#phrases). They pass when both values are strings and the left one starts, or ends, with the right one, code point by code point, and for the last two when it doesn't. Anything but two strings, two numbers included, fails with `unusable`, and the rest is as [compare.fail](#compare) says.

**[compare.alphabetical]** Four more comparisons, `alphabetically_before`, `alphabetically_after`, `alphabetically_lte` and `alphabetically_gte`, are what the sentences `is alphabetically before`, `is alphabetically after`, `is alphabetically on or before` and `is alphabetically on or after` read into ([sentence.phrase.alphabetical](syntax.md#phrases)). They MUST pass when both values are strings and the left one comes before, or after, the right one, or for the last two is the same or comes before, or after. Strings are compared code point by code point, so an uppercase ASCII letter comes before a lowercase one, and a character above U+FFFF after any character below it. Equal strings fail the first two and pass the last two. Anything but two strings, two numbers included, MUST fail with `unusable`, and the rest is as [compare.fail](#compare) says.

<!-- examples: compare.alphabetical -->

**Examples**

| Check                           | Input                                            | Result                             |
|---------------------------------|--------------------------------------------------|------------------------------------|
| `x is alphabetically after "a"` | `{"things": [{"id": "t1", "x": "Z"}]}`           | value, x is "Z"                    |
| `x is alphabetically after "a"` | `{"things": [{"id": "t1", "x": 5}]}`             | unusable, x is 5, which isn't text |
| `x is alphabetically before y`  | `{"things": [{"id": "t1", "x": "！", "y": "😀"}]}` | satisfied                          |

<!-- end examples -->

**[compare.list]** The sentences `is one of`, `is not one of`, `contains`, `does not contain`, `contains all of`, `contains none of`, `contains some of`, `does not contain all of`, `matches` and `does not match` read into ten more comparisons when what follows is a field ([sentence.phrase.field](syntax.md#phrases)): `in`, `not_in`, `includes`, `excludes`, `includes_all`, `excludes_all`, `includes_some`, `not_includes_all`, `matches_any` and `not_matches_any`, in that order. Each MUST pass and fail as the rule of its operator says, with the right side's value as its value, values or patterns, so [compare.pass](#compare) and [compare.fail](#compare) don't apply.

Follows from:

- [`in`](#in), [`not_in`](#not_in), [`includes` and `excludes`](#includes-and-excludes), [`includes_some` and `not_includes_all`](#includes_some-and-not_includes_all), [`matches_any` and `not_matches_any`](#matches_any-and-not_matches_any): what each comparison means.
- [compare.inputs](#compare): the row has two entries in `inputs`.

**[compare.list.order]** The sides of the comparisons of [compare.list](#compare) are looked at in this order:

1. When the right side ends anything but `found`, or fails as [walk.right.fail](#compare) says when it walks a list, the row MUST fail with that cause, whatever the left side is.
2. When the right side was read but can't be used, the row MUST fail with `unusable`, whatever the left side is. It can't be used when it isn't a list, when its values have more than one type, when it holds a pattern that isn't a valid regular expression, and when it is empty after `includes_all`, `excludes_all`, `includes_some` or `not_includes_all`. After `includes` and `excludes`, anything that was read can be used.
3. Only then do the left side's outcome and type count, as the rule of the operator says.

**[walk.right]** The path after a phrase that takes a list, `is one of`, `is in`, `is not one of`, `is not in`, `contains all of`, `contains none of`, `contains some of`, `does not contain all of`, `matches` and `does not match`, MUST walk lists the way a path after `every` does, wherever it starts: at the input, the params, the subject, a parent at any level, a part or an alias. It walks when it has no `named by` step and plain reading can't end `found` because a key meets a list, the value the path starts at included. The root of the params is always an object, so it is never walked. The value on the right is then the list of what the path ends at in each item, in order, and the phrase compares with it as with any list.

A path that meets no list on the way reads a list at its end as one value. A path that walked a list walks a list at its end too, as [walk.lists](#every-and-some) says. The path of a phrase that takes one value, like `is`, `starts with`, `contains` or `does not contain`, isn't read this way. All of this holds in a `whose` too, the `whose` of a `count of`, a `sum of`, an `every` and a `some` included, and in the sentences of a `for` line.

Follows from:

- [walk.lists](#every-and-some), [walk.start](#every-and-some): how a path walks lists, the value it starts at included.
- [walk.right.plain](#compare): a path that meets no list is read as any path is, so a list that is `null`, missing, text or an object fails as `null`, `absent` or `unusable`.
- [contains.value](#includes-and-excludes): a phrase that takes one value.

<!-- examples: walk.right -->

**Examples**

| Check                                                            | Input                                                                          | Result                                                      |
|------------------------------------------------------------------|--------------------------------------------------------------------------------|-------------------------------------------------------------|
| `$params.v is in states ignoring case`                           | `{"things": [[{"states": ["A"]}, {"states": ["b"]}]]}`<br>params: `{"v": "a"}` | satisfied                                                   |
| `$params.v is in states ignoring case`                           | `{"things": [[{"states": ["B"]}, {"states": ["b"]}]]}`<br>params: `{"v": "a"}` | value, $params.v is "a", and thing[].states[] is ["B", "b"] |
| `from: $input`<br>`identified_by: id`<br>`id is in $input[0].id` | `[{"id": "a"}]`                                                                | unusable, $input[0].id is "a", which isn't a list           |

<!-- end examples -->

**[walk.right.fail]** The right side MUST fail the row when it can't be read from every item, whatever the left side is, and no item is left out. Its cause is:

- `absent` for an item with no value at the end of the path, even when other items have one, because Ergo can't tell whether the list is complete;
- `null` for an item with `null` there;
- what [walk.lists](#every-and-some) says for a list that is missing, `null` or not a list;
- `unusable` for an item that isn't an object, or a read past something that isn't an object;
- `value` for an empty list, because it holds nothing to compare with, after `is not one of` and the four `contains … of` phrases too, where a list not walked is `unusable`.

When several fail, the row MUST take the worst cause, in the order of [Causes](#causes). Values that can't be used after the phrase, like names of more than one type after `is one of`, fail as `unusable`, as [compare.list](#compare) says.

The message SHOULD say what failed in the words an `every` uses, and name the value where the read stopped, even when another item holds a list there. When every item was read, it SHOULD name the left side and the list the right side read.

Follows from:

- [message.items](#messages): the words an `every` uses.
- [message.value](#messages), [walk.right.inputs](#compare): how the two sides are named when every item was read.

Known gaps: [OPEN.md](OPEN.md#differs-from-the-general-rules)

<!-- examples: walk.right.fail -->

**Examples**

| Check                                                             | Input                                                                                               | Result                                                   |
|-------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------|----------------------------------------------------------|
| `count of deps whose name is in $input.sbom.components.name is 1` | `{"sbom": {"components": []}, "repos": [{"id": "r1", "deps": [{"name": "click", "n": 2}]}]}`        | value, $input.sbom.components is []                      |
| `id is in l.o[0]`                                                 | `{"things": [{"id": "a", "l": [{"o": [["a"]]}, {"o": {"x": 1}}]}]}`                                 | unusable, item 2 of l: o is {"x": 1}, which isn't a list |
| `every xs.n is in $params.envs.name`                              | `{"prs": [{"id": "p", "xs": [{"n": "a"}, {"n": "b"}]}]}`<br>params: `{"envs": [{"name": "a"}, {}]}` | absent, item 2 of $params.envs: name is missing          |

<!-- end examples -->

**[walk.right.inputs]** The right side's entry in the row's `inputs`, where [path.right_inputs](#what-a-row-shows) gives it one, MUST be named after the path with `[]` after each list walked, and hold what each item's path ended at, `null` where it ended missing, with the location of each. When the walk can't be completed, the entry MUST hold what was read, `[]` when nothing was. A path that starts with a dot reads the subject's field, and MUST keep the dot in the entry's name when a part, a parent subject or an alias has the same first name, and leave it out otherwise. The message SHOULD write the path the same way.

Follows from:

- [path.right_inputs](#what-a-row-shows): which rows list a path from the input, the params or the subject, and where.
- [walk.inputs](#every-and-some): how a walked path is named, and what it holds.
- [value.refs](#values): a path from the input or the params is in the check's `$refs` too.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), and a list in the middle of a name, or a subject that is a list, read on the right of a phrase, under [left for a later PR](OPEN.md#left-for-a-later-pr)

**[walk.right.plain]** A path that meets no list on the way MUST be read as a path is read anywhere else, whatever its steps: one that ends at a list, or reads into something that is `null` or missing, gives the cause and the entry in `inputs` it gives there, and the message SHOULD be the one it gives there. A ref that reads into something that can't hold the next step, like text, MUST fail as `unusable`, and the message SHOULD say which value it is, as it does for a path from the subject.

Follows from:

- [path.unusable](#reading-a-path): a read into something that can't hold the next step.

## Text ignoring case and surrounding spaces

**[text.ignoring]** `is`, `equals`, `is equal to`, `is not`, `does not equal`, `is one of`, `is not one of`, `is in` and `is not in` can end with `ignoring case`, `ignoring surrounding spaces` or `ignoring case and surrounding spaces` ([sentence.phrase.ignoring](syntax.md#phrases)), whether the values are written out or read from a path. Both sides MUST be prepared before they are compared:

- the field and the written values;
- a field on the right, and a root on the right, like a `$params` or `$input` path, a part or a parent;
- each piece of a `followed by` on the right;
- each item of a list read from a path of one step, a field of the subject, `$params` or `$input`, which walks the subject or `$input` when it is a list.

A list read from a path of more than one step is written wrong for now ([sentence.phrase.ignoring](syntax.md#phrases)). A piece of a `followed by` that isn't text MUST fail as `unusable`, and one that is `null` as `null`, like any other side. The row's `inputs` MUST show each value as it is in the input, never prepared, and so SHOULD its message.

Follows from:

- [text.case](#text-ignoring-case-and-surrounding-spaces), [text.surrounding_spaces](#text-ignoring-case-and-surrounding-spaces): how a value is prepared.
- [walk.start](#every-and-some): a subject or an input that is a list is walked.

<!-- examples: text.ignoring -->

**Examples**

| Check                                  | Input                                                                          | Result                                                      |
|----------------------------------------|--------------------------------------------------------------------------------|-------------------------------------------------------------|
| `$params.v is in states ignoring case` | `{"things": [[{"states": ["B"]}, {"states": ["b"]}]]}`<br>params: `{"v": "a"}` | value, $params.v is "a", and thing[].states[] is ["B", "b"] |
| `x is in $input.ls ignoring case`      | `{"things": [{"id": "t1", "x": "A"}], "ls": ["a"]}`                            | satisfied                                                   |

<!-- end examples -->

**[text.case]** `ignoring case` MUST lowercase each code point on its own, with Unicode's simple lowercase mapping, which is what OPA's `lower` does. So a dotted capital I becomes a plain i, a capital sigma always becomes the plain small sigma and never the final one, a capital sharp s becomes a small sharp s, and the Kelvin sign becomes k. There is no full case folding, so a double s and a sharp s stay different. The Unicode version isn't pinned.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[text.surrounding_spaces]** `ignoring surrounding spaces` MUST drop every character with Unicode's `White_Space` property at the start and at the end, the characters [sentence.ends](syntax.md#the-grammar) lists, which is what OPA's `trim_space` does. So a no-break space (U+00A0), a next line (U+0085), an ideographic space (U+3000) and a line separator (U+2028) are dropped, and a zero-width space (U+200B) and a byte order mark (U+FEFF) stay. Spaces inside the text MUST stay, so two words with two spaces between them don't equal the same words with one.

**[text.not_text]** A value that is missing MUST fail the check as `absent`, and `null` as `null`, as without the words. A value that is there but isn't text, a number, `true` or `false`, a list or an object, MUST fail it as `unusable`, on either side. The `not` forms fail the same way, and MUST NOT pass on a value that can't be compared.

Each item of a list read from a path is a value on the right, and isn't left aside when it is `null`, unlike in [in.values](#in) without the words. An item that is `null` MUST fail the check as `null`, and one that is there but isn't text as `unusable`, whatever the field holds, so the field matching another item doesn't save it. The worst cause of all of them, the field's included, MUST win. The message SHOULD name such items once, in list order, after what the field itself can't give, and a list that only holds `null` names each item too. A list read from each item of a subject that is a list SHOULD name its items as [walk.right.fail](#compare) does.

Follows from:

- [sentence.phrase.ignoring](syntax.md#phrases): a written value that isn't text, `null` included, is written wrong, so every written value the check compares is text.
- [message.items](#messages): three items at most, and then `and N more`.
- [problems.all_said](#which-problems-a-message-says), [problems.item_order](#which-problems-a-message-says): the worst cause wins, and the order.

<!-- examples: text.not_text -->

**Examples**

| Check                                  | Input                                                                             | Result                                                             |
|----------------------------------------|-----------------------------------------------------------------------------------|--------------------------------------------------------------------|
| `$params.v is in states ignoring case` | `{"things": [[{"states": ["A"]}, {"states": ["b", 3]}]]}`<br>params: `{"v": "a"}` | unusable, item 2 of thing: item 2 of states is 3, which isn't text |
| `x is in $input.ls ignoring case`      | `{"things": [{"id": "t1", "x": "A"}], "ls": ["a", 3]}`                            | unusable, item 2 of $input.ls is 3, which isn't text               |
| `x is in $input.ls ignoring case`      | `{"things": [{"id": "t1", "x": "A"}], "ls": ["a", null]}`                         | null, item 2 of $input.ls is null                                  |

<!-- end examples -->

**[text.not_text.root]** A list with an item that is `null` or isn't text can't be used, whatever the field holds, so after `every`, `some`, `count of` and `sum of`, in a `whose` and in the sentences of a `for` line, it is a root on which no item can pass, read before any item. It MUST fail the check, even when the list walked is empty or a `whose` leaves no item, with `if any` too, and the row MUST take the worst cause of the list's items and of everything else it says. Its problem SHOULD be said once, before any item, and then each item whose own value the phrase can't compare, in list order.

Follows from:

- [tally.walk](#counts-and-sums-in-sentences), [walk.flaws](#every-and-some), [for.roots](#for): a root is read before any item.
- [problems.all_said](#which-problems-a-message-says): the row's cause is the worst of all it says.
- [problems.same_path](#which-problems-a-message-says), [problems.where_said](#which-problems-a-message-says): the root is said once, before any item.
- [message.items](#messages): the items in list order.

<!-- examples: text.not_text.root -->

**Examples**

| Check                                        | Input                                                       | Result                                                   |
|----------------------------------------------|-------------------------------------------------------------|----------------------------------------------------------|
| `every xs.v, if any, is in ys ignoring case` | `{"things": [{"id": "t1", "xs": [], "ys": [1, "a"]}]}`      | unusable, item 1 of ys is 1, which isn't text            |
| `every xs.v, if any, is in ys ignoring case` | `{"things": [{"id": "t1", "xs": [], "ys": ["a", null]}]}`   | null, item 2 of ys is null                               |
| `some xs.v is in ys ignoring case`           | `{"things": [{"id": "t1", "xs": [{}], "ys": ["a", null]}]}` | absent, item 2 of ys is null; item 1 of xs: v is missing |

<!-- end examples -->

## Counts and sums in sentences

A side of `compare` can also be `count_of` or `sum_of`, each with a path, `whose`, a list of basic checks, and `text`, the words that wrote it, or an `elapsed` side, see [tally.elapsed](#counts-and-sums-in-sentences). `add` can take `text` too, and `count_of`, `sum_of` and `elapsed` among the sides it adds up. They're what `count of`, `sum of` and `plus` read into, see [sentence.derived.count](syntax.md#derived-values).

**[tally.walk]** The path of a `count_of` or a `sum_of` MUST be walked as [walk.lists](#every-and-some) says, but an empty list adds nothing. A path into an item that isn't an object, `null` included, or from a subject that isn't an object or a list, MUST fail the side as `not_an_object`. A `null` at the end of the path is a value, and one before the end MUST fail the side as `null`. A ref, a `named by` key or a root that the path or the `whose` reads outside the items MUST be read before any item and fail the side as [walk.flaws](#every-and-some) says, even on an empty list. A root a phrase walks as a list MUST fail the side as [walk.right.fail](#compare) says, even when no item is kept. This holds for a part, a parent, a parent's part, an alias of an earlier `for` line, the subject's own name, a subject's field with a leading dot (inside a `whose` or `that` it is the item's, as [sentence.resolve.dot](syntax.md) says), `$params` and `$input`, in an `every` or `some` phrase, a `whose`, a `that`, and a `for` line's `whose` and sentences. The side MUST take the worst cause of all it reads, and a root on the comparison's other side SHOULD NOT hide the list's problem in the message.

Follows from:

- [walk.lists](#every-and-some): a list that's missing, `null` or not a list fails as `absent`, `null` or `unusable`, and so does a path where no step walks a list.
- [walk.start](#every-and-some): a subject that is a list is walked.
- [path.null](#reading-a-path): a `null` before the end of the path stops the read there.
- [tally.count](#counts-and-sums-in-sentences), [tally.sum](#counts-and-sums-in-sentences): how a `null` at the end of the path is counted or added.
- [problems.where_said](#which-problems-a-message-says), [problems.all_said](#which-problems-a-message-says), [problems.item_order](#which-problems-a-message-says): each key and root is said once, before any item, worst cause first and then by name, then the list, then each item.
- [row.parts.lists](#what-a-row-shows): the list's own `list` entry.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule), and a part that is a list, read in a `whose` beside a list that can't be read, under [left for a later PR](OPEN.md#left-for-a-later-pr)

<!-- examples: tally.walk -->

**Examples**

| Check                                                                                 | Input                                                                               | Result                                                                                    |
|---------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------|
| `count of pull_requests.commits is 3`                                                 | `{"releases": [{"pull_requests": [{"commits": []}, {"commits": []}], "id": "r1"}]}` | value, count of pull_requests.commits is 0                                                |
| `count of items.m.n is 3`                                                             | `{"releases": [{"items": [{"m": {"n": 1}}, {"m": null}], "id": "r1"}]}`             | null, item 2 of items: m is null                                                          |
| `count of es whose zz is m named by $input.k and whose v is m named by $input.j is 0` | `{"things": [{"id": "t", "m": {"a": 2}}], "k": 3, "j": 3}`                          | unusable, $input.j is 3, which isn't text; $input.k is 3, which isn't text; es is missing |

<!-- end examples -->

**[tally.field]** `count of`, `sum of` and `count of distinct` over `<field> of <list> whose <conditions>` MUST walk the list as [tally.walk](#counts-and-sums-in-sentences) says, keep its items as [tally.whose](#counts-and-sums-in-sentences) says, and count or add the field of the kept items only, read as the dot path reads it: a list along the field is walked, and a `that` before `of` keeps the field's values. The side MUST refuse what the dot path refuses, with the same causes. The row's `inputs` MUST hold the number, the kept values under the sentence's words and the whole list, as [walk.kept](#every-and-some) says for `every`.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: tally.field -->

**Examples**

| Check                                                | Input                                                                                      | Result                                     |
|------------------------------------------------------|--------------------------------------------------------------------------------------------|--------------------------------------------|
| `count of status of tests whose kind is "unit" is 2` | `{"builds": [{"id": "b1", "tests": [{"kind": "unit", "status": "a"}, {"kind": "unit"}]}]}` | absent, item 2 of tests: status is missing |
| `count of status of tests whose kind is "unit" is 2` | `{"builds": [{"id": "b1", "tests": {}}]}`                                                  | unusable, tests is {}, which isn't a list  |

<!-- end examples -->

**[tally.whose]** The `whose` checks MUST decide each item of the innermost list walked as [walk.items](#every-and-some) says. A name they read against the focus MUST be read only for each item. A name they read from a root, like `$params`, a part, a parent, an alias or the subject's own name, or on the right of the phrase after `every` or `some`, MUST be read once, before any item, whether or not an item needs it and on either side of the phrase, and its problem MUST fail the side with its cause, even on an empty list. So MUST a `named by` key read from a root, after a `that` too, and the path read through it. Each item MUST take the cause of the paths the `whose` reads from it, and one it can't decide MUST take that cause alone: what the side counts or adds, the field after `of` included, MUST NOT be read for it. The side MUST take the worst cause of all. A key that is missing or `null` SHOULD be said even beside an item that fails worse. A `count of` or a `sum of` in a `whose` that starts at a root is such a name too, and MUST be read and listed in `inputs` as on its own. A `from` line's conditions, and a `whose` on or under a `for` line, MUST read them the same way.

Follows from:

- [walk.flaws](#every-and-some): a ref, a `named by` key or a root that can't be used fails the check, whatever the list holds.
- [path.ref_step](#reading-a-path), [path.field_step](#reading-a-path): a key that is missing, `null` or not text ends the path read through it as `absent`, `null` or `unusable`.
- [problems.where_said](#which-problems-a-message-says), [problems.all_said](#which-problems-a-message-says): what is read from a root is said once, before any item, and the side takes the worst cause of all it says.
- [row.parts.keys](#what-a-row-shows): a key that can't be read is said once, on the assertion, with the key as its input.
- [sentence.whose.undecided](syntax.md#every-some-and-whose): an item a condition can't decide fails a `count of` or a `sum of` with that item's cause.
- [tally.walk](#counts-and-sums-in-sentences), [tally.inputs](#counts-and-sums-in-sentences): how a `count of` or a `sum of` reads its path, and lists it in `inputs`, on its own.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule), [differs from the general rules](OPEN.md#differs-from-the-general-rules), and, under [left for a later PR](OPEN.md#left-for-a-later-pr), a `named by` key or a root read outside the items beside items that fail on their own, a root in a `whose` beside the items it can't read, and a `named by` key that isn't text said once before any item

<!-- examples: tally.whose -->

**Examples**

| Check                                                                                   | Input                                                                                                           | Result                                          |
|-----------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------|-------------------------------------------------|
| `count of findings whose severity is "high" is 1`                                       | `{"releases": [{"findings": [{"severity": "high"}, {}], "id": "r1"}]}`                                          | absent, item 2 of findings: severity is missing |
| `count of check_runs whose conclusion exists and whose conclusion is $params.want is 0` | `{"commits": [{"sha": "abc", "check_runs": [{"name": "lint", "conclusion": null}]}]}`<br>params: `{"other": 1}` | absent, $params.want is missing                 |
| `count of rows whose n is count of $params.lst.k is 0`                                  | `{"objs": [{"rows": []}]}`<br>params: `{"lst": [{"k": 1}, {}]}`                                                 | absent, item 2 of $params.lst: k is missing     |

<!-- end examples -->

**[tally.member]** `count of member of <path>` and `sum of member of <path>` MUST read the members of the object the path ends at as [walk.member](#every-and-some) says, and count or add them as the items of a list, so `count of member of` counts the members that pass the `whose`. A member the `whose` can't read, or one `sum of` can't add, SHOULD be named `member <key> of <list>`.

<!-- examples: tally.member -->

**Examples**

| Check                                                       | Input                                                                              | Result                                                                                                 |
|-------------------------------------------------------------|------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------|
| `count of member of evidence whose kind is "approval" is 1` | `{"things": [{"evidence": {"x": {"kind": "scan"}, "y": {}, "z": 3}, "id": "t1"}]}` | not_an_object, member y of evidence: kind is missing; member z of evidence is 3, which isn't an object |
| `sum of member of costs is at most 3`                       | `{"things": [{"costs": {"a": 1, "b": 5, "c": "x"}, "id": "t1"}]}`                  | unusable, member c of costs is "x", which isn't a number                                               |

<!-- end examples -->

**[tally.count]** `count_of` MUST be the number of values the path ends at in the items left in, `null` included. A value that's missing MUST fail the side as `absent`.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: tally.count -->

**Examples**

| Check                                             | Input                                                                                      | Result                                                 |
|---------------------------------------------------|--------------------------------------------------------------------------------------------|--------------------------------------------------------|
| `count of findings whose severity is "high" is 1` | `{"releases": [{"findings": [{"severity": "low"}], "id": "r1"}]}`                          | value, count of findings whose severity is "high" is 0 |
| `count of items.m.n is 1`                         | `{"releases": [{"id": "r1", "items": [{"m": {"n": null}}]}]}`                              | satisfied                                              |
| `count of status of tests is 2`                   | `{"builds": [{"id": "b1", "tests": [{"kind": "unit", "status": "a"}, {"kind": "unit"}]}]}` | absent, item 2 of tests: status is missing             |

<!-- end examples -->

**[tally.distinct]** With `distinct`, `count_of` and `sum_of` MUST take each value once among the items left in: a value the same as one taken already, as [walk.distinct](#every-and-some) says, is left out before the values are counted or added. A value that's missing MUST still fail the side, and the list's entry in `inputs` MUST hold every value, copies included.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: tally.distinct -->

**Examples**

| Check                                            | Input                                                                  | Result                                       |
|--------------------------------------------------|------------------------------------------------------------------------|----------------------------------------------|
| `count of distinct commits.author is at least 2` | `{"s": {"commits": [{"author": "ann"}, {"author": "ann"}]}}`           | value, count of distinct commits.author is 1 |
| `count of distinct commits.author is at least 2` | `{"s": {"commits": [{"author": "ann"}, {"x": 1}, {"author": "bob"}]}}` | absent, item 2 of commits: author is missing |
| `sum of distinct stages.usd is 3.5`              | `{"s": {"stages": [{"usd": 1.5}, {"usd": 2}, {"usd": 1.5}]}}`          | satisfied                                    |

<!-- end examples -->

**[tally.sum]** `sum_of` MUST add up the values the path ends at in the items left in, and is 0 over none. A value that's missing MUST fail the side as `absent`, `null` as `null`, and anything else that isn't a number as `unusable`. Numbers MUST be added as decimals, and so MUST the sides of an `add` with `text`. Take every number added, a count, a sum or an elapsed number included, and the result, and let p be the most decimal places any of them has, counted on the value and not on how it is written, with or without an exponent or zeros at the end. p MUST be at most 15, and each of them times 10^p MUST be a whole number below 10^15 in absolute value, the result included. If not, the side MUST fail as `unusable` and its entry MUST be `null`. That is stricter than 15 significant digits for big round numbers, but it fails closed, and every implementation can decide it exactly.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: tally.sum -->

**Examples**

| Check                     | Input                                                                      | Result                                                                                                                     |
|---------------------------|----------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------|
| `sum of items.usd is 30`  | `{"releases": [{"items": [{"usd": null}, {}, {"usd": "x"}], "id": "r1"}]}` | unusable, item 1 of items: usd is null; item 2 of items: usd is missing; item 3 of items: usd is "x", which isn't a number |
| `sum of items.usd is 0.3` | `{"releases": [{"items": [{"usd": 0.1}, {"usd": 0.2}], "id": "r1"}]}`      | satisfied                                                                                                                  |
| `x plus y is at least 0`  | `{"releases": [{"x": 1e+20, "y": 1e+20, "id": "r1"}]}`                     | unusable, x plus y needs more than 15 digits                                                                               |

<!-- end examples -->

**[tally.elapsed]** An `elapsed` side has `unit`, which is `seconds`, `minutes`, `hours`, `days` or `weeks`, two paths, `elapsed_from` and `elapsed_to`, and `text`. Its number MUST be the time from the first path to the second in that unit: the nanoseconds between them divided by 1, 60, 3600, 86400 or 604800 times 10^9, rounded down to 6 decimal places. Both paths MUST end `found` and hold two times of one format, as [time.format](#compare_time) says: two RFC 3339 strings, compared as the instants they name, two dates, read as midnight UTC on that day, or two numbers from -9000000000 to 9000000000, read as seconds and rounded to the nearest microsecond. When both paths end `found`, any other values MUST fail the side as `unusable`, as [time.fail](#compare_time) says, and a path that ends anything but `found` fails it as [tally.fail](#counts-and-sums-in-sentences) says. When `elapsed_to` is before `elapsed_from`, the side has no number and the check MUST fail as `value`. The row's `inputs` MUST have the entry named after `text`, then one for each path, `elapsed_from` first, each filled as a path in `compare` is.

Follows from:

- [sentence.derived.elapsed](syntax.md#derived-values): where an elapsed time goes, and that in a `whose` an item whose end is before its start is left out.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: tally.elapsed -->

**Examples**

| Check                                              | Input                                                                                                  | Result                                                                                    |
|----------------------------------------------------|--------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------|
| `days elapsed from first_seen_ts to now_ts is 3.5` | `{"vulns": [{"id": "v1", "first_seen_ts": "2026-10-01T00:00:00Z", "now_ts": "2026-10-04T12:00:00Z"}]}` | satisfied                                                                                 |
| `days elapsed from started to ended is at most 5`  | `{"vulns": [{"id": "v1", "started": 5, "ended": 4}]}`                                                  | value, started is 5, and ended is 4                                                       |
| `days elapsed from started to ended is 17`         | `{"vulns": [{"id": "v1", "started": "2026-09-15", "ended": "2026-10-02T00:00:00Z"}]}`                  | unusable, started is "2026-09-15", which isn't a time written like "2026-10-02T00:00:00Z" |

<!-- end examples -->

**[tally.between]** `is between` after a `count_of`, `sum_of`, `add` or `elapsed` side MUST read the number the side works out, and pass when `min <= number <= max`, compared by value. Outside the range it MUST fail with `value`. A side that fails MUST give the check its cause, as [tally.fail](#counts-and-sums-in-sentences) says, and the row's `inputs` MUST be those [tally.inputs](#counts-and-sums-in-sentences) says.

Follows from:

- [range.pass](#range): a number is compared with the bounds as a field is.
- [range.bounds](#range): the bounds.

<!-- examples: tally.between -->

**Examples**

| Check                                                   | Input                                                     | Result                                  |
|---------------------------------------------------------|-----------------------------------------------------------|-----------------------------------------|
| `count of x is between 1 and 3`                         | `{"releases": [{"id": "r1", "x": [1, 2, 3]}]}`            | satisfied                               |
| `count of x is between 1 and 3`                         | `{"releases": [{"id": "r1", "x": [1, 2, 3, 4]}]}`         | value, count of x is 4                  |
| `days elapsed from started to ended is between 1 and 2` | `{"vulns": [{"id": "v1", "started": 86400, "ended": 0}]}` | value, started is 86400, and ended is 0 |

<!-- end examples -->

**[tally.not_between]** `is not between` after a `count_of`, `sum_of`, `add` or `elapsed` side MUST pass when the number the side works out is below `min` or above `max`, compared by value, and MUST fail with `value` from `min` to `max`. A side that fails MUST give the check its cause, as [tally.fail](#counts-and-sums-in-sentences) says.

<!-- examples: tally.not_between -->

**Examples**

| Check                               | Input                                        | Result                 |
|-------------------------------------|----------------------------------------------|------------------------|
| `count of l is not between 2 and 3` | `{"things": [{"id": "t1", "l": [1]}]}`       | satisfied              |
| `count of l is not between 2 and 3` | `{"things": [{"id": "t1", "l": [1, 2, 3]}]}` | value, count of l is 3 |
| `count of l is not between 2 and 3` | `{"things": [{"id": "t1"}]}`                 | absent, l is missing   |

<!-- end examples -->

**[tally.fail]** A side that fails MUST give the check its cause, as a path that ends anything but `found` does in [compare.fail](#compare), and the worst one when both sides fail. An `add` MUST fail as its worst operand does.

Known gaps: in OPEN.md, rows of a `count`, `sum` or `plus` whose two sides fail in different ways, under [left for a later PR](OPEN.md#left-for-a-later-pr)

<!-- examples: tally.fail -->

**Examples**

| Check                  | Input                                                      | Result                                       |
|------------------------|------------------------------------------------------------|----------------------------------------------|
| `base plus extra is 5` | `{"releases": [{"base": null, "extra": "x", "id": "r1"}]}` | unusable, extra is "x", which isn't a number |
| `base plus extra is 5` | `{"releases": [{"base": null, "id": "r1"}]}`               | absent, extra is missing, and base is null   |
| `total is base plus 2` | `{"releases": [{"total": 5, "id": "r1"}]}`                 | absent, base is missing                      |

<!-- end examples -->

**[tally.inputs]** For each side that's worked out, the row's `inputs` MUST have an entry named after its `text`, holding the number, or `null` when the side failed. For a `count_of` or a `sum_of`, the list it walked MUST come next, named and filled as [walk.inputs](#every-and-some) says, and for an `add`, each side it adds up, as if it stood alone. The left side's entries MUST come before the right side's, and an entry already shown isn't shown again, so the right side of a comparison that counts the same list as the left side shows only its number. The paths a `whose` reads from outside the item, a parent's, `$input`'s or the subject's own part, MUST come after those two, sorted by name, as [walk.inputs](#every-and-some) says, and a path among them whose `named by` reads a field of the item MUST show the part before the name and not the path it names.

Follows from:

- [row.inputs_once](#what-a-row-shows): an entry already shown isn't shown again.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: tally.inputs -->

**Examples**

| Check                                                                     | Input                                                                                         | Result                                                                                                                    |
|---------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------|
| `count of findings is 2`                                                  | `{"releases": [{"findings": [{"id": 1}, {"id": 2}], "id": "r1"}]}`                            | satisfied<br>inputs: `count of findings`, `findings[]`                                                                    |
| `count of findings whose severity is "high" is at most count of findings` | `{"releases": [{"id": "r1", "findings": [{"severity": "high"}, {"severity": "low"}]}]}`       | satisfied<br>inputs: `count of findings whose severity is "high"`, `findings[]`, `count of findings`                      |
| `count of xs.v whose v does not equal $input.m named by key is 0`         | `{"things": [{"id": "t", "xs": [{"v": {"key": "a", "v": 1}}, {"v": {"key": "b", "v": 2}}]}]}` | absent, $input.m is missing<br>inputs: `count of xs.v whose v does not equal $input.m named by key`, `xs[].v`, `$input.m` |

<!-- end examples -->

## `compare_time`

`compare_time` takes the same parameters as `compare`, and compares two times.

**[time.format]** A time is a number, an RFC 3339 string or a date. A date is a string `YYYY-MM-DD` with nothing after it, and the date and year follow the same rules as in an RFC 3339 string. An RFC 3339 string has the form `YYYY-MM-DDTHH:MM:SS`, then optionally `.` and one or more digits, then `Z` or an offset `+HH:MM` or `-HH:MM`. The `T` and `Z` are uppercase. The date must exist, so `2024-02-30` and `1900-02-29` don't. The hour is 00 to 23, minutes and seconds 00 to 59, and the offset 00:00 to 23:59. The year, as written, is 1678 to 2261. Only the first nine digits of the fraction count. Any other string isn't a time.

**[time.pass]** It passes when both paths end `found`, both values are RFC 3339 strings, both are dates or both are numbers, and `left cmp right` holds. RFC 3339 strings are compared as the instants they name, so `2024-01-01T01:00:00+01:00` equals `2024-01-01T00:00:00Z`. Dates are compared as days, so `2024-01-31` is before `2024-02-01`. Numbers are compared by value, with no unit attached.

**[time.fail]** It fails with the worse of the two paths' outcomes when either ends anything but `found`, and with `unusable` when the values aren't two times in the same format, a number and a string included, and a date and an RFC 3339 string too, even one at midnight, because a date doesn't say in which time zone it starts. Otherwise it fails with `value`.

## `any_of`

`any_of` takes named options, each a list of checks that must all pass, and passes when one of its options does.

**[any_of.pass]** It passes when every check of at least one option passes.

**[any_of.cause]** Each option that fails has a cause: `value` when one of its `present` checks found its field missing, and otherwise the first, in the order of [causes](#causes), among its checks, or `value`. The row takes the first among its options.

**[any_of.refs]** A ref that ends anything but `found`, as [value.ref](#values) says, fails the checks that read it, and so their option, but not the others: when another option passes, so does the row. A ref that reads the wrong kind of value for its check, like a `values` ref that isn't a list, fails the row as `unusable`, even when another option passes.

**[any_of.inputs]** The row shows every path any option reads, once each, sorted by name. For an `every` or `some` in an option, that's its list, with the whole items, and the names it reads.

## `all_of`

`all_of` takes `checks`, a list of basic checks, and `assertions`, the text of each one. It's what a check written as several sentences reads into, joined with `and` or listed under `assert`, see [sentence.assert.list](syntax.md#the-shape-of-a-sentence). It's one check, with one row per subject, because its sentences say one thing together, and a policy that wants a row for each writes them as separate checks.

**[all_of.pass]** It passes when every one of its checks passes.

**[all_of.cause]** When it fails, its cause is the first, in the order of [causes](#causes), among the checks that failed.

**[all_of.inputs]** The row shows every path any of its checks reads, once each, sorted by name.

**[all_of.failed_assertions]** The row's `failures` has an `assertion` entry for each sentence that failed, in the order they were written, with its own `cause`, `inputs`, `message` and `locations` in the policy, and has none when the check passes. A sentence that walks a list has its items under it. When a ref one of them reads can't be used, that one is listed with cause `unusable` and the others with their own causes.

## `every` and `some`

`every` and `some` take a path, a basic check, `whose`, a list of basic checks, `if_any`, and `distinct` when the sentence has it. They're what the sentences `every <path> …` and `some <path> …` read into, see [sentence.every.walk](syntax.md#every-some-and-whose).

**[walk.lists]** The path MUST be read one step at a time:

1. At a step where at least one value read so far is a list, and the step isn't a position, every one of those values is walked: each of its items goes on along the path in its place.
2. At that step, a value that's missing, `null` or not a list fails as `absent`, `null` or `unusable`, and an empty list fails as `value`, unless `if_any` is true, when it's skipped.
3. After the last step, a value that's a list is walked the same way.

A path where no step walks a list MUST fail at the first value along it that isn't an object, as `absent` when it's missing, `null` when it's `null`, and `unusable` otherwise, or, when every value along it is an object, at the value the path ends at, as `unusable`, and that place SHOULD be the one `list` entry in `failures`. So a lone list that's `null` fails as `null`, as it does when another item's list is walked.

Known gaps: in OPEN.md, [which steps a walk walks](OPEN.md#which-steps-a-walk-walks), [sentences the spec doesn't say enough about yet](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet) and [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: walk.lists -->

**Examples**

| Check                                                 | Input                                                                                               | Result                                                            |
|-------------------------------------------------------|-----------------------------------------------------------------------------------------------------|-------------------------------------------------------------------|
| `every commits.signed is true`                        | `{"releases": [{"id": "r1", "commits": {"signed": true}}]}`                                         | unusable, commits.signed is true, which isn't a list or an object |
| `every pull_requests.commits.signed is true`          | `{"releases": [{"id": "r1", "pull_requests": [{"commits": [{"signed": true}]}, {"commits": []}]}]}` | value, item 2 of pull_requests: commits is []                     |
| `every pull_requests.commits.signed, if any, is true` | `{"releases": [{"id": "r1", "pull_requests": [{"commits": []}, {"commits": [{"signed": true}]}]}]}` | satisfied                                                         |

<!-- end examples -->

**[walk.start]** A path that starts at the subject, a part, a `for` alias or `$input` MUST walk that value when it is a list, after `every`, `some`, `count of` and `sum of`, for a `for` line's item with no position, and on the right of the phrases [walk.right](#compare) names, a subject and an alias alike. A `null` subject MUST fail as `not_an_object`. Only that first list is walked: an item of it that's a list fails as `not_an_object` when the path goes on into it.

A path that starts at a walked subject MUST be named after the subject in `inputs`, and a part at its start is written out after that name, with no `part` tag. The message and `failures` SHOULD name its items the same way, and the items of an alias after the alias.

A check that also reads a field of the subject where it doesn't read each item MUST fail as `not_an_object` as a whole and read no item, and SHOULD say once that the subject isn't an object. The places are a key with `named by`, a bare name on the right of the phrase after `every` or `some`, a name read from the subject in a `whose`, and a field a sentence of a `for` line reads, but not the right of those phrases. A position read from the subject isn't one.

Follows from:

- [walk.lists](#every-and-some), [tally.walk](#counts-and-sums-in-sentences): an empty list walked fails unless `if_any` is true, and adds nothing to a `count of` or a `sum of`.
- [path.not_an_object](#reading-a-path): a path anywhere else that starts at a list ends `not_an_object`, and a position read from it reads the list.
- [subjects.chain.not_an_object](#requirements): a parent that is a list is one value, which gives its child no subjects.
- [walk.flaws](#every-and-some): a `null` subject fails as `not_an_object`.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), and an `any_of` option that reads a field of a subject that is a list, under [left for a later PR](OPEN.md#left-for-a-later-pr)

<!-- examples: walk.start -->

**Examples**

| Check                                                                                                                | Input                                                                              | Result                                                                          |
|----------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------|---------------------------------------------------------------------------------|
| `from: every teams`<br>`identified_by: its position`<br>`every rows.v is in name`                                    | `{"teams": [[{"name": "bob", "rows": [{"v": "bob"}]}, {"rows": [{"v": "bob"}]}]]}` | absent, item 2 of t: name is missing                                            |
| `from: every things`<br>`identified_by: its position`<br>`has: {pl: c}`<br>`for: every owner as o`<br>`o is pl.name` | `{"things": [[{"owner": "a", "c": {"name": "a"}}]]}`                               | not_an_object, t is [{"c": {"name": "a"}, "owner": "a"}], which isn't an object |
| `from: $input`<br>`identified_by: id`<br>`every $input.id is "a"`                                                    | `[{"id": "a"}]`                                                                    | satisfied                                                                       |

<!-- end examples -->

**[walk.items]** Each item of the innermost list walked MUST be checked on its own. The basic check reads the rest of the path, after the item, and the `whose` checks read their paths from the focus, the value the path ends at, which is the item itself when the path ends at the list. A focus that isn't an object MUST fail a check that reads a field of it as `not_an_object`, a missing one as `absent`, and one the path couldn't reach as the path does. The `whose` checks decide each item in this order:

1. An `exists` check that finds its field missing or `null`, the focus itself included, leaves the item out, whatever the other checks give.
2. A `whose` check that fails with any cause but `value` leaves the item undecided, even when another one fails with `value`. That holds for an `exists` check that fails with another cause, like on an item that isn't an object.
3. A `whose` check that fails with `value` leaves the item out.

Follows from:

- [sentence.resolve.focus](syntax.md#where-a-name-resolves): the focus the `whose` checks read from.
- [sentence.resolve.root](syntax.md#where-a-name-resolves): the other names of the basic check resolve from their root, so a bare name is the subject's field.
- [present.missing](#present), [present.filter](#present): an `exists` check that finds its field missing or `null` fails with `value`, and so rules out what it filters.
- [scope.unreadable](#scope): a filter that can't decide fails, as an undecided item does.

<!-- examples: walk.items -->

**Examples**

| Check                                                                  | Input                                                                                        | Result                                                                    |
|------------------------------------------------------------------------|----------------------------------------------------------------------------------------------|---------------------------------------------------------------------------|
| `every pull_requests whose count of reviews is at least 2 exists`      | `{"releases": [{"pull_requests": [{"title": "x", "reviews": null}], "id": "r1"}]}`           | null, item 1 of pull_requests: reviews is null                            |
| `every status that is not k of tests whose kind is "unit" is "passed"` | `{"builds": [{"id": "b", "tests": [{"kind": "unit", "status": "passed", "k": "skipped"}]}]}` | not_an_object, item 1 of tests: status is "passed", which isn't an object |
| `every commits.signed is true`                                         | `{"releases": [{"id": "r1", "commits": [{"signed": true}, {"signed": false}]}]}`             | value, item 2 of commits: signed is false                                 |

<!-- end examples -->

**[walk.every]** `every` MUST pass when nothing failed while walking, no item is undecided, every item left in passes, and at least one item is left in, or `if_any` is true. Otherwise it MUST fail with the first, in the order of [causes](#causes), among what failed, or with `value` when the only problem is that no item was left in.

Follows from:

- [walk.lists](#every-and-some), [walk.items](#every-and-some): what fails while walking, and which items are undecided or left in.

<!-- examples: walk.every -->

**Examples**

| Check                                                             | Input                                                                                       | Result                                                                           |
|-------------------------------------------------------------------|---------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------|
| `every pull_requests whose count of reviews is at least 2 exists` | `{"releases": [{"pull_requests": [{"title": "x", "reviews": [{"by": "a"}]}], "id": "r1"}]}` | value, pull_requests is [{"reviews": [{"by": "a"}], "title": "x"}]               |
| `every commits.signed is true`                                    | `{"releases": [{"id": "r1", "commits": [{"signed": false}, {}]}]}`                          | absent, item 1 of commits: signed is false; item 2 of commits: signed is missing |
| `every pull_requests.commits.signed, if any, is true`             | `{"releases": [{"id": "r1", "pull_requests": []}]}`                                         | satisfied                                                                        |

<!-- end examples -->

**[walk.some]** `some` MUST pass when at least one item left in passes. Otherwise it MUST fail with the first, in the order of [causes](#causes), among what failed while walking, the undecided items and the items that failed, or with `value` when there were none.

Follows from:

- [walk.lists](#every-and-some), [walk.items](#every-and-some): what fails while walking, and which items are undecided or left in.

<!-- examples: walk.some -->

**Examples**

| Check                                | Input                                                                                      | Result                                                                                 |
|--------------------------------------|--------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------|
| `some approvers.state is "APPROVED"` | `{"releases": [{"id": "r1", "approvers": [{"state": "CHANGES"}, {"state": "APPROVED"}]}]}` | satisfied                                                                              |
| `some approvers.state is "APPROVED"` | `{"releases": [{"id": "r1", "approvers": []}]}`                                            | value, approvers is []                                                                 |
| `some approvers.state is "APPROVED"` | `{"releases": [{"id": "r1", "approvers": [{"state": "CHANGES"}, {}]}]}`                    | absent, item 1 of approvers: state is "CHANGES"; item 2 of approvers: state is missing |

<!-- end examples -->

**[walk.distinct]** With `distinct`, an item left in whose value at the end of the path is the same as an earlier item's left in MUST be dropped, so it isn't checked again, and the earlier item's `item` entry in `failures` SHOULD list the location of every copy, in the order the walk reads them. Two values are the same when they're equal as JSON: the same type, strings with the same characters, numbers with the same value however they are written, lists with the same items in the same order, and objects with the same keys holding the same values, whatever order the keys are written in. An item a `whose` check can't decide isn't left in, and a value that's missing or can't be read is never the same as another, so both still fail with their cause. Copies pass or fail together, so dropping them MUST NOT change `passed` or `cause`, and the message and `failures` SHOULD name only the first of them. The row's `inputs` MUST still list every item, copies included.

Follows from:

- [sentence.distinct.place](syntax.md#every-some-and-whose): a basic check that reads another field of the item is written wrong, so it reads only the value, its own data and what lies outside the item.
- [walk.inputs](#every-and-some): the row's `inputs` list every item.

<!-- examples: walk.distinct -->

**Examples**

| Check                                   | Input                                                                              | Result    |
|-----------------------------------------|------------------------------------------------------------------------------------|-----------|
| `every distinct items.b is at least lo` | `{"prs": [{"id": "p", "lo": 3, "items": [{"b": 5, "lo": 1}, {"b": 5, "lo": 9}]}]}` | satisfied |

<!-- end examples -->

**[walk.flaws]** What a walk reads outside its items and can't use MUST fail the check, whatever the list holds: missing, `null`, not a list or empty:

1. A ref the check reads, in its path, its `whose` checks or its phrase, that can't be used, or a value of the input or the params that JSON can't hold, fails it as `unusable`, and its assertion SHOULD have no `item` entries, as a plain check's has none.
2. A `named by` key read from `$params` or `$input`, in the path, a `whose` or the phrase, is read once, before any item. It fails the check as `absent` when it is missing, `null` when it is `null`, and `unusable` when it isn't text. A `from` line's condition reads it the same way.
3. A root that is missing or `null` fails it as `absent` or `null`. One that the phrase, a `whose` or a `that` reads as a list and that isn't one, or one of the wrong type for any other phrase, fails it as `unusable`. A root is a `$params` or `$input` path, a field of the subject, a part, a parent's or a grandparent's part, or an alias, in an option of an `any_of` too.
4. A path that starts at a subject that isn't an object or a list, `null` included, fails it as `not_an_object`.

The message SHOULD name what can't be used, and never a list along the path, which the walk reads as a list. When a ref step in the path can't be read, the walk's entry in the row's `inputs` MUST hold `[]`, and the message SHOULD name the ref, then each root the phrase can't read, whatever its cause. After a `named by` key from outside the items that a `whose` reads, each item whose value before the key can't take a key SHOULD say so, with an `item` entry whose input is that value. When the list itself fails, the `item` entries SHOULD stay what they would be without the list's problem.

Follows from:

- [problems.where_said](#which-problems-a-message-says): what is read outside the item is said once, before any item, with no item in front, and a root read through an earlier `for` line's alias goes with its item.
- [problems.all_said](#which-problems-a-message-says), [problems.item_order](#which-problems-a-message-says): every key and root that can't be read or used is said, worst cause first and then by name, before the list, then what each item says on its own, and the row takes the worst cause.
- [walk.start](#every-and-some): a subject that is a list is walked.

Known gaps: in OPEN.md, [sentences the spec doesn't say enough about yet](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet), [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule), [differs from the general rules](OPEN.md#differs-from-the-general-rules), and, under [left for a later PR](OPEN.md#left-for-a-later-pr), a root on the right of the phrase beside a list that can't be read, a `named by` key or a root read outside the items beside items that fail on their own, params that aren't an object, a root on the right of the phrase after `every` or `some` beside items or a list that fail on their own, and a `named by` key that isn't text said once before any item

<!-- examples: walk.flaws -->

**Examples**

| Check                                      | Input                                                      | Result                                                                    |
|--------------------------------------------|------------------------------------------------------------|---------------------------------------------------------------------------|
| `every xs.v, if any, is not in $params.q`  | `{"prs": [{"id": "p", "xs": []}]}`<br>params: `{"q": "s"}` | unusable, $params.q is "s", which isn't a list                            |
| `every o named by $params.k is 1`          | `{"things": [{"id": "t", "o": "s"}]}`<br>params: `{}`      | unusable, $params.k is missing; o is "s", which isn't a list or an object |
| `every o named by $params.k, if any, is 1` | `{"things": [{"id": "t", "o": []}]}`<br>params: `{}`       | absent, $params.k is missing                                              |

<!-- end examples -->

**[walk.inputs]** The row's `inputs` MUST have one entry for the walk, named after the path with `[]` after each list walked, holding the value each item's path ended at, in order, `null` where it ended missing, the items `whose` leaves out included. Where the walk stopped early, `[]` follows only the lists it walked. The row MUST also list each path its check or its `whose` reads from outside the item, once each, as a plain check lists it, and sort the walk's own entry with them by name. Those paths are:

- a parent's path, an `$input` path read as a value and not as a `named by` key, after a phrase like `is in`, `contains all of` or `matches` too, and the subject's own part, named as the plain form names it, with its `part` tag;
- a bare name on the right that isn't a part's alias, and a name written with a dot, which are the subject's fields, a field such a name is `named by` included;
- a path of the two kinds above that walks a list, at its start or in the middle, on the right of a phrase [walk.right](#compare) names or after a `count of` or `sum of`, with `[]` after each list walked, the value of each item, `null` where an item stopped, one location for each, and the same `part` tag;
- a path with a `named by`. A bare `named by` key reads the subject's field. On the right of the phrase after `every` or `some`, a path with a bare key is listed with that field, and a path whose key starts at `$input`, `$params` or a part is listed as one entry with its key, like `$input.m named by $input.k`, except a `$params` path with a `$params` key, which isn't listed. In a `whose`, a path whose key is the subject's field is listed with the key, or only the key is when the path starts at the item or an alias.

A `for` alias's value MUST NOT be listed. A path whose `named by` reads a field of the item, in a `whose`, or an alias MUST NOT be listed as a whole, but the part before the name MUST be, once, on a `for` line and in a `from` line's conditions too, unless that part walks a list or starts at `$params`. A `$params` path read from outside the item MUST NOT be listed unless its `named by` key is the subject's field, and stays in the check's `$refs`.

Follows from:

- [path.right_inputs](#what-a-row-shows): the list or patterns after a phrase.
- [parts.tag](#parts): the `part` tag.
- [path.field_step](#reading-a-path): a `named by` on the right of the phrase after `every` or `some` reads the subject's field.
- [for.inputs](#for): nothing is listed of a part before the name that walks a list.
- [value.refs](#values): a `$params` path stays in `$refs`.
- [location.each](#where-a-value-was-read): one location for each value.

Known gaps: in OPEN.md, [sentences the spec doesn't say enough about yet](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet), [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule), and a list in the middle of a name, or a subject that is a list, read on the right of a phrase, under [left for a later PR](OPEN.md#left-for-a-later-pr)

<!-- examples: walk.inputs -->

**Examples**

| Check                                                                                          | Input                                                                                               | Result                                                                                   |
|------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------|
| `every prs.commits.sha exists`                                                                 | `{"builds": [{"id": "b1", "prs": [{"commits": [{"sha": "a"}, {}], "state": "open"}]}]}`             | value, item 1 of prs: item 2 of commits: sha is missing<br>inputs: `prs[].commits[].sha` |
| `from: every art.kids`<br>`identified_by: id`<br>`every xs.n is at least art.p named by k`     | `{"arts": [{"id": "a1", "p": {"lo": 2}, "kids": [{"id": "b1", "xs": [{"n": 4, "k": "lo"}]}]}]}`     | absent, k is missing<br>inputs: `art.p named by k`, `k`, `xs[].n`                        |
| `from: every artifact.releases`<br>`identified_by: id`<br>`some files.owner is artifact.owner` | `{"trail": {"artifacts": [{"id": "a1", "releases": [{"id": "r1", "files": [{"owner": "bob"}]}]}]}}` | absent, artifact.owner is missing<br>inputs: `artifact.owner`, `files[].owner`           |

<!-- end examples -->

**[walk.failed_items]** When the check fails, the row's `failures` SHOULD have one `assertion` entry, named by the sentence as written, with under it, in path order:

- each item that failed the basic check, as an `item` entry named `item N of <list>`, with `value` the item, `locations` where it sits, and `inputs` holding what the path read inside it;
- each undecided item, as an `item` entry whose `inputs` hold the field of the first `whose` check that couldn't decide, or `null`;
- each list that failed while walking, as a `list` entry named by the list.

A list walked inside an item SHOULD go under that item, and an item that `whose` left out SHOULD NOT be listed. A row that passes has no `failures`.

Follows from:

- [row.parts.kinds](#what-a-row-shows): the kinds of entry under `failures`.
- [message.items](#messages): how an item is named.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: walk.failed_items -->

**Examples**

| Check                                                 | Input                                                                                                 | Result                                                                        |
|-------------------------------------------------------|-------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------|
| `every commits.signed is true`                        | `{"releases": [{"id": "r1", "commits": [{"signed": false}, {"signed": true}, {"signed": false}]}]}`   | value, item 1 of commits: signed is false; item 3 of commits: signed is false |
| `every pull_requests.commits.signed is true`          | `{"releases": [{"id": "r1", "pull_requests": [{"commits": [{"signed": true}]}, {"commits": null}]}]}` | null, item 2 of pull_requests: commits is null                                |
| `every pull_requests.commits.signed, if any, is true` | `{"releases": [{"id": "r1", "pull_requests": [{"commits": []}, {"commits": [{"signed": false}]}]}]}`  | value, item 2 of pull_requests: item 1 of commits: signed is false            |

<!-- end examples -->

**[walk.failed_items.side]** A `whose` check that compares two sides SHOULD put one of them in the `inputs` of the item's entry: the side that wasn't read, or the left side when neither was read or both were. A side is read when its path ends `found`. A `count of` or `sum of` side has the path of its list, and is read only when that path ends `found` on a list, inside an `add` too. An `add` or `elapsed` side has the first of its paths that wasn't read, or its first path when all were. A side that reads outside the item, a `$params` or `$input` path, a part of the subject or a field of a parent subject, is named by its own path, written as in `inputs`, with its own location, not as a path inside the item.

Follows from:

- [walk.failed_items](#every-and-some): the item's entry.

<!-- examples: walk.failed_items.side -->

**Examples**

| Check                                                    | Input                                                                         | Result                                                                |
|----------------------------------------------------------|-------------------------------------------------------------------------------|-----------------------------------------------------------------------|
| `every items whose count of kids is at least min exists` | `{"things": [{"id": "t", "items": [{"kids": 5, "min": 1, "status": "ok"}]}]}` | unusable, item 1 of items: kids is 5, which isn't a list or an object |
| `every items whose lo is at least hi exists`             | `{"things": [{"id": "t", "items": [{"lo": 1, "status": "ok"}]}]}`             | absent, item 1 of items: hi is missing                                |
| `every items whose lo is at least hi exists`             | `{"things": [{"id": "t", "items": [{"lo": "x", "hi": 1, "status": "ok"}]}]}`  | unusable, item 1 of items: lo is "x", which isn't a number            |

<!-- end examples -->

**[walk.member]** `every member of <path>`, `some member of <path>` and `member of` on a `for` line MUST walk the path as `every` does, lists along it included, but read no list at the value it ends at: each member of each object it ends at is one item, in key order, which is code point order, and from there it is handled as an item of a list. An object with no members is an empty list. The row's input for the object MUST be named as the path is written, with the members' values in key order and each member's location.

A failed member SHOULD be named `member <key> of <list>` wherever a list item is named `item N of <list>`, in the message and in `failures`, with the key written as a path writes it and the list named as for an item. On a `for` line it SHOULD be named with the alias's list, and after three members the message SHOULD end as it does after three items. In its entry in `failures`, the input that holds the member SHOULD be named by the path and the member's key, as a path writes it.

Follows from:

- [walk.items](#every-and-some): how an item is handled.
- [sentence.path.string](syntax.md#paths): how a path writes a key.
- [message.items](#messages), [message.alias](#messages): how an item and its list are named, and a sentence that reads only the alias names the item.

<!-- examples: walk.member -->

**Examples**

| Check                                                                                  | Input                                                                             | Result                                                                                                                                                             |
|----------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `every member of statuses is "DONE"`                                                   | `{"things": [{"statuses": {"build": "DONE", "sign-off": "FAILED"}, "id": "t1"}]}` | value, member sign-off of statuses is "FAILED"                                                                                                                     |
| `every member of statuses is "DONE"`                                                   | `{"things": [{"statuses": {"a; b": 1, "": 2, "1": 3, "a.b": 4}, "id": "t1"}]}`    | unusable, member "" of statuses is 2, which isn't text; member "1" of statuses is 3, which isn't text; member "a.b" of statuses is 4, which isn't text; and 1 more |
| `for: every records as r, every member of r.evidence as e`<br>`e.status is "COMPLETE"` | `{"things": [{"records": [{"evidence": {"x": {"status": "NO"}}}], "id": "t1"}]}`  | value, item 1 of records: member x of r.evidence: e.status is "NO"                                                                                                 |

<!-- end examples -->

**[walk.member.not_an_object]** A value the path of `member of` ends at that is there but isn't an object, a list, text, a number or true or false, MUST fail as `unusable`, and SHOULD be named with the message a check gives where it needs an object, with a `list` entry in `failures`. A value that is missing or `null` MUST fail as `absent` or `null`, as any path does. The row's input for the object MUST then have the `outcome` `unusable`, `absent` or `null`. This holds on a `count of` or a `sum of` whose path has no list along it, and on a `for` line's second list. When an `every member of` sentence walks a list on the way and no object is found at any of its ends, the input MUST take the worst of what the ends hold, in the order [Causes](#causes) gives, whatever the order of the items.

Follows from:

- [row.parts.outcome](#what-a-row-shows): the `outcome` of an input.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [differs from the general rules](OPEN.md#differs-from-the-general-rules)

<!-- examples: walk.member.not_an_object -->

**Examples**

| Check                                                                                  | Input                                                                     | Result                                                                                       |
|----------------------------------------------------------------------------------------|---------------------------------------------------------------------------|----------------------------------------------------------------------------------------------|
| `every member of statuses is "DONE"`                                                   | `{"things": [{"statuses": ["DONE"], "id": "t1"}]}`                        | unusable, statuses is ["DONE"], which isn't an object                                        |
| `every member of rs.statuses is "DONE"`                                                | `{"things": [{"rs": [{"statuses": null}, {"statuses": 3}], "id": "t1"}]}` | unusable, item 1 of rs: statuses is null; item 2 of rs: statuses is 3, which isn't an object |
| `for: every records as r, every member of r.evidence as e`<br>`e.status is "COMPLETE"` | `{"things": [{"records": [{"evidence": [1]}], "id": "t1"}]}`              | unusable, item 1 of records: r.evidence is [1], which isn't an object                        |

<!-- end examples -->

**[walk.kept]** `every <field> of <list> whose <conditions>` MUST be checked as `every <list> whose <conditions>` is, with the field read on each item left in as the rest of `every <list>.<field>` is: a list along the field is walked, and a `named by` key in it is read once, before any item, and one that can't be read fails the check, even with no item left in. A `that` between the field and `of` keeps an item left in by the field's value, as a `whose` reads the end of the dot path, and only there. A kept item without the field MUST fail as `absent`, one a `whose` can't decide with its cause, and a failed item SHOULD be named by its place in the list, an item of a list along the field under it. The row's `inputs` MUST be those of `every <list> whose <conditions>`, and one more entry, named by the sentence's words from the field to its last condition, holding the value each read of the field ended at, in list order, `null` where it is missing, with where each was read. That entry SHOULD NOT be an input of the assertion, and MUST have the `part` of the list only.

Follows from:

- [walk.items](#every-and-some): which items are left in, and how an item that can't be decided fails.
- [sentence.resolve.root](syntax.md#where-a-name-resolves), [sentence.resolve.clause](syntax.md#where-a-name-resolves): where the names of the field and of a `that` resolve.
- [location.read](#where-a-value-was-read), [location.each](#where-a-value-was-read): where each value of the entry was read.
- [parts.tag](#parts): which entries a part tags.
- [walk.lists](#every-and-some): how the rest of `every <list>.<field>` is read.
- [walk.every](#every-and-some), [walk.some](#every-and-some): how `every` and `some` fail with no item left in.

Known gaps: in OPEN.md, [sentences the spec doesn't say enough about yet](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet), [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: walk.kept -->

**Examples**

| Check                                                    | Input                                                                                     | Result                                 |
|----------------------------------------------------------|-------------------------------------------------------------------------------------------|----------------------------------------|
| `every status of tests whose kind is "unit" is "passed"` | `{"builds": [{"id": "b", "tests": [{"kind": "e2e"}, {"kind": "unit", "status": "no"}]}]}` | value, item 2 of tests: status is "no" |

<!-- end examples -->

## `for`

`for` takes `items`, one or two, each with `every` or `some`, a path, `whose`, `if_any`, an alias and, when the item has it, `distinct` or `member`, and `checks` and `assertions`, as `all_of` does. It's what a check with a `for` line reads into, see [sentence.for.line](syntax.md#the-for-line).

**[for.walk]** Each item's path MUST be walked as an `every` or `some` path is, and its alias stands for the value the path ends at in each item of the innermost list walked. That value is the focus, which the item's `whose` checks read. An item `whose` keeps MUST fail, without its checks being run, when its path ends at a value that's missing, as `absent`, or that can't be read, as `unusable`, and when the path goes on into an item that isn't an object, `null` included, as `not_an_object`, with a position or `some` too. The second item's path and its `whose` checks can start at the first item's alias, and then the second item is walked again for each item of the first list, reading an alias that holds a list item by item. When the second item's path goes on into an item of the first list that isn't an object, that item fails as `not_an_object`. An item with `member of` reads each member of the object its path ends at as one item, and its alias stands for the member's value.

Follows from:

- [walk.lists](#every-and-some): how a path is walked, and how a list along it fails.
- [walk.items](#every-and-some): when an item is undecided or left out by its `whose`.
- [walk.start](#every-and-some): an alias that holds a list is read item by item.
- [walk.member](#every-and-some): `member of` reads each member of an object as one item.

<!-- examples: for.walk -->

**Examples**

| Check                                                                                           | Input                                                                               | Result                                                                       |
|-------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------|------------------------------------------------------------------------------|
| `for: some pull_requests as pr, every pr.commits, if any, as commit`<br>`commit.signed is true` | `{"releases": [{"id": "r1", "pull_requests": [{"commits": [{"signed": false}]}]}]}` | value, item 1 of pull_requests: item 1 of pr.commits: commit.signed is false |
| `for: every pull_requests.title as t`<br>`t is not "WIP"`                                       | `{"releases": [{"id": "r1", "pull_requests": [{"title": "Fix"}, {}]}]}`             | absent, item 2 of pull_requests: title is missing                            |

<!-- end examples -->

**[for.pick]** An item with a position MUST walk its path as [for.walk](#for) says, with an empty list allowed along the way, and pick one of the items its `whose` keeps in these steps. When an item fails at any step, nothing is picked.

1. An item the `whose` can't decide fails the check with its cause.
2. With `sorted by`, the items are ordered by the field read on each, the focus: numbers, RFC 3339 times and dates as [time.pass](#compare_time) compares them, or with `alphabetically` strings as [compare.alphabetical](#compare) does. A field that's missing fails its item as `absent`, a `null` one as `null`, one on an item that isn't an object as `not_an_object`, and any other the order can't use as `unusable`. When numbers, times and dates mix, the items of the first kind in that order are kept and the others fail as `unusable`. Without `sorted by`, the order is the walk's.
3. The position counts from 1, from the start of that order, or from its end with `last of` and `from last`. A position past the end, an empty list included, fails the check as `absent`.
4. When another item's field equals the picked item's, the check fails as `ambiguous`.
5. Otherwise the alias stands for the picked item, tried as an `every` over that one item.

A position past the end SHOULD give no item in `failures`. On a tie, each item with that value SHOULD be in `failures` as `ambiguous`, with the value as its `value`.

A pick fails the same way written first or second, unless it reads the first item's alias in its path, `whose` or `sorted by`: then it is picked again for each item of the first list. An item of the first list that picks nothing fails as `absent` and SHOULD NOT be listed in `failures`, and one whose pick fails another way SHOULD be, with that failure under it.

Follows from:

- [time.pass](#compare_time): how times and dates are ordered.
- [compare.alphabetical](#compare): how strings are ordered with `alphabetically`.
- [for.try](#for): how the picked item is tried.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: for.pick -->

**Examples**

| Check                                                                                  | Input                                                                                       | Result                                             |
|----------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------|----------------------------------------------------|
| `for: last of tags as tag`<br>`tag is "v2"`                                            | `{"releases": [{"id": "r1", "tags": ["v10", "v2"]}]}`                                       | satisfied                                          |
| `for: first of owners sorted by name alphabetically as owner`<br>`owner.name is "Zoe"` | `{"teams": [{"id": "t1", "owners": [{"name": "adam"}, {"name": "Zoe"}, {"name": "bob"}]}]}` | satisfied                                          |
| `for: first of owners sorted by name alphabetically as owner`<br>`owner.name is "Zoe"` | `{"teams": [{"id": "t1", "owners": [{"name": "Zoe"}, {"name": "Zoe"}, {"name": "adam"}]}]}` | ambiguous, item 1 and item 2 of owners tie on name |

<!-- end examples -->

**[for.try]** The checks MUST read the subject, with each alias standing for its item. A check reads an alias when a path in it starts at the alias, a `whose` included, or has a step `named by` it, and not when a quoted string holds the alias's name. With one item, an item passes when all the checks pass. With two, an item of the first list passes when the second item passes for it, by its `every` or `some`, where an item of the second list passes when all the checks pass. A failed item's cause MUST be the first, in the order of causes, among the checks that failed, or what failed in the second item's walk.

Follows from:

- [walk.every](#every-and-some), [walk.some](#every-and-some): when the second item passes for an item of the first list.
- [Causes](#causes): the order of causes.

<!-- examples: for.try -->

**Examples**

| Check                                                                                           | Input                                                                                                | Result                                                                                                      |
|-------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------|
| `for: every commits as c`<br>`c.signed is true`                                                 | `{"releases": [{"id": "r1", "commits": [{"signed": false}, {"signed": true}, {"signed": 1}]}]}`      | unusable, item 1 of commits: c.signed is false; item 3 of commits: c.signed is 1, which isn't true or false |
| `for: some pull_requests as pr, every pr.commits, if any, as commit`<br>`commit.signed is true` | `{"releases": [{"id": "r1", "pull_requests": [{"commits": [{"signed": false}]}, {"commits": []}]}]}` | satisfied                                                                                                   |

<!-- end examples -->

**[for.if_any]** When an item's list is empty with `, if any,`, or its `whose` leaves no item in it, the checks that don't read that item's alias MUST still run, as when the list fails, and a check that reads the alias has nothing to check and MUST be left out.

- When that is the second item's list, an item of the first list is tried with only the checks that don't read the second item's alias, so the item passes when every check reads that alias. This holds with `every` or `some` first, and for an item that isn't an object too, apart from an alias read whole.
- When that is the first item's list, the check reads as a `for` line with only the second item and the checks that don't read the first item's alias would, and the second list can still fail while walking. When every check reads the first item's alias, the check passes whatever the second list holds. A second item whose path, `whose` or `sorted by` reads the first item's alias is left out with it.
- With no item left, the checks that read no alias run once, and the row SHOULD name what they read with no item in front, with no items under the sentence.

In every case the row's `inputs` MUST be those of the whole `for` line.

Follows from:

- [for.pass](#for): the checks that read no alias run when the list fails too.
- [for.try](#for), [walk.every](#every-and-some): when a check reads an alias, how an item is tried with one item, and that it passes when nothing is checked.
- [for.walk](#for), [row.parts.kinds](#what-a-row-shows): how a list fails while walking.
- [for.roots](#for): an alias read whole, and the names said with no item in front.
- [for.inputs](#for): the row's `inputs`.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: for.if_any -->

**Examples**

| Check                                                                      | Input                                                                                  | Result    |
|----------------------------------------------------------------------------|----------------------------------------------------------------------------------------|-----------|
| `for: every envs, if any, as d`<br>`count of tests whose kind is d.k is 1` | `{"builds": [{"id": "b1", "envs": [], "tests": [{"kind": "unit"}, {"kind": "e2e"}]}]}` | satisfied |

<!-- end examples -->

**[for.named_by]** A path with a `named_by` step MUST read the key that the step's alias holds for the item being tried, as a ref step reads a key from the params. When the alias holds `null`, the check fails as `null`, and when it holds anything else that isn't a string, a number included, as `unusable`. The alias has to be given before it's used: in the `assert` lines, or in a later item's path or `whose`. Sentences write such a step as `<path> named by <alias>`.

Follows from:

- [path.ref_step](#reading-a-path): how a ref step reads a key.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[for.distinct]** An item with `distinct` MUST drop the items its `whose` keeps whose value is the same as an earlier one's, and its alias stands for the first of them. A second item is walked for the first copy only, so what lies under the other copies isn't read or shown. Its `item` entry in `failures` SHOULD list the location of every copy, in the order the walk reads them, and the entries under it what the sentences read through the alias on the first copy.

Follows from:

- [walk.distinct](#every-and-some): which items have the same value.

**[for.pass]** The check MUST pass or fail as the first item does, by its `every` or `some`, with its items tried as [for.try](#for) says, and:

- A sentence that reads no alias MUST be run and judged on its own whatever the walk does, and fail the check when it fails: when the list fails while walking or a `named by` key on the line can't be read, as for fine items. So MUST one that reads the first alias but not the second, for an item of the first list whose second list fails.
- A sentence that reads an alias isn't run when the walk breaks.
- An object item of the first list fails when what a later line or a sentence reads through its alias is missing, `null` or of the wrong type, even when nothing is checked for it.
- That doesn't hold for an item that isn't an object, apart from an alias read whole and [for.roots](#for) item 4, so it passes when nothing is checked.

The message SHOULD say the sentences that read no alias first, as written, and then what the walk broke, and each SHOULD have its own `assertion` entry, beside the walk's `list` entry or the key in the row's `inputs`. When no item passes, each problem read through an alias SHOULD be said with its item in front.

Follows from:

- [walk.every](#every-and-some), [walk.some](#every-and-some): how the first item passes or fails.
- [for.roots](#for): what is read through an alias, and an alias read whole.
- [for.if_any](#for): a list that is empty with `, if any,`, or that its `whose` leaves empty.
- [row.parts.keys](#what-a-row-shows): a key that can't be read sits in the row's `inputs`.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule) and [differs from the general rules](OPEN.md#differs-from-the-general-rules)

<!-- examples: for.pass -->

**Examples**

| Check                                          | Input                                                             | Result                        |
|------------------------------------------------|-------------------------------------------------------------------|-------------------------------|
| `for: some commits as c`<br>`c.signed is true` | `{"releases": [{"id": "r1", "commits": [{}, {"signed": true}]}]}` | satisfied                     |
| `for: every xs as x`<br>`x is 1`<br>`z is 3`   | `{"things": [{"id": "t", "z": 2}]}`                               | absent, z is 2; xs is missing |
| `for: every xs as x`<br>`x is 1`<br>`z is 3`   | `{"things": [{"id": "t", "z": 3, "xs": []}]}`                     | value, xs is []               |

<!-- end examples -->

**[for.inputs]** The row's `inputs` MUST hold these, once each and sorted by name, even when no check was run:

- Each item's list, named after its path with `[]` after each list walked, holding the values its alias stands for. A second item that starts at the first item's alias, or at a parent's name, is named with it, like `pr.approvers[]`, and holds, in order, the items of every list it walked under the items the first item kept. A picked item is named where it is, like `item 1 of commits`, and holds the item. When nothing is picked, the list is shown as for any item, and so is the second item's list when the first list is empty, even when its `whose` or `sorted by` reads the first item's alias.
- What the checks and the line's own `whose` would show on their own, apart from paths that start at an alias: a list or patterns read from `$params` or `$input`, a list an `every` or `some` walks from `$params` and a field a `named by` reads from the subject included.
- For a path, an `every`, a `some`, a `count of` or a `sum of` that reads through an alias, what [walk.inputs](#every-and-some) lists for it, but never what it reads through the alias or the number a count or a sum works out.

What lies under an item the first item's `whose` leaves out, or can't decide, was never read, so it isn't shown, but the first item's own entry holds every item of its list.

Follows from:

- [walk.inputs](#every-and-some): the inputs of a walk, the items a `whose` leaves out, and a list a phrase walks.
- [path.right_inputs](#what-a-row-shows): a list or patterns read from `$params` or `$input`.
- [compare.join](#compare): the pieces of a `followed by`.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: for.inputs -->

**Examples**

| Check                                                                                              | Input                                                                                             | Result                                     |
|----------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------|--------------------------------------------|
| `for: every commits as c`<br>`c.author does not equal owner`                                       | `{"releases": [{"id": "r1", "owner": "ann", "commits": [{"author": "bob"}, {"author": "cat"}]}]}` | satisfied<br>inputs: `commits[]`, `owner`  |
| `for: item 2 from last of owners sorted by name alphabetically as owner`<br>`owner.name is "adam"` | `{"teams": [{"id": "t1", "owners": [{"name": "adam"}, {"name": "Zoe"}, {"name": "bob"}]}]}`       | satisfied<br>inputs: `item 1 of owners`    |
| `for: every items whose k is 1 as z, every z.subs as y`<br>`y is 1`                                | `{"things": [{"id": "a", "items": [{"k": 1, "subs": [1]}, {"k": 2, "subs": [5, 6]}]}]}`           | satisfied<br>inputs: `items[]`, `z.subs[]` |

<!-- end examples -->

**[for.failed_items]** When the check fails, `failures` SHOULD have an `assertion` entry for each sentence that failed, named by the sentence as written, with the items of the first list it failed for under it, in list order. Each is an `item` entry named like `item 2 of pull_requests`, with `value` what its alias stands for, or `null` when that's missing or can't be read, and `locations` where it sits. With two items, an item's cause is the first, in the order of causes, among the causes it failed with for the second list's items, and the items of the second list that the sentence failed for sit under it. A sentence that doesn't read the alias is an entry of its own, with no item of the `for` line in front: its `failures` hold its own items, as they would as a check of its own, and are `[]` when it walks none, and its `message` is the one it would give as a check of its own. What the `for` line's own walk breaks, before any sentence is checked, sits on the row. An item of the first list isn't listed when the second item's position picks nothing for it.

Follows from:

- [Causes](#causes): the order of causes.
- [for.second_items](#for): the items of the second list under an item of the first.
- [for.shared_failures](#for): what the `for` line's own walk breaks sits on the row.

Known gaps: [OPEN.md](OPEN.md#differs-from-the-general-rules)

<!-- examples: for.failed_items -->

**Examples**

| Check                                          | Input                                                                             | Result                                                                            |
|------------------------------------------------|-----------------------------------------------------------------------------------|-----------------------------------------------------------------------------------|
| `for: some commits as c`<br>`c.signed is true` | `{"releases": [{"id": "r1", "commits": [{"signed": false}, {"signed": false}]}]}` | value, item 1 of commits: c.signed is false; item 2 of commits: c.signed is false |

<!-- end examples -->

**[for.second_items]** With two items, a sentence that reads the second item's alias SHOULD have, under each item of the first list it failed for, the items of the second list that it failed for, in path order. Each is an `item` entry with its own `cause`, named like `item 2 of commits`, or with the first item's alias when the second item starts at it, like `item 1 of pr.approvers`, and holding the inputs that pair read. An item of the second list that failed before any sentence was checked for it isn't under a sentence.

Follows from:

- [for.try](#for): when a sentence reads an alias.
- [for.second_failures](#for): where an item of the second list that failed before any sentence goes.

<!-- examples: for.second_items -->

**Examples**

| Check                                                                                            | Input                                                                                             | Result                                                                                                                                          |
|--------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------|
| `for: some approvers as approver, every commits as commit`<br>`approver.t is more than commit.t` | `{"pull_requests": [{"id": "p1", "approvers": [{"t": 5}], "commits": [{"t": 1}, {"t": 9}, {}]}]}` | absent, item 1 of approvers: item 2 of commits: approver.t is 5, and commit.t is 9; item 1 of approvers: item 3 of commits: commit.t is missing |

<!-- end examples -->

**[for.failure_inputs]** An `item` entry under a sentence, and an `assertion` entry with no items, SHOULD have `inputs`, however many items failed, and these `inputs` MUST NOT change `passed`, `cause` or an item's name. They hold:

- when the sentence walks a list on the item, through the alias or not, or a `count of` or a `sum of` there can't read an item: only what the sentence read through the alias outside that list and the value a `count of` or a `sum of` works out, as the list's items sit under the item;
- otherwise: the entries the sentence would show in its own row's `inputs` on that item, or on that pair for an item of the second list, in that order and with each alias named as the sentence writes it, but never the list it walks.

An `every` or a `some` lists instead the entries that start at an alias first and then the rest, a `whose`'s reads and a parent's field included, each part sorted by name. A `count of` on an empty list gives the count `0`, the list `[]` and no locations. A sentence that doesn't read the second alias shows what it read on its item of the first list. A `named by` that names an alias adds no entry, because the item's `value` holds it.

Follows from:

- [row.parts.for](#what-a-row-shows): the items of a list walked on an item sit under it.
- [row.parts.lists](#what-a-row-shows): the list a sentence walks isn't an input of its own.
- [path.inputs](#what-a-row-shows), [compare.inputs](#compare), [tally.inputs](#counts-and-sums-in-sentences): the entries of a sentence's own row, and their order.
- [walk.inputs](#every-and-some), [walk.right](#compare): the entries of an `every` or `some`, and a list walked on the right.
- [row.inputs_once](#what-a-row-shows), [location.merged](#where-a-value-was-read): a value read twice, and entries with the same name.
- [location.failed_items](#where-a-value-was-read), [location.read](#where-a-value-was-read): where a path through an alias starts and stops.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [differs from the general rules](OPEN.md#differs-from-the-general-rules)

<!-- examples: for.failure_inputs -->

**Examples**

| Check                                                     | Input                                                                               | Result                                                                      |
|-----------------------------------------------------------|-------------------------------------------------------------------------------------|-----------------------------------------------------------------------------|
| `for: every batches as b`<br>`b named by key is 9`        | `{"releases": [{"id": "r1", "key": "k1", "batches": [{"k1": 9}, {"k1": [1, 2]}]}]}` | unusable, item 2 of batches: b named by key is [1, 2], which isn't a number |
| `for: every m as x`<br>`item 3 of x.q is 1`               | `{"items": [{"id": "t1", "m": [{"q": [{"z": 1}]}]}]}`                               | absent, item 1 of m: item 3 of x.q is missing                               |
| `for: every xs as x`<br>`every "#rows".n is at least x.v` | `{"things": [{"id": "t1", "#rows": [{"n": 1, "z": 2}], "xs": [{"v": 5, "w": 7}]}]}` | value, item 1 of xs: item 1 of "#rows": n is 1, and x.v is 5                |

<!-- end examples -->

**[for.second_failures]** With two items, a failed item of the first list SHOULD have under it what failed in the second item when it failed for it before any sentence was checked, and nothing otherwise:

- an `item` entry for an item a `whose` couldn't decide or can't read, or whose path ended at a value that's missing or can't be read, named as [for.second_items](#for) says, with `value` what its alias stands for, or `null`, also when the second item's `whose` reads the first item's alias;
- a `list` entry for a list that failed while walking, missing, `null`, not a list or empty.

A path whose ref step can't be read gives neither: it is a root, said once, as a `named by` key is.

Follows from:

- [row.parts.keys](#what-a-row-shows): a `named by` key that can't be read is said once and gives no `list` entry.

Known gaps: [OPEN.md](OPEN.md#differs-from-the-general-rules)

<!-- examples: for.second_failures -->

**Examples**

| Check                                                               | Input                                                                                  | Result                                                                                                                  |
|---------------------------------------------------------------------|----------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------|
| `for: every ws as w, every w.o named by $params.k as x`<br>`x is 1` | `{"things": [{"id": "t", "ws": [{"o": {"a": [1]}}, {"o": "s"}, {}]}]}`<br>params: `{}` | unusable, $params.k is missing; item 2 of ws: w.o is "s", which isn't a list or an object; item 3 of ws: w.o is missing |

<!-- end examples -->

**[for.shared_failures]** What the `for` line's own walk breaks SHOULD sit on the row, after the assertion entries, and not under each sentence that reads an alias:

- A first list that failed while walking is a `list` entry, like `xs`.
- What [for.second_failures](#for) lists that is the same for every item of the first list sits on the row once: a second list that doesn't start at the first item's alias and failed while walking, and, when none of the second item's `whose` checks reads that alias either, the items that can't be read or that a `whose` couldn't decide.
- What [for.second_failures](#for) lists for one item sits under that item's `item` entry on the row, with an empty message, like `item 2 of ws` holding the `list` entry `w2.ys`.

This is the one exception to the order of levels in [row.parts.order](#what-a-row-shows). An item that failed a sentence still sits under that sentence. An item of the first list that failed only because of what sits on the row once isn't listed, and one that is listed has as its cause the first, in the order of causes, among the causes of its sentences and of what's still under it. Where these entries sit MUST NOT change the row's cause.

Follows from:

- [problems.all_said](#which-problems-a-message-says): every problem is said once.
- [Causes](#causes): the order of causes.

Known gaps: [OPEN.md](OPEN.md#differs-from-the-general-rules)

<!-- examples: for.shared_failures -->

**Examples**

| Check                                                                                                           | Input                                                                  | Result                                                                                                |
|-----------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------|
| `for: every xs as p, first of ys as q`<br>`q.n is 1`                                                            | `{"things": [{"id": "t", "xs": [{"v": 1}, {"v": 2}], "ys": "s"}]}`     | unusable, ys is "s", which isn't a list or an object                                                  |
| `from: pr`<br>`identified_by: its location`<br>`for: every xs as x, every ys.zs as y`<br>`x.t is more than y.t` | `{"pr": {"xs": [{"t": 5}, {"t": 0}], "ys": [{"zs": [{"t": 1}]}, {}]}}` | absent, item 2 of ys: zs is missing; item 2 of xs: item 1 of ys: item 1 of zs: x.t is 0, and y.t is 1 |
| `for: every xs whose k is 1 as p, first of ys whose k is p.k as q`<br>`q.n is 1`                                | `{"things": [{"id": "a", "xs": [{"j": 1}, {"k": 1}]}]}`                | absent, ys is missing; item 1 of xs: k is missing                                                     |

<!-- end examples -->

**[for.flaws]** A `for` line MUST fail in these cases:

- When a ref the check reads can't be used, or the input or params hold something JSON can't, it fails as `unusable`.
- When an item's path starts at a subject that isn't an object, it fails as `not_an_object`, unless the subject is a list and the item has no position: then the item walks it.
- When a ref step in the first item's path can't be read, it fails with the ref's cause, and that path's input holds `[]`. In the second item's path, the first list's item fails with the ref's cause instead.

In the first and the last case, the row SHOULD have no `item` entries. An item that fails as `not_an_object` because a path goes on into it SHOULD be named by its value in the message, and its `value` in `failures` SHOULD be `null`.

A root of a second item's `whose` that reads the first item's alias MUST be read for each item of the first list, before the second list's items, even when that list is empty, and SHOULD be said under that item, after the roots that don't read an alias.

Follows from:

- [walk.flaws](#every-and-some): a ref that can't be used, and what JSON can't hold.
- [for.roots](#for): a root a sentence reads is named once, with no item in front.
- [walk.start](#every-and-some): a list subject is walked.
- [for.second_failures](#for), [for.shared_failures](#for): where a second item's path whose ref step can't be read is listed.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: for.flaws -->

**Examples**

| Check                                                                                    | Input                                                                       | Result                                                                  |
|------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------|-------------------------------------------------------------------------|
| `for: every shas named by $params.k as sha`<br>`sha.ok is true`                          | `{"releases": [{"id": "r1", "shas": {"a": ["x"]}}]}`<br>params: `{}`        | absent, $params.k is missing                                            |
| `for: every pull_requests.title as t`<br>`t is not "WIP"`                                | `{"releases": [{"id": "r1", "pull_requests": [{"title": "Fix"}, "text"]}]}` | not_an_object, item 2 of pull_requests is "text", which isn't an object |
| `from: every xs`<br>`identified_by: its position`<br>`for: every thing as k`<br>`k is 1` | `{"xs": [[1, 2]]}`                                                          | value, item 2 of thing is 2                                             |

<!-- end examples -->

**[for.roots]** A root is a name under a `for` line whose value doesn't depend on the item: a field of the subject or of a part, `$params` or `$input` alone or with a path, an alias of an earlier line, and a list on a later line that doesn't depend on the item, in the line's own `whose` as much as in its sentences. Each root MUST be read once, before any item.

1. A root that a compare or `is in` phrase reads as a value, one that a `count of` or `sum of` reads, and a `named by` key MUST fail the check when it is missing, `null` or of a type the phrase can't read, even when the list is empty, with or without `, if any,`. So MUST an item that the `whose` or `that` of such a `count of` or `sum of` can't decide, whatever its phrase, when that `whose` reads no alias of the line. On the left, the phrases are:
   - `is`, `equals`, `is not` and `does not equal`;
   - `is at least`, `is at most`, `is more than` and `is less than`;
   - `starts with`, `ends with`, `does not start with`, `does not end with` and `is alphabetically …`;
   - `is before`, `is after`, `is on or before` and `is on or after`, when the value isn't a time at all;
   - `is … within`, `is not … within`, `equals … within` and `does not equal … within`.

   On the right, they are the compares and `is in`. In `count of w.z`, the first step that can't be read is the one named, an object at the end is named as not a list, and a list along the path is walked as usual.
2. A root read any other way, like after `every` or before `exists`, is read for each item, and once when there's no item.
3. A name that depends on the item keeps the item in front: the line's own alias, a `named by` key read from the item, and a path read through such a key, the part before the key included. Such a path is read with each item, and not at all when there is none.
4. An alias of an earlier line read through a field that can't be read fails only its item, so with `some` first the check still passes when another item passes. That holds for an item that is an object, and an item that isn't is judged only as [for.try](#for) says and isn't named here. An alias read whole doesn't need its item to be an object, and fails like any other root when its value can't be read. An item that is a list fails when a field read through its alias, on the right of a phrase [walk.right](#compare) names, can't be read on one of its members, even when nothing is checked for it. A field read anywhere else through the alias of such an item is judged as [for.pass](#for) says.

The row's cause MUST be the worst of everything it says, the roots' included, and `failures` SHOULD list every item that failed under its sentence, also when the message names a root once.

The message SHOULD say what [problems.all_said](#which-problems-a-message-says) gives, in this order:

1. the sentences that read no alias, each with its own roots;
2. the roots of the line's own `whose`, then those of each other sentence in the order written, each group worst cause first and then by name, each root once, as its phrase says it elsewhere, with no item in front, and with the sentence not said again after them. A count's item that its `whose` can't decide is said there once, as the count says it alone;
3. each item, without the roots again. An alias of an earlier line is said with that line's item in front, and a `null` item under a `named by` key read from it is said once, as the item being `null`. A root in a relative clause doesn't hide what an item says on its own.

Follows from:

- [problems.where_said](#which-problems-a-message-says): a root read outside the item is said once, with no item in front, a root of a later line's `whose` included.
- [problems.all_said](#which-problems-a-message-says): every problem is said, and the cause is the worst of them.
- [problems.all_said](#which-problems-a-message-says), [path.start](#reading-a-path): params that aren't an object, and the cause and the message of a check that doesn't read them.
- [for.pass](#for), [for.if_any](#for): the sentences that read no alias run whatever the walk does, and on an empty list, where a root of the right type that doesn't match fails the check.
- [for.flaws](#for): a root of a later line's `whose` that reads the first item's alias, said under each item of the first list.
- [walk.right](#compare), [walk.right.fail](#compare): a part, a parent's name or an item that holds a list is walked on the right of a phrase, and how a member that can't be read fails.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule), [differs from the general rules](OPEN.md#differs-from-the-general-rules), and params that aren't an object under [left for a later PR](OPEN.md#left-for-a-later-pr)

<!-- examples: for.roots -->

**Examples**

| Check                                                                                                                 | Input                                                                         | Result                                                                         |
|-----------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------|--------------------------------------------------------------------------------|
| `for: every ks as k, every xs, if any, as m`<br>`m.t named by k is 1`                                                 | `{"prs": [{"id": "p0", "ks": [3], "xs": []}]}`                                | unusable, item 1 of ks: k is 3, which isn't text                               |
| `for: every xs as m, every $params.q as x`<br>`x is at least m.v`                                                     | `{"prs": [{"id": "p0", "xs": [{"v": 1}, {"v": "x"}]}]}`<br>params: `{}`       | unusable, $params.q is missing; item 2 of xs: m.v is "x", which isn't a number |
| `from: prs`<br>`identified_by: id`<br>`has: {pl: c}`<br>`for: every xs as m`<br>`count of xs whose v is in pl.z is 0` | `{"prs": [{"id": "p0", "xs": [{"v": 1, "ys": [{"v": 1}]}]}]}`<br>params: `{}` | absent, pl.z is missing                                                        |

<!-- end examples -->

## Requirements

A policy has two sections. `subjects` defines each kind of subject once, and `requirements` says what must be true of them. A subject definition has a way to find its subjects (`from`), which can end with filters after `whose`, and a path to each subject's id (`identified_by`). A requirement names one subject definition with `subject`, and has `require`, `min_subjects` and checks. It can also have a `description` and `meta`, which Ergo copies into the report and never reads, and so can the policy.

**[requirement.subject]** A requirement checks the subjects of the definition it names, with its own rows. Several requirements can name the same definition. A requirement that names none, or one that isn't in `subjects`, is written wrong, so its `$well_formed` row fails. The name of the definition is the `type` in each row's `subject`.

**[subjects.from]** A subject definition's `from` is a path into the input. For a line without `every` or `named by each of` that doesn't start at another subject's name, when its path has one name and ends `found` on a list, each item MUST be a subject, in list order, and when its path ends `found` on an object, that object MUST be the only subject. The other lines give their subjects as the rules this one follows from say.

Follows from:

- [subjects.from.list](#requirements): a path with more than one name that meets a list without `every`.
- [subjects.from.value](#requirements): a path that ends at text, a number or true or false.
- [subjects.every](#requirements): the subjects of a line with `every`.
- [subjects.sentence.keys](#requirements): the subjects of a line with `named by each of`.
- [subjects.sentence.narrow](#requirements), [subjects.chain](#requirements): the subjects of a line that starts at another subject's name.

**[subjects.from.input]** With no steps, a `from` line MUST read the whole input, so a list input gives each of its items as a subject when the line has no `named by each of`, as [subjects.from](#requirements) says. A position right after `$input`, in square brackets or with `first of`, MUST read the input's list as a position reads a list in a field.

Follows from:

- [sentence.path.index](syntax.md#paths): how a position reads a list.
- [subjects.from.value.input](#requirements): a whole input that is text, a number or true or false.

**[subjects.from.unreadable]** A `from` path that ends missing or `null`, or that can't be read, MUST give no subjects, apart from the keys of [subjects.from.keys](#requirements), and the requirement's `$min_subjects` row MUST fail with the path's outcome, `absent`, `null` or `unusable`, even with `min_subjects: 0`, because that is what a typo in `from` looks like.

Follows from:

- [path.absent](#reading-a-path), [path.null](#reading-a-path), [path.unusable](#reading-a-path): the outcome a path ends with.

**[subjects.from.keys]** A `from` line with `named by each of` MUST still make a subject of each key when its path can't be read, unless the line is a child subject whose parent isn't an object.

Follows from:

- [subjects.sentence.keys.path](#requirements): the keys stay subjects and `$min_subjects` fails.
- [subjects.chain.not_an_object](#requirements): a child subject whose parent isn't an object.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.from.every]** A `from` line with `every` whose `named by` key, read from `$params` or `$input`, can't be used MUST give no subjects and fail `$min_subjects` with the key's outcome, as [subjects.from.unreadable](#requirements) says, and its requirement MUST stay in the report.

Follows from:

- [path.ref_step](#reading-a-path): when a key can't be used, and the outcome it ends with.
- [subjects.from.unreadable](#requirements): no subjects, and a failed `$min_subjects` row even with `min_subjects: 0`.

**[subjects.from.names]** The names of a `from` line MUST be `$input` when the line starts there, the name of another subject it starts at, each field, and each key a `named by` reads, and nothing else.

**[subjects.from.names.dot]** A dot in front of the first name MUST NOT count as a name, so a field written with a leading dot is one name, as it is without the dot. A position, like an index in square brackets or `first of`, MUST NOT count as a name either, because it picks one item.

**[subjects.from.names.count]** So a path of one field MUST have one name, and each of these MUST have two: `$input` and a field, two fields, another subject's name and a field, a field `named by` a key, and two fields with a position between them.

**[subjects.from.list]** A `from` line with more than one name and no `every` meets a list when a name along it holds a list and isn't followed by a position, when the value it starts at is a list and is `$input` or another subject, or when it ends at a list. Such a line MUST give no subjects, and `$min_subjects` MUST fail as `unusable`, even with `min_subjects: 0`, or as `not_an_object` when the list is the parent subject itself. The data decides whether a value is a list, so the line MUST NOT be written wrong. A list read through a position isn't met.

The message SHOULD name the list and the fix, as `<list> is a list: write every <path> to read each item`, where `<list>` names the list as [message.from](#messages) names the place a read stopped, and `<path>` is the line's path as written.

Follows from:

- [subjects.from.names](#requirements): the names of a line.
- [subjects.chain.not_an_object](#requirements): a parent subject that isn't an object.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[subjects.from.value]** A `from` line without `every` that ends at text, a number or true or false MUST give that value as one subject, whatever the number of names, and a check MUST read it by the subject's name.

Follows from:

- [subjects.from.value.input](#requirements): a whole input that is text, a number or true or false gives no subject.
- [subjects.every.broken.no_list](#requirements): a line with `every` that reads no list fails at such a value.

**[subjects.from.value.input]** A `from` line that reads the whole input, when the input is itself text, a number or true or false, MUST give no subject and fail `$min_subjects` as `unusable`, even with `min_subjects: 0`.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[subjects.one_type]** All the subjects a `from` line gives MUST be of one type: an object, a list, text, a number or true or false, so a whole number and a decimal are both numbers. A subject that is `null` has no type here and is still a subject. When the types differ, `$min_subjects` MUST fail as `unusable`, even with `min_subjects: 0`, and the subjects MUST still be listed and checked. A child subject's subjects are counted per parent, so the types only have to match within each parent.

The message SHOULD name the first value of each type, in list order, each with what it is, joined with `, `, naming each value as [message.items](#messages) names an item, with the path as written, and `failures` SHOULD have an `item` entry for each value it names.

Follows from:

- [subjects.failed_items](#requirements): the entries of the values the message names.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.one_type.children]** A line whose subjects mix types MUST still have its child subjects read one parent at a time, and the mix MUST fail only the `$min_subjects` row of the line that mixes them.

Follows from:

- [subjects.chain](#requirements): a child subject is read from each subject of its parent in turn.

**[subjects.one_type.children.rows]** The requirements on a child subject of a line whose subjects mix types ([subjects.one_type.children](#requirements)) MUST get a `$min_subjects` row for each parent. A parent that is an object MUST get the row it would get anyway, a parent that isn't one MUST fail its row as [subjects.chain.not_an_object](#requirements) says, apart from a list parent that the child's own `from` line reads with `every`, and the child's own rows MUST be kept. The message of a row that fails SHOULD say what the parent is.

Follows from:

- [subjects.every.child](#requirements): a parent that is a list, under a line with `every`.

**[subjects.failed_items]** A failing `$min_subjects` row whose message names items SHOULD have an `item` entry in `failures` for each item it names, in list order: the first value of each type that [subjects.one_type](#requirements) names, and each item that [subjects.every.same](#requirements) names, where the name is a list and where it isn't.

Follows from:

- [subjects.every.broken.failures](#requirements): the entries of the `$min_subjects` row of a line with `every`.

**[subjects.failed_items.entry]** Each entry SHOULD have `unusable` as its cause, the clause the message says about that item as its `message`, and the value it read as its input, with the outcome `usable`, because the value itself reads fine. When that value is the item itself, its `message` SHOULD keep the item's name.

**[subjects.failed_items.nested]** An item inside an item's list SHOULD be an entry under that item's entry.

**[subjects.failed_items.once]** An item that both [subjects.one_type](#requirements) and [subjects.every.same](#requirements) name SHOULD have one entry, and a clause both give SHOULD be said once, the first time.

Follows from:

- [message.join](#messages): a clause that repeats one before it is left out.

**[subjects.failed_items.empty]** Every failed `$min_subjects` row SHOULD have `failures`, `[]` when it has no entries, whatever its `from` line, and a row that fails only for too few subjects too.

**[subjects.failed_items.root]** A line without `every` walks nothing, so the read of its path SHOULD NOT be an entry in `failures` when the line can't use it: when it ends missing, `null` or can't be read ([subjects.from.unreadable](#requirements)), reads a whole input that isn't a list or an object ([subjects.from.value.input](#requirements)), or meets a list ([subjects.from.list](#requirements), [subjects.keyed.list_before](#requirements)). That read MUST be one of the row's `inputs` after the count, with its `outcome` and the `locations` where it stopped, and so MUST the read of a key the line reads with `named by` that can't be read and the read of a path before `named by each of` that can't be used ([subjects.sentence.keys.path](#requirements)). A path before `named by each of` that is only `$input` or the parent subject's name MUST NOT add a read. The read MUST be named as [Naming a path](syntax.md#naming-a-path) says: a path that starts at `$input` is named without it, and the whole input is `$input`, and a path read from a parent is named as written from the parent.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[subjects.no_from]** A subject definition without `from`, or with nothing at all, `null` in YAML, MUST read the input field named like the subject, as `from: <name>` would, and `from: $input` reads the whole input. Either way the subject needs `identified_by`, so a definition that is `null` MUST be written wrong.

Follows from:

- [ids.source](#ids): a subject that reads its own items and has no `identified_by` is written wrong.

**[subjects.sentence]** `from` MUST be a string, read as a `from` line, and `identified_by` a string, read as a path or one of the forms. A `from` or an `identified_by` written any other way, like a list, a number or `null`, MUST be written wrong, with `not a string` under `subjects.<name>.from` or `subjects.<name>.identified_by`.

Follows from:

- [sentence.subject.from](syntax.md#subjects): how a `from` line is written.
- [ids.forms](#ids): `its location`, `its position` and `its value`.
- [policy.old_fields](syntax.md#policies): the fields of a subject definition.

**[subjects.sentence.path]** A `from` line's path MUST read into the input, and `named by` MUST read a key as a ref step does. A path that starts at `$input` MUST read into the input as one without it does, and `$input` alone the whole input. A path that starts at `$params` MUST be written wrong, with `a from reads the input, so it can't start at $params` under `subjects.<name>.from`.

Follows from:

- [path.ref_step](#reading-a-path): how a key is read.

**[subjects.sentence.keys]** `named by each of` MUST make each key in the list a subject. Each key MUST be a subject even when the object doesn't have it, with the object as its location, so a key the object lacks fails its own checks instead of being skipped.

Follows from:

- [location.start](#where-a-value-was-read): where a subject the object doesn't have points.

<!-- examples: subjects.sentence.keys -->

**Examples**

| Check                                                        | Input                                                        | Result    |
|--------------------------------------------------------------|--------------------------------------------------------------|-----------|
| `from: suites named by each of $params.names`<br>`id exists` | `{"suites": {"a": {"id": 1}}}`<br>params: `{"names": ["a"]}` | satisfied |

<!-- end examples -->

**[subjects.sentence.keys.path]** When the path before `named by each of` doesn't end `found` on an object, each key MUST still be a subject, unless the line is a child subject whose parent isn't an object ([subjects.chain.not_an_object](#requirements)). `$min_subjects` MUST then fail with the path's outcome, or with `unusable` when it read something that isn't an object, a list included, even with `min_subjects: 0`, so the requirement is never met, even when every check passes.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.sentence.keys.list]** When the list is read but isn't a list of strings, there MUST be no subjects, and `$min_subjects` MUST fail as `unusable`, even with `min_subjects: 0`. When the path of the list ends anything but `found`, missing or `null` included, there MUST be no subjects either, and `$min_subjects` MUST fail with that outcome, as a ref does, even with `min_subjects: 0`.

Follows from:

- [value.ref](#values): a ref that ends anything but `found` fails the check with its outcome.
- [subjects.keyed.list](#requirements): how the path of the list is read.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[subjects.sentence.keys.order]** The path MUST be read before the list, left to right, so a ref in the path that is missing, `null` or not a string MUST decide the cause, `absent`, `null` or `unusable`, whatever the list holds. Only when every ref in the path reads a string does the list decide.

**[subjects.sentence.whose]** The `whose` conditions of a `from` line MUST be the subject's filters, and the expression of its `$applies` entry SHOULD join them with ` and `, in the order written, each printed in the report's spelling.

Follows from:

- [scope.filters](#scope): what a filter decides.

**[subjects.sentence.narrow]** A `from` line whose path is another subject's name and nothing more narrows that subject: its subjects MUST be that subject's, kept when they pass that subject's filters and its own. The expression of its `$applies` entry SHOULD give the conditions of the `from` lines along the chain, outermost first.

Follows from:

- [subjects.chain](#requirements): a line that goes on into another subject.

**[subjects.sentence.position]** A position right after another subject's name, in square brackets or with `first of` or `item N of`, is more than the name, so the line MUST NOT narrow that subject: it MUST make a child subject that reads that position inside each parent, and MUST NOT drop the position.

Follows from:

- [subjects.chain.not_an_object.position](#requirements): how a position after the parent's name is read.

**[subjects.sentence.loop]** A `from` line whose chain of narrowed subjects leads to a loop, whether or not the loop comes back to its own subject, MUST be written wrong, with its problem listed under `subjects.<name>.from`.

Follows from:

- [subjects.chain.loop](#requirements): the problem of a chain that comes back to a subject already in it.

**[subjects.sentence.blank]** A `from` line that starts at a subject whose name is blank MUST be written wrong, with the problem that the quoted name isn't a subject name, because no requirement can name that subject either. Such a line MUST NOT narrow anything, for the same reason, though the report still lists that subject.

Follows from:

- [report.subjects.listed](#statuses): which subjects the report lists.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[subjects.narrow.id]** A subject that narrows another MUST take the id of the subject it narrows. One that also has its own `identified_by`, `its location`, `its position` and `its value` included, MUST be written wrong, with `not allowed on a subject that narrows another` listed under `subjects.<name>.identified_by` in `$well_formed`. A policy that wants another id writes a second subject that reads the same path, with its own `identified_by`.

Follows from:

- [subjects.sentence.narrow](#requirements): which `from` line narrows another subject.
- [ids.forms](#ids): `its location`, `its position` and `its value`.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.chain]** A `from` line whose path starts at another subject's name and goes on, with more steps or with `named by each of`, makes a child subject, and that other subject is its parent. The child's subjects MUST be read from each subject of the parent that the parent's own `from` line and conditions keep, by reading the rest of the path in it. They SHOULD come in the order of the parent's subjects.

Follows from:

- [subjects.chain.dot](#requirements): a first key written with a dot is the input field, so that line isn't a child subject.

<!-- examples: subjects.chain -->

**Examples**

| Check                                                          | Input                                                    | Result    |
|----------------------------------------------------------------|----------------------------------------------------------|-----------|
| `from: every parent.items`<br>`identified_by: n`<br>`n exists` | `{"things": [{"id": "a", "n": 1, "items": [{"n": 1}]}]}` | satisfied |

<!-- end examples -->

**[subjects.chain.in]** Every row of a requirement on a child subject whose `subject` is the child subject, apart from `$well_formed`, MUST carry under `in` the id of the parent it was read from, unless [subjects.chain.count](#requirements) gives the row no `in`. `$well_formed` MUST NOT have `in`, because it is about the requirement as written.

**[subjects.chain.parent]** In a check of a child subject, a bare first key that is the parent's name MUST read the parent and not a field of the subject, except where a relative clause makes it a field of the focus. As the key after `named by`, the parent's name MUST read the parent everywhere, in a relative clause too, so the parent's value is the key.

Follows from:

- [sentence.resolve.clause](syntax.md#where-a-name-resolves): which names in a relative clause are a field of the focus, and which read their own root.

**[subjects.chain.dot]** A `from` line whose first key is written with a dot MUST read that key as the input field and never as a subject, so the line isn't a child subject, with `named by each of` too. A child subject whose path goes on after the parent's name and then has `named by each of` MUST read the keys inside the value that path reaches in each parent.

Follows from:

- [sentence.path.start](syntax.md#paths): a first key written with a dot is always the field.

**[subjects.chain.written_wrong]** A requirement on a child subject whose parent is written wrong MUST be written wrong too, and its `$well_formed` row MUST list the parent's problems. A `from` or `identified_by` string that can't be read MUST be written wrong, with its problems listed under `subjects.<name>.from` or `subjects.<name>.identified_by`.

**[subjects.chain.nested]** A parent MAY itself be a child subject, as [subjects.chain.levels](#requirements) says.

**[subjects.chain.narrow]** A subject that narrows a child subject MUST keep the child's subjects that pass the child's conditions and its own, as it does for a subject read from the input, and each MUST keep the child's id and the same `in`.

Follows from:

- [subjects.sentence.narrow](#requirements): how a subject narrows another.
- [subjects.narrow.id](#requirements): a subject that narrows another takes its id.

**[subjects.chain.narrow.count]** The subjects of a subject that narrows a child subject MUST be counted per parent, as the child's are, and its checks MUST read the child's parent by its name. Such a subject MAY be narrowed in turn.

Follows from:

- [subjects.chain.count](#requirements): a child subject is counted per parent.
- [subjects.chain.parent](#requirements): a check reads the parent by its name.

**[subjects.chain.loop]** Every subject in a chain that comes back to a subject already in it, through child subjects, subjects that narrow or both, MUST be written wrong, with `leads to a loop` listed under its `from`, however deep the chain is.

**[subjects.chain.count]** A child subject MUST be counted per parent. Each parent that its conditions keep gets its own `$min_subjects` and `$unique_ids` rows, with its `in`, so a parent with fewer subjects than `min_subjects` fails its own row, and ids only need to be unique within each parent, so the same id under two parents passes. With no parent subject at all, there MUST be one `$min_subjects` row and one `$unique_ids` row, with no `in`, and `$min_subjects` fails with `value`, or passes with `min_subjects: 0`, as for any subject that finds none. When the parent's `from` can't be read, there MUST be one `$min_subjects` row with no `in`, and it MUST fail with that cause.

Follows from:

- [ids.unique](#ids): under a parent subject, ids only have to be unique inside that parent.
- [subjects.chain.scope](#requirements): what a parent that its conditions leave out, or can't decide, gets.

**[subjects.chain.scope]** A parent that its own conditions leave out MUST give no rows: its child subjects aren't subjects of the requirement, so nothing in them is read, not even their ids. A parent whose conditions can't be decided MUST get one `$min_subjects` row, with its `in`, that fails with the condition's cause, even with `min_subjects: 0`, and no `$unique_ids` row, and its child subjects MUST NOT be read or checked. A parent left out by its own conditions hides no doubt about identity, because the ids of the subjects it holds are only compared within one parent.

Follows from:

- [ids.unique](#ids): under a parent subject, ids are only compared inside that parent.

**[subjects.chain.not_an_object]** A child subject whose parent isn't an object, `null` included, can't read its `from` path in that parent, so its `$min_subjects` row for that parent MUST fail as `not_an_object`, with `in` up to the parent, even with `min_subjects: 0`. That holds unless its path has a position right after the parent's name, as [subjects.chain.not_an_object.position](#requirements) says, it reads a parent that is a list with `every`, as [subjects.every.child](#requirements) says, or a `named by` key in its path can't be read, when the row takes the key's outcome, `absent` or `null`.

Follows from:

- [subjects.chain.levels.in](#requirements): `in` holds every ancestor up to the parent.

Known gaps: in OPEN.md, a key that can't be read, under [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.chain.not_an_object.below]** An engine MUST NOT read anything below a parent that isn't an object, so a `named by each of` in the child's `from` line MUST NOT make a subject of its keys there, unlike a path before it that can't be read. This holds for a child of a child and for a child of a subject that narrows another.

Follows from:

- [subjects.sentence.keys.path](#requirements): a path before `named by each of` that can't be read still makes a subject of each key.

**[subjects.chain.not_an_object.field]** A child subject whose parent is an object MUST fail `$min_subjects` with the cause [subjects.from.unreadable](#requirements) gives, `absent`, `null` or `unusable`, when the rest of the path can't be read in it, and not as `not_an_object`.

Follows from:

- [subjects.from.unreadable](#requirements): the cause of a path that ends missing or `null`, or that can't be read.

Known gaps: in OPEN.md, a path that meets `null` before its end, under [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.chain.not_an_object.position]** A child subject whose path has a position right after the parent's name, `first of` included, MUST read the parent as a list, so a parent that isn't an object fails `$min_subjects` with the cause [subjects.from.unreadable](#requirements) gives, and not as `not_an_object`. A position further along the path MUST be read too, before `named by each of` included, and never dropped.

Follows from:

- [path.not_an_object](#reading-a-path): a path whose first step is a position reads its start as a list.
- [subjects.from.unreadable](#requirements): the cause of a path that can't be read.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule) and [differs from the general rules](OPEN.md#differs-from-the-general-rules)

**[subjects.chain.not_an_object.keys]** When a position right after the parent's name comes before `named by each of`, each key MUST still be a subject, even when the parent isn't an object, and `$min_subjects` MUST fail as [subjects.sentence.keys.path](#requirements) says.

Follows from:

- [subjects.chain.not_an_object.position](#requirements): a position right after the parent's name reads the parent as a list.
- [subjects.sentence.keys.path](#requirements): the keys stay subjects, and the cause of the path before them.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ), and a parent that is `null`, under [where both engines differ from a rule](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.chain.levels]** A chain MAY be three subjects deep, when a parent is itself a child subject. Each level MUST pick its subjects within each subject of the level above, so a subject out of scope at any level leaves out everything below it.

**[subjects.chain.levels.in]** Every row whose `subject` is at the third level of a chain, apart from `$well_formed`, MUST carry under `in` the id of every ancestor, unless [subjects.chain.levels.undecided](#requirements) says otherwise. `$min_subjects` and `$unique_ids` MUST count per direct parent, so each direct parent gets its own rows.

**[subjects.chain.levels.undecided]** An ancestor whose conditions can't be decided, or in which its child subjects' `from` can't be read, MUST get one `$min_subjects` row that fails with that cause, with `in` up to that ancestor, and an engine MUST NOT read anything below it. With no direct parent at all, across every ancestor, there MUST be one `$min_subjects` row with no `in`.

Follows from:

- [subjects.chain.count](#requirements): one row with no `in` when there is no parent.

**[subjects.chain.levels.read]** A check MUST read any ancestor, and its parts, by the ancestor's name, in double quotes when the name has a space or is a word of the grammar. A part whose alias is the name of an ancestor MUST be written wrong.

Follows from:

- [sentence.subject.quoted](syntax.md#subjects): a subject's name with a space, or named like a word of the grammar, is quoted.
- [parts.alias](syntax.md#parts): an alias named like a subject, and the problem it gives.

**[subjects.chain.levels.narrow]** A subject that narrows another MUST be at the level of the subject it narrows, so narrowing doesn't count as a level. A child of a subject that narrows a child subject is at the third level of its chain, and its rows MUST carry under `in` the narrowing subject, by its own name, and the parent of the subject it narrows.

**[subjects.chain.levels.limit]** In a chain of more than three subjects, the subject at the fourth level MUST be written wrong, with `a chain of more than three subjects isn't supported yet` listed under `subjects.<name>.from` in the `$well_formed` row of a requirement on it, where `<name>` is that subject's name. The subjects above it MUST NOT be written wrong because of it, so a requirement on the subject at the third level is checked as usual.

**[subjects.every]** A `from` line with `every` MUST read its path in these steps:

1. It reads one list at the value its path starts at, the input for a line that starts there, and one at each name along the path that isn't followed by a position, the last one included.
2. Where a value there is a list, each of its items goes on along the path in its place, and where it isn't, the value goes on as it is.
3. Every value it reaches at the end is a subject: an object, text, a number, true or false, or a list that is an item of the last list read.

The subjects SHOULD come in the order the read reaches them. They don't belong to the items the read went through, so their rows MUST NOT carry those items under `in`, and no name in a check reads those items.

Follows from:

- [sentence.subject.every](syntax.md#subjects): how the line is written.
- [subjects.every.lists](#requirements): a list inside a list is an item.
- [subjects.every.broken](#requirements): where the read breaks.

**[subjects.every.lists]** A list directly inside a list MUST be an item like any other, and `every` MUST NOT read into it. So `every` over a list of lists gives each inner list as a subject, and when the path reads a name in such an inner list, `$min_subjects` MUST fail as `not_an_object`, because a name can't be read in a list.

**[subjects.every.lists.text]** Where `every` reads a name in text, a number or true or false, that place MUST fail `$min_subjects` as `unusable`, not as `not_an_object`, and the message SHOULD say what a check says for the same path, naming the value where the read stopped.

**[subjects.every.lists.levels]** A policy MAY read the objects inside the inner lists by naming each level as a subject: one subject read from the outer list, and a child subject with `every` over a name of that subject.

Follows from:

- [subjects.every.child](#requirements): `every` reads a parent that is a list item by item.

**[subjects.every.same]** A name that `every` reads as a list in one item MUST be a list in every item. When it is a list in some items and text, a number, true or false or an object in others, `$min_subjects` MUST fail as `unusable`, and its message SHOULD say the kind of the value in each item it names, in list order.

**[subjects.every.same.subjects]** The items of those lists and the values that aren't lists MUST all still be subjects, listed and checked. Where the name is missing or `null`, `$min_subjects` MUST fail as [subjects.every.broken](#requirements) says.

**[subjects.every.child]** A `from` line with `every` MAY start at another subject's name. Then it MUST read the rest of its path from each parent in turn, as a child subject does, with the parent under `in` on each row, and each parent MUST get its own `$min_subjects` and `$unique_ids` rows. A parent that is a list MUST be read with `every` too, so each of its items goes on along the path. A parent that isn't an object or a list, `null` included, MUST fail as [subjects.chain.not_an_object](#requirements) says, and that row's `failures` SHOULD be `[]`, because nothing below the parent is read.

Follows from:

- [subjects.chain](#requirements): a child subject is read from each parent in turn.
- [subjects.chain.count](#requirements): a child subject is counted per parent.

**[subjects.every.subject_name]** A subject's name at the start of a `from` line stands for one subject at a time, never a list, so `every` MUST NOT apply to the name itself. A `from` line that is `every` and another subject's name, with or without conditions, MUST be written wrong, with `<name> is a subject: write "<name> whose …" to narrow it, without "every"`, where `<name>` is that other subject's name, listed under the `from` of the subject the line belongs to. The same line without `every` narrows that subject. A subject's own name at the start of its own `from` line MUST read the input field.

Follows from:

- [subjects.sentence.narrow](#requirements): a line that is another subject's name and conditions narrows that subject.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[subjects.every_narrowed]** A subject that narrows a subject read with `every`, directly or through other subjects that narrow, MUST take that subject's subjects, as [subjects.every](#requirements) reads them, and keep those that pass its own conditions. So the subjects it starts from, and its `total`, MUST be those of the subject it narrows, and its `$min_subjects` and `$unique_ids` expressions SHOULD start with `every`, like those of the subject it narrows.

Follows from:

- [sentence.subject.narrow](syntax.md#subjects), [subjects.sentence.narrow](#requirements): how a subject narrows another.

**[subjects.every.count]** Subjects read with `every` MUST be counted once, across every list, so there is one `$min_subjects` row and one `$unique_ids` row, and ids MUST be unique across all of them. A child subject read with `every` is counted once per parent instead, as [subjects.every.child](#requirements) says. An empty list MUST add no subject and fail nothing, so when every list along the path is empty, `$min_subjects` fails with `value`, or passes with `min_subjects: 0`.

Follows from:

- [min_subjects](#requirements): when the row passes.

**[subjects.every.broken]** The read of a `from` line with `every` breaks at each of these places, and each MUST fail `$min_subjects`, even with `min_subjects: 0`:

- a value that is missing or `null` where a name is read
- a name read as a list that is missing or `null` in an item
- a name read in an item that isn't an object
- a path where no list was read at all

The row MUST take the worst cause of them, and the subjects that could be read MUST still be checked.

Follows from:

- [Causes](#causes): which cause is the worst.
- [subjects.every.lists](#requirements), [subjects.every.lists.text](#requirements): the cause of a name read in an item that isn't an object.
- [subjects.every.broken.no_list](#requirements): where a path with no list breaks.

**[subjects.every.broken.no_list]** A path where `every` reads no list MUST fail at the first value along it that isn't an object, as `absent` when it is missing, `null` when it is `null` and `unusable` otherwise, or, when every value along it is an object, at the value the path ends at, as `unusable`.

**[subjects.every.broken.failures]** The failed `$min_subjects` row of a subject read with `every` SHOULD have one entry under `failures` for each place the read broke, the list first and then the items in list order, and an entry for each item that [subjects.failed_items](#requirements) names. Its `failures` SHOULD be `[]` when nothing broke and it names no item.

Follows from:

- [row.parts](#what-a-row-shows), [row.parts.kinds](#what-a-row-shows): the entries of a failed row.
- [row.parts.order](#what-a-row-shows): the list first, then the items in list order.

**[subjects.every.broken.list]** When a list the line walks can't be read, for any reason, the row's `inputs` MUST hold the list's own read after the count, with its `outcome` and the `locations` where the read stopped. The row SHOULD have a `list` entry for it under `failures`, named as the message names the list, that holds the same read.

**[subjects.every.broken.item]** A place inside an item SHOULD be an `item` entry under `failures`, named `item <n> of <list>`, with:

- the item as its `value`, and where it sits as its `locations`
- the clause the message says about it as its `message`, without the item's name, apart from an item that isn't an object, which keeps its name
- the read as its input, named by the path with the item's place in brackets, counted from 0, with the `value` it read, or `null` when that is missing or can't be read, the `locations` where the read stopped and its `outcome`

**[subjects.every.broken.input]** When the read of a line that starts at the input breaks on the input itself, the place MUST be named `$input` in the row's `inputs`, and SHOULD be in the message and under `failures`. A path from the input SHOULD start at `$input`, with an item's place in brackets, and an item of the input that is itself the place the read broke SHOULD be named `item <n> of $input`.

**[subjects.every.broken.child]** For a child subject read with `every`, the read of a list in a parent MUST be named in the row's `inputs` by the rest of the path, after the parent's name, and SHOULD be named so in the message and under `failures`. In a parent that is itself a list, which [subjects.every.child](#requirements) walks, an item where the read breaks SHOULD be named `item <n> of <parent>`, with the parent's name, and its read SHOULD be named from the parent's name, with the item's place in brackets.

**[subjects.every.broken.position]** A position that isn't there is a place where the read breaks, as `absent`. The message SHOULD say `item <n> of <list> is missing`, and its `list` entry, named `item <n> of <list>`, SHOULD hold the read named as the path is written, with the `outcome` `absent`.

Follows from:

- [subjects.every.broken.list](#requirements): the read of the list in the row's `inputs`.

**[subjects.every.broken.key]** A key the line reads with `named by` that can't be read MUST be one of the row's `inputs` after the count, with its `outcome`. It SHOULD have no entry under `failures`, which is `[]` unless the list fails too.

**[subjects.every.member]** A `from` line with `every member of` MUST read its path as `every` does, but read no list at the value the path ends at. Each member of each object the path ends at MUST be one item, and the item's location MUST end with its key. The items SHOULD come in key order, which is code point order, because the members of an object have no order of their own.

Follows from:

- [sentence.subject.member](syntax.md#subjects): how the line is written.
- [subjects.every](#requirements): how `every` reads a path.

**[subjects.every.member.item]** From there, an item MUST be handled as an item of a list that `every` reads: in its conditions and its `$applies` row, in `$min_subjects`, where an empty object counts as an empty list, in `$unique_ids`, in the causes along the path, and for members of different types.

Follows from:

- [subjects.every.count](#requirements): how the items are counted.
- [subjects.every.broken](#requirements): the causes along the path.
- [subjects.one_type](#requirements): items of different types.

**[subjects.every.member.child]** A line with `every member of` that starts at another subject's name MUST read a child subject, as [subjects.every.child](#requirements) says. With the parent's name alone, it MUST read the members of each parent, and a parent that isn't an object, a list included, MUST fail as [subjects.chain.not_an_object](#requirements) says. With `$input` alone, it MUST read the members of the input.

**[subjects.every.member.broken]** When no list is read along the path and the read stops before the value the path ends at, `$min_subjects` MUST fail with the cause `every` gives on the same path, and SHOULD give the same message.

Follows from:

- [subjects.every.broken.no_list](#requirements): where a path with no list breaks.

**[subjects.every.member.expression]** The `$min_subjects` and `$unique_ids` expressions SHOULD write the path with `every member of` in front, and so SHOULD those of a subject that narrows it.

**[subjects.every.member.not_an_object]** A value the path of `every member of` ends at that is there but isn't an object, a list, text, a number or true or false included, MUST fail `$min_subjects` as `unusable`, even with `min_subjects: 0`.

**[subjects.every.member.not_an_object.message]** Each such value SHOULD be named in the message with what a check says where it needs an object, and SHOULD have an entry under `failures`, sorted by path.

Follows from:

- [subjects.every.broken.failures](#requirements): one entry for each place the read broke.

**[subjects.every.member.not_an_object.others]** The members of the values that are objects MUST still be subjects and still be checked. A value that is missing or `null` MUST give `absent` or `null`, as for any path.

**[subjects.every.member.id]** The id of a subject read with `every member of` MUST be its key, unless the subject has `identified_by`: then the id MUST be the value at that path inside the member, as for an item of a list. So the same key in two objects the path ends at fails `$unique_ids` as a repeated id, unless `identified_by` gives the two members different ids. A member whose `identified_by` is missing or `null` has no id, and MUST fail `$unique_ids`. `its position` and `its location` MUST replace the key as a field does, and the key is the last part of the position. `its value` MUST be the member's own value.

Follows from:

- [subjects.id](#requirements): the id of an item of a list.
- [unique_ids](#requirements): a subject with no id fails `$unique_ids`.
- [ids.forms](#ids), [ids.forms.position](#ids): `its position`, `its location` and `its value`, and the parts of a position.

**[subjects.keyed.list_before]** A `from` line whose path meets a list before `named by each of`, at a name along it or at the value it starts at when that is `$input` or another subject, MUST fail `$min_subjects` as `unusable`, and its keys MUST still be subjects. A parent subject that is a list MUST fail as `not_an_object` instead, as [subjects.chain.not_an_object](#requirements) says. `every` can't go with `named by each of`, so the way to read the keys in each item is a child subject whose parent is read from the list.

The message SHOULD name the list and point to a child subject, as `<list> is a list, but named by each of reads the keys of one object: make each item a subject and read the keys in it`, where `<list>` names the list as [message.from](#messages) names the place a read stopped.

Follows from:

- [subjects.sentence.keys.path](#requirements): the keys stay subjects when the path doesn't end on an object.
- [subjects.chain.not_an_object](#requirements): a parent subject that isn't an object, whose keys aren't subjects.

**[subjects.distinct]** A `from` line with `every distinct` MUST make one subject of the values at the end of its walk that are the same, before its conditions are read: the first one, in the order the walk reaches them, which also gives the subject its id.

Follows from:

- [walk.distinct](#every-and-some): when two values are the same.
- [ids.input](#ids): the id comes from the first copy.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: subjects.distinct -->

**Examples**

| Check                                                                                       | Input                                                                                      | Result    |
|---------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------|-----------|
| `from: every distinct sbom.components`<br>`identified_by: its location`<br>`version exists` | `{"sbom": {"components": [{"name": "a", "version": "1"}, {"name": "a", "version": "1"}]}}` | satisfied |

<!-- end examples -->

**[subjects.distinct.locations]** Each location that a row of a subject made by `every distinct` ([subjects.distinct](#requirements)), its `$applies` row or a row of one of its child and grandchild subjects reads through the subject, its parts or a child subject MUST be listed once for each copy in the row's `inputs`, in the walk's order, and SHOULD be listed the same way in the inputs of the row's entries in `failures`.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[subjects.distinct.input]** A read in one of the rows of [subjects.distinct.locations](#requirements) whose path starts at `$input` MUST list only the location it names, once.

**[subjects.distinct.copies]** `$min_subjects` MUST list the location of every copy, and `$unique_ids` the location of every copy's id, so subjects that share an id but differ in anything else MUST all be kept and still fail `$unique_ids`. Ergo never picks one of two pieces of evidence that disagree.

**[subjects.distinct.expression]** The `$min_subjects` and `$unique_ids` expressions SHOULD say `every distinct`, and so SHOULD those of a subject that narrows it.

Follows from:

- [subjects.every_narrowed](#requirements): the expressions of a subject that narrows one read with `every`.

**[subjects.keyed.list]** The list after `named by each of` is a list of keys read from `$params` or `$input`. Its path MUST be read as any path is and never walks a list, so a field on the way that holds a list MUST fail `$min_subjects` as `unusable`, and so MUST text, a number or true or false, and the line MUST give no subject. The message SHOULD name the value where the read stopped.

Follows from:

- [path.unusable](#reading-a-path), [path.not_an_object](#reading-a-path): the outcome of a path that meets a value it can't read a key in.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[subjects.keyed.list.refs]** When the path of the list after `named by each of` fails as [subjects.keyed.list](#requirements) says, at a list, text, a number or true or false on the way, the `$refs` of `$min_subjects` and `$unique_ids` MUST list the path as written, with the value `null`.

**[subjects.keyed.list.start]** A path of the list after `named by each of` that starts anywhere but `$params` or `$input` ([subjects.keyed.list](#requirements)), at a field written bare or with a dot, at a parent's field or at the parent itself, MUST be written wrong, so a parent's field, or the parent itself, can't list the keys of its children.

**[subjects.keyed.list.well_formed]** For such a path ([subjects.keyed.list.start](#requirements)), `$well_formed` MUST list `"named by each of" takes a list from $params or $input, so it can't start at a field or a subject` under `subjects.<name>.from`, and nothing is read from that path, so the requirement MUST get no other row.

**[subjects.keyed.id]** A subject whose `from` line uses `named by each of` MUST take its key as its id, because the key is what names a subject the object doesn't have. So it can't have an `identified_by`, a form included: one that does MUST be written wrong, and `$well_formed` MUST list `not allowed with "named by each of": the key is the id` under `subjects.<name>.identified_by`, with any other problem with that `identified_by`, like `not a string`. A subject whose parent is a keyed one MUST NOT be written wrong for having its own `identified_by`.

Follows from:

- [ids.forms](#ids): `its location`, `its position` and `its value`.

<!-- examples: subjects.keyed.id -->

**Examples**

| Check                                                                             | Input                                                        | Result    |
|-----------------------------------------------------------------------------------|--------------------------------------------------------------|-----------|
| `from: suites named by each of $params.names`<br>`id exists`                      | `{"suites": {"a": {"id": 1}}}`<br>params: `{"names": ["a"]}` | satisfied |
| `from: every suites named by $params.group`<br>`identified_by: id`<br>`id exists` | `{"suites": {"g": [{"id": 1}]}}`<br>params: `{"group": "g"}` | satisfied |

<!-- end examples -->

**[subjects.id]** A subject definition's `identified_by` MUST be read as a path inside each subject, or as `its location`, `its position` or `its value`, except for a subject listed by `named by each of` and a subject that narrows another, which can't have one.

Follows from:

- [ids.forms](#ids): the id each form gives.
- [subjects.keyed.id](#requirements), [subjects.narrow.id](#requirements): the subjects whose `from` line gives their id.

**[subjects.id.start]** An `identified_by` that starts at `$input` or `$params` MUST be written wrong, with `identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"` under `subjects.<name>.identified_by`. A subject listed by `named by each of` MUST list this problem beside the one [subjects.keyed.id](#requirements) gives.

**[subjects.id.value]** The value of an `identified_by` path MUST be the subject's id, or `null` when the path doesn't end `found`, so a subject that isn't an object MUST have no id, because a path read on it ends `not_an_object`. The forms MUST give their own id.

Follows from:

- [path.not_an_object](#reading-a-path): a path read on a value that isn't an object.
- [ids.forms](#ids): the id each form gives.

**[subjects.id.none]** A subject without an id MUST still get its rows, and MUST fail `$unique_ids`.

Follows from:

- [unique_ids](#requirements): a subject without an id fails the row.

**[subjects.not_an_object]** An item that isn't an object MUST still be a subject, and its checks MUST fail as the paths they read say, which is `not_an_object` for a path with steps that starts at it, apart from the exceptions [path.not_an_object](#reading-a-path) lists.

Follows from:

- [path.not_an_object](#reading-a-path): a path with steps on a value that isn't an object, and its exceptions.

**[require]** `require` is `every` or `some`, and `every` by default. Under `every`, every subject in scope must pass every check. Under `some`, at least one subject in scope must pass every check by itself, so two subjects that each pass half the checks don't meet it.

**[require.some.parent]** Under `some`, a child subject ([subjects.chain](#requirements)) needs a passing subject under each parent: every parent that has a subject in scope must have at least one that passes every check by itself, and the requirement isn't met when one has none. The parent is the direct parent, the one whose id is the last in `in` ([subjects.chain.levels](#requirements)), so with release, artifact and signature, each artifact needs a passing signature. A parent with no subject in scope isn't decided here: it fails its own `$min_subjects` row, or passes it with `min_subjects: 0`, and then it is skipped. The rows under a parent that has a passing subject aren't violations and aren't counted in `causes`, and every failing row under a parent that has none is, with the parent under `in`. Ergo adds no row of its own for a parent. Subjects that have no `in`, the ones of a subject that isn't a child subject, a subject that narrows one of those, and a `from` line with `every` that reads from the input like `every commits.pull_requests`, are one group, as [require] says.

**[min_subjects]** `min_subjects` is a whole number from 0 to 1,000,000, and 1 by default. The `$min_subjects` row passes when `from` could be read and at least that many subjects are left after the subject's filters. Its input is the number left. Otherwise it fails with `value`, or with the cause in [subjects.from.unreadable].

**[unique_ids]** A subject whose id is missing or `null` MUST count as a subject without an id, so the `$unique_ids` row fails for it, because the report would write its id as `null` and its rows couldn't say which subject they are about. Any other value that an `identified_by` path reads MUST count as an id, an empty string, `0`, `false`, `[]` and `{}` included.

Follows from:

- [ids.unique](#ids): the `$unique_ids` row fails when two subjects share an id or a subject has none.
- [subjects.id.value](#requirements): the value an `identified_by` path reads is the id.

**[unique_ids.fails]** The `$unique_ids` row MUST fail for each subject whose `identified_by` read doesn't end `found`, and for each subject that is `null`, unless its id is its key, its position or its location.

Follows from:

- [subjects.id](#requirements): what `identified_by` reads.
- [ids.forms](#ids), [subjects.keyed.id](#requirements), [subjects.every.member.id](#requirements): the ids that every subject has, its position, its location and its key.

**[unique_ids.keyed]** A subject listed by `named by each of` MUST have its key as its id, also when the object doesn't have the key or holds `null` or any other value at it, so the `$unique_ids` row MUST NOT fail for it as a subject without an id.

Follows from:

- [subjects.keyed.id](#requirements): a subject listed by `named by each of` takes its key as its id.

**[unique_ids.filters]** The `$unique_ids` row MUST count the subjects that the filters of the subject, and of each subject it narrows, leave out, as it counts those in scope: an id that one of them shares MUST repeat, and one of them without an id MUST fail the row. Two subjects with one id could be the same thing, and Ergo never picks one of them.

Follows from:

- [ids.filters](#ids): a filter never hides a doubt about identity.

**[unique_ids.snapshots]** The `$unique_ids` row of a child subject MUST compare only the ids of the subjects read from one parent, so records that are snapshots of one thing, each read as a parent, can hold child subjects that share an id.

Follows from:

- [subjects.chain.count](#requirements): a child subject is counted per parent.

**[unique_ids.input]** The row's input MUST list each id that more than one subject has, once, sorted by its JSON text as shown in [syntax.md](syntax.md#expressions). Subjects without an id MUST NOT count as sharing one.

Follows from:

- [added.inputs](syntax.md#checks-ergo-adds): the name of the row's input.

**[unique_ids.cause]** The row MUST fail with `value` when an id repeats. For each subject without an id, it MUST fail with `null` when the subject is `null`, and otherwise with the cause its id's read ends with. With several causes, the row MUST take the worst.

Follows from:

- [path.absent](#reading-a-path), [path.null](#reading-a-path), [path.unusable](#reading-a-path), [path.not_an_object](#reading-a-path): the cause an `identified_by` path ends with.
- [ids.forms.value](#ids): the cause of `its value` on an object or a list.
- [Causes](#causes): which cause is the worst.

**[unique_ids.message]** The row's message SHOULD say the repeated ids first, as what is worked out across all the subjects, and then each subject without an id, in the order of the subjects, named by its place as an item is named, with what `<identified_by> exists` says on it.

Follows from:

- [problems.where_said](#which-problems-a-message-says): a problem outside an item is said apart from one inside it.
- [message.items](#messages): how an item is named.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[unique_ids.message.shapes]** A subject that is `null` SHOULD be named as `null`, with no path of its id after it, and the entry's input SHOULD be the read of the subject, not of its id, with the `outcome` `null`. A subject that isn't an object, when `identified_by` is a path, and one that is an object or a list, with `its value`, SHOULD be named with its value and what it isn't. Its entry's input SHOULD have the `outcome` its read ends with: `null`, `not_an_object` or `unusable`.

Follows from:

- [message.cause](#messages): what a message says for `null`, `not_an_object` and `unusable`.
- [message.items.not_an_object](#messages): how an item that isn't an object is named.

**[unique_ids.failures]** Each subject without an id that is an item of a list its `from` line reads, or is read from inside such an item, SHOULD be an `item` entry in the row's `failures`, with the read of its id as its input, with that read's `outcome`, and a subject read from a list in a list SHOULD sit under the entry of the outer item.

Follows from:

- [row.parts](#what-a-row-shows): a failed row lists every part that failed.

**[unique_ids.inside]** A subject read from inside an item of a list its `from` line reads SHOULD be named by that item, which is its entry, and the clause after the item SHOULD name the rest of the path, to its id, as a plain walk names what it found in an item.

Follows from:

- [message.items](#messages): what a plain walk says after the item.

**[unique_ids.not_item]** A subject that is neither an item of a list its `from` line reads nor read from inside such an item SHOULD have no entry in `failures`. The read of its id, or of the subject when the subject is `null`, MUST be added to the row's `inputs`, with its `outcome`, and the message SHOULD name it from where the subject was read.

Follows from:

- [row.parts.outcome](#what-a-row-shows): the `outcome` of an input.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[unique_ids.ancestors]** A requirement on a child subject MUST check the ids of every ancestor too, the parent and the grandparent, on `$unique_ancestor_ids` rows whose `subject` is the ancestor.

Follows from:

- [subjects.chain](#requirements), [subjects.chain.levels](#requirements): what a child subject is, and how deep a chain goes.

**[unique_ids.ancestors.follow]** A `$unique_ancestor_ids` row MUST check the ids of the ancestor's subjects as a `$unique_ids` row checks those of a requirement's subjects: it fails for an id that repeats and for an ancestor without an id, with the same causes, and it counts the subjects the ancestor's filters leave out. An ancestor without an id SHOULD be named from where it was read, as a subject without an id is, and the row's `failures` SHOULD have the same entries as a `$unique_ids` row's.

Follows from:

- [unique_ids](#requirements), [unique_ids.fails](#requirements), [unique_ids.filters](#requirements), [unique_ids.cause](#requirements): when the row fails, which subjects count, and with which cause.
- [unique_ids.message](#requirements), [unique_ids.not_item](#requirements): how a subject without an id is named.
- [unique_ids.failures](#requirements), [unique_ids.inside](#requirements): the entries of its `failures`.

**[unique_ids.ancestors.id]** An ancestor that has no `identified_by` and needs one is written wrong, so a requirement on a subject below it MUST fail its `$well_formed` row and get no other row.

Follows from:

- [ids.source](#ids): when a subject needs an `identified_by`.
- [subjects.chain.written_wrong](#requirements): a parent that's written wrong makes the requirement written wrong.
- [well_formed](#requirements): a requirement that's written wrong gets only that row.

**[unique_ids.ancestors.levels]** Each level of ancestors MUST get its `$unique_ancestor_ids` rows as `$unique_ids` does: the outermost level one row, with no `in`, and the level below it one row for each subject of the outermost level in scope, with that subject under `in`. The rows SHOULD come outermost level first.

Follows from:

- [subjects.chain.count](#requirements), [subjects.chain.levels.in](#requirements): a child subject is counted once for each parent, with its ancestors under `in`.
- [order](#row-order): the order of the rows.

**[unique_ids.ancestors.row]** A `$unique_ancestor_ids` row that fails MUST leave the requirement not met, and MUST NOT change any other row. Its input MUST be named `repeated <ancestor> ids`, where `<ancestor>` is the name of the ancestor's subject.

Follows from:

- [added.inputs](syntax.md#checks-ergo-adds): the name of the row's input.

**[unique_ids.ancestors.unreadable]** An ancestor whose `from` can't be read MUST get a `$unique_ancestor_ids` row with no ids, which passes. The levels below it, and those below an ancestor whose conditions can't be decided, MUST get no `$unique_ancestor_ids` row.

Follows from:

- [subjects.chain.levels.undecided](#requirements): nothing below such an ancestor is read.

**[unique_ids.ancestors.some]** Under `some` too, two parents that share an id MUST fail the `$unique_ancestor_ids` row, so the requirement isn't met, even though their child subjects carry the same `in` and count as one parent under `some` ([require.some.parent](#requirements)).

Follows from:

- [require.some.parent](#requirements): under `some`, each parent needs a passing child subject.

**[unique_ids.ancestors.none]** A requirement on a subject that has no parent MUST have no `$unique_ancestor_ids` row, and its `checks` SHOULD have no entry for it.

**[unique_ids.ancestors.entry]** The `$unique_ancestor_ids` entry in a requirement's `checks` SHOULD have as its `description` the description of `$unique_ids` for each level, joined with ` and `, outermost first, each after the first starting with a lowercase letter, and as its `expression` the expression of `$unique_ids` for each level, joined with ` and `, outermost first.

Follows from:

- [added.text](syntax.md#checks-ergo-adds): the description and the expression of `$unique_ids`.

**[well_formed]** The `$well_formed` row passes when the requirement can be read into the model, names a subject definition that can be read too, and has at least one check. Otherwise it fails with `value`, and the requirement is never met. Its inputs start with `count(checks)` and `require`, and `require` stays second when it is what's wrong, listing its problem. A requirement that's written wrong gets only that row: Ergo doesn't read its subjects, so it has no `$min_subjects`, `$unique_ids`, `$unique_ancestor_ids`, `$applies` or check rows, and its `subjects` counts are 0. The policy alone decides whether it's written wrong, so it fails on every input, and any other row would be checked against a policy Ergo couldn't read as written. Its entry in `requirements` still lists every check, the ones Ergo adds included, so the report shows what the policy wrote. Other requirements of the policy still get their rows.

**[names.dollar]** A name written in a policy that starts with `$` MUST be written wrong, with `a name can't start with $`, so a name can't be mistaken for one of Ergo's own, like `$well_formed`, `$refs` or `$policy`. That holds for the name of a subject, a requirement, a check, an `any_of` option and a part. Only `$input` and `$params` can also be read: they aren't names, so they keep working at the start of a path, and a sentence path that starts with `$policy` MUST be written wrong. The problem MUST be listed under `subjects.<name>`, `checks.<name>`, `subjects.<subject>.has.<alias>`, or `requirement name` for a requirement, and as `option <name>: a name can't start with $` for an option, in the `$well_formed` row of each requirement it touches. A `$` after the first character MUST NOT make a name written wrong as this rule says. A check with such a name MUST NOT have an entry of its own in `requirements`, so no name ever stands for two checks. A `for` alias can't be written with a `$`, because the line doesn't parse.

**[names.edge]** A name of the kinds [names.dollar](#requirements) lists MUST also be written wrong when its first or last character is a space or an invisible character: one that Unicode gives the property White_Space or the general category Cf. So a name that starts or ends with one is refused, whatever else it holds, and so is a name that is only spaces, apart from a subject's, as [names.empty.subject](#requirements) says.

**[names.edge.space]** The spaces of [names.edge](#requirements) MUST be exactly the characters with the property White_Space: U+0009 to U+000D, U+0020, U+0085, U+00A0, U+1680, U+2000 to U+200A, U+2028, U+2029, U+202F, U+205F and U+3000.

**[names.edge.invisible]** The invisible characters of [names.edge](#requirements) MUST be exactly those of the general category Cf: U+00AD, U+0600 to U+0605, U+061C, U+06DD, U+070F, U+0890 and U+0891, U+08E2, U+180E, U+200B to U+200F, U+202A to U+202E, U+2060 to U+2064, U+2066 to U+206F, U+FEFF, U+FFF9 to U+FFFB, U+110BD, U+110CD, U+13430 to U+1343F, U+1BCA0 to U+1BCA3, U+1D173 to U+1D17A, U+E0001 and U+E0020 to U+E007F.

**[names.edge.problem]** The problem MUST be `a name can't start or end with a space or an invisible character`, listed where [names.dollar](#requirements) lists its own, and for an `any_of` option as `option <name>: a name can't start or end with a space or an invisible character`.

**[names.edge.both]** A name with both problems MUST list both, sorted by their text, so the one about spaces comes first. For a part, these problems MUST come in place of `invalid alias`, as the problem about `$` does.

**[names.edge.inside]** A space inside a name MUST NOT make it written wrong as [names.edge](#requirements) says, and a full-width dollar sign, U+FF04, at its start MUST NOT make it written wrong as [names.dollar](#requirements) says, because it isn't `$`.

**[names.edge.for]** A `for` alias that starts or ends with a space MUST be written wrong too, because the line doesn't parse.

**[names.empty]** An empty name MUST be written wrong, with `a name can't be empty`, for the name of a requirement, a check, an `any_of` option and a part, listed where [names.dollar](#requirements) lists its own, and for an `any_of` option as `option : a name can't be empty`.

**[names.empty.part]** For a part, `a name can't be empty` MUST come in place of `invalid alias`.

**[names.empty.subject]** A subject whose name is empty, or only the spaces of [names.edge.space](#requirements), can't be named by a requirement, because a requirement whose `subject` is such a string MUST be written wrong with `empty or not a string` under `subject`, and the problem SHOULD go on with what [written_wrong.what_to_write](syntax.md#written-wrong) says to write. So such a subject is never read, and it MUST NOT add a problem of its own, the one of [names.edge](#requirements) included, as a subject starting with `$` that no requirement names adds none.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[names.empty.for]** An empty `for` alias MUST be written wrong, because the line doesn't parse.

## Ids

**[ids.unique]** Every subject has one id, and no two subjects share one. Under a parent subject, ids only have to be unique inside that parent. An implementation MUST fail `$unique_ids`, and `$unique_ancestor_ids`, when two subjects share an id or a subject has none, as [unique_ids](#requirements) says, and MUST give the row even when the ids can't repeat.

**[ids.source]** The policy says where the id comes from: a field, `its value`, `its position` or `its location`, unless the `from` line already gives it, which is the key for `named by each of` ([subjects.keyed.id](#requirements)) and `every member of` ([subjects.every.member.id](#requirements)), or the id of the subject it narrows ([subjects.narrow.id](#requirements)). There is no default: a subject whose `from` line reads its own items and that has no `identified_by`, a definition that is `null` included ([subjects.no_from](#requirements)), is written wrong, and `$well_formed` lists `missing: write a path, like "id" or "build.number", or "its location", "its position" or "its value"` under `subjects.<name>.identified_by`. A subject whose `from` line doesn't parse, or isn't a string, or whose definition isn't an object or `null`, gets no such problem, because what it reads can't be told. Nor does one whose `from` path is a blank name alone, with or without conditions, because that line narrows nothing and reads nothing ([subjects.sentence.blank](#requirements)). A path that goes on after that name still needs one. An implementation MUST NOT make an id from the whole subject.

**[ids.input]** An id never depends on evaluation: it comes from the input and the path of the `from` line only. A `whose`, a sort, a pick and merged copies never change it. An implementation MUST work out the id before it reads the conditions, and MUST give the same id whatever a `whose`, `sorted by`, a position or `distinct` keeps. So with `every distinct` the id is the first copy's ([subjects.distinct](#requirements)).

**[ids.filters]** A filter never hides a doubt about identity: the subjects a `whose` leaves out still count ([unique_ids](#requirements)). A parent its own conditions leave out hides none, because the ids of its child subjects are only compared inside it ([subjects.chain.scope](#requirements)).

**[ids.forms]** `its position` and `its location` give an id to every subject, `null` and items that aren't objects included. An id from a form was read where its subject is, and with `every distinct` where the first copy is ([subjects.distinct](#requirements)). A position or a location tells subjects apart inside one report, and a field is the way to follow a subject from one report to the next.

Follows from:

- [ids.source](#requirements): where the policy says the id comes from.
- [location.start](#where-a-value-was-read): where a subject is in the input.

**[ids.forms.position]** A position has one part for each list, and each object of members, that the `from` line read on the way to the subject, outermost first, counted from the value the line starts at, which is the parent for a child subject. A value that goes on as it is because it isn't a list adds no part, and neither does a position written in the line. One part is the id itself, two or more are a list, and none is an empty list. An implementation MUST count positions from 1. A part is:

| The line read        | The part          |
| -------------------- | ----------------- |
| a list               | the item's number |
| an object of members | the member's key  |

**[ids.forms.location]** A location is the place of the subject in the input, written as `locations` are ([location.start](#where-a-value-was-read)). An implementation MUST write locations from 0, with the escapes of RFC 6901.

**[ids.forms.value]** A value is the subject itself when it is text, a number or true or false. The read of an `its value` id holds the subject's value, also when it can't be used. An implementation MUST give no id to `its value` on an object, a list or `null`, so `$unique_ids` fails for such a subject, as [unique_ids](#requirements) says:

| The subject is      | `$unique_ids` fails as                                                         |
| ------------------- | ------------------------------------------------------------------------------ |
| an object or a list | `unusable`, saying what it is, because it is there but the wrong kind of value |
| `null`              | `null`                                                                         |

**[ids.printed]** The id is data, and what a person reads is printed from it, with the parent's name when there is one. The report MUST hold the id as the JSON value it is, like a number, a string or a list.

## Parts

A subject can have parts: named paths inside itself, each with an alias, written as [syntax.md](syntax.md#parts) says. A part is a short name for a long path, so a policy that reads the same attestation in six checks writes where it is once.

**[parts.swap]** A part's alias stands for its path inside the subject. A check that starts a path with the alias MUST give exactly the rows that the same check gives with the path written out in its place, with the same `passed`, the same `cause` and the same values. So a part that is missing, `null` or of the wrong type MUST fail the check as the full path would, with `absent`, `null` or `unusable`, or with `not_an_object` when the subject isn't an object, and so MUST a `named by` in the part's path that can't be read. Only the names differ: a row's `expression`, its `inputs` and the names under its `failures` keep the alias.

Follows from:

- [path.not_an_object](#reading-a-path), [path.absent](#reading-a-path), [path.null](#reading-a-path), [path.unusable](#reading-a-path): how the full path fails.
- [path.ref_step](#reading-a-path): how a `named by` in the path fails.
- [name.part](syntax.md#naming-a-path): how a path read through a part is named.

<!-- examples: parts.swap -->

**Examples**

| Check                                                                                                      | Input                                                                         | Result               |
|------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------|----------------------|
| `from: things`<br>`identified_by: id`<br>`has: {w: meta.w}`<br>`every items whose lo is at least w exists` | `{"things": [{"id": "t", "items": [{"lo": 1, "status": "ok"}], "meta": {}}]}` | absent, w is missing |

<!-- end examples -->

**[parts.tag]** An entry in a row's `inputs` that was read through a part MUST have `part`, an object with the `name` and the `id` of the part, besides its own `name` and `value`, and so MUST the same entry in a violation's `inputs`. An entry under `failures` SHOULD have the tag in its `inputs` the same way. An entry that reads through two parts in one value, like a sum of the `count of` a list of one part and a field of another, and an entry that doesn't go through a part MUST NOT have `part`. The tag MUST NOT change `passed`, `cause` or a value.

Follows from:

- [for.failure_inputs](#for): the `inputs` of an entry under `failures`.

**[parts.tag.name]** The `name` of the tag MUST be the alias as the check writes it, which is also a key of the subject's `parts` in the report. For a part of a child subject's parent, it MUST be the parent's name and the alias, joined by a dot, with the parent's name written as a check writes it, so a parent named like a word of the grammar is quoted.

Follows from:

- [report.subjects.parts](#statuses): the subject's `parts` in the report, by alias.
- [parts.chain](#parts): a check reads a parent's part through the parent's name.

**[parts.tag.id]** The `id` of the tag MUST be the value at the part's `identified_by`, read inside the part for the row's subject, or for the parent for a parent's part, as it is: any JSON value. It MUST be `null` when the part has no `identified_by`, or when that path leads nowhere or to `null`.

**[parts.tag.walk]** An entry of a walk that goes through a list inside the part MUST keep its tag, and is named with the full path. A `count of` or `sum of` entry MUST have the tag only when the list it counts or adds up starts at the part, because that is where its value comes from. An entry for a part that the `whose` of a `count of` or `sum of` reads MUST have the tag either way, so when the list starts at the subject and only the `whose` reads a part, the count has no tag, because the `whose` only picks which of the subject's own items to count, and the entry for the part has one.

Follows from:

- [name.part](syntax.md#naming-a-path): a walk through a list inside a part's path is named with the full path.

**[parts.where]** A part's alias MUST be read as the part wherever a bare first key reads the subject:

1. in the subject's checks
2. in the assertions of a `for` line, and in a later item of it whose path starts at the subject
3. in the conditions of the subject's own `from` line, on the left of a `whose` too, unless the key is written with a dot
4. in the conditions of a subject that narrows it

Follows from:

- [sentence.path.start](syntax.md#paths): where a bare first key reads the subject.
- [parts.narrow](#parts): a subject that narrows another keeps its parts.

**[parts.where.clause]** Inside a relative clause, a part's alias MUST be read as the part on the right side, and on the left only in the conditions of its subject's own `from` line, where it reads the part of each candidate. The focus's own field on the right of a `whose` is written with a dot. The right side of a one-line `every` or `some` resolves from the root, so it MUST read the part too, and a name written with a dot there is the subject's field. So in a check, a name on the left of a `whose` is the item's own field, and the same name on the right of a one-line `every` reads the part.

Follows from:

- [sentence.resolve.clause](syntax.md#where-a-name-resolves): which names in a relative clause are a field of the focus.
- [sentence.resolve.root](syntax.md#where-a-name-resolves): a name on the right side reads its own root.

**[parts.where.terms]** An alias in any term of a `plus` on the right side MUST read the part as [parts.where.clause](#parts) says, and so MUST an alias in each path of an elapsed time there. A parent's name in a term of a `plus` or in the path of an elapsed time there MUST read the parent. A bare field in a term of a `plus` inside a `whose` reads the item's own field.

Follows from:

- [sentence.resolve.clause](syntax.md#where-a-name-resolves): which names in a relative clause are a field of the focus.

**[parts.where.tally]** A `count of` or `sum of` counts as a side in a relative clause: on the right it MUST read the part, and on the left the item's own path. After `that` it MUST read the part whatever the items are, and the subject's own name MUST be read the same way. So after `that`, a part's alias reads the part even when each item is a number, and the subject's own name followed by a field reads that field of the subject.

Follows from:

- [parts.where.clause](#parts): an alias is read on the right side of a relative clause, and, except in the conditions of the subject's own `from` line, not on the left.

**[parts.where.parent]** A parent's name MUST be read as a part's alias is, in a `count of` or a `sum of` on the right side of a `whose`, in `every`, `some`, `count of` and `sum of`, and for a `for` item. A parent's name written with a dot on the right MUST read the item's field. A parent whose field is missing, `null` or not a list MUST fail the check as `absent`, `null` or `unusable`. So on the right of a `whose`, the parent's name followed by a field reads the parent's field, and on the left it is the item's own field of that name.

Follows from:

- [parts.where.tally](#parts): how a `count of` or `sum of` in a relative clause reads an alias.
- [path.not_an_object](#reading-a-path), [tally.walk](#counts-and-sums-in-sentences): how a field that is missing, `null` or not a list fails.

**[parts.shadow]** A part's alias MUST shadow a field of the subject with the same name, so a path that starts with it reads the part and not the field. A first key written with a dot MUST read the field, as it reads a field named like a word of the grammar.

Follows from:

- [sentence.path.start](syntax.md#paths): a first key written with a dot is always the field.

**[parts.narrow]** A subject that narrows another MUST keep its parts, and MAY add its own. Its checks and its conditions MUST read the parts it keeps as parts of its own.

Follows from:

- [report.subjects.parts](#statuses): the report lists the parts it keeps.

**[parts.chain]** The name of a child subject's parent MUST give everything the parent has, its fields and its parts, so a path that starts with the parent's name and goes on with a part's alias reads that part, and a `from` line can start from one. A part is only reached through its subject: a bare first key in a check of the child subject named like a part of the parent MUST read the child subject's own field, and a part of the child subject MUST NOT be read as one of the parent's.

Follows from:

- [subjects.chain.parent](#requirements): a check reads the parent by its name.

<!-- examples: parts.chain -->

**Examples**

| Check                                                                                              | Input                                                              | Result    |
|----------------------------------------------------------------------------------------------------|--------------------------------------------------------------------|-----------|
| `"x y" has: {pa: meta}`<br>`from: every "x y".pa.items`<br>`identified_by: n`<br>`"x y".pa.k is 1` | `{"things": [{"id": "a", "meta": {"k": 1, "items": [{"n": 1}]}}]}` | satisfied |

<!-- end examples -->

## Scope

**[scope.filters]** A subject is in scope when it passes every filter in its definition's `from` line. Each subject gets one `$applies` row when the definition has filters, and a subject that's out of scope gets no other rows, but its `$applies` row stays.

**[scope.out]** A subject is out of scope only when every filter it fails fails with `value`, or one of them is a `present` filter that found its field missing ([present.filter]). Then its `$applies` row fails with `value`.

**[scope.unreadable]** When a filter fails with any other cause, Ergo can't tell whether the subject is in scope. Its `$applies` row fails with the first such cause, in the order of [causes](#causes), even when another filter would rule it out, and the requirement isn't met, even with `min_subjects: 0`.

**[scope.failures]** An `$applies` row has the `failures` the check row would have if its conditions were the assertions of a check: an `assertion` entry for each condition that failed, in the order written, with its own `cause`, `inputs`, `message` and `locations` like `$policy:/subjects/t/from#2`, and under a `some` or an `every` condition the items it walks, as [walk.failed_items](#every-and-some) says, and under a `count of` or a `sum of` the items it can't read, as [row.parts.items](#what-a-row-shows) says, whether the condition is alone or not. A row that passes has none. A single condition that isn't a `some` or an `every`, like `environment is "prod"`, has one assertion entry, as a plain check does. The row's own `cause` is the one [scope.out](#scope) and [scope.unreadable](#scope) give, so the `cause` of an entry can be `absent` or `null` where the row's is `value`, as when a `present` filter rules the subject out.

## Statuses

**[status]** Each requirement has a `status`:

- `not_met` when its `$well_formed`, `$min_subjects`, `$unique_ids` or `$unique_ancestor_ids` row fails, when an `$applies` row fails with anything but `value`, or when its checks fail under `require`
- `not_applicable` when it would otherwise be met but no subject is in scope, which only happens with `min_subjects: 0`
- `met` otherwise

**[compliant]** The report is `compliant` when it has at least one requirement and none is `not_met`. A policy with no requirements is never compliant, because it doesn't check anything, and its report has Ergo's own requirement `$policy`, which is never met ([policy.no_requirements](syntax.md#policy)).

**[report.requirements]** The report MUST have an entry for each requirement, by name. An entry has:

| Field         | Holds                                                               |
| ------------- | ------------------------------------------------------------------- |
| `description` | The requirement's, or empty text when it has none.                  |
| `meta`        | The requirement's, or an empty object when it has none.             |
| `require`     | As written, or `every` when it has none ([require](#requirements)). |
| `subject`     | The subject's name, or `null` when it names none or an unknown one. |
| `status`      | The [status](#statuses).                                            |
| `subjects`    | `total`, found by `from`, and `matching`, in scope.                 |
| `checks`      | Each check as written, and the ones Ergo adds.                      |
| `causes`      | See [report.causes](#statuses).                                     |

A check has `description`, `meta` and `expression`. All the filters of the subject share one `$applies` entry in `checks`. A requirement's `meta` with a value [report.policy.wrong](#statuses) names shows as `{}`.

Follows from:

- [added.text](syntax.md#checks-ergo-adds): the `description` and `expression` of the checks Ergo adds.

**[report.policy]** The report MUST have the policy's `description` and `meta` at its top, next to `compliant`. Each is empty text or an empty object when the policy has none, and `null` counts as none.

**[report.policy.wrong]** A policy `description` that isn't text, or a `meta` that isn't an object, makes the `$well_formed` row of every requirement fail, because the policy belongs to all of them, and the report MUST show empty text or an empty object in its place. A `meta` that holds something JSON can't makes the same row fail too, and shows as an empty object. These are a number out of range and a number with more than 15 significant digits ([sentence.value.scalar](syntax.md#values)). The row says which, as `number out of range` or `number with more than 15 significant digits`. A number like that in the `meta` of the policy, of a requirement or of a check makes the row fail, and the report shows `{}` for the `meta` of the policy and of a requirement. A requirement fails only its own row.

**[report.keys]** Every object in the report, `meta` and values copied from the input included, has its keys sorted by code point, whatever order the policy or the input wrote them in.

**[report.version]** The report MUST have `ergo` at its top, holding the version of the spec the implementation follows, starting with `v`, even when the policy names another version or none.

**[report.engine]** The report MUST have `engine` at its top, saying which implementation made it, with two fields and nothing else:

| Field     | Holds                                                                                                 |
| --------- | ----------------------------------------------------------------------------------------------------- |
| `name`    | Text made of `ergo-` and the engine, like `ergo-rego` or `ergo-rust`.                                  |
| `version` | Text, the engine's version. Both are the engine's own, so they match its release tag, like `rego-v0.3.0`. |

Apart from `engine`, a report MUST depend only on the policy, the input and the params. So it says nothing about the machine that made it, like the version of OPA, and an implementation MUST read nothing from that machine: no clock, randomness, network or environment variables.

**[report.hash]** The hash of a report is the SHA-256, in lowercase hex, of the report without `engine`, written as [RFC 8785](https://www.rfc-editor.org/rfc/rfc8785) says. So the same policy, input, params and spec version give the same hash whichever engine made the report, apart from numbers that a 64-bit float doesn't keep (see [OPEN.md](OPEN.md#numbers-in-a-reports-hash)). An implementation doesn't have to compute it.

**[report.subjects]** The report MUST have `subjects` at its top, with an entry for each subject a requirement uses, by name. An entry has:

| Field           | Holds                                                                    |
| --------------- | ------------------------------------------------------------------------ |
| `description`   | The subject's, or empty text when it has none or it isn't text.          |
| `from`          | How the subject is found, see [report.subjects.from](#statuses).         |
| `identified_by` | Where its id comes from, see [report.subjects.identified_by](#statuses). |
| `parts`         | Its parts, see [report.subjects.parts](#statuses).                       |

A subject that is written wrong still has its entry.

**[report.subjects.listed]** The subjects listed are the one a requirement names, the subjects that subject narrows or reads from, and so on to the end of the chain. A subject no requirement uses MUST NOT be listed, and a requirement with no subject, or one that isn't in the policy, lists none. A subject whose `from` starts at another subject lists that subject even when the line is written wrong. A `from` that doesn't parse, or isn't text, lists no other subject.

**[report.subjects.from]** `from` is the line printed the same way whatever spaces or form the policy used, with each name and position written as the naming rules of [name.keys](syntax.md#naming-a-path) write them. A subject without `from` reads the input field named like it, and shows that name written as [name.keys](syntax.md#naming-a-path) writes it. A `from` that is written wrong or isn't text, and the `from` of a subject in a loop ([subjects.chain.loop](#requirements)), shows `<invalid from>`, even when the line reads and has only a problem like values of mixed types. So does a subject that has `applies_to` or `of`, because those fields said how it was found. Any other unknown field leaves `from` as it is.

**[report.subjects.identified_by]** `identified_by` is the path of the subject's id, or `its location`, `its position` or `its value` with one space between the words, or `null` when the subject has none. A subject that narrows another MUST show the id of the subject at the top of its chain, the one that narrows nothing, also when its own `from` is written wrong and whatever `identified_by` it has itself ([subjects.narrow.id](#requirements)). A `from` line that starts at a blank name narrows nothing ([subjects.sentence.blank](#requirements)). An id that is written wrong shows `<invalid identified_by>`. When the subjects it narrows loop, no subject is at the top: it shows `null`, or `<invalid identified_by>` when it has an `identified_by` of its own. A subject that narrows nothing shows `null` when it has no `identified_by`, because its `from` line gives the id or because it is written wrong without one ([ids.source](#ids)).

**[report.subjects.parts]** `parts` lists every part the subject has, the ones it keeps from a subject it narrows included, by alias. Each part has `from`, its path written the way a sentence writes it, so the spaces around it are dropped, and a key read with brackets is written with `named by`, and `identified_by`, the path of its id or `null` when it has none. A part written as one line has no id. A part written wrong shows `<invalid from>` for a path that can't be read and `<invalid identified_by>` for an id that can't, and a part that is neither text nor an object shows `<invalid from>` and `null`.

Follows from:

- [name.keys](syntax.md#naming-a-path): how a name is written in `from`.
- [parts.narrow](#parts): which parts a narrowing subject keeps.
- [subjects.narrow.id](#requirements): the id of a subject that narrows another.

**[report.causes]** `causes` lists the causes of the rows that would be [violations](#violations) of the requirement, each with `rows`, the number of rows that have it. It counts rows, not subjects, and lists the causes in the order of [causes](#causes), worst first. A requirement that's `met` or `not_applicable` has an empty list.

## Row order

**[order]** Rows come in this order, whatever order the policy was written in:

1. all the `$well_formed` rows, then all the `$min_subjects` rows, then all the `$unique_ids` rows, then all the `$unique_ancestor_ids` rows, then all the `$applies` rows, then the requirements' own checks
2. within each of those, requirements in name order
3. within a requirement, subjects in the order the subject's `from` found them, and `$unique_ancestor_ids` rows outermost ancestor first
4. within a subject, checks in name order

Names are sorted by code point.

## Violations

**[violations]** The violations of a report are its rows that are real problems, in the order of `results`, each with its check's `description` and `expression` added and its `$refs` added at the end of its `inputs`, each entry once: one the row lists already isn't added again. Each keeps its row's `message` ([messages](#messages)). A violation keeps its row's `failures`, a `$min_subjects` row's included, and so does an `$applies` row that has them ([scope.failures](#scope)). The violations leave out rows that passed, `$applies` rows that failed with `value`, and every row of a requirement that's `met` or `not_applicable`, so under `require: some` the subjects that failed aren't violations when another one passed, or, for a child subject, when another one passed under the same parent ([require.some.parent](#requirements)). They're worked out from the report alone.

## Examples

Experimental. These rules say what the outcome of an example means, written as [syntax.md](syntax.md#examples) says, and what a runner does with it. A runner builds the report for the example's input, its params and the policy, and checks the outcome against it. With a `when` line, it does so for each variation of the input the line makes ([when.variations](#examples)), and not for the input as written.

These are runner rules ([README.md](README.md#two-kinds-of-rules)): a tool that runs examples follows them, and an engine that only builds reports doesn't need them.

**[outcome.match]** Each line of an outcome MUST agree with the report:

- `compliant` and `not compliant` agree with `compliant`.
- A requirement line, or a heading with a status, agrees when the requirement has that `status`: `is met` is `met`, `is not met` is `not_met` and `is not applicable` is `not_applicable`.
- A check line agrees as [outcome.match.row](#examples) says.
- A scope line matches the `$applies` row of its subject. `is in scope` agrees when the row passed, and `is out of scope` when it failed with `value` ([scope.out](#scope)), so it never agrees with a row that failed with another cause ([scope.unreadable](#scope)).

An example passes when every line agrees and no failure is left out under [outcome.coverage](#examples).

**[outcome.match.row]** A check line agrees with the row of the heading's requirement for that check and that subject, by its type and id, and for a child subject by the id of each subject its `in` names too, so two lines that differ only after `in` name two rows. The row MUST have passed for `passes` and failed for `fails`, and:

- With `because`, the message after it MUST equal the row's whole `message`, not a part of it.
- With `with cause`, the row's `cause` MUST equal the word after it, so a row with no `cause` never agrees.

When several rows share that check, subject type and id, and the same ids after `in`, every one of them MUST agree with the line. A check line with no such row doesn't agree. A line with no id ([outcome.lines.added](syntax.md#examples)) matches a row whose `id` is `null`, of the line's subject or, with no subject written, of the requirement's own subject, and with the same ids after `in`, or no `in` when the line has none.

An id that is a number MUST match an id that is a number of the same value, however either is written, and never a string. Any other id matches an equal JSON value, and the ids after `in` match the same way.

**[outcome.match.no_row]** When a check line names a row the report doesn't have, and the `$min_subjects` row of the line's subject in the heading's requirement failed, the runner SHOULD say so with that row's message, like `the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing`. For a child subject, that row is one whose `in` names some or all of the subjects the line names after `in`, with the same ids, or one with no `in` ([subjects.chain.count](#requirements)). A line for `$min_subjects` itself only says that the row is missing. When the subject's definition has no `from`, so that it reads the input's field named like the subject ([subjects.no_from](#requirements)), the runner SHOULD add a hint that says so and that `from` names the list its subjects are in, once for the example. The report doesn't change: the advice is the runner's, not the row's ([message.row](#messages)).

**[outcome.coverage]** Each line covers a part of the report, and every row that failed inside what the lines cover MUST be named by a `fails` line. Outside what the lines cover, nothing is checked.

| Line                                           | Covers                         |
| ---------------------------------------------- | ------------------------------ |
| `compliant` or `not compliant`                 | the whole report               |
| a requirement line, or a heading with a status | the whole requirement          |
| a check line                                   | its check in its requirement   |
| a heading without a status                     | only the checks its lines name |
| a scope line                                   | `$applies` in its requirement  |

- An `$applies` row that failed with `value`, for a subject out of scope, isn't a failure, so it needs no line, even under a heading with a status, and it is checked only where a line names it.
- A row that failed and that the form can't name yet, like an `$applies` row that failed with `absent`, MUST fail the example when the lines cover it.

Follows from:

- [outcome.policy_wrong](#examples): a failed `$well_formed` row is never checked against an example's lines, because the example isn't run.

**[outcome.policy_wrong]** When any report a runner builds for an example has a failed `$well_formed` row, the policy is written wrong, and the runner MUST run no example. The examples MUST count as not run, not as passed or failed, so no check is listed as missing and no finding is listed, and the run MUST fail so it never looks like a pass. The runner SHOULD say each problem once, for the policy, with the message of every failed `$well_formed` row.

Known gaps: [OPEN.md](OPEN.md#the-when-runner)

**[outcome.missing]** After running every example, a runner MUST find each check of the policy that no check line shows failing, and each one no check line shows passing. Each one MUST fail the run, as a failed example does. It counts check lines, not requirement lines, and only those of the examples that passed. It counts per check, not per cause. A runner MUST list them only when every example passed: while an example fails it lists none and the run fails for that example, because a check can look missing just because the example that shows it failed. Each one SHOULD be listed as `missing: no example shows <check> of <requirement> passing`, or `failing`.

Follows from:

- [outcome.match](#examples): when an example passes.

**[outcome.parts]** Experimental. A runner MUST also find each option of an `any_of` with two or more, and each sentence of a check, or of an option, with two or more, that no example that passed shows deciding a row. A sentence is one assertion, so `a and b` counts as two. An example shows a part deciding a row when, with the part left out of the policy, one of its check lines of that check no longer agrees on whether its row passed, or a row of that check that its check lines cover fails with no `fails` line naming it, on the input or, for an example with a `when` line, on any variation. The message after `because` and the word after `with cause` play no part here. A part that can't be left out, or whose report can't be read, shows nothing. Each part found MUST fail the run, and SHOULD be listed as [outcome.missing](#examples) says, like `missing: no example shows option authors of reviewed of four_eyes passing alone` or `missing: no example shows sentence 1 of option authors of reviewed of four_eyes failing alone`.

Follows from:

- [outcome.coverage](#examples): which rows an example's check lines cover.
- [when.variations](#examples): the variations of an example with a `when` line.

**[vary.changes]** Experimental. A runner can run each input again with changes that must not matter, each to one list or one object at a time, and only the input, never the params. A list of two items or more is turned by moving its first item to the end, once for each item but the last, and is put in reverse order. A list of one item or more gets a copy of its last item at the end and a copy of its first item at the start. An object of one field or more gets a copy of its first field in key order under the key `<key> copy`, or `<key> copy 2` and so on when that key is taken. A change whose list equals the list as written, or the list of a change already made, isn't run. A list that subjects are read from gets no copied item unless they are identified by their position or their location, because a copy would repeat an id. In the same way, an object whose members are subjects identified by a field or by their value gets no copied field. A runner finds these lists by reading the `from` lines over the input, whether or not a report locates them, and with `all` too.

**[vary.where]** Experimental. With `read`, a runner picks the lists and objects to change from the locations of each row of the report of the input, one row at a time ([location](#where-a-value-was-read)). A location points at an item or a field when it points at it or inside it. A list is turned and reversed only when a location points at the list itself, or at some but not all of its items. It gets copied items only when a location points at the list itself or at every one of its items. An object gets a copied field only when a location points at it or at every one of its fields. With `all`, every list and object is changed, with `none`, nothing is, and a runner uses `read` unless it is told otherwise. On the inputs as written, `read` and `all` find the same, except that `all` also copies an item a `for` line picks, which can tie the sort ([for.pick](#for)).

**[vary.inputs]** Experimental. A runner changes each input the examples use as written, with its params, once, the input of an example with a `when` line included, and compares each change with the report of that input. It also changes each variation of an example with a `when` line ([when.variations](#examples)), and compares it with the report of that variation. With `read` it changes only the lists and objects on the path to a place the variation changed, and the place itself.

**[vary.finding]** Experimental. A runner matches the rows of the two reports by requirement, check, subject type, id and the ids after `in`, and the rows of a subject identified by its position or its location by the place of the subject, in scope or not, followed back through the change. A row under a parent so identified is matched by the place of its parent in the same way. Rows that match one another, like those of two subjects that share an id, are compared as a set of their `passed`, `cause` and failed items, whatever their order in the report. A finding is a row whose `passed` or `cause` differs, a row that fails in both on other items, comparing the locations of the `item` entries in its `failures` as sets after following them back, a new row that fails, and a row that disappears. The message, the `inputs` and the locations of a row are never compared. A finding fails the run, as a failed example does, and a runner lists the findings only when every example passed, like [outcome.missing](#examples).

**[vary.acknowledged]** Experimental. An example on the same input acknowledges a finding when one of its `when` lines makes the same kind of change at the place of the finding, named as [when.fit](#examples) names places, and its outcome lines cover every row the finding names ([outcome.coverage](#examples)). A `goes in reverse order` line stands for every other order of a list, a `gets` line for one more item in a list and an `appears as` line for one more field in an object. A finding on a variation of an example is acknowledged by an example with the same `for` line and the same `when` lines, compared as read, and a line of the right kind at that place, among them or one more. An example also acknowledges a finding on one of its own variations when one of its own `when` lines makes that kind of change at that place, and its outcome lines cover every row the finding names. A runner doesn't list an acknowledged finding, and it doesn't fail the run.

**[vary.shown]** Experimental. A runner shows each finding once for each input or variation, with the row as it was and how it moved, and under it each change that moved it, in the order they are made.

**[when.shown]** When an example with a `when` line fails because its outcome doesn't agree on some variations, a runner SHOULD show the variations that broke it, in the order they are made, and under each one what didn't agree ([when.shown.rows](#examples)). It shows each variation by what changed, not the whole input: each place it changed, named as a path from the input as [when.fit](#examples) names it, and how, with a value printed as [message.print](#messages) prints it:

- `becomes`: `<place> is now <value>`.
- `gets`: `<place> is now <list>`, with the list as [when.shown.gets](#examples) says.
- `goes missing`: `<place> is now missing`.
- `appears as`: `<place> is now added as <value>`.
- `goes in reverse order`: `<place> is now in reverse order`, after every other place of its variation, because its change is made last ([when.change](#examples)).

A runner MAY show only the first of these variations, if it says how many it left out, as `and <n> more`, counting every variation that broke the example and isn't shown. It doesn't have to show the variations that agree.

Follows from:

- [when.outcome](#examples): an example with a `when` line fails when its outcome doesn't agree on a variation.
- [when.variations](#examples): the order the variations are made in.
- [message.items](#messages), [problems.all_said](#which-problems-a-message-says): how the variations left out are counted.

**[when.shown.gets]** After `gets`, a runner SHOULD show the list after the value was added, and before it goes in reverse order when it does. When the list has 5 items or fewer, it shows every item. A longer list shows the added item, found by its place and not by its value, between the item before it and the item after it, when they exist. Two or more items before those are written as a count, `<n> items`, and two or more after them as `<n> more`, but a single item is written as itself, never as a count. Each value is printed as [message.print](#messages) prints it, and a count isn't quoted, so it can't be read as a value. This is for the runner's display only, so a message in a report still prints a list as [message.print](#messages) says.

**[when.shown.rows]** Under each variation it shows ([when.shown](#examples)), a runner SHOULD show everything that didn't agree on it:

- each outcome line that didn't agree, with what the report says, as `the report says <line>`, where the line names the row's cause after `with cause` when it says `fails`, and the row's message.
- each failed row that no line names ([outcome.coverage](#examples)), with its message.

A row that passed under a `fails` line or an `is out of scope` line has one more line under the one that names it, with what the row read, written as [message.value](#messages) writes a failed row's values. An entry whose location, followed in the input or params the row was built from, ends at an object or a list stopped before its field ([location.read](#where-a-value-was-read)) reads `<name> is missing`, any other `null` reads `<name> is null`, and a row with no `inputs` has no such line. So a variation that breaks two rows names both, and a row it has already named isn't named a second time.

Follows from:

- [problems.all_said](#which-problems-a-message-says): everything that didn't agree is said.

**[when.places]** An example's `when` lines and `for` line MUST each be read once, on the input as written, with the rules of a check, so a line never sees the change of another. Nothing is read on a changed input, so a value is the same in every variation. What a line reaches:

- The path after `every` or `one of`, in either line, is walked. It reaches the value it ends at in each item of the innermost list walked, in the order of the walk, and with `member of` each member of each object it ends at, in key order.
- A path with nothing in front is read without a walk and reaches one value, and a position in front of it picks one item of the list it ends at.
- A position on the `for` line picks one item among those its walk reaches, counted from the start or from the end, with an empty list allowed along the way.
- The second item of a `for` line is read again for each item the first one gives.

A value after `becomes`, `gets` or `appears as` that is a path is read without a walk, and gives what it finds there. The path of `appears as` names a field that isn't there: everything before its last step is read without a walk, and the last step is the key of the field added there.

Follows from:

- [Reading a path](#reading-a-path), [walk.lists](#every-and-some), [walk.start](#every-and-some), [walk.member](#every-and-some), [for.walk](#for): how paths are read and walked.
- [sentence.path.index](syntax.md#paths), [for.pick](#for): how a position picks an item.
- [when.value](syntax.md#examples): a value named after `the value` is the value of that name in `tests.values`, as written.
- [when.reading](syntax.md#examples): a bare first name is an alias of the `for` line when it gives one, and a field of the input otherwise.
- [when.fit](#examples): a value read from a path that ends at `null` doesn't fit, as a root read as a value fails when it is `null` ([for.roots](#for)), and [when.change](#examples): `null` written as the value sets `null`.

**[when.variations]** A variation is the input with some of its places changed. Each word gives a number of choices:

| Word     | Choices                                |
| -------- | -------------------------------------- |
| `every`  | one, changing all it reaches at once   |
| `one of` | one for each item it reaches, in order |
| `gets`   | one for each place in its list         |

A position, and a path with nothing in front, give one, and so do `goes in reverse order` and `appears as`. The places of `gets` run from before the first item to after the last, so a list of n items gives n + 1, and an empty list gives one.

A `when` line MUST be made under the last item of the `for` line whose alias it reads, in its path or its value, and once, outside the `for` line, when it reads none of its aliases. A variation takes one choice from every line and makes all of them, and every combination MUST be made, in the order [when.variations.order](#examples) gives.

**[when.variations.order]** The choices combine as if every line were made under the last item of the `for` line, with the first line changing slowest:

- Under an item with `every`, a variation takes one choice from what is made inside each item, and every combination is made, with the first item changing slowest.
- Under an item with `one of`, the choices inside the first item come first, then those inside the second, and so on, and the other items stay as written.
- Under a position, they are the choices inside that one item.

The one exception is a line made outside an item with `every` that reaches two items or more, because it is made once there: a variation takes one choice from what is made inside the items and one from each such line, with the items changing slowest, and then those lines in the order they are written. So the variations have a fixed order, and a line that reads no alias is made once, however many items the `for` line reaches. A runner says the places a variation changed in the order its choices are made, apart from what [when.shown](#examples) moves.

**[when.change]** `becomes` puts its value at each place it changes, in place of what is there, `null` included. `goes missing` removes each place it changes: a field leaves its object, and an item leaves its list, so `every d.approvers goes missing` leaves `[]`. `gets` adds its value to the list as a new item at the place chosen, counted among the items as written, so an item of the list that goes missing doesn't move that place. `appears as` adds its field to its object, with its value. A change inside a list or an object is made before a `gets` or an `appears as` on it. `goes in reverse order` puts the items of its list in reverse order, last of all, so a change to an item of the list, or to a place inside one, and a `gets` on the list itself, are made first, and the items then move with their changes: with `commits` holding `a` then `b`, `for: every pull_requests as pr, last of pr.commits as c` with `when: [c.verified becomes false, pr.commits goes in reverse order]` makes a variation where the changed `b` comes first. Everything else in the input stays as written.

**[when.fit]** A change that doesn't fit the input MUST fail the example with a message, and the example never passes. A change doesn't fit when:

- a line reads a key that isn't in its object, an index or a position past the end of its list, a step into `null` or into a value that can't hold it, or a key after `named by` that isn't text.
- a path after `every` or `one of` walks no list, or walks a list or an object that is empty.
- the path of `gets` or `goes in reverse order` ends at a value that isn't a list.
- the field of `appears as` is already there, `null` included, or the place it is added to isn't an object, like an item of a list.
- a value read from a path ends at `null`.
- one variation would change a place twice, as [when.fit.twice](#examples) says.

So `becomes` and `goes missing` need the place to be there, and an input that needs the field gives it as `null`. A runner SHOULD name the place as a path from the input, with indexes in brackets, like `<place> is missing` for a `becomes` whose place isn't there and `<place> is already there` for the field of `appears as`.

**[when.fit.twice]** One variation MUST NOT change a place twice, or a place inside another one it changes, whether one line or two make the changes. So a line whose value reads a `for` alias and whose path doesn't, which changes one place once for each item of that alias ([when.variations](#examples)), doesn't fit when there are two items or more. Only `becomes` and `goes missing` conflict with a change inside their place. `gets`, `appears as` and `goes in reverse order` keep what their place holds, so a change inside it fits with them. A `gets` and a reversal of one list fit together too, but two changes of the same kind on one place don't, like two `gets` on one list ([when.change](#examples)).

**[when.fit.unchanged]** An example MUST also fail when every variation equals the input as written, as [value.equal](#values) compares values, like a `becomes` that sets the value already there, or a `goes in reverse order` on a list that is the same in reverse order, an empty list included. A variation that can't be compared with the input, like one that holds a number Ergo can't read, counts as equal to it. Some variations equal to the input are fine.

**[when.limit]** An example makes at most 100 variations. One whose lines would make more fails with a message that says how many, like `this when makes 3486784401 variations; at most 100`, and no variation of it is run. The count is worked out from the sizes of the lists the lines reach, without making the variations, so it is exact however large it is. A runner never runs only some of them and never picks at random, so two runs of one policy always agree. A line that can't be read on the input ([when.fit](#examples)) is said first, and a place changed twice only when the count is within the limit.

**[when.outcome]** For an example with a `when` line, a runner builds one report for each variation, with the example's params, and checks the example's outcome on each one with [outcome.match](#examples) and [outcome.coverage](#examples). It builds no report for the input as written and never checks the outcome on it, so an outcome that already holds there is fine. The example passes when its outcome passes on every variation. A message after `because` must equal the row's whole message on every variation, so when the message changes from one variation to the next, the example fails. A cause after `with cause` must equal the row's cause on every variation too. For [outcome.missing](#examples), a check line of an example that passed shows its check, as in any example.

**[outcome.print]** The outcome a runner prints for a report MUST be `compliant` or `not compliant`, then each requirement as a heading with its status and a line for each row of its own checks, and its lines MUST be these:

- A requirement with no such row is a requirement line on its own.
- A row of a check Ergo adds that passed has no line, and one that failed has the line [outcome.lines.added](syntax.md#examples) gives it.
- An `$applies` row has a line only when it failed with `value`, `<subject> <id> is out of scope because <message>`, and one that failed with another cause can't be written.
- An id is written as [outcome.ids](syntax.md#examples) says, and a number as the report writes it, not as the input does.
- A child subject's line names each subject of its row's `in` after its id, parent first, as [outcome.lines.check](syntax.md#examples) says.

The runner SHOULD list the requirements in name order and the lines in the order of `results`.

A row whose `in` doesn't name the subjects its `from` line is read inside can't be written, apart from a row of a check Ergo adds with no `in` at all, which a child subject with no parent has, and whose line names no parent.

Follows from:

- [subjects.chain.count](#requirements): a child subject with no parent has rows of the checks Ergo adds with no `in`.
- [outcome.print.none](#examples): a report with a row that can't be written has no outcome.

**[outcome.print.text]** A line MUST read back as its row. When a longer subject name or check name of the policy starts the same way, a runner tries these lines in this order, and takes the first that reads back as the row:

1. The line as it is, with its ids plain.
2. The line with every string id quoted, its own and those after `in`.
3. The line without `because` and the message, with its ids plain.
4. The line without `because` and the message, with every string id quoted.

A line names no cause, but a line that names one, as [when.shown.rows](#examples) writes it, tries these four steps, and then the same four again without its cause.

A runner that prints an outcome as YAML MUST write each line and each heading so that YAML reads it back as the same text. A line or heading that YAML would read as another value, like one that holds `: `, or that holds a character YAML can't hold as it is, like U+007F, a C1 control character, U+2028 or U+2029, MUST be quoted, and such a character MUST be written as an escape inside double quotes, like `\u007F`. A runner SHOULD quote a line or a heading only when it needs to.

**[outcome.print.none]** A report MUST have no outcome when it has:

- a failed `$well_formed` row.
- two rows of one check and one subject, by type, id and the ids after `in`, whose lines differ, because no line agrees with both.
- a row that can't be written ([outcome.print](#examples)), or that the form can't name yet ([outcome.lines](syntax.md#examples)).
- a row that no line reads back as ([outcome.print.text](#examples)), like a row whose number id would read as part of a longer subject name.
- a requirement with lines whose heading could name two requirements ([outcome.lines](syntax.md#examples)).
