package ergo_test

import data.ergo

_ft_shapes := [
	{"v": {"a": 1}},
	{"v": {"a": 2}},
	{"v": {"a": "x"}},
	{"v": {}},
	{},
	{"v": null},
	{"v": 3},
	{"v": {"a": 1, "n": {"a": 2}}},
	{"v": {"a": 1, "n": {"a": 1}}},
]

_ft_test(kind, stored, shape) := object.union({"kind": kind}, {stored: shape.v | "v" in object.keys(shape)})

_ft_sets(stored) := array.concat([[[], []], [[_ft_test("e2e", stored, {"v": {"a": 9}})], []]], [s |
	some shape in _ft_shapes
	u := _ft_test("unit", stored, shape)
	o := _ft_test("e2e", stored, {"v": {"a": 9}})
	k := _ft_test("unit", stored, {"v": {"a": 1}})
	some s in [[[u, o], [u]], [[o, k, u, o, k], [k, u, k]]]
])

_ft_builds(stored, key, value) := [object.union({"id": concat("", ["b", format_int(i, 10)]), "tests": s[0], "units": s[1]}, _ft_subject_key(key, value)) | some i, s in _ft_sets(stored)]

_ft_subject_key(key, value) := {"key": value.v} if {
	key == "key"
	"v" in object.keys(value)
}

else := {}

_ft_input(stored, key, value) := object.union({"builds": _ft_builds(stored, key, value)}, {"k": value.v | key == "$input.k"; "v" in object.keys(value)})

_ft_params(key, value) := {"k": value.v | key == "$params.k"; "v" in object.keys(value)}

_ft_fronts := {
	"count": [["count", "count of "]],
	"sum": [["sum", "sum of "]],
	"distinct": [["count_distinct", "count of distinct "], ["sum_distinct", "sum of distinct "]],
	"every": [["every_distinct", "every distinct "]],
}

_ft_thats := [["", ""], ["_that", " that is not 2"]]

_ft_extra(field, key, "count") := {
	"count_right_kept": concat("", ["count of ", field, " that is not n named by ", key, ` of tests whose kind is "unit" is 1`]),
	"count_right_dotted": concat("", ["count of units.", field, " that is not n named by ", key, " is 1"]),
}

_ft_extra(_, _, "sum") := {}

_ft_extra(_, _, "distinct") := {}

_ft_extra(field, key, "every") := {"line": {"for": `every tests whose kind is "unit" as t`, "assert": concat("", ["t.", field, " named by ", key, " is 1"])}}

_ft_checks(field, key, group) := object.union(
	object.union(
		{concat("", [f[0], t[0], "_kept"]): concat("", [f[1], field, " named by ", key, t[1], ` of tests whose kind is "unit" is 1`]) | some f in _ft_fronts[group]; some t in _ft_thats},
		{concat("", [f[0], t[0], "_dotted"]): concat("", [f[1], "units.", field, " named by ", key, t[1], " is 1"]) | some f in _ft_fronts[group]; some t in _ft_thats},
	),
	_ft_extra(field, key, group),
)

_ft_extra_twins("count") := [["count_right_kept", "count_right_dotted"]]

_ft_extra_twins("sum") := []

_ft_extra_twins("distinct") := []

_ft_extra_twins("every") := [["every_distinct_kept", "line"]]

_ft_twins(group) := array.concat(
	[[concat("", [f[0], t[0], "_kept"]), concat("", [f[0], t[0], "_dotted"])] | some f in _ft_fronts[group]; some t in _ft_thats],
	_ft_extra_twins(group),
)

_ft_report(field, stored, key, value, group) := ergo.report(
	_ft_input(stored, key, value), {
		"ergo_spec": ergo._spec,
		"subjects": {"build": {"from": "builds", "identified_by": "id"}},
		"requirements": {"r": {"subject": "build", "checks": _ft_checks(field, key, group)}},
	},
	_ft_params(key, value),
)

_ft_verdicts(report, id, check) := [[r.passed, r.cause] | some r in report.results; r.subject.id == id; r.check == check]

default _ft_cause_free(_, _, _, _, _) := false

_ft_cause_free(stored, value, b, t, _) if {
	startswith(t[0], "every_distinct")
	value != {"v": "a"}
	some u in b.units
	not is_object(object.get(u, stored, null))
}

_ft_cause_free(_, value, _, t, key) if {
	startswith(t[0], "every_distinct")
	value != {"v": "a"}
	startswith(key, "$")
	_ft_twin_listed(t[1])
}

_ft_twin_listed(twin) if endswith(twin, "dotted")

_ft_twin_listed("line")

