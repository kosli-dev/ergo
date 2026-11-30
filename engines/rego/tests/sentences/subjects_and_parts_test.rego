package ergo_test

import data.ergo
import rego.v1

test_a_from_condition_that_cannot_be_turned_back_into_text_is_written_wrong_and_never_dropped if {
	read := ergo._s_from_read("x", {"path": {"steps": ["xs"]}, "where": [{"nonsense": true, "phrase": {"op": "is", "value": 1}}]}, {"x": {"from": "xs"}}, {"parts": {}, "descend": {}, "narrow": {}})
	"whose: a condition can't be read" in read.problems
}

test_a_subject_that_narrows_a_child_descends_from_the_childs_parent if {
	parts := ergo._p_parts({
		"art": {"from": "arts"},
		"b": {"from": "art.bs"},
		"nb": {"from": "b whose x exists"},
		"nnb": {"from": "nb whose y exists"},
		"c": {"from": "nnb.cs"},
		"na": {"from": "art whose z exists"},
	})
	parts.descend == {"b": "art", "nb": "art", "nnb": "art", "c": "nnb"}
}

test_every_member_of_a_subjects_name_is_a_child_and_never_narrows_it if {
	fl := {"every": true, "member": true, "path": {"steps": ["rec"]}}
	subjects := {"rec": {"from": "records"}, "m": {"from": "every member of rec"}}
	ergo._s_descends("m", fl, subjects)
	not ergo._s_narrows("m", fl, subjects)
	ergo._s_every_unsupported("m", fl, subjects) == set()
}

test_member_of_goes_after_every_and_never_with_distinct if {
	ergo._s_every_unsupported("a", {"member": true, "path": {"steps": ["x"]}}, {}) == {`on a from line, member of goes after every, like "every member of record.evidence"`}
	ergo._s_every_unsupported("b", {"every": true, "distinct": true, "member": true, "path": {"steps": ["x"]}}, {}) == {"distinct can't go with every member of"}
}

test_distinct_member_of_without_every_says_each_of_its_three_problems if {
	ergo._s_every_unsupported("a", {"distinct": true, "member": true, "path": {"steps": ["x"]}}, {}) == {
		"distinct can't go with every member of",
		`on a from line, distinct goes after every, like "every distinct sbom.components"`,
		`on a from line, member of goes after every, like "every member of record.evidence"`,
	}
}

_id_problems(from, id) := ergo._s_field_problems("d", {"from": from, "identified_by": id}, "identified_by", {"d": {"identified_by": ergo._s_id_read(id)}}, {"d": ergo._from_line(from)})

test_its_position_on_a_from_line_that_can_never_read_a_list_is_written_wrong if {
	every from in ["builds.tests", "$input.ds", "art.pulls", "builds[0].tests", "art named by $params.k"] {
		_id_problems(from, "its position") == ["its position needs a from line that reads a list: write its location"]
	}
}

test_its_position_on_a_from_line_that_can_read_a_list_has_no_problem if {
	every from in ["ds", "$input", "builds[0]", "$input[0]", "first of builds", "every builds.tests", "every member of records.evidence", "every distinct sbom.components whose x exists"] {
		_id_problems(from, "its position") == []
	}
}

test_its_location_and_its_value_need_no_list if {
	every id in ["its location", "its value"] {
		_id_problems("builds.tests", id) == []
	}
}

test_a_form_on_a_keyed_subject_has_only_the_keyed_problem if {
	every id in ["its location", "its position", "its value"] {
		_id_problems("art.suites named by each of $params.names", id) == ["not allowed with named by each of: the key is the id"]
	}
}

test_a_form_is_carried_into_the_compiled_subject if {
	every form in ["location", "position", "value"] {
		ergo._s_id_field({"identified_by": {"form": form}}) == {"identified_by": {"form": form}}
	}
	ergo._s_id_field({"identified_by": {"path": ["id"]}}) == {"identified_by": ["id"]}
}
