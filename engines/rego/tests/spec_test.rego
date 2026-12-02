package spec_test

import data.ergo

known_differences := {
	"derived / a count over a list reached through a list, whose whose compares the item's value with a root read through a key the item holds, puts in each item entry the field the whose read inside the item / the root is missing and the items have the key but their own value is missing or null",
	"derived / a count over a list reached through a list, whose whose compares the item's value with a root read through a key the item holds, puts in each item entry the field the whose read inside the item / the root is null and the items have the key but their own value is missing or null",
	"derived / a count over a list reached through a list, whose whose compares the item's value with a root read through a key the item holds, puts in each item entry the field the whose read inside the item / the root isn't an object and the items have the key but their own value is missing or null",
	"derived / a count whose whose has a condition that leaves an item out and one that can't decide it / fails as absent when the item the name leaves out has no conclusion, whatever order the conditions are in, and some passes",
	"derived / a count whose whose has a condition that leaves an item out and one that can't decide it / fails as null when the item the name leaves out has a null conclusion, whatever order the conditions are in, and some passes",
	"derived / a parent's name used as the named by key of a count's whose, with no for line, is read before any item, so it fails on an empty list too / fails as unusable on a parent that isn't text, before any item, whether es is empty, null or missing",
	"derived / an every or some whose whose reads a root from $input through a key the item holds fails on the root, said once, when each item reads fine / the root is a number",
	"derived / an every or some whose whose reads a root from $input through a key the item holds fails on the root, said once, when each item reads fine / the root is an empty list",
	"derived / an every or some whose whose reads a root from $input through a key the item holds fails on the root, said once, when each item reads fine / the root is missing",
	"derived / an every or some whose whose reads a root from $input through a key the item holds fails on the root, said once, when each item reads fine / the root is null",
	"derived / an every or some whose whose reads a root from $params through a key the item holds fails on the root, said once, when each item reads fine / the root is null",
	"field_of / a field in front of a list with whose, named like a for alias, is the alias, which shadows a field with the same name / the alias is the text the phrase wants, and the unit test's own field isn't",
	"field_of / a list along the field of the items a whose keeps is walked, as the for line over the kept items does: every, which passes when every commit of a merged pull request passes and an open pull request is not read / every sha of a merged pull request is ok, and the open pull request's bad commit is not read",
	"field_of / a list along the field of the items a whose keeps is walked, as the for line over the kept items does: every, which passes when every commit of a merged pull request passes and an open pull request is not read / two merged pull requests, all ok",
	"field_of / a list along the field of the items a whose keeps: a commit that is not an object fails as not_an_object / a null commit and a number commit",
	"field_of / a list along the field of the items a whose keeps: a kept pull request whose list of commits is empty, null, missing or text fails the list under that pull request, as the walk does / one kept pull request has commits that are text, the other passes",
	"field_of / a list along the field of the items a whose keeps: a kept pull request whose list of commits is empty, null, missing or text fails the list under that pull request, as the walk does / one kept pull request has no commit, the other passes",
	"field_of / a list along the field of the items a whose keeps: a kept pull request whose list of commits is empty, null, missing or text fails the list under that pull request, as the walk does / one kept pull request has no commits field, the other passes",
	"field_of / a list along the field of the items a whose keeps: a kept pull request whose list of commits is empty, null, missing or text fails the list under that pull request, as the walk does / one kept pull request has null commits, the other passes",
	"field_of / a list along the field of the items a whose keeps: a kept pull request whose list of commits is empty, null, missing or text fails the list under that pull request, as the walk does / the empty list of a pull request the whose leaves out is not read",
	"field_of / a list along the field of the items a whose keeps: chained and whose after the list keeps the pull requests that both conditions keep / a bad commit in a kept pull request",
	"field_of / a list along the field of the items a whose keeps: chained and whose after the list keeps the pull requests that both conditions keep / the merged draft is left out and its bad commit is not read",
	"field_of / a list along the field of the items a whose keeps: every fails on the commit that failed, named by its place in its list under its pull request / a commit whose sha is a number",
	"field_of / a list along the field of the items a whose keeps: every fails on the commit that failed, named by its place in its list under its pull request / a commit whose sha is null",
	"field_of / a list along the field of the items a whose keeps: every fails on the commit that failed, named by its place in its list under its pull request / a commit with no sha",
	"field_of / a list along the field of the items a whose keeps: every fails on the commit that failed, named by its place in its list under its pull request / a commit with the wrong sha",
	"field_of / a list along the field of the items a whose keeps: every fails on the commit that failed, named by its place in its list under its pull request / a failed commit in each of two merged pull requests, and the worst cause wins",
	"field_of / a list along the field of the items a whose keeps: every fails on the commit that failed, named by its place in its list under its pull request / the third and fourth failures are counted in the message",
	"field_of / a list along the field of the items a whose keeps: every, if any, passes when the whose keeps nothing and when a list is empty, and fails on a bad commit / a merged pull request has a bad commit",
	"field_of / a list along the field of the items a whose keeps: every, if any, passes when the whose keeps nothing and when a list is empty, and fails on a bad commit / a merged pull request has no commit",
	"field_of / a list along the field of the items a whose keeps: exists, which fails as value on a commit with no sha or a null sha / a commit has a null sha",
	"field_of / a list along the field of the items a whose keeps: exists, which fails as value on a commit with no sha or a null sha / a commit has no sha",
	"field_of / a list along the field of the items a whose keeps: exists, which fails as value on a commit with no sha or a null sha / every merged commit has a sha",
	"field_of / a list along the field of the items a whose keeps: some passes on one passing commit among kept pull requests, and fails with the causes of what failed when none passes / no commit passes",
	"field_of / a list along the field of the items a whose keeps: some passes on one passing commit among kept pull requests, and fails with the causes of what failed when none passes / no pull request is merged",
	"field_of / a list along the field of the items a whose keeps: some passes on one passing commit among kept pull requests, and fails with the causes of what failed when none passes / one commit passes among bad ones",
	"field_of / a list along the field of the items a whose keeps: the whose keeps no pull request, with a list of pull requests, an empty list, and as a missing or null list / no pull request is merged",
	"field_of / a list along the field of the items a whose keeps: with no list in any kept item the path is read as the dot path reads it on an object / commits is an object with a bad sha",
	"field_of / a list along the field of the items a whose keeps: with no list in any kept item the path is read as the dot path reads it on an object / commits is missing in the only kept pull request",
	"field_of / a named by in a field with a that between the field and of: the that keeps the items by the field value, then every / a unit test with 3 stays and fails",
	"field_of / a named by in a field with a that between the field and of: the that keeps the items by the field value, then every / the unit test with 2 is left out by the that",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the input: every / a unit test has 2 under the key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the input: every / a unit test has text under the key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the input: every / a unit test whose m has no such key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the input: every / a unit test with no m",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the input: every / every unit test has 1 under the key, and the e2e test's 9 is not read",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the input: every / no test is a unit test",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a test with another kind and no m is left out",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a unit test has 2 under the key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a unit test has text under the key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a unit test whose m has no such key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a unit test whose m is a list",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a unit test whose m is a number",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a unit test whose m is null",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / a unit test with no m",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / every unit test has 1 under the key, and the e2e test's 9 is not read",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / no test is a unit test",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / the list is empty",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the params: every / the other key a unit test holds is not read",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the subject: every / a unit test has 2 under the key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the subject: every / a unit test whose m has no such key",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps, with the key from the subject: every / every unit test has 1 under the key, and the e2e test's 9 is not read",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps: every, if any / a unit test has 2",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps: every, if any / no test is a unit test",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps: every, if any / the list is empty",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps: some / no test is a unit test",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps: some / no unit test has 1",
	"field_of / a named by in the field in front of a list with a whose is read on each item the whose keeps: some / one unit test has 1, another has 2",
	"field_of / a named by in the field in front of a list with a whose: a list that is missing, null or not a list fails as the list does / the list is an object",
	"field_of / a named by in the field in front of a list with a whose: a list that is missing, null or not a list fails as the list does / the list is missing",
	"field_of / a named by in the field in front of a list with a whose: a list that is missing, null or not a list fails as the list does / the list is null",
	"for / a count of or sum of whose whose or that can't decide an item, over a root read through a named by key, a parent or an earlier line's alias, in a sentence under a for line, reads the root once, before any item / fails on an empty list with if any and says the items each count can't decide once, as it says them alone",
	"for / a count of or sum of whose whose or that can't decide an item, over a root read through a named by key, a parent or an earlier line's alias, in a sentence under a for line, reads the root once, before any item / with two items, says the items each count can't decide once, with no item of the line in front",
	"for / a count's or sum's that which decides each item, or reads the line's alias, in a sentence under a for line over an empty list with if any, passes / passes when an item has no k, which exists leaves out, and when the that reads the line's alias, since no item of the line runs it",
	"for / a count's whose or a sum's that that reads a root through a named by key that is the line's alias or an earlier line's alias is judged for each item, with the key that item holds / passes when each item's sum or count passes, and on an empty second list with if any",
	"for / a count's whose or that that reads the line's alias only as a named by key and is compared with a number leaves the items it can't decide to each item of the line, so an empty list passes / passes on an empty list with if any though an item has no k, because each sentence reads the line's alias",
	"for / a count's whose that reads $params through a named by key that is the line's alias holding text, in a sentence under a for line, is judged for each item / passes when each item's count is at most 5",
	"for / a for line whose second list has a named by key from $params that is missing / says the key once and then each item's list that fails whatever the key",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is read before any item of that list, so it fails on an empty list too / fails the item of xs as unusable when the key x isn't text and as null when it's null, with es empty, and passes when it's text",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is said for each item of the first list beside a second list that fails / fails as unusable when es is empty with no if any, saying es once and then the key for the item of xs that holds 3",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is said for each item of the first list beside a second list that fails / fails as unusable when es is missing, saying es once and then the key for the item of xs that holds 3",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is said for each item of the first list beside a second list that fails / fails as unusable when es is null, saying es once and then the key for the item of xs that holds 3",
	"for / a part that holds a list is walked by a whose in `count of m.ys whose v is in pl.z is 0` / the part holds an empty list and the list has an item",
	"for / a part that holds a list is walked in the whose of a for line and in a whose under it / an empty part fails as value",
	"for / a walk through a for line's alias leaves a root after the phrase to the assertion, and each item keeps its own cause and the items of its list / an item whose list holds five items without v",
	"for / an earlier line's alias of the wrong type, on the right of a count's whose in a sentence under a second for line over an empty list, fails the check / fails as unusable with the item of ys in front when y.rv is an object, though xs is empty",
	"for / the roots of the line's own whose come before the roots of its sentences, whatever their causes / $params.min is missing and says first, though $params.a has the worse cause",
	"members / count of member of a root that isn't an object, or that a key from outside the item names, on a for line over an empty list / fails on the root before any item, with or without if any, and says the empty list after it only without if any",
	"members / every member of on a for line whose whose reads a named by key from $params that isn't text, beside a member that fails on its own field / says the key once, before any member, and then the member that has its own problem",
	"messages / nothing hides a problem / the roots come first and then each item, and the row takes the worst cause",
	"parts / a part's alias on the right of a whose, with a part that is missing, null or not a list / fails closed for each thing, and never reads the items' own field instead",
	"row_parts / a count whose reads a null root through a key the item holds says the root once on the assertion and each item that can't give the key as an entry / the root is null, one item has no key and one has a null key",
	"row_parts / a count whose reads a null root through a key the item holds, and a field after the key, says the root once on the assertion and each item that can't give the key as an entry / the root is null, one item has no key and one has a null key",
	"sentences / a for alias on the right of a whose, with an alias that is null, text or an object / fails closed for each thing, and never reads the items' own field instead",
	"sentences / a named by key from the subject on the left of a whose reads the subject, and never the item's own key / each test has m named by the subject's key, and one test has a key of its own",
}

