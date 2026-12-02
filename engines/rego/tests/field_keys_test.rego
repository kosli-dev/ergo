package ergo_test

import data.ergo

_fk_keys := ["key", "$params.k", "$input.k"]

_fk_values := [{"v": "a"}, {}, {"v": null}, {"v": 3}, {"v": ["a"]}]

_fk_shapes := [
	{"m": {"a": 1}},
	{"m": {"a": 2}},
	{"m": {"a": "x"}},
	{"m": {}},
	{},
	{"m": null},
	{"m": 3},
	{"m": {"a": 1, "n": {"a": 2}}},
	{"m": {"a": 1, "n": {"a": 1}}},
]

_fk_other := {"kind": "e2e", "m": {"a": 9}}

_fk_ok := {"kind": "unit", "m": {"a": 1}}

_fk_sets := array.concat([[[], []], [[_fk_other], []]], [s |
	some shape in _fk_shapes
	u := object.union({"kind": "unit"}, shape)
	some s in [[[u, _fk_other], [u]], [[_fk_other, _fk_ok, u, _fk_other, _fk_ok], [_fk_ok, u, _fk_ok]]]
])

_fk_builds(key, value) := [object.union({"id": concat("", ["b", format_int(i, 10)]), "tests": s[0], "units": s[1]}, _fk_subject_key(key, value)) | some i, s in _fk_sets]

_fk_subject_key("key", value) := {"key": value.v} if "v" in object.keys(value)

else := {}

_fk_input(key, value) := object.union({"builds": _fk_builds(key, value)}, {"k": value.v | key == "$input.k"; "v" in object.keys(value)})

_fk_params(key, value) := {"k": value.v | key == "$params.k"; "v" in object.keys(value)}

_fk_checks(q, if_any, key) := {
	"kept": concat("", [q, " m named by ", key, ` of tests whose kind is "unit"`, if_any, " is 1"]),
	"dotted": concat("", [q, " units.m named by ", key, if_any, " is 1"]),
	"line": {"for": concat("", [q, ` tests whose kind is "unit"`, if_any, " as t"]), "assert": concat("", ["t.m named by ", key, " is 1"])},
	"that_kept": concat("", [q, " m named by ", key, ` that is not 2 of tests whose kind is "unit"`, if_any, " is 1"]),
	"that_dotted": concat("", [q, " units.m named by ", key, " that is not 2", if_any, " is 1"]),
	"right_kept": concat("", [q, " m that is not n named by ", key, ` of tests whose kind is "unit"`, if_any, " is 1"]),
	"right_dotted": concat("", [q, " units.m that is not n named by ", key, if_any, " is 1"]),
}

_fk_twins := [["kept", "dotted"], ["kept", "line"], ["that_kept", "that_dotted"], ["right_kept", "right_dotted"]]

_fk_report(key, value, q) := ergo.report(
	_fk_input(key, value), {
		"ergo_spec": ergo._spec,
		"subjects": {"build": {"from": "builds", "identified_by": "id"}},
		"requirements": {"r": {"subject": "build", "checks": _fk_checks(q[0], q[1], key)}},
	},
	_fk_params(key, value),
)

_fk_verdicts(report, id, check) := [[r.passed, r.cause] | some r in report.results; r.subject.id == id; r.check == check]

_fk_differences(key, value, q) := array.concat(
	[[key, value, q, "written wrong"] | some r in report.results; r.check == "$well_formed"; r.passed != true],
	[[key, value, q, b.id, t, _fk_verdicts(report, b.id, t[0]), _fk_verdicts(report, b.id, t[1])] |
		some b in _fk_builds(key, value)
		some t in _fk_twins
		_fk_unlike(_fk_verdicts(report, b.id, t[0]), _fk_verdicts(report, b.id, t[1]), _fk_cause_free(key, value, b, t[1]))
	],
) if report := _fk_report(key, value, q)

default _fk_cause_free(_, _, _, _) := false

_fk_cause_free(_, value, b, _) if {
	value != {"v": "a"}
	some u in b.units
	not is_object(object.get(u, "m", null))
}

_fk_cause_free(key, value, _, twin) if {
	value != {"v": "a"}
	startswith(key, "$")
	endswith(twin, "dotted")
}

_fk_unlike([], _, _)

_fk_unlike([a], [b], _) if a[0] != b[0]

_fk_unlike(a, b, false) if a != b

test_a_named_by_key_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path_and_the_for_line if {
	every key in _fk_keys {
		every value in _fk_values {
			every q in [["every", ""], ["every", ", if any,"], ["some", ""]] {
				_fk_differences(key, value, q) == []
			}
		}
	}
}
