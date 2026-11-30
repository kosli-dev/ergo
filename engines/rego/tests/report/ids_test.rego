package ergo_test

import data.ergo
import rego.v1

_form_id(from, form, entry) := id if {
	resolved := ergo._resolved_subjects with data.ergo_subjects as {"d": {"from": from, "identified_by": {"form": form}}}
	id := ergo._entry_subject_ref(entry, {"subject": "d"}, form).id with data.ergo_resolved as resolved
}

_resolved_with_id(id) := r if {
	r := ergo._resolved_subjects with data.ergo_subjects as {"d": {"from": ["ds"], "identified_by": id}}
}

test_the_id_form_is_worked_out_once_per_subject_and_is_empty_for_a_path if {
	ergo._id_form_of({"subject": "d"}) == "" with data.ergo_resolved as _resolved_with_id(["id"])
	every form in ["location", "position", "value"] {
		ergo._id_form_of({"subject": "d"}) == form with data.ergo_resolved as _resolved_with_id({"form": form})
	}
}

test_an_entry_of_a_subject_with_no_id_form_reads_its_id_path if {
	entry := {"subject": {"id": "x"}, "at": "/ds/0", "i": 0}
	ref := ergo._entry_subject_ref(entry, {"subject": "d"}, "") with data.ergo_resolved as _resolved_with_id(["id"])
	ref == {"type": "d", "id": "x"}
}

test_a_keyed_entry_keeps_its_key_as_id_even_with_an_id_form if {
	entry := {"subject": {}, "at": "/ds/k", "key": "k"}
	ref := ergo._entry_subject_ref(entry, {"subject": "d"}, "position") with data.ergo_resolved as _resolved_with_id({"form": "position"})
	ref == {"type": "d", "id": "k"}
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

test_its_position_counts_a_list_the_line_starts_at_before_any_name_unless_the_line_writes_its_position if {
	_form_id(["tests"], "position", {"subject": 1, "at": "/0/tests/1", "c": [0, "tests", 1]}) == [1, 2]
	_form_id([1, "tests"], "position", {"subject": 3, "at": "/1/tests/0", "c": [1, "tests", 0]}) == 1
}

test_its_value_is_the_subject_only_when_it_is_text_a_number_or_true_or_false if {
	every subj in ["MIT", 3, 0, true, false, ""] {
		_form_id(["ds"], "value", {"subject": subj, "at": "/ds/0", "i": 0}) == subj
	}
	every subj in [{"a": 1}, {}, [1], [], null] {
		_form_id(["ds"], "value", {"subject": subj, "at": "/ds/0", "i": 0}) == null
	}
}