_topic_cases(topic) := json.unmarshal(replace(json.marshal(data.spec.cases[topic]), "{{spec}}", ergo._spec))

failures := union({_topic_failures(topic) | some topic, _ in data.spec.cases})

_topic_failures(topic) := _failures(topic, _topic_cases(topic))

_failures(topic, groups) := {concat(" / ", [topic, group.description, c.description]) |
	some group in groups
	some c in group.cases
	not _passes(group, c)
	print(_failure_text(topic, group, c))
}

_failure_text(topic, group, c) := concat("\n", [
	concat(" / ", [topic, group.description, c.description]),
	"expected:",
	json.marshal_with_options(object.remove(c, ["description"]), {"pretty": true}),
	"actual:",
	json.marshal_with_options(_report(group, c), {"pretty": true}),
])

_known_in(topic) := known_differences & _case_names(topic)

_compiled_differences(topic) := _differences_compiled(topic, _topic_cases(topic))

_differences_compiled(topic, groups) := {concat(" / ", [topic, group.description, c.description]) |
	some group in groups
	form := json.unmarshal(json.marshal(ergo.compile(group.policy)))
	some c in group.cases
	ergo.report(c.input, form, object.get(group, "params", {})) != _report(group, c)
}

_case_names(topic) := {concat(" / ", [topic, group.description, c.description]) |
	some group in _topic_cases(topic)
	some c in group.cases
}