_ft_unlike(a, b, free) if {
	count(a) != 1
} else if {
	count(b) != 1
} else if {
	a[0][0] != b[0][0]
} else if {
	not free
	a != b
}

_ft_differences(report, builds, twins, stored, key, value) := array.concat(
	[r.check | some r in report.results; r.check == "$well_formed"; r.passed != true],
	[[b.id, t, _ft_verdicts(report, b.id, t[0]), _ft_verdicts(report, b.id, t[1])] |
		some b in builds
		some t in twins
		_ft_unlike(_ft_verdicts(report, b.id, t[0]), _ft_verdicts(report, b.id, t[1]), _ft_cause_free(stored, value, b, t, key))
	],
)

_ft_compared(report, builds, twins) := count([t |
	some b in builds
	some t in twins
	count(_ft_verdicts(report, b.id, t[0])) == 1
	count(_ft_verdicts(report, b.id, t[1])) == 1
])

_ft_agrees(group, field, stored, key, value, n) if {
	builds := _ft_builds(stored, key, value)
	count(builds) == n
	twins := _ft_twins(group)
	report := _ft_report(field, stored, key, value, group)
	_ft_differences(report, builds, twins, stored, key, value) == []
	_ft_compared(report, builds, twins) == n * count(twins)
}

test_the_tally_differential_tests_compare_twelve_twins_in_four_groups if {
	[count(_ft_twins(g)) | some g in ["count", "sum", "distinct", "every"]] == [3, 2, 4, 3]
	count({t | some g in ["count", "sum", "distinct", "every"]; some t in _ft_twins(g)}) == 12
}

test_each_report_of_the_tally_differential_tests_reads_twenty_builds if {
	count(_ft_sets("m")) == 20
	_ft_builds("m", "key", {"v": 3})[0] == {"id": "b0", "tests": [], "units": [], "key": 3}
	_ft_builds("m", "key", {})[0] == {"id": "b0", "tests": [], "units": []}
	_ft_builds("m", "$params.k", {"v": 3})[0] == {"id": "b0", "tests": [], "units": []}
}

test_a_count_of_a_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "key", {"v": "a"}, 20)

test_a_sum_of_a_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "key", {"v": "a"}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "key", {"v": "a"}, 20)

test_every_distinct_of_a_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "key", {"v": "a"}, 20)

test_a_count_of_a_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "key", {}, 20)

test_a_sum_of_a_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "key", {}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "key", {}, 20)

test_every_distinct_of_a_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "key", {}, 20)

test_a_count_of_a_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "key", {"v": null}, 20)

test_a_sum_of_a_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "key", {"v": null}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "key", {"v": null}, 20)

test_every_distinct_of_a_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "key", {"v": null}, 20)

test_a_count_of_a_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "key", {"v": 3}, 20)

test_a_sum_of_a_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "key", {"v": 3}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "key", {"v": 3}, 20)

test_every_distinct_of_a_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "key", {"v": 3}, 20)

test_a_count_of_a_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "key", {"v": ["a"]}, 20)

test_a_sum_of_a_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "key", {"v": ["a"]}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "key", {"v": ["a"]}, 20)

test_every_distinct_of_a_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "key", {"v": ["a"]}, 20)

test_a_count_of_a_quoted_dollar_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", `"$m"`, "$m", "key", {"v": "a"}, 20)

test_a_sum_of_a_quoted_dollar_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", `"$m"`, "$m", "key", {"v": "a"}, 20)

test_a_count_or_sum_of_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", `"$m"`, "$m", "key", {"v": "a"}, 20)

test_every_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", `"$m"`, "$m", "key", {"v": "a"}, 20)

test_a_count_of_a_quoted_dollar_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", `"$m"`, "$m", "key", {}, 20)

test_a_sum_of_a_quoted_dollar_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", `"$m"`, "$m", "key", {}, 20)

test_a_count_or_sum_of_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", `"$m"`, "$m", "key", {}, 20)

test_every_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", `"$m"`, "$m", "key", {}, 20)

test_a_count_of_a_quoted_dollar_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", `"$m"`, "$m", "key", {"v": null}, 20)

test_a_sum_of_a_quoted_dollar_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", `"$m"`, "$m", "key", {"v": null}, 20)

test_a_count_or_sum_of_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", `"$m"`, "$m", "key", {"v": null}, 20)

test_every_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", `"$m"`, "$m", "key", {"v": null}, 20)

test_a_count_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", `"$m"`, "$m", "key", {"v": 3}, 20)

test_a_sum_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", `"$m"`, "$m", "key", {"v": 3}, 20)

