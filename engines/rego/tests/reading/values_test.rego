package ergo_test

import data.ergo
import rego.v1

test_ergos_absent_marker_is_something_only_an_input_that_fails_closed_can_hold if {
	req := lookalike_req("items", {"m": "o does not exist"})
	rep := report({"items": [{"id": 1, "o": ergo._absent}]}, req)
	[[r.check, r.passed, r.cause] | some r in rep.results; r.check in {"$min_subjects", "m"}] == [["$min_subjects", false, "unusable"], ["m", false, "unusable"]]
	from_params := report({"items": [{"id": 1}]}, req) with data.params as {"x": ergo._absent}
	[[r.check, r.passed, r.cause] | some r in from_params.results; r.check in {"$min_subjects", "m"}] == [["$min_subjects", false, "unusable"], ["m", false, "unusable"]]
}

test_a_pointer_reads_into_a_list_a_name_holds_and_stops_where_the_read_stopped if {
	ergo._pointer("/x", [10, 20], [1]) == "/x/1"
	ergo._pointer("/x", [10], [3]) == "/x"
	ergo._pointer("/x", 5, ["a"]) == "/x"
	ergo._pointer("/x", 5, []) == "/x"
	ergo._pointer("", {"a": [{"b": 1}]}, ["a", 0, "c"]) == "/a/0"
}

test_a_read_that_starts_at_a_name_nothing_holds_has_no_location_and_never_leaves_the_report if {
	ergo._path_input({}, ["$nope", "a"]) == {"name": "$nope.a", "value": null, "locations": [], "ergo/outcome": "absent"}
	ergo._locations_of({}, ["$nope", "a"]) == []
	ergo._unread_at({}, {"path": ["$nope", "a"]}, {}) == {}
	ergo._fail_locations({"path": ["$nope", "a"]}) == []
}

test_two_reads_of_the_same_value_merge_into_one_input_with_the_worst_outcome if {
	usable := {"name": "m", "value": [], "locations": []}
	unusable := {"name": "m", "value": [], "locations": [], "ergo/outcome": "unusable"}
	absent := {"name": "m", "value": [], "locations": [], "ergo/outcome": "absent"}
	ergo._merged_inputs([usable, unusable]) == [unusable]
	ergo._merged_inputs([unusable, usable]) == [unusable]
	ergo._merged_inputs([absent, unusable, usable]) == [unusable]
	ergo._merged_inputs([usable, usable]) == [usable]
	other := {"name": "m", "value": [], "locations": ["/m"], "ergo/outcome": "absent"}
	ergo._merged_inputs([other, unusable]) == [unusable, other]
	said := {"name": "m", "value": [], "locations": [], "ergo/outcome": "usable"}
	ergo._merged_inputs([said, usable]) == [said]
	ergo._merged_inputs([said, unusable]) == [unusable]
	worked := {"name": "count of m", "value": 0, "locations": [], "ergo/worked": true}
	ergo._merged_inputs([worked, worked, unusable]) == [worked, unusable]
}

_form_id(from, form, entry) := id if {
	resolved := ergo._resolved_subjects with data.ergo_subjects as {"d": {"from": from, "identified_by": {"form": form}}}
	id := ergo._entry_ref_of(entry, {"subject": "d"}).id with data.ergo_resolved as resolved
}

test_its_location_is_the_place_of_the_entry_whatever_the_subject_is if {
	every subj in [{"id": 1}, null, [1], "a"] {
		_form_id(["ds"], "location", {"subject": subj, "at": "/ds/1", "i": 1}) == "/ds/1"
	}
	_form_id([], "location", {"subject": {}, "at": ""}) == ""
}

test_its_location_takes_the_first_copy_of_a_parent_in_place_of_its_placeholder if {
	entry := {"subject": {}, "at": "~p/commits/0", "c": ["commits", 0]}
	_form_id(["commits"], "location", entry) == "/prs/2/commits/0" with input as {"ergo/names": {"$at": {"doc": "~p", "firsts": {"~p": "/prs/2"}}}}
}

test_its_position_is_its_one_part_or_the_list_of_its_parts_and_a_null_item_has_one if {
	_form_id(["ds"], "position", {"subject": null, "at": "/ds/2", "i": 2}) == 3
	_form_id(["builds", "tests"], "position", {"subject": {}, "at": "/builds/0/tests/1", "c": ["builds", 0, "tests", 1]}) == [1, 2]
	_form_id(["builds", 0, "tests"], "position", {"subject": {}, "at": "/builds/0/tests/1", "c": ["builds", 0, "tests", 1]}) == 2
	_form_id(["builds", "tags"], "position", {"subject": "c", "at": "/builds/1/tags", "c": ["builds", 1, "tags"]}) == 2
	_form_id(["records", "evidence"], "position", {"subject": {}, "at": "/records/0/evidence/sign-off", "c": ["records", 0, "evidence", "sign-off"]}) == [1, "sign-off"]
	_form_id([], "position", {"subject": {}, "at": ""}) == []
	_form_id([0], "position", {"subject": {}, "at": "/0"}) == []
}

test_its_value_is_the_subject_only_when_it_is_text_a_number_or_true_or_false if {
	every subj in ["MIT", 3, 0, true, false, ""] {
		_form_id(["ds"], "value", {"subject": subj, "at": "/ds/0", "i": 0}) == subj
	}
	every subj in [{"a": 1}, {}, [1], [], null] {
		_form_id(["ds"], "value", {"subject": subj, "at": "/ds/0", "i": 0}) == null
	}
}