test_every_known_difference_names_a_case if known_differences - union({_case_names(topic) | some topic, _ in data.spec.cases}) == set()

_tested_topics := {"any_of", "compare", "compare_time", "contains", "deep_walks", "derived", "distinct", "equals", "field_of", "for", "ids", "ignoring", "in", "list_items", "list_starts", "members", "messages", "missing", "non_empty_string", "parts", "patterns", "present", "range", "requirements", "row_parts", "sentences", "subject_name", "subjects", "that", "walks"}

test_every_folder_of_cases_has_a_test_of_its_own if {t | some t, _ in data.spec.cases} == _tested_topics

test_the_any_of_cases_pass if {
	_topic_failures("any_of") == _known_in("any_of")
	_compiled_differences("any_of") == set()
}

test_the_compare_cases_pass if {
	_topic_failures("compare") == _known_in("compare")
	_compiled_differences("compare") == set()
}

test_the_compare_time_cases_pass if {
	_topic_failures("compare_time") == _known_in("compare_time")
	_compiled_differences("compare_time") == set()
}

test_the_ignoring_cases_pass_part_1_of_3 if _case_part_passes("ignoring", 0, 3)

test_the_ignoring_cases_pass_part_2_of_3 if _case_part_passes("ignoring", 1, 3)

test_the_ignoring_cases_pass_part_3_of_3 if _case_part_passes("ignoring", 2, 3)

test_the_ignoring_cases_pass_compiled_part_1_of_3 if _differences_compiled("ignoring", _case_part("ignoring", 0, 3)) == set()

test_the_ignoring_cases_pass_compiled_part_2_of_3 if _differences_compiled("ignoring", _case_part("ignoring", 1, 3)) == set()

test_the_ignoring_cases_pass_compiled_part_3_of_3 if _differences_compiled("ignoring", _case_part("ignoring", 2, 3)) == set()

test_the_contains_cases_pass if {
	_topic_failures("contains") == _known_in("contains")
	_compiled_differences("contains") == set()
}

test_the_deep_walks_cases_pass if {
	_topic_failures("deep_walks") == _known_in("deep_walks")
	_compiled_differences("deep_walks") == set()
}

test_the_distinct_cases_pass_part_1_of_20 if _case_part_passes("distinct", 0, 20)

test_the_distinct_cases_pass_part_2_of_20 if _case_part_passes("distinct", 1, 20)

test_the_distinct_cases_pass_part_3_of_20 if _case_part_passes("distinct", 2, 20)

test_the_distinct_cases_pass_part_4_of_20 if _case_part_passes("distinct", 3, 20)

test_the_distinct_cases_pass_part_5_of_20 if _case_part_passes("distinct", 4, 20)

test_the_distinct_cases_pass_part_6_of_20 if _case_part_passes("distinct", 5, 20)

test_the_distinct_cases_pass_part_7_of_20 if _case_part_passes("distinct", 6, 20)

test_the_distinct_cases_pass_part_8_of_20 if _case_part_passes("distinct", 7, 20)

test_the_distinct_cases_pass_part_9_of_20 if _case_part_passes("distinct", 8, 20)

test_the_distinct_cases_pass_part_10_of_20 if _case_part_passes("distinct", 9, 20)

test_the_distinct_cases_pass_part_11_of_20 if _case_part_passes("distinct", 10, 20)

test_the_distinct_cases_pass_part_12_of_20 if _case_part_passes("distinct", 11, 20)

test_the_distinct_cases_pass_part_13_of_20 if _case_part_passes("distinct", 12, 20)

test_the_distinct_cases_pass_part_14_of_20 if _case_part_passes("distinct", 13, 20)

test_the_distinct_cases_pass_part_15_of_20 if _case_part_passes("distinct", 14, 20)

test_the_distinct_cases_pass_part_16_of_20 if _case_part_passes("distinct", 15, 20)

test_the_distinct_cases_pass_part_17_of_20 if _case_part_passes("distinct", 16, 20)

test_the_distinct_cases_pass_part_18_of_20 if _case_part_passes("distinct", 17, 20)

test_the_distinct_cases_pass_part_19_of_20 if _case_part_passes("distinct", 18, 20)

test_the_distinct_cases_pass_part_20_of_20 if _case_part_passes("distinct", 19, 20)

test_the_distinct_cases_pass_compiled_part_1_of_20 if _differences_compiled("distinct", _case_part("distinct", 0, 20)) == set()

test_the_distinct_cases_pass_compiled_part_2_of_20 if _differences_compiled("distinct", _case_part("distinct", 1, 20)) == set()

test_the_distinct_cases_pass_compiled_part_3_of_20 if _differences_compiled("distinct", _case_part("distinct", 2, 20)) == set()

test_the_distinct_cases_pass_compiled_part_4_of_20 if _differences_compiled("distinct", _case_part("distinct", 3, 20)) == set()

test_the_distinct_cases_pass_compiled_part_5_of_20 if _differences_compiled("distinct", _case_part("distinct", 4, 20)) == set()