test_a_count_or_sum_of_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", `"$m"`, "$m", "key", {"v": 3}, 20)

test_every_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", `"$m"`, "$m", "key", {"v": 3}, 20)

test_a_count_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", `"$m"`, "$m", "key", {"v": ["a"]}, 20)

test_a_sum_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", `"$m"`, "$m", "key", {"v": ["a"]}, 20)

test_a_count_or_sum_of_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", `"$m"`, "$m", "key", {"v": ["a"]}, 20)

test_every_distinct_of_a_quoted_dollar_field_named_by_the_subjects_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", `"$m"`, "$m", "key", {"v": ["a"]}, 20)

test_a_count_of_a_field_named_by_a_param_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$params.k", {"v": "a"}, 20)

test_a_sum_of_a_field_named_by_a_param_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$params.k", {"v": "a"}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_a_param_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$params.k", {"v": "a"}, 20)

test_every_distinct_of_a_field_named_by_a_param_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$params.k", {"v": "a"}, 20)

test_a_count_of_a_field_named_by_a_param_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$params.k", {}, 20)

test_a_sum_of_a_field_named_by_a_param_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$params.k", {}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_a_param_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$params.k", {}, 20)

test_every_distinct_of_a_field_named_by_a_param_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$params.k", {}, 20)

test_a_count_of_a_field_named_by_a_param_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$params.k", {"v": null}, 20)

test_a_sum_of_a_field_named_by_a_param_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$params.k", {"v": null}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_a_param_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$params.k", {"v": null}, 20)

test_every_distinct_of_a_field_named_by_a_param_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$params.k", {"v": null}, 20)

test_a_count_of_a_field_named_by_a_param_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$params.k", {"v": 3}, 20)

test_a_sum_of_a_field_named_by_a_param_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$params.k", {"v": 3}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_a_param_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$params.k", {"v": 3}, 20)

test_every_distinct_of_a_field_named_by_a_param_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$params.k", {"v": 3}, 20)

test_a_count_of_a_field_named_by_a_param_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$params.k", {"v": ["a"]}, 20)

test_a_sum_of_a_field_named_by_a_param_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$params.k", {"v": ["a"]}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_a_param_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$params.k", {"v": ["a"]}, 20)

test_every_distinct_of_a_field_named_by_a_param_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$params.k", {"v": ["a"]}, 20)

test_a_count_of_a_field_named_by_an_input_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$input.k", {"v": "a"}, 20)

test_a_sum_of_a_field_named_by_an_input_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$input.k", {"v": "a"}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_an_input_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$input.k", {"v": "a"}, 20)

test_every_distinct_of_a_field_named_by_an_input_key_as_text_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$input.k", {"v": "a"}, 20)

test_a_count_of_a_field_named_by_an_input_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$input.k", {}, 20)

test_a_sum_of_a_field_named_by_an_input_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$input.k", {}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_an_input_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$input.k", {}, 20)

test_every_distinct_of_a_field_named_by_an_input_key_when_missing_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$input.k", {}, 20)

test_a_count_of_a_field_named_by_an_input_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$input.k", {"v": null}, 20)

test_a_sum_of_a_field_named_by_an_input_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$input.k", {"v": null}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_an_input_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$input.k", {"v": null}, 20)

test_every_distinct_of_a_field_named_by_an_input_key_when_null_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$input.k", {"v": null}, 20)

test_a_count_of_a_field_named_by_an_input_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$input.k", {"v": 3}, 20)

test_a_sum_of_a_field_named_by_an_input_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$input.k", {"v": 3}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_an_input_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$input.k", {"v": 3}, 20)

test_every_distinct_of_a_field_named_by_an_input_key_as_a_number_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$input.k", {"v": 3}, 20)

test_a_count_of_a_field_named_by_an_input_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("count", "m", "m", "$input.k", {"v": ["a"]}, 20)

test_a_sum_of_a_field_named_by_an_input_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("sum", "m", "m", "$input.k", {"v": ["a"]}, 20)

test_a_count_or_sum_of_distinct_of_a_field_named_by_an_input_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("distinct", "m", "m", "$input.k", {"v": ["a"]}, 20)

test_every_distinct_of_a_field_named_by_an_input_key_as_a_list_has_the_verdict_and_cause_of_the_dot_path if _ft_agrees("every", "m", "m", "$input.k", {"v": ["a"]}, 20)

