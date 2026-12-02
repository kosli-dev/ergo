package ergo_test

import data.ergo
import rego.v1

two_checks_req := {"subject": "s", "require": "some", "checks": {
	"a": ".a exists",
	"b": "b exists",
}}

passing_row := {"passed": true, "cause": "satisfied"}

evaluation_with(rows, matching, scope_readable) := {
	"well_formed": passing_row,
	"unique_ids": [passing_row],
	"unique_ancestor_ids": [],
	"min_subjects": [passing_row],
	"scope_readable": scope_readable,
	"rows_complete": ergo._rows_complete(rows, matching, two_checks_req),
	"subject_rows": rows,
	"matching": count(matching),
}

test_a_subject_missing_a_check_row_does_not_count_as_passing if {
	ergo._holds(two_checks_req, evaluation_with([[passing_row, passing_row]], [{"subject": {}}], true))
	not ergo._holds(two_checks_req, evaluation_with([[passing_row]], [{"subject": {}}], true))
}

test_a_subject_in_scope_without_rows_does_not_let_some_pass_on_nothing if {
	ergo._holds(two_checks_req, evaluation_with([], [], true))
	not ergo._holds(two_checks_req, evaluation_with([], [{"subject": {}}], true))
}

test_a_subject_without_an_applies_row_leaves_the_scope_unknown if {
	subjects := {"s": {"from": ["items"], "applies_to": {"f": {"op": "present", "path": ["a"]}}}}
	resolved := ergo._resolved_subjects with data.ergo_subjects as subjects
	ergo._scope_readable([{"subject": {}}, {"subject": {}}], [passing_row, passing_row], two_checks_req) with data.ergo_subjects as subjects with data.ergo_resolved as resolved
	not ergo._scope_readable([{"subject": {}}, {"subject": {}}], [passing_row], two_checks_req) with data.ergo_subjects as subjects with data.ergo_resolved as resolved
	not ergo._scope_readable([{"subject": {}}], [{"passed": false, "cause": "absent"}], two_checks_req) with data.ergo_subjects as subjects with data.ergo_resolved as resolved
}

test_message_of_a_row_writes_every_line_separator_of_a_name_as_an_escape if {
	every sep, esc in {"\u2028": "\\u2028", "\u2029": "\\u2029", "\u0085": "\\u0085"} {
		ergo._m_row_one_line({"message": concat("", ["a", sep, "b"])}).message == concat("", ["a", esc, "b"])
	}
}

test_message_of_a_row_without_a_line_separator_is_the_same_row if {
	row := {"message": "a is 1", "passed": false}
	ergo._m_row_one_line(row) == row
	ergo._m_row_one_line({"passed": true}) == {"passed": true}
}

test_a_model_check_with_an_inputs_list_echoes_each_path_in_its_row_inputs if {
	check := {"op": "present", "path": ["x"], "inputs": [["y"], ["x"]]}
	[i.name | some i in ergo._check_inputs({"x": 1, "y": 2}, check)] == ["y", "x"]
}

test_a_model_check_with_an_inputs_list_does_not_echo_an_entry_that_is_not_a_path if {
	check := {"op": "present", "path": ["x"], "inputs": [{"z": 1}, ["x"]]}
	[i.name | some i in ergo._check_inputs({"x": 1}, check)] == ["x"]
}

test_a_ref_that_is_not_a_path_in_the_input_or_the_params_has_no_location if {
	ergo._ref_entries_in({["x"]}, {}) == [{"name": "<invalid ref>", "value": null, "locations": [], "outcome": "absent"}]
}

test_message_of_a_row_writes_line_separators_as_escapes_at_every_level_of_its_failures if {
	leaf := {"message": "c d"}
	inner := {"message": "b c", "failures": [leaf]}
	entry := {"message": "a b", "failures": [inner]}
	row := ergo._m_row_one_line({"message": "x y", "failures": [entry]})
	row.message == "x\\u2028y"
	row.failures[0].message == "a\\u2028b"
	row.failures[0].failures[0].message == "b\\u2028c"
	row.failures[0].failures[0].failures[0].message == "c\\u2028d"
}

test_a_list_compare_whose_right_side_is_the_ref_itself_finds_a_ref_of_the_wrong_kind_unusable if {
	node := {"op": "compare", "cmp": "in", "left": ["s"], "right": ["$$params", "l"]}
	ergo._ref_node_unfit(node, ["$$params", "l"], "a")
	ergo._ref_node_unfit(node, ["$$params", "l"], null)
	not ergo._ref_node_unfit(node, ["$$params", "l"], ["a"])
	not ergo._ref_node_unfit(node, ["$$params", "m"], "a")
}