test_the_distinct_cases_pass_compiled_part_6_of_20 if _differences_compiled("distinct", _case_part("distinct", 5, 20)) == set()

test_the_distinct_cases_pass_compiled_part_7_of_20 if _differences_compiled("distinct", _case_part("distinct", 6, 20)) == set()

test_the_distinct_cases_pass_compiled_part_8_of_20 if _differences_compiled("distinct", _case_part("distinct", 7, 20)) == set()

test_the_distinct_cases_pass_compiled_part_9_of_20 if _differences_compiled("distinct", _case_part("distinct", 8, 20)) == set()

test_the_distinct_cases_pass_compiled_part_10_of_20 if _differences_compiled("distinct", _case_part("distinct", 9, 20)) == set()

test_the_distinct_cases_pass_compiled_part_11_of_20 if _differences_compiled("distinct", _case_part("distinct", 10, 20)) == set()

test_the_distinct_cases_pass_compiled_part_12_of_20 if _differences_compiled("distinct", _case_part("distinct", 11, 20)) == set()

test_the_distinct_cases_pass_compiled_part_13_of_20 if _differences_compiled("distinct", _case_part("distinct", 12, 20)) == set()

test_the_distinct_cases_pass_compiled_part_14_of_20 if _differences_compiled("distinct", _case_part("distinct", 13, 20)) == set()

test_the_distinct_cases_pass_compiled_part_15_of_20 if _differences_compiled("distinct", _case_part("distinct", 14, 20)) == set()

test_the_distinct_cases_pass_compiled_part_16_of_20 if _differences_compiled("distinct", _case_part("distinct", 15, 20)) == set()

test_the_distinct_cases_pass_compiled_part_17_of_20 if _differences_compiled("distinct", _case_part("distinct", 16, 20)) == set()

test_the_distinct_cases_pass_compiled_part_18_of_20 if _differences_compiled("distinct", _case_part("distinct", 17, 20)) == set()

test_the_distinct_cases_pass_compiled_part_19_of_20 if _differences_compiled("distinct", _case_part("distinct", 18, 20)) == set()

test_the_distinct_cases_pass_compiled_part_20_of_20 if _differences_compiled("distinct", _case_part("distinct", 19, 20)) == set()

test_the_equals_cases_pass if {
	_topic_failures("equals") == _known_in("equals")
	_compiled_differences("equals") == set()
}

test_the_field_of_cases_pass if {
	_topic_failures("field_of") == _known_in("field_of")
	_compiled_differences("field_of") == set()
}

test_the_in_cases_pass_part_1_of_4 if _part_passes("in", 0, 4)

test_the_in_cases_pass_compiled_part_1_of_4 if _differences_compiled("in", _part("in", 0, 4)) == set()

test_the_in_cases_pass_part_2_of_4 if _part_passes("in", 1, 4)

test_the_in_cases_pass_compiled_part_2_of_4 if _differences_compiled("in", _part("in", 1, 4)) == set()

test_the_in_cases_pass_part_3_of_4 if _part_passes("in", 2, 4)

test_the_in_cases_pass_compiled_part_3_of_4 if _differences_compiled("in", _part("in", 2, 4)) == set()

test_the_in_cases_pass_part_4_of_4 if _part_passes("in", 3, 4)

test_the_in_cases_pass_compiled_part_4_of_4 if _differences_compiled("in", _part("in", 3, 4)) == set()

test_the_list_items_cases_pass_part_1_of_6 if _case_part_passes("list_items", 0, 6)

test_the_list_items_cases_pass_part_2_of_6 if _case_part_passes("list_items", 1, 6)

test_the_list_items_cases_pass_part_3_of_6 if _case_part_passes("list_items", 2, 6)

test_the_list_items_cases_pass_part_4_of_6 if _case_part_passes("list_items", 3, 6)

test_the_list_items_cases_pass_part_5_of_6 if _case_part_passes("list_items", 4, 6)

test_the_list_items_cases_pass_part_6_of_6 if _case_part_passes("list_items", 5, 6)

test_the_list_items_cases_pass_compiled_part_1_of_6 if _differences_compiled("list_items", _case_part("list_items", 0, 6)) == set()

test_the_list_items_cases_pass_compiled_part_2_of_6 if _differences_compiled("list_items", _case_part("list_items", 1, 6)) == set()

test_the_list_items_cases_pass_compiled_part_3_of_6 if _differences_compiled("list_items", _case_part("list_items", 2, 6)) == set()

test_the_list_items_cases_pass_compiled_part_4_of_6 if _differences_compiled("list_items", _case_part("list_items", 3, 6)) == set()

test_the_list_items_cases_pass_compiled_part_5_of_6 if _differences_compiled("list_items", _case_part("list_items", 4, 6)) == set()

test_the_list_items_cases_pass_compiled_part_6_of_6 if _differences_compiled("list_items", _case_part("list_items", 5, 6)) == set()

test_the_list_starts_cases_pass_part_1_of_6 if _case_part_passes("list_starts", 0, 6)

test_the_list_starts_cases_pass_part_2_of_6 if _case_part_passes("list_starts", 1, 6)

test_the_list_starts_cases_pass_part_3_of_6 if _case_part_passes("list_starts", 2, 6)

test_the_list_starts_cases_pass_part_4_of_6 if _case_part_passes("list_starts", 3, 6)

test_the_list_starts_cases_pass_part_5_of_6 if _case_part_passes("list_starts", 4, 6)

test_the_list_starts_cases_pass_part_6_of_6 if _case_part_passes("list_starts", 5, 6)

test_the_list_starts_cases_pass_compiled_part_1_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 0, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_2_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 1, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_3_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 2, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_4_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 3, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_5_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 4, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_6_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 5, 6)) == set()

test_the_subject_name_cases_pass_part_1_of_4 if _part_passes("subject_name", 0, 4)

test_the_subject_name_cases_pass_part_2_of_4 if _part_passes("subject_name", 1, 4)

test_the_subject_name_cases_pass_part_3_of_4 if _part_passes("subject_name", 2, 4)

test_the_subject_name_cases_pass_part_4_of_4 if _part_passes("subject_name", 3, 4)

test_the_subject_name_cases_pass_compiled_part_1_of_4 if _differences_compiled("subject_name", _part("subject_name", 0, 4)) == set()

