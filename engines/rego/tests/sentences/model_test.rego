package ergo_test

import data.ergo
import rego.v1

test_requirements_and_checks_that_are_not_objects_are_left_to_the_other_rules if {
	ergo._s_requirements(null, {}) == null
	ergo._s_requirements({"r": 1}, {}) == {"r": 1}
	ergo._s_requirements({"r": {"checks": []}}, {}) == {"r": {"checks": []}}
	ergo._s_requirements({"r": {"checks": {"d": 1}}}, {}) == {"r": {"checks": {"d": 1}}}
}

test_a_check_is_read_as_a_sentence_only_where_the_policy_wrote_one if {
	not ergo._s_read({"op": "present", "path": ["x"], "expression": "x exists"}, false)
	ergo._s_read({"op": "present", "path": ["x"], "expression": "x exists"}, true)
	ergo._s_sentences({"r": {"checks": ["x exists"]}, "q": 1}, {"r": {"checks": ["x exists"]}, "q": 1}) == set()
	ergo._s_sentences(null, null) == set()
	ergo._s_written_here({}, "applies_to", "f") == false
}

test_a_sentence_that_reads_into_no_check_is_written_wrong_rather_than_run if {
	ergo._s_or_unrunnable(set()) == {"can't be run"}
	ergo._s_or_unrunnable({"x"}) == {"x"}
}

test_every_and_some_read_into_a_walk_with_its_conditions if {
	c := ergo._s_written_check(`every approvers.username whose state is "APPROVED", if any, is in $params.staff`)
	c.op == "every"
	c.path == ["approvers", "username"]
	c.whose == [{"op": "equals", "path": ["state"], "value": "APPROVED"}]
	c.check.op == "in"
	c.if_any == true
}

test_member_of_reads_into_a_walk_a_tally_and_a_for_item_that_say_member if {
	c := ergo._s_written_check(`every member of statuses whose k is 1 is "DONE"`)
	c.op == "every"
	c.path == ["statuses"]
	c.member == true
	t := ergo._s_written_check(`count of member of evidence is 1`)
	t.left == {"count_of": ["evidence"], "whose": [], "text": "count of member of evidence", "member": true}
	ergo._basic_form(t.left) == "count_of"
	f := ergo._s_written_check({"for": "every records as r, every member of r.evidence as e", "assert": "e.status is 1"})
	f.items[1].member == true
	not f.items[0].member
}

test_a_name_as_the_named_by_key_of_a_count_on_the_left_of_a_count_whose_reads_that_name if {
	c := {"cmp": "eq", "left": {"count_of": ["u", {"named_by_field": "artifact"}], "text": "count of u named by artifact", "whose": []}, "op": "compare", "right": {"literal": 1}}
	named := ergo._s_named_cond(c, {"artifact"})
	named.left.count_of == ["u", {"named_by": "artifact"}]
	named.right == {"literal": 1}
}