test_a_row_that_fails_as_ambiguous_gets_its_unusable_inputs_marked_like_one_that_fails_as_unusable if {
	every cause in ["unusable", "not_an_object", "ambiguous"] {
		ergo._m_marked_cause(cause)
	}
	not ergo._m_marked_cause("absent")
	not ergo._m_marked_cause("null")
}

test_a_check_with_no_written_policy_to_read_has_no_written_form if {
	ergo._written_check({"req": "r", "name": "c"}) == null
}

test_a_side_of_is_ignoring_case_read_from_a_ref_needs_text_whatever_the_comparison if {
	ergo._ref_side_kind({"op": "compare", "cmp": "eq", "left": ["x"], "right": {"ref": ["$$params", "v"]}, "ignoring": "case"}) == "text"
	ergo._ref_side_kind({"op": "compare", "cmp": "ne", "left": ["x"], "right": {"ref": ["$$params", "v"]}, "ignoring": "surrounding spaces"}) == "text"
}

test_a_list_after_is_in_ignoring_case_that_holds_an_item_that_isnt_text_has_the_outcome_unusable_in_refs if {
	r := ["$$params[]", "l"]
	c := {"op": "in", "path": ["x"], "values": {"ref": r}, "ignoring": "case"}
	ergo._ref_use(c, r) == "unusable" with data.ergo_params as {"l": ["a", 3]}
	ergo._ref_use(c, r) == "unusable" with data.ergo_params as {"l": ["a", null]}
	ergo._ref_use(c, r) == "unusable" with data.ergo_params as {"l": [null]}
	ergo._ref_use(c, r) == "usable" with data.ergo_params as {"l": ["a"]}
	ergo._ref_use(c, r) == "usable" with data.ergo_params as {"l": []}
	ergo._ref_use(object.union(c, {"op": "not_in"}), r) == "unusable" with data.ergo_params as {"l": [1, 2]}
	ergo._ref_use(object.remove(c, ["ignoring"]), r) == "usable" with data.ergo_params as {"l": ["a", null]}
	every_c := {"op": "every", "path": ["xs", "v"], "check": c, "whose": [], "if_any": false}
	ergo._ref_use(every_c, r) == "unusable" with data.ergo_params as {"l": ["a", null]}
	w := ["$$input[]", "ok"]
	walked := {"op": "in", "path": ["x"], "values": {"ref": w}, "ignoring": "case"}
	ergo._ref_use(walked, w) == "unusable" with data.ergo_document as [{"ok": ["a"]}, {"ok": ["b", 3]}]
	ergo._ref_use(walked, w) == "usable" with data.ergo_document as [{"ok": ["a"]}, {"ok": ["b"]}]
}

test_a_walked_list_after_is_in_ignoring_case_that_holds_a_null_item_has_the_outcome_unusable_in_refs if {
	w := ["$$input[]", "ok"]
	walked := {"op": "in", "path": ["x"], "values": {"ref": w}, "ignoring": "case"}
	ergo._ref_use(walked, w) == "unusable" with data.ergo_document as [{"ok": ["a"]}, {"ok": ["b", null]}]
	ergo._ref_use(walked, w) == "absent" with data.ergo_document as [{"ok": ["a"]}, {}]
	ergo._ref_use(walked, w) == "null" with data.ergo_document as [{"ok": ["a"]}, {"ok": null}]
	ergo._ref_use(object.remove(walked, ["ignoring"]), w) == "null" with data.ergo_document as [{"ok": ["a"]}, {"ok": ["b", null]}]
}

test_an_item_that_is_missing_or_unusable_is_unread_and_a_text_item_is_read if {
	ergo._rwalk_item_unread({"v": ergo._absent})
	ergo._rwalk_item_unread({"v": ergo._unusable_mark})
	ergo._rwalk_item_unread({"v": null, "iv": {"a": 1}})
	not ergo._rwalk_item_unread({"v": "a"})
	not ergo._rwalk_item_unread({"v": null, "iv": 1})
}

test_a_key_the_field_in_front_of_a_list_reads_from_the_subject_is_a_key_field_of_the_check if {
	ergo._key_fields(ergo._s_model(ergo._sentence(`every m named by key of tests whose kind is "unit" is 1`).assertions[0])) == ["key"]
	ergo._key_fields(ergo._s_model(ergo._sentence(`every m named by $params.k of tests whose kind is "unit" is 1`).assertions[0])) == []
}

test_the_inputs_of_a_field_in_front_of_a_list_with_a_key_from_the_subject_are_sorted_by_name if {
	check := ergo._s_model(ergo._sentence(`every m named by key of tests whose kind is "unit" is 1`).assertions[0])
	inputs := ergo._with_key_fields({"key": "a"}, check, [{"name": "m named by key of tests", "value": [], "locations": []}, {"name": "tests[]", "value": [], "locations": []}])
	[i.name | some i in inputs] == ["key", "m named by key of tests", "tests[]"]
}