test_the_subject_name_cases_pass_compiled_part_2_of_4 if _differences_compiled("subject_name", _part("subject_name", 1, 4)) == set()

test_the_subject_name_cases_pass_compiled_part_3_of_4 if _differences_compiled("subject_name", _part("subject_name", 2, 4)) == set()

test_the_subject_name_cases_pass_compiled_part_4_of_4 if _differences_compiled("subject_name", _part("subject_name", 3, 4)) == set()

test_the_that_cases_pass if {
	_topic_failures("that") == _known_in("that")
	_compiled_differences("that") == set()
}

test_the_messages_cases_pass_part_1_of_4 if _part_passes("messages", 0, 4)

test_the_messages_cases_pass_compiled_part_1_of_4 if _differences_compiled("messages", _part("messages", 0, 4)) == set()

test_the_messages_cases_pass_part_2_of_4 if _part_passes("messages", 1, 4)

test_the_messages_cases_pass_compiled_part_2_of_4 if _differences_compiled("messages", _part("messages", 1, 4)) == set()

test_the_messages_cases_pass_part_3_of_4 if _part_passes("messages", 2, 4)

test_the_messages_cases_pass_compiled_part_3_of_4 if _differences_compiled("messages", _part("messages", 2, 4)) == set()

test_the_messages_cases_pass_part_4_of_4 if _part_passes("messages", 3, 4)

test_the_messages_cases_pass_compiled_part_4_of_4 if _differences_compiled("messages", _part("messages", 3, 4)) == set()

test_the_missing_cases_pass if {
	_topic_failures("missing") == _known_in("missing")
	_compiled_differences("missing") == set()
}

test_the_non_empty_string_cases_pass if {
	_topic_failures("non_empty_string") == _known_in("non_empty_string")
	_compiled_differences("non_empty_string") == set()
}

test_the_parts_cases_pass_part_1_of_3 if _part_passes("parts", 0, 3)

test_the_parts_cases_pass_part_2_of_3 if _part_passes("parts", 1, 3)

test_the_parts_cases_pass_part_3_of_3 if _part_passes("parts", 2, 3)

test_the_parts_cases_pass_compiled_part_1_of_3 if _differences_compiled("parts", _part("parts", 0, 3)) == set()

test_the_parts_cases_pass_compiled_part_2_of_3 if _differences_compiled("parts", _part("parts", 1, 3)) == set()

test_the_parts_cases_pass_compiled_part_3_of_3 if _differences_compiled("parts", _part("parts", 2, 3)) == set()

test_the_patterns_cases_pass if {
	_topic_failures("patterns") == _known_in("patterns")
	_compiled_differences("patterns") == set()
}

test_the_present_cases_pass if {
	_topic_failures("present") == _known_in("present")
	_compiled_differences("present") == set()
}

test_the_range_cases_pass if {
	_topic_failures("range") == _known_in("range")
	_compiled_differences("range") == set()
}

test_the_row_parts_cases_pass if {
	_topic_failures("row_parts") == _known_in("row_parts")
	_compiled_differences("row_parts") == set()
}

test_the_ids_cases_pass_part_1_of_4 if _dealt_part_passes("ids", 0, 4)

test_the_ids_cases_pass_part_2_of_4 if _dealt_part_passes("ids", 1, 4)

test_the_ids_cases_pass_part_3_of_4 if _dealt_part_passes("ids", 2, 4)

test_the_ids_cases_pass_part_4_of_4 if _dealt_part_passes("ids", 3, 4)

test_the_ids_cases_pass_compiled_part_1_of_4 if _differences_compiled("ids", _dealt_part("ids", 0, 4)) == set()

test_the_ids_cases_pass_compiled_part_2_of_4 if _differences_compiled("ids", _dealt_part("ids", 1, 4)) == set()

test_the_ids_cases_pass_compiled_part_3_of_4 if _differences_compiled("ids", _dealt_part("ids", 2, 4)) == set()

test_the_ids_cases_pass_compiled_part_4_of_4 if _differences_compiled("ids", _dealt_part("ids", 3, 4)) == set()

test_the_members_cases_pass if {
	_topic_failures("members") == _known_in("members")
	_compiled_differences("members") == set()
}

test_the_requirements_cases_pass if {
	_topic_failures("requirements") == _known_in("requirements")
	_compiled_differences("requirements") == set()
}

_part(topic, n, parts) := [group | some i, group in _topic_cases(topic); i % parts == n]

_case_part(topic, n, parts) := [object.union(group, {"cases": cases}) |
	some i, group in _topic_cases(topic)
	cases := [c | some j, c in group.cases; (i + j) % parts == n]
	count(cases) > 0
]

_case_part_passes(topic, n, parts) if _failures(topic, _case_part(topic, n, parts)) == known_differences & {concat(" / ", [topic, group.description, c.description]) |
	some group in _case_part(topic, n, parts)
	some c in group.cases
}

_dealt_part(topic, n, parts) := [object.union(group, {"cases": cases}) |
	groups := _topic_cases(topic)
	some i, group in groups
	before := sum([count(g.cases) | some g in array.slice(groups, 0, i)])
	cases := [c | some j, c in group.cases; (before + j) % parts == n]
	count(cases) > 0
]

_dealt_part_passes(topic, n, parts) if {
	groups := _dealt_part(topic, n, parts)
	_failures(topic, groups) == known_differences & {concat(" / ", [topic, group.description, c.description]) |
		some group in groups
		some c in group.cases
	}
}

_part_passes(topic, n, parts) if _failures(topic, _part(topic, n, parts)) == known_differences & {concat(" / ", [topic, group.description, c.description]) |
	some group in _part(topic, n, parts)
	some c in group.cases
}

test_the_sentences_cases_pass_part_1_of_8 if _part_passes("sentences", 0, 8)

test_the_sentences_cases_pass_part_2_of_8 if _part_passes("sentences", 1, 8)

test_the_sentences_cases_pass_part_3_of_8 if _part_passes("sentences", 2, 8)

test_the_sentences_cases_pass_part_4_of_8 if _part_passes("sentences", 3, 8)