_ft_commits := [
	{"v": [{"sha": 1}]},
	{"v": [{"sha": 1}, {"sha": 2}]},
	{"v": [{"sha": 1}, {"sha": 1}]},
	{"v": []},
	{},
	{"v": null},
	{"v": {"sha": 1}},
	{"v": 3},
	{"v": [{"sha": 1}, {}]},
	{"v": [{"sha": null}]},
	{"v": [{"sha": "x"}]},
]

_ft_pr(state, stored, shape) := object.union({"state": state}, {stored: shape.v | "v" in object.keys(shape)})

_ft_pr_sets(stored) := array.concat([[[], []], [[_ft_pr("open", stored, {"v": [{"sha": 9}]})], []]], [s |
	some shape in _ft_commits
	m := _ft_pr("merged", stored, shape)
	o := _ft_pr("open", stored, {"v": [{"sha": 9}]})
	k := _ft_pr("merged", stored, {"v": [{"sha": 1}]})
	some s in [[[m, o], [m]], [[o, k, m, o, k], [k, m, k]]]
])

_ft_pr_builds(stored) := [{"id": concat("", ["b", format_int(i, 10)]), "prs": s[0], "merged": s[1]} | some i, s in _ft_pr_sets(stored)]

_ft_along_checks(field, group) := object.union(
	{concat("", [f[0], t[0], "_kept"]): concat("", [f[1], field, ".sha", t[1], ` of prs whose state is "merged" is 1`]) | some f in _ft_fronts[group]; some t in _ft_thats},
	{concat("", [f[0], t[0], "_dotted"]): concat("", [f[1], "merged.", field, ".sha", t[1], " is 1"]) | some f in _ft_fronts[group]; some t in _ft_thats},
)

_ft_along_twins(group) := [[concat("", [f[0], t[0], "_kept"]), concat("", [f[0], t[0], "_dotted"])] | some f in _ft_fronts[group]; some t in _ft_thats]

_ft_along_report(field, stored, group) := ergo.report(
	{"builds": _ft_pr_builds(stored)}, {
		"ergo_spec": ergo._spec,
		"subjects": {"build": {"from": "builds", "identified_by": "id"}},
		"requirements": {"r": {"subject": "build", "checks": _ft_along_checks(field, group)}},
	},
	{},
)

_ft_along_agrees(group, field, stored) if {
	report := _ft_along_report(field, stored, group)
	twins := _ft_along_twins(group)
	[r | some r in report.results; r.check == "$well_formed"; r.passed != true] == []
	[[b.id, t] | some b in _ft_pr_builds(stored); some t in twins; _ft_unlike(_ft_verdicts(report, b.id, t[0]), _ft_verdicts(report, b.id, t[1]), false)] == []
	count([t | some b in _ft_pr_builds(stored); some t in twins; count(_ft_verdicts(report, b.id, t[0])) == 1; count(_ft_verdicts(report, b.id, t[1])) == 1]) == 24 * count(twins)
}

test_each_report_of_the_list_along_differential_tests_compares_twenty_four_builds_on_ten_twins_in_four_groups if {
	count(_ft_pr_sets("c")) == 24
	[count(_ft_along_twins(g)) | some g in ["count", "sum", "distinct", "every"]] == [2, 2, 4, 2]
}

test_a_count_of_a_list_along_a_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("count", "c", "c")

test_a_sum_of_a_list_along_a_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("sum", "c", "c")

test_a_count_or_sum_of_distinct_of_a_list_along_a_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("distinct", "c", "c")

test_every_distinct_of_a_list_along_a_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("every", "c", "c")

test_a_count_of_a_list_along_a_quoted_dollar_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("count", `"$c"`, "$c")

test_a_sum_of_a_list_along_a_quoted_dollar_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("sum", `"$c"`, "$c")

test_a_count_or_sum_of_distinct_of_a_list_along_a_quoted_dollar_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("distinct", `"$c"`, "$c")

test_every_distinct_of_a_list_along_a_quoted_dollar_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path if _ft_along_agrees("every", `"$c"`, "$c")

test_a_tally_row_missing_on_the_field_side_is_a_difference_even_when_the_cause_is_free if _ft_unlike([], [[true, "satisfied"]], true)

test_a_tally_twin_row_missing_is_a_difference_even_when_the_cause_is_free if _ft_unlike([[true, "satisfied"]], [], true)

test_tally_twin_rows_with_other_verdicts_are_a_difference_even_when_the_cause_is_free if _ft_unlike([[true, "satisfied"]], [[false, "value"]], true)

test_tally_twin_rows_with_other_causes_are_a_difference_unless_the_cause_is_free if {
	_ft_unlike([[false, "unusable"]], [[false, "null"]], false)
	not _ft_unlike([[false, "unusable"]], [[false, "null"]], true)
}