test_the_sentences_cases_pass_part_5_of_8 if _part_passes("sentences", 4, 8)

test_the_sentences_cases_pass_part_6_of_8 if _part_passes("sentences", 5, 8)

test_the_sentences_cases_pass_part_7_of_8 if _part_passes("sentences", 6, 8)

test_the_sentences_cases_pass_part_8_of_8 if _part_passes("sentences", 7, 8)

test_the_sentences_cases_pass_compiled_part_1_of_8 if _differences_compiled("sentences", _part("sentences", 0, 8)) == set()

test_the_sentences_cases_pass_compiled_part_2_of_8 if _differences_compiled("sentences", _part("sentences", 1, 8)) == set()

test_the_sentences_cases_pass_compiled_part_3_of_8 if _differences_compiled("sentences", _part("sentences", 2, 8)) == set()

test_the_sentences_cases_pass_compiled_part_4_of_8 if _differences_compiled("sentences", _part("sentences", 3, 8)) == set()

test_the_sentences_cases_pass_compiled_part_5_of_8 if _differences_compiled("sentences", _part("sentences", 4, 8)) == set()

test_the_sentences_cases_pass_compiled_part_6_of_8 if _differences_compiled("sentences", _part("sentences", 5, 8)) == set()

test_the_sentences_cases_pass_compiled_part_7_of_8 if _differences_compiled("sentences", _part("sentences", 6, 8)) == set()

test_the_sentences_cases_pass_compiled_part_8_of_8 if _differences_compiled("sentences", _part("sentences", 7, 8)) == set()

test_the_subjects_cases_pass_part_1_of_6 if _part_passes("subjects", 0, 6)

test_the_subjects_cases_pass_part_2_of_6 if _part_passes("subjects", 1, 6)

test_the_subjects_cases_pass_part_3_of_6 if _part_passes("subjects", 2, 6)

test_the_subjects_cases_pass_part_4_of_6 if _part_passes("subjects", 3, 6)

test_the_subjects_cases_pass_part_5_of_6 if _part_passes("subjects", 4, 6)

test_the_subjects_cases_pass_part_6_of_6 if _part_passes("subjects", 5, 6)

test_the_subjects_cases_pass_compiled_part_1_of_6 if _differences_compiled("subjects", _part("subjects", 0, 6)) == set()

test_the_subjects_cases_pass_compiled_part_2_of_6 if _differences_compiled("subjects", _part("subjects", 1, 6)) == set()

test_the_subjects_cases_pass_compiled_part_3_of_6 if _differences_compiled("subjects", _part("subjects", 2, 6)) == set()

test_the_subjects_cases_pass_compiled_part_4_of_6 if _differences_compiled("subjects", _part("subjects", 3, 6)) == set()

test_the_subjects_cases_pass_compiled_part_5_of_6 if _differences_compiled("subjects", _part("subjects", 4, 6)) == set()

test_the_subjects_cases_pass_compiled_part_6_of_6 if _differences_compiled("subjects", _part("subjects", 5, 6)) == set()

test_the_derived_cases_pass_part_1_of_6 if _part_passes("derived", 0, 6)

test_the_derived_cases_pass_part_2_of_6 if _part_passes("derived", 1, 6)

test_the_derived_cases_pass_part_3_of_6 if _part_passes("derived", 2, 6)

test_the_derived_cases_pass_part_4_of_6 if _part_passes("derived", 3, 6)

test_the_derived_cases_pass_part_5_of_6 if _part_passes("derived", 4, 6)

test_the_derived_cases_pass_part_6_of_6 if _part_passes("derived", 5, 6)

test_the_derived_cases_pass_compiled_part_1_of_6 if _differences_compiled("derived", _part("derived", 0, 6)) == set()

test_the_derived_cases_pass_compiled_part_2_of_6 if _differences_compiled("derived", _part("derived", 1, 6)) == set()

test_the_derived_cases_pass_compiled_part_3_of_6 if _differences_compiled("derived", _part("derived", 2, 6)) == set()

test_the_derived_cases_pass_compiled_part_4_of_6 if _differences_compiled("derived", _part("derived", 3, 6)) == set()

test_the_derived_cases_pass_compiled_part_5_of_6 if _differences_compiled("derived", _part("derived", 4, 6)) == set()

test_the_derived_cases_pass_compiled_part_6_of_6 if _differences_compiled("derived", _part("derived", 5, 6)) == set()

test_the_for_cases_pass_part_1_of_24 if _dealt_part_passes("for", 0, 24)

test_the_for_cases_pass_part_2_of_24 if _dealt_part_passes("for", 1, 24)

test_the_for_cases_pass_part_3_of_24 if _dealt_part_passes("for", 2, 24)

test_the_for_cases_pass_part_4_of_24 if _dealt_part_passes("for", 3, 24)

test_the_for_cases_pass_part_5_of_24 if _dealt_part_passes("for", 4, 24)

test_the_for_cases_pass_part_6_of_24 if _dealt_part_passes("for", 5, 24)

test_the_for_cases_pass_part_7_of_24 if _dealt_part_passes("for", 6, 24)

test_the_for_cases_pass_part_8_of_24 if _dealt_part_passes("for", 7, 24)

test_the_for_cases_pass_part_9_of_24 if _dealt_part_passes("for", 8, 24)

test_the_for_cases_pass_part_10_of_24 if _dealt_part_passes("for", 9, 24)

test_the_for_cases_pass_part_11_of_24 if _dealt_part_passes("for", 10, 24)

test_the_for_cases_pass_part_12_of_24 if _dealt_part_passes("for", 11, 24)

test_the_for_cases_pass_part_13_of_24 if _dealt_part_passes("for", 12, 24)

test_the_for_cases_pass_part_14_of_24 if _dealt_part_passes("for", 13, 24)

test_the_for_cases_pass_part_15_of_24 if _dealt_part_passes("for", 14, 24)

test_the_for_cases_pass_part_16_of_24 if _dealt_part_passes("for", 15, 24)

test_the_for_cases_pass_part_17_of_24 if _dealt_part_passes("for", 16, 24)

test_the_for_cases_pass_part_18_of_24 if _dealt_part_passes("for", 17, 24)

test_the_for_cases_pass_part_19_of_24 if _dealt_part_passes("for", 18, 24)

test_the_for_cases_pass_part_20_of_24 if _dealt_part_passes("for", 19, 24)

test_the_for_cases_pass_part_21_of_24 if _dealt_part_passes("for", 20, 24)

test_the_for_cases_pass_part_22_of_24 if _dealt_part_passes("for", 21, 24)

test_the_for_cases_pass_part_23_of_24 if _dealt_part_passes("for", 22, 24)

test_the_for_cases_pass_part_24_of_24 if _dealt_part_passes("for", 23, 24)

test_the_for_cases_pass_compiled_part_1_of_40 if _differences_compiled("for", _dealt_part("for", 0, 40)) == set()

test_the_for_cases_pass_compiled_part_2_of_40 if _differences_compiled("for", _dealt_part("for", 1, 40)) == set()

test_the_for_cases_pass_compiled_part_3_of_40 if _differences_compiled("for", _dealt_part("for", 2, 40)) == set()

test_the_for_cases_pass_compiled_part_4_of_40 if _differences_compiled("for", _dealt_part("for", 3, 40)) == set()

test_the_for_cases_pass_compiled_part_5_of_40 if _differences_compiled("for", _dealt_part("for", 4, 40)) == set()

test_the_for_cases_pass_compiled_part_6_of_40 if _differences_compiled("for", _dealt_part("for", 5, 40)) == set()

test_the_for_cases_pass_compiled_part_7_of_40 if _differences_compiled("for", _dealt_part("for", 6, 40)) == set()

test_the_for_cases_pass_compiled_part_8_of_40 if _differences_compiled("for", _dealt_part("for", 7, 40)) == set()

test_the_for_cases_pass_compiled_part_9_of_40 if _differences_compiled("for", _dealt_part("for", 8, 40)) == set()

test_the_for_cases_pass_compiled_part_10_of_40 if _differences_compiled("for", _dealt_part("for", 9, 40)) == set()

test_the_for_cases_pass_compiled_part_11_of_40 if _differences_compiled("for", _dealt_part("for", 10, 40)) == set()

test_the_for_cases_pass_compiled_part_12_of_40 if _differences_compiled("for", _dealt_part("for", 11, 40)) == set()

test_the_for_cases_pass_compiled_part_13_of_40 if _differences_compiled("for", _dealt_part("for", 12, 40)) == set()

test_the_for_cases_pass_compiled_part_14_of_40 if _differences_compiled("for", _dealt_part("for", 13, 40)) == set()

test_the_for_cases_pass_compiled_part_15_of_40 if _differences_compiled("for", _dealt_part("for", 14, 40)) == set()

test_the_for_cases_pass_compiled_part_16_of_40 if _differences_compiled("for", _dealt_part("for", 15, 40)) == set()

test_the_for_cases_pass_compiled_part_17_of_40 if _differences_compiled("for", _dealt_part("for", 16, 40)) == set()

test_the_for_cases_pass_compiled_part_18_of_40 if _differences_compiled("for", _dealt_part("for", 17, 40)) == set()

test_the_for_cases_pass_compiled_part_19_of_40 if _differences_compiled("for", _dealt_part("for", 18, 40)) == set()

test_the_for_cases_pass_compiled_part_20_of_40 if _differences_compiled("for", _dealt_part("for", 19, 40)) == set()

test_the_for_cases_pass_compiled_part_21_of_40 if _differences_compiled("for", _dealt_part("for", 20, 40)) == set()

test_the_for_cases_pass_compiled_part_22_of_40 if _differences_compiled("for", _dealt_part("for", 21, 40)) == set()

test_the_for_cases_pass_compiled_part_23_of_40 if _differences_compiled("for", _dealt_part("for", 22, 40)) == set()

test_the_for_cases_pass_compiled_part_24_of_40 if _differences_compiled("for", _dealt_part("for", 23, 40)) == set()

test_the_for_cases_pass_compiled_part_25_of_40 if _differences_compiled("for", _dealt_part("for", 24, 40)) == set()

test_the_for_cases_pass_compiled_part_26_of_40 if _differences_compiled("for", _dealt_part("for", 25, 40)) == set()

test_the_for_cases_pass_compiled_part_27_of_40 if _differences_compiled("for", _dealt_part("for", 26, 40)) == set()

test_the_for_cases_pass_compiled_part_28_of_40 if _differences_compiled("for", _dealt_part("for", 27, 40)) == set()

test_the_for_cases_pass_compiled_part_29_of_40 if _differences_compiled("for", _dealt_part("for", 28, 40)) == set()

test_the_for_cases_pass_compiled_part_30_of_40 if _differences_compiled("for", _dealt_part("for", 29, 40)) == set()

test_the_for_cases_pass_compiled_part_31_of_40 if _differences_compiled("for", _dealt_part("for", 30, 40)) == set()

test_the_for_cases_pass_compiled_part_32_of_40 if _differences_compiled("for", _dealt_part("for", 31, 40)) == set()

test_the_for_cases_pass_compiled_part_33_of_40 if _differences_compiled("for", _dealt_part("for", 32, 40)) == set()

test_the_for_cases_pass_compiled_part_34_of_40 if _differences_compiled("for", _dealt_part("for", 33, 40)) == set()

test_the_for_cases_pass_compiled_part_35_of_40 if _differences_compiled("for", _dealt_part("for", 34, 40)) == set()

test_the_for_cases_pass_compiled_part_36_of_40 if _differences_compiled("for", _dealt_part("for", 35, 40)) == set()

test_the_for_cases_pass_compiled_part_37_of_40 if _differences_compiled("for", _dealt_part("for", 36, 40)) == set()

test_the_for_cases_pass_compiled_part_38_of_40 if _differences_compiled("for", _dealt_part("for", 37, 40)) == set()

test_the_for_cases_pass_compiled_part_39_of_40 if _differences_compiled("for", _dealt_part("for", 38, 40)) == set()

test_the_for_cases_pass_compiled_part_40_of_40 if _differences_compiled("for", _dealt_part("for", 39, 40)) == set()

test_the_walks_cases_pass_part_1_of_6 if _case_part_passes("walks", 0, 6)

test_the_walks_cases_pass_compiled_part_1_of_6 if _differences_compiled("walks", _case_part("walks", 0, 6)) == set()

test_the_walks_cases_pass_part_2_of_6 if _case_part_passes("walks", 1, 6)

test_the_walks_cases_pass_compiled_part_2_of_6 if _differences_compiled("walks", _case_part("walks", 1, 6)) == set()

test_the_walks_cases_pass_part_3_of_6 if _case_part_passes("walks", 2, 6)

test_the_walks_cases_pass_compiled_part_3_of_6 if _differences_compiled("walks", _case_part("walks", 2, 6)) == set()

test_the_walks_cases_pass_part_4_of_6 if _case_part_passes("walks", 3, 6)

test_the_walks_cases_pass_compiled_part_4_of_6 if _differences_compiled("walks", _case_part("walks", 3, 6)) == set()

test_the_walks_cases_pass_part_5_of_6 if _case_part_passes("walks", 4, 6)

test_the_walks_cases_pass_compiled_part_5_of_6 if _differences_compiled("walks", _case_part("walks", 4, 6)) == set()

test_the_walks_cases_pass_part_6_of_6 if _case_part_passes("walks", 5, 6)

test_the_walks_cases_pass_compiled_part_6_of_6 if _differences_compiled("walks", _case_part("walks", 5, 6)) == set()

test_a_case_with_the_wrong_rows_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input", "identified_by": "x"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": []}],
	}]}
}

test_a_case_with_the_wrong_status_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "status": {"s": "not_met"}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_expression_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "expressions": {"s": {"c": "y is present"}}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_refs_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "refs": {"s": {"c": [{"name": "$$params.x", "value": 1}]}}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_requirement_entry_is_listed_by_name if {
	every want in [{"subjects": {"matching": 2, "total": 1}}, {"checks": {"$min_subjects": {"description": "nope"}}}] {
		failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
			"description": "group",
			"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
			"cases": [{"description": "case", "input": {"x": 1}, "requirements": {"s": want}, "results": [{
				"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
				"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
			}]}],
		}]}
	}
}

test_a_case_with_the_wrong_violations_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "violations": [{}], "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_compliant_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "compliant": false, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_report_field_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "report": {"description": "nope"}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

_passes(group, c) if {
	report := _report(group, c)
	[r | some r in report.results; _compared(r.check, c)] == c.results
	every name, status in object.get(c, "status", {}) {
		report.requirements[name].status == status
	}
	object.get(c, "compliant", report.compliant) == report.compliant
	every name, checks in object.get(c, "expressions", {}) {
		every check, expression in checks {
			report.requirements[name].checks[check].expression == expression
		}
	}
	every name, want in object.get(c, "requirements", {}) {
		every field, value in want {
			_field_matches(report.requirements[name], field, value)
		}
	}
	_violations_match(c, report)
	every field, value in object.get(c, "report", {}) {
		report[field] == value
	}
	every name, checks in object.get(c, "refs", {}) {
		every check, refs in checks {
			object.get(report.requirements[name].checks[check], "$refs", []) == refs
		}
	}
}

_violations_match(c, _) if not "violations" in object.keys(c)

_violations_match(c, report) if c.violations == ergo.violations(report)

_field_matches(entry, "checks", value) if {
	every check, fields in value {
		every field, value in fields {
			entry.checks[check][field] == value
		}
	}
}

_field_matches(entry, field, value) if {
	field != "checks"
	entry[field] == value
}

_report(group, c) := ergo.report(c.input, group.policy, group.params) if "params" in object.keys(group)

_report(group, c) := ergo.report(c.input, group.policy, {}) if not "params" in object.keys(group)

_compared(check, _) if not startswith(check, "$")

_compared("$applies", _)

_compared(check, c) if {
	some r in c.results
	r.check == check
}

test_a_known_difference_that_passes_fails_its_folder if {
	cases := {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input", "identified_by": "x"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": 1}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1, "locations": ["/x"]}],
		}]}],
	}]}
	_topic_failures("topic") == set() with data.spec.cases as cases
	_known_in("topic") == {"topic / group / case"} with data.spec.cases as cases with known_differences as {"topic / group / case", "other / g / c"}
}

_wrapped_compile(policy) := {"wrapped": policy}

test_a_case_whose_compiled_policy_gives_another_report_is_listed_by_name if {
	_compiled_differences("topic") == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": []}],
	}]}
		with data.ergo.compile as _wrapped_compile
}

test_a_dealt_part_takes_the_cases_of_every_group_in_turn if {
	cases := {"topic": [
		{"description": "a", "cases": [{"description": "1"}, {"description": "2"}, {"description": "3"}]},
		{"description": "b", "cases": [{"description": "4"}]},
		{"description": "c", "cases": [{"description": "5"}, {"description": "6"}]},
	]}
	dealt := [[concat("/", [group.description, c.description]) | some group in _dealt_part("topic", n, 4); some c in group.cases] | some n in numbers.range(0, 3)] with data.spec.cases as cases
	dealt == [["a/1", "c/5"], ["a/2", "c/6"], ["a/3"], ["b/4"]]
	[count(_dealt_part("topic", n, 4)) | some n in numbers.range(0, 3)] == [2, 2, 1, 1] with data.spec.cases as cases
}

test_the_spec_placeholder_is_filled_whole_and_inside_text if {
	cases := {"topic": [{"policy": {"ergo_spec": "{{spec}}"}, "cases": [{"results": [{"message": "expected {{spec}} here"}]}]}]}
	filled := _topic_cases("topic") with data.spec.cases as cases
	filled[0].policy.ergo_spec == ergo._spec
	filled[0].cases[0].results[0].message == concat("", ["expected ", ergo._spec, " here"])
}

test_a_case_that_writes_another_version_is_still_rejected if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "v0.5", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": 1}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1, "locations": ["/x"]}],
		}]}],
	}]}
}

test_a_case_with_the_shown_mark_is_read_as_one_without if {
	failures == set() with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input", "identified_by": "x"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "shown": ["path.start"], "input": {"x": 1}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": 1}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1, "locations": ["/x"]}],
		}]}],
	}]}
}
