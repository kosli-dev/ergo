package ergo_test

import data.ergo
import rego.v1

test_an_every_leaf_compared_with_a_plain_value_reads_no_root if {
	check := {"op": "every", "path": ["xs"], "check": {"op": "compare", "left": ["v"], "cmp": "eq", "right": 1}}
	ergo._leaf_without_roots(check.check)
	ergo._leaf_root_flaw(check, {"xs": [{"v": 1}]}) == ""
}

test_a_right_side_that_is_a_ref_is_the_root_it_reads if {
	ergo._side_root({"right": {"ref": ["$$params", "q"]}}, ["$$params", "q"])
	ergo._side_root({"right": ["$$params", "q"]}, ["$$params", "q"])
}

test_a_left_side_is_a_root_as_much_as_a_right_side if {
	ergo._side_root({"left": ["$$params", "q"], "right": 1}, ["$$params", "q"])
	not ergo._side_root({"left": ["v"], "right": 1}, ["$$params", "q"])
}

test_a_root_before_is_in_ignoring_case_that_isnt_text_is_a_root_no_item_can_pass if {
	p := ["$$params", "k"]
	listed := {"op": "in", "path": p, "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	ergo._root_state({}, listed, p, set()) == "unusable" with data.ergo_params as {"k": 3, "l": ["a"]}
	ergo._m_for_root_text({}, listed, p, "unusable") == "$params.k is 3, which isn't text" with data.ergo_params as {"k": 3, "l": ["a"]}
	ergo._root_state({}, object.union(listed, {"op": "not_in"}), p, set()) == "unusable" with data.ergo_params as {"k": 3, "l": ["a"]}
	ergo._root_state({}, listed, p, set()) == "value" with data.ergo_params as {"k": "a", "l": ["a"]}
	ergo._root_state({}, object.remove(listed, ["ignoring"]), p, set()) == "value" with data.ergo_params as {"k": 3, "l": ["a"]}
}

test_a_root_a_whose_cant_read_stands_in_for_a_value_so_each_item_is_still_read if {
	same := {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["$$params", "p"]}
	ergo._root_stand_in(same) == {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["v"]}
	order := {"op": "compare", "cmp": "gte", "left": ["v"], "right": ["$$params", "min"]}
	ergo._root_stand_in(order) == {"op": "compare", "cmp": "gte", "left": ["v"], "right": {"literal": 0}}
	timed := {"op": "compare_time", "cmp": "gt", "left": ["at"], "right": ["$$params", "t"]}
	ergo._root_stand_in(timed) == {"op": "compare_time", "cmp": "gt", "left": ["at"], "right": {"literal": "1970-01-01T00:00:00Z"}}
	listed := {"op": "in", "path": ["v"], "values": {"ref": ["$$params[]", "l"]}}
	ergo._root_stand_in(listed) == {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["v"]}
}

test_a_root_read_through_a_subject_key_stands_in_for_a_value_so_each_item_is_still_read if {
	every pr in [{"key": "b"}, {"key": 3}, {}] {
		every root in [["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}], ["$$input", "m", {"named_by_field": "\u0003pr\u0003key"}]] {
			ergo._root_stand_in({"op": "compare", "cmp": "eq", "left": ["v"], "right": root}) == {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["v"]} with input as {"ergo/names": {"ergo/subject": pr}}
			ergo._root_stand_in({"op": "compare", "cmp": "gte", "left": ["v"], "right": root}) == {"op": "compare", "cmp": "gte", "left": ["v"], "right": {"literal": 0}} with input as {"ergo/names": {"ergo/subject": pr}}
		}
	}
}

test_a_walk_whose_subject_key_isnt_text_takes_the_worst_cause_beside_a_list_or_a_root_that_cant_be_read if {
	every row in [
		[{"key": true}, ["$$input", "m", {"named_by_field": "\u0003pr\u0003key"}]],
		[{"key": 3, "tests": null}, ["$$input", "m", {"named_by_field": "\u0003pr\u0003key"}]],
		[{"key": "a", "m": [1]}, [`${"alias":"pr","n":0,"of":null,"old":true}`, "m", {"named_by_field": "\u0003pr\u0003key"}]],
	] {
		[pr, root] := row
		check := {"op": "some", "path": ["tests"], "check": {"op": "present", "path": ["x"]}, "if_any": false, "whose": [{"op": "compare", "cmp": "eq", "left": ["v"], "right": root}]}
		ergo._walk_row(check, pr).cause == "unusable" with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_document as {"m": {"a": 1}}
	}
}

test_a_root_read_through_a_null_subject_key_has_no_stand_in_because_each_item_says_the_root_it_cant_read if {
	c := {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}]}
	ergo._root_stand_in(c) == c with input as {"ergo/names": {"ergo/subject": {"key": null}}}
	ergo._walk_keyed({"op": "every", "path": ["tests"], "check": {"op": "present", "path": ["x"]}, "whose": [c]}) with input as {"ergo/names": {"ergo/subject": {"key": null}}}
}

test_a_walk_whose_root_is_read_through_a_subject_key_says_the_root_once_and_then_each_item_it_cant_read if {
	pr := {"key": "b", "tests": [{"v": 1}, {}]}
	every row in [[["$$input", "m", {"named_by_field": "\u0003pr\u0003key"}], "$input.m named by pr.key is missing"], [["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}], "$params.m named by pr.key is missing"]] {
		[root, said] := row
		whose := {"op": "every", "path": ["tests"], "check": {"op": "present", "path": ["x"]}, "if_any": false, "whose": [{"op": "compare", "cmp": "eq", "left": ["v"], "right": root}]}
		that := {"op": "every", "path": ["tests", "v"], "check": {"op": "present", "path": ["x"]}, "if_any": true, "whose": [{"op": "compare", "cmp": "eq", "left": [], "right": root}]}
		every check in [whose, that] {
			r := ergo._walk_row(check, pr) with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_document as {"m": {"a": 1}} with data.ergo_params as {"m": {"a": 1}}
			[x.text | some x in r.root_msgs] == [said, "item 2 of tests: v is missing"]
		}
	}
}

test_a_root_read_through_a_key_the_item_holds_has_no_stand_in_because_each_item_reads_its_own_root if {
	c := {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["$$params", "m", {"named_by_field": "k"}]}
	ergo._root_stand_in(c) == c
}

test_a_root_list_after_is_in_ignoring_case_stands_in_for_text_so_an_item_whose_own_value_isnt_text_is_still_named if {
	listed := {"op": "in", "path": ["v"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	ergo._root_stand_in(listed) == {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["v"], "ignoring": "case"}
	ergo._leaf_cause(ergo._root_stand_in(listed), {"v": 5}) == "unusable"
	field := {"op": "compare", "cmp": "in", "left": ["v"], "right": [`${"alias":"thing","n":0,"of":null,"old":true}`, "ys"], "ignoring": "case"}
	ergo._leaf_cause(ergo._root_stand_in(field), {"v": 5}) == "unusable"
	ergo._root_stand_in(object.union(listed, {"op": "not_in"})) == {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["v"], "ignoring": "case"}
	ergo._leaf_cause(ergo._root_stand_in(object.union(field, {"cmp": "not_in"})), {"v": 5}) == "unusable"
	ergo._root_stand_in(object.union(field, {"cmp": "not_in"})).cmp == "eq"
}

test_a_list_after_is_in_ignoring_case_in_a_one_line_every_is_a_root_read_before_any_item if {
	field := {"op": "compare", "cmp": "in", "left": ["x"], "right": [`${"alias":"","n":-1,"of":null,"old":true}`, "ys"], "ignoring": "case"}
	every_field := {"op": "every", "path": ["xs", "x"], "check": field, "whose": [], "if_any": true}
	ergo._walk_root_flaw(every_field, {"xs": [], "ys": ["a", null]}) == "null"
	ergo._walk_root_flaw(every_field, {"xs": [], "ys": [1, "a"]}) == "unusable"
	ergo._walk_root_flaw(every_field, {"xs": [], "ys": ["a"]}) == ""
	ergo._walk_root_flaw(every_field, {"xs": [], "ys": 3}) == ""
	ergo._walk_root_flaw(every_field, {"xs": []}) == ""
	not ergo._items_judged_alone({"xs": [{"x": 2}], "ys": 3}, every_field)
	not ergo._items_judged_alone({"xs": [{"x": 2}]}, every_field)
	ergo._walk_root_flaw(object.union(object.remove(every_field, ["check"]), {"check": object.remove(field, ["ignoring"])}), {"xs": [], "ys": ["a", null]}) == ""
	ergo._walk_root_msgs(every_field, {"xs": [], "ys": ["a", null]}) == ["item 2 of ys is null"]
	ergo._walk_root_msgs(every_field, {"xs": [], "ys": [1, "a"]}) == ["item 1 of ys is 1, which isn't text"]
	ergo._items_judged_alone({"xs": [], "ys": [3]}, every_field)
	not ergo._items_judged_alone({"xs": [], "ys": ["a"]}, every_field)
	ergo._whose_alone({"xs": [], "ys": [3]}, every_field).check == {"op": "in", "path": ["x"], "values": [""], "ignoring": "case"}
	ergo._whose_alone({"xs": [], "ys": [3]}, object.union(every_field, {"check": {"cmp": "not_in"}})).check == {"op": "in", "path": ["x"], "values": [""], "ignoring": "case"}
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	every_ref := {"op": "every", "path": ["xs", "x"], "check": ref, "whose": [], "if_any": true}
	ergo._walk_root_flaw(every_ref, {"xs": []}) == "null" with data.ergo_params as {"l": [null]}
	ergo._walk_root_msgs(every_ref, {"xs": []}) == ["item 1 of $params.l is null"] with data.ergo_params as {"l": [null]}
}

test_a_part_root_after_any_list_phrase_stands_in_for_a_value_so_each_item_is_still_read if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	every cmp in ["in", "not_in", "includes", "excludes"] {
		ergo._root_stand_in({"op": "compare", "cmp": cmp, "left": ["v"], "right": part}) == {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["v"]}
	}
	every cmp in ["matches_any", "not_matches_any", "includes_all", "excludes_all", "includes_some", "not_includes_all"] {
		c := {"op": "compare", "cmp": cmp, "left": ["v"], "right": part}
		ergo._root_stand_in(c) != c
	}
}

test_a_root_stand_in_after_a_phrase_that_needs_a_list_still_fails_an_item_that_isnt_one if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	ref := {"ref": ["$$params[]", "cs", "name"]}
	conds := array.concat(
		[{"op": op, "path": ["tags"], "values": ref} | some op in ["includes", "excludes", "includes_some", "not_includes_all"]],
		[{"op": "compare", "cmp": cmp, "left": ["tags"], "right": part} | some cmp in ["includes_all", "excludes_all", "includes_some", "not_includes_all"]],
	)
	every c in conds {
		[ergo._row_cause(ergo._root_stand_in(c), item, "") | some item in [{"tags": "a"}, {"tags": 3}, {"tags": {}}, {}, {"tags": null}]] == ["unusable", "unusable", "unusable", "absent", "null"]
		every tags in [[], ["a"], [1, "a"], [null]] {
			ergo._row_cause(ergo._root_stand_in(c), {"tags": tags}, "") in {"satisfied", "value"}
		}
	}
}

test_a_root_stand_in_after_a_pattern_phrase_still_fails_an_item_that_isnt_text if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	ref := {"ref": ["$$params[]", "cs", "name"]}
	conds := array.concat(
		[{"op": op, "path": ["v"], "patterns": ref} | some op in ["matches_any", "not_matches_any"]],
		[{"op": "compare", "cmp": cmp, "left": ["v"], "right": part} | some cmp in ["matches_any", "not_matches_any"]],
	)
	every c in conds {
		[ergo._row_cause(ergo._root_stand_in(c), item, "") | some item in [{"v": 3}, {"v": [1]}, {"v": {}}, {}, {"v": null}]] == ["unusable", "unusable", "unusable", "absent", "null"]
		ergo._row_cause(ergo._root_stand_in(c), {"v": "s"}, "") in {"satisfied", "value"}
	}
}

test_a_root_on_the_left_of_a_list_phrase_has_no_stand_in_so_the_item_is_still_read_as_a_list if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	every cmp in ["not_in", "matches_any", "not_matches_any", "includes_all", "excludes_all", "includes_some", "not_includes_all"] {
		c := {"op": "compare", "cmp": cmp, "left": part, "right": ["f"]}
		ergo._root_stand_in(c) == c
	}
}

test_a_root_a_whose_cant_read_has_no_stand_in_after_a_key_or_a_phrase_b9_leaves_out if {
	keyed := {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["$$params", "m", {"ref": ["$$params", "k"]}]}
	ergo._root_stand_in(keyed) == keyed
	starts := {"op": "compare", "cmp": "starts_with", "left": ["v"], "right": ["$$params", "p"]}
	ergo._root_stand_in(starts) == starts
	includes := {"op": "includes", "path": ["tags"], "value": {"ref": ["$$params", "t"]}}
	ergo._root_stand_in(includes) == includes
}

test_a_root_list_after_is_in_ignoring_case_fails_with_the_worst_cause_of_its_items_and_names_each if {
	ref := {"op": "in", "path": ["v"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	p := ["$$params[]", "l"]
	ergo._root_state({"v": "a"}, ref, p, set()) == "unusable" with data.ergo_params as {"l": ["a", 3]}
	ergo._root_state({"v": "a"}, ref, p, set()) == "null" with data.ergo_params as {"l": ["a", null]}
	ergo._root_state({"v": "a"}, ref, p, set()) == "value" with data.ergo_params as {"l": ["a"]}
	ergo._m_for_root_text({"v": "a"}, ref, p, "unusable") == "item 2 of $params.l is 3, which isn't text" with data.ergo_params as {"l": ["a", 3]}
	ergo._m_for_root_text({"v": "a"}, ref, p, "null") == "item 2 of $params.l is null" with data.ergo_params as {"l": ["a", null]}
}

test_a_row_whose_items_fail_only_on_a_root_beside_a_list_after_is_in_ignoring_case_says_the_roots_and_no_item if {
	c := {"op": "in", "path": ["$$params", "k"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	check := {"op": "every", "path": ["xs"], "whose": [c], "check": {"op": "present", "path": ["x"]}, "if_any": true}
	r := ergo._walk_row(check, {"xs": [{"v": "a"}]}) with data.ergo_params as {"l": ["a", null]} with input as {}
	r.cause == "absent"
	[m.text | some m in r.root_msgs] == ["$params.k is missing", "item 2 of $params.l is null"]
	not "other_roots" in object.keys(r)
	ok := ergo._walk_row(check, {"xs": [{"v": "a"}]}) with data.ergo_params as {"l": ["a"]} with input as {}
	[m.text | some m in ok.root_msgs] == ["$params.k is missing"]
}

test_a_walked_list_after_is_in_ignoring_case_takes_the_worst_cause_of_its_values_as_a_walked_root if {
	ref := {"op": "in", "path": ["v"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	ergo._walked_root_states(ref) == {"unusable"} with data.ergo_document as {"cs": [{"name": 3}]} with input as {}
	ergo._walked_root_states(ref) == {"unusable", "null"} with data.ergo_document as {"cs": [{"name": null}, {"name": true}]} with input as {}
	ergo._walked_root_states(ref) == set() with data.ergo_document as {"cs": [{"name": "a"}]} with input as {}
	ergo._walked_root_states(object.remove(ref, ["ignoring"])) == set() with data.ergo_document as {"cs": [{"name": 3}]} with input as {}
}

test_a_walked_root_is_judged_for_the_words_at_its_own_condition_so_each_row_walks_the_check_once if {
	ref := {"op": "in", "path": ["v"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	p := ["$$input[]", "cs", "name"]
	ergo._walked_root_states_at(ref, p) == {"unusable"} with data.ergo_document as {"cs": [{"name": 3}]} with input as {}
	ergo._walked_root_states_at(object.remove(ref, ["ignoring"]), p) == set() with data.ergo_document as {"cs": [{"name": 3}]} with input as {}
	ergo._walked_root_states_at(ref, p) == {"absent"} with data.ergo_document as {"cs": [{"name": null}, {}]} with input as {}
}

test_a_walked_part_list_after_is_in_ignoring_case_is_a_root_no_item_can_pass_when_an_item_isnt_text if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	field := {"op": "compare", "cmp": "in", "left": ["x"], "right": part, "ignoring": "case"}
	ergo._walked_root_states_at(field, part) == {"unusable"} with input as {"ergo/names": {"ergo/subject": {"p": [{"name": 3}]}}}
	ergo._walked_root_states_at(field, part) == {"absent", "unusable"} with input as {"ergo/names": {"ergo/subject": {"p": [{"name": 3}, {}]}}}
	ergo._walked_root_states_at(field, part) == set() with input as {"ergo/names": {"ergo/subject": {"p": [{"name": "a"}]}}}
	ergo._walked_root_states_at(object.remove(field, ["ignoring"]), part) == set() with input as {"ergo/names": {"ergo/subject": {"p": [{"name": 3}]}}}
	ergo._m_walked_root_text(field, "unusable") == "item 1 of pl: name is 3, which isn't text; item 2 of pl: name is missing" with input as {"ergo/names": {"ergo/subject": {"p": [{"name": 3}, {}]}}}
	not ergo._m_walked_root_text(field, "absent") with input as {"ergo/names": {"ergo/subject": {"p": [{"name": 3}, {}]}}}
}

test_a_row_whose_items_fail_worse_than_its_roots_keeps_its_items if {
	c := {"op": "in", "path": ["$$params", "k"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	check := {"op": "every", "path": ["xs"], "whose": [c], "check": {"op": "present", "path": ["x"]}, "if_any": true}
	ergo._rooted_cause_said(check, {"xs": [{"v": "a"}]}, {"cause": "null", "fails": [{"msg": "$params.k is missing"}]}, "absent") with data.ergo_params as {"l": ["a"]} with input as {}
	not ergo._rooted_cause_said(check, {"xs": [{"v": "a"}]}, {"cause": "unusable", "fails": [{"msg": "$params.k is missing"}]}, "absent") with data.ergo_params as {"l": ["a"]} with input as {}
}

test_a_row_without_the_words_whose_items_fail_on_a_null_item_of_the_list_keeps_its_item_entries_as_before if {
	c := {"op": "in", "path": ["$$params", "k"], "values": {"ref": ["$$input[]", "cs", "name"]}}
	check := {"op": "every", "path": ["xs"], "whose": [c], "check": {"op": "present", "path": ["x"]}, "if_any": true}
	r := {"cause": "null", "fails": [{"msg": "item 1 of $input.cs: name is null"}]}
	not ergo._rooted_cause_said(check, {"xs": [{}]}, r, "absent") with data.ergo_document as {"cs": [{"name": null}]} with data.ergo_params as {} with input as {}
	words := object.union(check, {"whose": [object.union(c, {"ignoring": "case"})]})
	ergo._rooted_cause_said(words, {"xs": [{}]}, r, "absent") with data.ergo_document as {"cs": [{"name": null}]} with data.ergo_params as {} with input as {}
}

test_a_walked_list_after_is_in_ignoring_case_in_a_one_line_every_is_a_root_read_before_any_item_when_the_walked_roots_are_read if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	field := {"op": "compare", "cmp": "in", "left": ["x"], "right": part, "ignoring": "case"}
	every_part := {"op": "every", "path": ["xs", "x"], "check": field, "whose": [], "if_any": false}
	three := {"p": [{"name": 3}]}
	ergo._text_leaf_flawed(every_part, three) == [field] with input as {"ergo/names": {"ergo/subject": three}} with ergo._walk_roots_on as true
	ergo._walk_root_flaw(every_part, three) == "unusable" with input as {"ergo/names": {"ergo/subject": three}} with ergo._walk_roots_on as true
	ergo._walk_root_msgs(every_part, three) == ["item 1 of pl: name is 3, which isn't text"] with input as {"ergo/names": {"ergo/subject": three}} with ergo._walk_roots_on as true
	ergo._text_leaf_flawed(every_part, three) == [] with input as {"ergo/names": {"ergo/subject": three}}
	fine := {"p": [{"name": "a"}]}
	ergo._text_leaf_flawed(every_part, fine) == [] with input as {"ergo/names": {"ergo/subject": fine}} with ergo._walk_roots_on as true
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	every_ref := object.union(object.remove(every_part, ["check"]), {"check": ref})
	ergo._walk_root_flaw(every_ref, {}) == "unusable" with input as {"ergo/names": {"ergo/subject": {}}} with data.ergo_document as {"cs": [{"name": 3}]} with ergo._walk_roots_on as true
	ergo._walk_root_msgs(every_ref, {}) == ["item 1 of $input.cs: name is 3, which isn't text"] with input as {"ergo/names": {"ergo/subject": {}}} with data.ergo_document as {"cs": [{"name": 3}]} with ergo._walk_roots_on as true
}

test_a_line_that_isnt_a_for_line_keeps_no_roots_for_its_sentences if {
	check := {"op": "every", "path": ["xs"], "whose": [{"op": "compare", "left": ["v"], "cmp": "gte", "right": ["$$params", "min"]}], "check": {"op": "compare", "left": ["v"], "cmp": "eq", "right": 1}}
	subj := {"xs": [{"v": 1}]}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	said := ergo._root_said_kept(check, subj) with input as names with data.ergo_params as {}
	said.kept == {}
	said.all == ergo._walk_root_said(check, subj) with input as names with data.ergo_params as {}
	said.all != []
}

test_an_empty_list_on_the_right_of_a_one_line_walk_is_a_root_flaw_only_when_the_walked_roots_are_read_again if {
	check := ergo._s_written_check("every xs.v, if any, is in $input.cs.name")
	subj := {"xs": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	ergo._leaf_root_flaw(check, subj) == "" with input as names with data.ergo_document as {"cs": []}
	ergo._leaf_root_flaw(check, subj) == "value" with input as names with ergo._walk_roots_on as true with data.ergo_document as {"cs": []}
	ergo._leaf_root_flaw(check, subj) == "value" with input as names with ergo._walk_roots_on as true with data.ergo_document as {"cs": [{"name": []}]}
	ergo._leaf_root_flaw(check, subj) == "" with input as names with ergo._walk_roots_on as true with data.ergo_document as {"cs": [{"name": "a"}]}
}

test_an_empty_list_a_for_line_sentence_walks_on_the_right_is_a_root_flaw_only_when_the_walked_roots_are_read_again if {
	every sentence in ["r.v is in q.name", "r.v is not one of q.name", "r.tags contains all of q.name"] {
		check := ergo._s_written_check({"for": "every rows, if any, as r", "assert": sentence})
		every q in [[], [{"name": []}]] {
			subj := {"rows": [], "q": q}
			names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
			ergo._walk_root_flaw(check, subj) == "" with input as names
			ergo._walk_root_flaw(check, subj) == "value" with input as names with ergo._walk_roots_on as true
		}
	}
	read := {"rows": [], "q": [{"name": "a"}]}
	check := ergo._s_written_check({"for": "every rows, if any, as r", "assert": "r.v is in q.name"})
	ergo._walk_root_flaw(check, read) == "" with input as {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}} with ergo._walk_roots_on as true
}

test_a_tally_of_member_of_a_root_on_a_for_line_reads_the_object_as_its_members if {
	read := {"xs": [{"n": 10}], "ms": {"a": {"v": 1}, "b": {"v": 5}}, "o": {"ms": {}}}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every assert in [
		"count of member of ms whose v is at least x.n is 0",
		"count of member of ms is at most x.n",
		"sum of member of o.ms is at most x.n",
		"count of member of $params.ms is at most x.n",
		"sum of member of $input.ms is at most x.n",
		"x.n is at least count of member of ms",
	] {
		check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		ergo._walk_root_flaw(check, read) == "" with input as names with data.ergo_params as {"ms": {"a": 1}} with data.ergo_document as {"ms": {"a": 1}}
	}
}

test_a_tally_of_a_root_object_without_member_of_on_a_for_line_is_still_unusable if {
	read := {"xs": [{"n": 10}], "ms": {"a": 1}}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every assert in ["count of ms is at most x.n", "count of $params.ms is at most x.n", "count of ms is at most count of member of ms"] {
		check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		ergo._walk_root_flaw(check, read) == "unusable" with input as names with data.ergo_params as {"ms": {"a": 1}}
	}
}

test_a_tally_of_member_of_a_root_on_a_for_line_that_isnt_an_object_says_it_needs_an_object_once if {
	read := {"xs": [{"n": 1}, {"n": 2}], "o": {"ms": "s"}, "t": true, "f": false, "n": 3, "ls": [{"v": 1}]}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every assert, said in {
		"count of member of o.ms is at most x.n": `o.ms is "s", which isn't an object`,
		"count of member of o.ms whose v is 1 is 1": `o.ms is "s", which isn't an object`,
		"count of member of t is at most x.n": "t is true, which isn't an object",
		"sum of member of f is at most x.n": "f is false, which isn't an object",
		"x.n is at least sum of member of n": "n is 3, which isn't an object",
		"count of member of ls is at most x.n": `ls is [{"v": 1}], which isn't an object`,
		"count of member of $params.ms is at most x.n": `$params.ms is "s", which isn't an object`,
		"count of member of $params.ls is at most x.n": "$params.ls is [1, 2], which isn't an object",
	} {
		check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		ergo._walk_root_msgs(check, read) == [said] with input as names with data.ergo_params as {"ms": "s", "ls": [1, 2]}
		ergo._walk_root_flaw(check, read) == "unusable" with input as names with data.ergo_params as {"ms": "s", "ls": [1, 2]}
	}
}

test_a_tally_of_a_root_named_by_a_key_from_outside_the_item_on_a_for_line_says_its_problem_once if {
	read := {"xs": [{"n": 1}, {"n": 2}], "k": "a", "mm": {"a": "s"}, "ml": {"a": [{"v": 1}]}, "mo": {"a": {"v": 1}}}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every assert, said in {
		"count of member of mm named by $params.k is at most x.n": [`mm.a is "s", which isn't an object`, "unusable"],
		"sum of member of ml named by $params.k is at most x.n": [`ml.a is [{"v": 1}], which isn't an object`, "unusable"],
		"count of member of mm named by k is at most x.n": [`mm.a is "s", which isn't an object`, "unusable"],
		"count of mm named by $params.k is at most x.n": [`mm.a is "s", which isn't a list or an object`, "unusable"],
		"count of mo named by $params.k is at most x.n": [`mo.a is {"v": 1}, which isn't a list`, "unusable"],
		"count of member of mm named by $params.j is at most x.n": ["mm.b is missing", "absent"],
	} {
		check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		ergo._walk_root_msgs(check, read) == [said[0]] with input as names with data.ergo_params as {"k": "a", "j": "b"}
		ergo._walk_root_flaw(check, read) == said[1] with input as names with data.ergo_params as {"k": "a", "j": "b"}
	}
}

test_a_tally_of_params_named_by_a_key_on_a_for_line_says_its_problem_once_by_the_key_it_read if {
	read := {"xs": [{"n": 1}, {"n": 2}]}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every assert, said in {
		"count of member of $params.pm named by $params.k is at most x.n": `$params.pm.a is "s", which isn't an object`,
		"count of $params.pm named by $params.k is at most x.n": `$params.pm.a is "s", which isn't a list or an object`,
	} {
		check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		ergo._walk_root_msgs(check, read) == [said] with input as names with data.ergo_params as {"k": "a", "pm": {"a": "s"}}
		ergo._walk_root_flaw(check, read) == "unusable" with input as names with data.ergo_params as {"k": "a", "pm": {"a": "s"}}
	}
}

test_a_tally_of_a_root_named_by_a_key_from_outside_the_item_on_a_for_line_reads_the_members_it_names if {
	read := {"xs": [{"n": 1}], "mo": {"a": {"v": 1}}, "ml": {"a": [1]}}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every assert in ["count of member of mo named by $params.k is at most x.n", "count of ml named by $params.k is at most x.n"] {
		check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		ergo._walk_root_flaw(check, read) == "" with input as names with data.ergo_params as {"k": "a"}
	}
}

test_a_tally_of_member_of_a_root_on_a_for_line_over_an_empty_list_fails_on_the_root_with_or_without_if_any if {
	read := {"xs": [], "ms": [{"v": 1}, {"v": 5}], "mm": {"a": {"v": 1}, "zz": "s", "n": null}}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every line in ["every xs as x", "every xs, if any, as x"] {
		every assert, said in {
			"count of member of ms is at most x.n": [`ms is [{"v": 1}, {"v": 5}], which isn't an object`, "unusable"],
			"sum of member of ms is at most x.n": [`ms is [{"v": 1}, {"v": 5}], which isn't an object`, "unusable"],
			"count of member of mm named by $params.k is at most x.n": [`mm.zz is "s", which isn't an object`, "unusable"],
			"count of member of mm named by $params.j is at most x.n": ["mm.b is missing", "absent"],
			"count of member of mm named by $params.i is at most x.n": ["mm.n is null", "null"],
		} {
			check := ergo._s_written_check({"for": line, "assert": assert})
			ergo._walk_root_msgs(check, read) == [said[0]] with input as names with data.ergo_params as {"k": "zz", "j": "b", "i": "n"}
			ergo._walk_root_flaw(check, read) == said[1] with input as names with data.ergo_params as {"k": "zz", "j": "b", "i": "n"}
		}
	}
}

test_a_tally_of_member_of_a_root_named_by_a_key_on_a_for_line_walks_a_list_before_the_key if {
	read := {"xs": [{"n": 10}], "k": "a", "mm": [{"a": {"v": 1}}, {"a": {"v": 5}}], "o": {"mm": [{"a": {"v": 1}}]}}
	names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
	every assert in [
		"count of member of mm named by $params.k is at most x.n",
		"count of member of mm named by k is at most x.n",
		"count of member of o.mm named by $params.k is at most x.n",
	] {
		check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		ergo._walk_root_msgs(check, read) == [] with input as names with data.ergo_params as {"k": "a"}
		ergo._walk_root_flaw(check, read) == "" with input as names with data.ergo_params as {"k": "a"}
	}
}

test_a_tally_of_a_root_in_the_whose_of_a_for_line_is_read_before_any_item_so_it_fails_on_an_empty_list if {
	subj := {"xs": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	every row in [
		["count of member of", "", "s", "unusable", [`$params.ms is "s", which isn't an object`]],
		["count of member of", "", [{"v": 1}], "unusable", [`$params.ms is [{"v": 1}], which isn't an object`]],
		["sum of member of", "", false, "unusable", [`$params.ms is false, which isn't an object`]],
		["count of member of", " plus 1", "s", "unusable", [`$params.ms is "s", which isn't an object`]],
		["count of", "", "s", "unusable", [`$params.ms is "s", which isn't a list or an object`]],
		["count of", "", {"a": 1}, "unusable", [`$params.ms is {"a": 1}, which isn't a list`]],
		["count of member of", "", {"a": 1}, "", []],
		["count of member of", " plus 1", {"a": 1}, "", []],
		["count of", "", [1], "", []],
	] {
		[tally, added, ms, flaw, said] := row
		check := ergo._s_written_check({"for": concat("", ["every xs whose n is at least ", tally, " $params.ms", added, ", if any, as x"]), "assert": "x.n exists"})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as {"ms": ms}
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as {"ms": ms}
	}
}

test_a_tally_of_a_root_in_the_whose_of_a_one_line_every_is_read_before_any_item_so_it_fails_on_an_empty_list if {
	subj := {"xs": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	every row in [
		["count of member of", "s", "unusable", [`$params.ms is "s", which isn't an object`]],
		["count of member of", [1], "unusable", [`$params.ms is [1], which isn't an object`]],
		["sum of member of", false, "unusable", [`$params.ms is false, which isn't an object`]],
		["count of", "s", "unusable", [`$params.ms is "s", which isn't a list or an object`]],
		["count of", {}, "unusable", [`$params.ms is {}, which isn't a list`]],
		["sum of", {"a": 1}, "unusable", [`$params.ms is {"a": 1}, which isn't a list`]],
		["count of member of", {"a": 1}, "", []],
		["count of", [1], "", []],
	] {
		[tally, ms, flaw, said] := row
		check := ergo._s_written_check(concat("", ["every xs whose n is at least ", tally, " $params.ms, if any, exists"]))
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as {"ms": ms}
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as {"ms": ms}
	}
}

test_a_tally_of_a_root_named_by_a_key_in_the_whose_of_a_for_line_is_named_by_the_key_as_written if {
	every xs in [[], [{"n": 5}, {"n": 1}]] {
		subj := {"xs": xs}
		names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
		check := ergo._s_written_check({"for": "every xs whose n is at least count of member of $params.m named by $params.k, if any, as x", "assert": "x.n exists"})
		ergo._walk_root_flaw(check, subj) == "unusable" with input as names with data.ergo_params as {"m": {"a": "s"}, "k": "a"}
		ergo._walk_root_msgs(check, subj) == [`$params.m named by $params.k is "s", which isn't an object`] with input as names with data.ergo_params as {"m": {"a": "s"}, "k": "a"}
	}
}

test_a_sum_of_a_root_in_a_whose_whose_list_is_missing_says_the_missing_name_once if {
	subj := {"xs": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	check := ergo._s_written_check({"for": "every xs whose n is at least sum of $params.ms.k, if any, as x", "assert": "x.n exists"})
	ergo._walk_root_flaw(check, subj) == "absent" with input as names with data.ergo_params as {}
	ergo._walk_root_msgs(check, subj) == ["$params.ms.k is missing"] with input as names with data.ergo_params as {}
}

test_a_sum_of_a_root_in_a_whose_with_a_value_it_cant_add_fails_before_any_item_so_it_fails_on_an_empty_list if {
	subj := {"xs": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	every row in [
		["sum of", [1, "x"], "unusable", [`item 2 of $params.ms is "x", which isn't a number`]],
		["sum of", [1, null], "null", ["item 2 of $params.ms is null"]],
		["sum of", [{"name": "b"}, {}], "unusable", [`item 1 of $params.ms is {"name": "b"}, which isn't a number`, `item 2 of $params.ms is {}, which isn't a number`]],
		["sum of member of", {"a": "x", "b": 1}, "unusable", [`member a of $params.ms is "x", which isn't a number`]],
		["sum of", [1, 2], "", []],
		["sum of member of", {"a": 1}, "", []],
	] {
		[tally, ms, flaw, said] := row
		every check in [
			ergo._s_written_check(concat("", ["every xs whose n is at least ", tally, " $params.ms, if any, exists"])),
			ergo._s_written_check({"for": concat("", ["every xs whose n is at least ", tally, " $params.ms, if any, as x"]), "assert": "x.n exists"}),
		] {
			ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as {"ms": ms}
			ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as {"ms": ms}
		}
	}
}

test_a_walked_sum_of_a_field_named_like_the_line_alias_never_reads_its_kept_items_as_numbers_up_front if {
	tests := [{"kind": "unit", "d": 1}, {"kind": "unit", "d": 1}]
	builds := [{"id": "b1", "envs": [5]}]
	on_params := `sum of d of $params.tests whose kind is "unit" is 10`
	on_input := `sum of d of $input.builds whose id is "b1" is 5`
	every row in [
		[on_params, {"tests": tests}, {}, "", []],
		[on_params, {}, {}, "absent", ["$params.tests is missing"]],
		[on_params, {"tests": null}, {}, "null", ["$params.tests is null"]],
		[on_params, {"tests": "s"}, {}, "unusable", [`$params.tests is "s", which isn't a list or an object`]],
		[on_input, {}, {"builds": builds}, "", []],
		[`sum of d that is at least 3 of $params.tests whose kind is "unit" is 10`, {"tests": tests}, {}, "", []],
		[`sum of d that is at least 3 of $params.tests whose kind is "unit" is 10`, {"tests": null}, {}, "null", ["$params.tests is null"]],
	] {
		[sentence, params, doc, flaw, said] := row
		subj := {"envs": [5]}
		names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
		check := ergo._s_written_check({"for": "every envs as d", "assert": sentence})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as params with data.ergo_document as doc
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as params with data.ergo_document as doc
	}
}

test_a_that_that_reads_the_alias_reads_only_the_field_up_front if {
	absent := ["item 1 of tests: e is missing"]
	every row in [
		[`sum of e that is d of tests whose kind is "unit" is 0`, [{"kind": "unit", "e": "x"}], "", []],
		[`sum of e that starts with d of tests whose kind is "unit" is 0`, [{"kind": "unit", "e": "xy"}], "", []],
		[`sum of e that is not d of tests whose kind is "unit" is 0`, [{"kind": "unit", "e": "x"}], "", []],
		[`count of e that is d of tests whose kind is "unit" is 0`, [{"kind": "unit", "e": null}], "", []],
		[`sum of e that is d of tests whose kind is "unit" is 0`, [{"kind": "unit", "e": null}], "", []],
		[`count of d that is null of tests whose kind is "unit" is 2`, [{"kind": "unit", "e": 1}], "", []],
		[`sum of e that is d of tests whose kind is "unit" is 0`, [{"kind": "unit"}], "absent", absent],
		[`count of e that is d of tests whose kind is "unit" is 1`, [{"kind": "unit"}], "absent", absent],
		[`count of e.n that is d of tests whose kind is "unit" is 1`, [{"kind": "unit", "e": "x"}], "unusable", [`item 1 of tests: e is "x", which isn't an object`]],
		[`count of e.n that is d of tests whose kind is "unit" is 1`, [{"kind": "unit", "e": {"m": 1}}], "absent", ["item 1 of tests: e.n is missing"]],
		[`count of e.n that is d of tests whose kind is "unit" is 1`, [{"kind": "unit", "e": [1]}], "not_an_object", ["item 1 of tests: item 1 of e is 1, which isn't an object"]],
		[`count of e that is d of tests whose kind is "unit" is 1`, [7], "not_an_object", ["item 1 of tests is 7, which isn't an object"]],
	] {
		[sentence, listed, flaw, said] := row
		every envs in [[], [5], ["y"]] {
			subj := {"envs": envs, "tests": listed}
			names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
			check := ergo._s_written_check({"for": "every envs, if any, as d", "assert": sentence})
			ergo._walk_root_flaw(check, subj) == flaw with input as names
			ergo._walk_root_msgs(check, subj) == said with input as names
		}
	}
}

test_a_count_or_sum_of_a_field_in_front_of_a_list_says_up_front_the_items_its_whose_cannot_decide_when_the_whose_reads_no_alias if {
	tests := [{"kind": "unit", "d": 1, "e": 1}, {"kind": null, "d": 1, "e": 1}]
	untold := [{"kind": "unit", "d": 1, "e": 1}, {"d": 1, "e": 1}]
	null_said := ["item 2 of tests: kind is null"]
	every row in [
		[`sum of d of tests whose kind is "unit" is 10`, tests, {}, "null", null_said],
		[`count of d of tests whose kind is "unit" is 0`, tests, {}, "null", null_said],
		[`count of distinct d of tests whose kind is "unit" is 0`, tests, {}, "null", null_said],
		[`sum of d.n of tests whose kind is "unit" is 10`, tests, {}, "null", null_said],
		[`sum of d that is at least 3 of tests whose kind is "unit" is 10`, tests, {}, "null", null_said],
		[`sum of e of tests whose kind is "unit" is at most d`, tests, {}, "null", null_said],
		[`count of tests whose kind is "unit" is at most d`, tests, {}, "null", null_said],
		[`sum of d of tests whose kind is "unit" is 10`, untold, {}, "absent", ["item 2 of tests: kind is missing"]],
		[`sum of d of $params.tests whose kind is "unit" is 10`, [], {"tests": tests}, "null", ["item 2 of $params.tests: kind is null"]],
		[`sum of e of tests whose kind is d is 10`, tests, {}, "", []],
		[`sum of d of tests whose kind is "unit" is 10`, [{"kind": "unit", "d": 1}], {}, "", []],
	] {
		[sentence, listed, params, flaw, said] := row
		every envs in [[], [5]] {
			subj := {"envs": envs, "tests": listed}
			names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
			check := ergo._s_written_check({"for": "every envs, if any, as d", "assert": sentence})
			ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as params
			ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as params
		}
	}
}

test_a_walked_count_or_sum_under_a_for_line_says_up_front_only_the_items_its_that_reads_with_no_alias_of_the_line if {
	every row in [
		["count of zw.k that exists is at most x.n", {"zw": [{"k": 1}, {"v": 2}]}, "", []],
		["sum of zw.k that exists is at most x.n", {"zw": [{"k": 1}, {"v": 2}]}, "", []],
		["count of zw.k that is x.v is at most x.n", {"zw": [{"k": 1}, {"v": 2}]}, "", []],
		["sum of zv.k that is x.v is at most x.n", {"zv": [{"k": 1}, {"k": "z"}]}, "", []],
		["count of tests.v that equals x.m named by key is 0", {"tests": [{"key": "a"}]}, "", []],
		["count of zw.k that is in $params.m named by x is at most x.n", {"zw": [{"k": 1}, {"v": 2}]}, "", []],
		["sum of zv.k that exists is at most x.n", {"zv": [{"k": 1}, {"k": "z"}]}, "unusable", [`item 2 of zv: k is "z", which isn't a number`]],
		["count of zw.k that is 1 is at most x.n", {"zw": [{"k": 1}, {"v": 2}]}, "absent", ["item 2 of zw: k is missing"]],
		["count of zw.k is at most x.n", {"zw": [{"k": 1}, {"v": 2}]}, "absent", ["item 2 of zw: k is missing"]],
		["count of zw.k that is x.v is at most x.n", {"zw": null}, "null", ["zw is null"]],
	] {
		[sentence, held, flaw, said] := row
		subj := object.union({"xs": []}, held)
		names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": sentence})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as {"m": {"a": [1, 2]}}
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as {"m": {"a": [1, 2]}}
	}
}

test_a_walked_count_or_sum_whose_that_reads_the_line_alias_reads_neither_its_items_nor_the_root_before_the_alias_up_front_but_still_reads_its_own_list if {
	zw := {"zw": [{"k": 1}, {"v": 2}]}
	zv := {"zv": [{"k": 1}, {"k": "z"}]}
	every row in [
		["count of zw.k that is in $params.m named by x is at most 5", zw, {}, {}, "", []],
		["count of zw.k that is in $params.m named by x is at most 5", zw, {"m": null}, {}, "", []],
		["count of zw.k that is in $params.m named by x is at most 5", zw, {"m": 3}, {}, "", []],
		["count of zw.k that is in $params.m named by x is at most 5", zw, {"m": {"a": [1, 2]}}, {}, "", []],
		["count of zw.k that is in $params.m named by x is at most x.n", zw, {}, {}, "", []],
		["count of zw.k that is in $params.m named by x.k is at most 5", zw, {}, {}, "", []],
		["count of zw.k that is in $params.m named by x.k is at most 5", zw, {"m": {"a": {"k": [1]}}}, {}, "", []],
		["count of zw.k that is in $input.m named by x is at most 5", zw, {}, {}, "", []],
		["count of zw.k that is in $input.m named by x is at most 5", zw, {}, {"m": 3}, "", []],
		["count of zw.k that is in $input.m named by x is at most 5", zw, {}, {"m": {"a": [1]}}, "", []],
		["sum of zv.k that is in $params.m named by x is at most 5", zv, {}, {}, "", []],
		["sum of zv.k that is in $params.m named by x is at most 5", zv, {"m": {"a": [1]}}, {}, "", []],
		["count of zw.k that is in $params.m named by x is at most 5", {}, {}, {}, "absent", ["zw is missing"]],
		["count of zw.k that is in $params.m named by x is at most 5", {"zw": null}, {}, {}, "null", ["zw is null"]],
		["count of zw.k that is in $params.m named by x is at most 5", {"zw": "s"}, {}, {}, "unusable", [`zw is "s", which isn't a list or an object`]],
	] {
		[sentence, held, params, doc, flaw, said] := row
		subj := object.union({"xs": []}, held)
		names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": sentence})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as params with data.ergo_document as doc
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as params with data.ergo_document as doc
	}
}

test_a_walked_count_whose_that_reads_the_line_alias_after_an_earlier_alias_says_up_front_only_the_earlier_alias_key_it_cant_read if {
	every row in [
		["count of zw.k that is in y.m named by x is at most 5", {"y": {"m": 3}}, {}, "", []],
		["count of zw.k that is in y.m named by x is at most 5", {"y": {"m": {"a": [1]}}}, {}, "", []],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {"y": {"m": 3}}, {"m": {"a": 3}}, "unusable", [`y is {"m": 3}, which isn't text`]],
		["count of zw.k that is in $params.m named by y named by x.k is at most 5", {"y": {"m": 3}}, {"m": {"a": 3}}, "unusable", [`y is {"m": 3}, which isn't text`]],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {"y": 3}, {"m": {"a": {"a": [1]}}}, "unusable", ["y is 3, which isn't text"]],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {"y": null}, {"m": {"a": {"a": [1]}}}, "null", ["y is null"]],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {"y": "a"}, {"m": {"a": {"a": [1]}}}, "", []],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {"y": "a"}, {"m": {"a": [1, 2]}}, "", []],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {"y": "a"}, {"m": {"a": {"b": [1]}}}, "", []],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {"y": "a"}, {}, "", []],
		["count of zw.k that is in $params.m named by x is at most 5", {"y": "a"}, {"m": {"a": [1, 2]}}, "", []],
		["count of zw.k that is in $params.m named by x.k is at most 5", {"y": "a"}, {"m": {"a": {"k": [1]}}}, "", []],
		["count of zw.k that is in y.m named by x is at most 5", {}, {}, "", []],
		["count of zw.k that is in $params.m named by y named by x is at most 5", {}, {"m": {"a": [1, 2]}}, "", []],
		["count of zw.k that is in $params.m named by y named by x.k is at most 5", {}, {"m": {"a": [1, 2]}}, "", []],
		["count of zw.k that is in $params.m named by x is at most 5", {}, {"m": {"a": [1, 2]}}, "", []],
	] {
		[sentence, bindings, params, flaw, said] := row
		subj := {"ys": [object.get(bindings, "y", null)], "xs": [], "zw": [{"k": 1}, 5]}
		names := {"ergo/names": object.union({"ergo/subject": subj, "$at": {"names": {}}}, bindings)}
		check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": sentence})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as params
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as params
	}
}

test_a_count_whose_that_reads_the_line_alias_judges_none_of_its_items_before_any_item_even_after_a_key_it_cant_confirm if {
	every row in [
		["count of zw.k that is in $params.m named by y named by x is at most 5", "a", {"m": {"a": {"a": [1]}}}, [{"k": 1}, 5], set()],
		["count of zw.k that is in $params.m named by y named by x is at most 5", "a", {"m": {"a": {"a": [1]}}}, [{"k": 1}, {"v": 2}], set()],
		["count of zw.k that is in $params.m named by y named by x is at most 5", "a", {"m": 3}, [{"k": 1}, 5], set()],
		["count of zw.k that is in $params.m named by y named by x.k is at most 5", "a", {"m": {"a": {"a": [1]}}}, [{"k": 1}, 5], set()],
		["count of zw.k that is in y.m named by x is at most 5", {"m": 3}, {}, [{"k": 1}, 5], set()],
		["count of zw.k that is in $params.m named by x is at most 5", "a", {}, [{"k": 1}, 5], set()],
		["sum of zw.k that is in $params.m named by y named by x is at most 5", "a", {"m": {"a": {"a": [1]}}}, [{"k": 1}, {"k": "s"}], set()],
		["count of zw.k that is in $params.m named by y is at most x.n", "a", {"m": {"a": [1]}}, [{"k": 1}, 5], {"not_an_object"}],
		["count of zw.k that is in $params.m named by y is at most x.n", "a", {"m": {"a": [1]}}, [{"k": 1}, {"v": 2}], {"absent"}],
	] {
		[sentence, bound, params, zw, states] := row
		subj := {"ys": [bound], "xs": [], "zw": zw}
		names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}, "y": bound}}
		check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": sentence})
		tallies := {t | some c in ergo._for_sentence_conds(check); some t in ergo._walked_tallies(c)} with input as names with data.ergo_params as params
		count(tallies) == 1
		every t in tallies {
			ergo._walked_tally_states(subj, t) == states with input as names with data.ergo_params as params
		}
	}
}

test_a_count_beside_a_plus_in_a_sentence_under_a_for_line_reads_its_root_before_any_item if {
	every row in [
		[{"zs": "s"}, "unusable", [`zs is "s", which isn't a list or an object`]],
		[{"zs": null}, "null", ["zs is null"]],
		[{}, "absent", ["zs is missing"]],
		[{"zs": [1]}, "", []],
	] {
		[fields, flaw, said] := row
		subj := object.union({"xs": []}, fields)
		names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
		every assertion in ["x.n is at least count of zs plus 1", "x.n is at least 1 plus count of zs", "count of zs plus 1 is at most x.n"] {
			check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
			ergo._walk_root_flaw(check, subj) == flaw with input as names
			ergo._walk_root_msgs(check, subj) == said with input as names
		}
	}
}

test_a_sum_in_a_sentence_under_a_for_line_reads_a_root_it_cant_add_before_any_item if {
	subj := {"xs": [], "zx": [1, "x"], "zn": [1, null], "zg": [1, 2]}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	params := {"sv": [1, "x"], "sm": {"a": 1, "b": "x"}, "sn": {"a": null}}
	every row in [
		["x.n is at least sum of zx", "unusable", [`item 2 of zx is "x", which isn't a number`]],
		["x.n is at least sum of zn", "null", ["item 2 of zn is null"]],
		["x.n is at least sum of $params.sv", "unusable", [`item 2 of $params.sv is "x", which isn't a number`]],
		["x.n is at least sum of member of $params.sm", "unusable", [`member b of $params.sm is "x", which isn't a number`]],
		["x.n is at least sum of member of $params.sn", "null", ["member a of $params.sn is null"]],
		["sum of zx plus 1 is at most x.n", "unusable", [`item 2 of zx is "x", which isn't a number`]],
		["x.n is at least sum of zg", "", []],
	] {
		[assertion, flaw, said] := row
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as params
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as params
	}
}

test_a_root_a_plus_adds_in_a_sentence_under_a_for_line_is_read_before_any_item if {
	subj := {"xs": [], "zs": "s", "zl": [1], "zn": null, "zg": 2}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	every row in [
		["x.n is at least zs plus 1", "unusable", [`zs is "s", which isn't a number`]],
		["1 plus zl is at most x.n", "unusable", ["zl is [1], which isn't a number"]],
		["x.n is at least $params.q plus 1", "unusable", [`$params.q is "s", which isn't a number`]],
		["x.n is at least 1 plus zn", "null", ["zn is null"]],
		["x.n is at least zm plus 1", "absent", ["zm is missing"]],
		["x.n is at least zg plus 1", "", []],
	] {
		[assertion, flaw, said] := row
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as {"q": "s"}
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as {"q": "s"}
	}
}

test_a_root_named_by_a_key_that_a_sentence_under_a_for_line_compares_or_adds_is_read_before_any_item if {
	subj := {"xs": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	every assertion in ["x.n is at least $params.m named by $params.k", "x.n is at least $params.m named by $params.k plus 1", "1 plus $params.m named by $params.k is at most x.n"] {
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
		ergo._walk_root_flaw(check, subj) == "unusable" with input as names with data.ergo_params as {"m": {"a": "s"}, "k": "a"}
		ergo._walk_root_msgs(check, subj) == [`$params.m named by $params.k is "s", which isn't a number`] with input as names with data.ergo_params as {"m": {"a": "s"}, "k": "a"}
		ergo._walk_root_flaw(check, subj) == "" with input as names with data.ergo_params as {"m": {"a": 2}, "k": "a"}
	}
}

test_an_item_a_count_whose_cant_decide_in_a_sentence_under_a_for_line_is_read_before_any_item if {
	subj := {"xs": [], "zr": 1, "zw": [{"k": 1}, {"k": "z"}], "zm": {"a": {"k": 1}, "b": {"k": null}}}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	every row in [
		["count of zw whose k is 1 is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`]],
		["count of zw whose k is at least $params.q is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`]],
		["count of zw whose k is at least $params.min is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`, "$params.min is missing"]],
		["count of member of zm whose k is at least 1 is at most x.n", "null", ["member b of zm: k is null"]],
		["1 plus count of zw whose $params.q is at most k is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`]],
		["count of zw.k that is at least $params.q is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`]],
		["count of zw whose k is at least zr is at most x.n", "absent", ["item 1 of zw: zr is missing; item 2 of zw: zr is missing"]],
		["count of zw whose k is at least x.n is 0", "", []],
		["count of zw whose k exists is at most x.n", "", []],
	] {
		[assertion, flaw, said] := row
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as {"q": 1}
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as {"q": 1}
	}
}

test_an_item_a_count_whose_cant_decide_is_read_before_any_item_whatever_the_root_and_the_phrase_of_its_whose if {
	bad := [{"k": 1}, {"k": "z"}]
	subj := {"xs": [], "mm": {"zw": bad}, "zw": bad, "zv": [{"k": 1}, {"k": {"a": 1}}], "zt": [{"k": "2020-01-01T00:00:00Z"}, {"k": 5}], "zl": [1]}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	params := {"key": "zw", "zw": bad, "zn": [{"k": 1}, {}], "l": [1], "n": 1, "t": "2020-06-01T00:00:00Z"}
	document := {"zw": bad, "zm": [{"k": 1}, {"k": null}], "zl": [1]}
	every row in [
		["count of mm named by $params.key whose k is 1 is at most x.n", "unusable", [`item 2 of mm.zw: k is "z", which isn't a number`]],
		["count of $params.zw whose k is 1 is at most x.n", "unusable", [`item 2 of $params.zw: k is "z", which isn't a number`]],
		["count of $input.zw whose k is 1 is at most x.n", "unusable", [`item 2 of $input.zw: k is "z", which isn't a number`]],
		["count of $params.zw.k that is 1 is at most x.n", "unusable", [`item 2 of $params.zw: k is "z", which isn't a number`]],
		["count of $params.zn.k that is 1 is at most x.n", "absent", ["item 2 of $params.zn: k is missing"]],
		["sum of $input.zm.k that is at least 1 is at most x.n", "null", ["item 2 of $input.zm: k is null"]],
		["sum of mm named by $params.key.k that is at least 1 is at most x.n", "unusable", [`item 2 of mm.zw: k is "z", which isn't a number`]],
		["count of zw whose k is in $params.l is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`]],
		["count of zw whose k is in $input.zl is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`]],
		["count of zv whose k is not in $params.l is at most x.n", "unusable", [`item 2 of zv: k is {"a": 1}, which isn't a number`]],
		["count of zv whose k is $params.n is at most x.n", "unusable", [`item 2 of zv: k is {"a": 1}, which isn't a number`]],
		["count of zw whose k is not $params.n is at most x.n", "unusable", [`item 2 of zw: k is "z", which isn't a number`]],
		["count of zt whose k is before $params.t is at most x.n", "unusable", [`item 2 of zt: k is 5, which isn't a time written like "2020-06-01T00:00:00Z"`]],
	] {
		[assertion, flaw, said] := row
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
		ergo._walk_root_flaw(check, subj) == flaw with input as names with data.ergo_params as params with data.ergo_document as document
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as params with data.ergo_document as document
	}
}

test_a_count_whose_that_reads_the_line_alias_only_as_a_named_by_key_is_not_read_before_any_item if {
	subj := {"xs": [], "zw": [{"k": 1}, {"k": 2}], "m": {"a": [1, 2]}, "zm": {"a": {"k": 1}}}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	params := {"m": {"a": [1, 2]}}
	document := {"m": {"a": [1, 2]}}
	every assertion in [
		"count of zw whose k is in $params.m named by x is at most x.n",
		"count of zw whose k is in m named by x is at most x.n",
		"count of zw whose k is in $input.m named by x is at most x.n",
		"count of zw whose k is in $params.m named by x.key is at most x.n",
		"count of zw.k that is in $params.m named by x is at most x.n",
		"count of member of zm whose k is in $params.m named by x is at most x.n",
		"count of zw whose k is m named by x is at most x.n",
	] {
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
		ergo._walk_root_flaw(check, subj) == "" with input as names with data.ergo_params as params with data.ergo_document as document
		ergo._walk_root_msgs(check, subj) == [] with input as names with data.ergo_params as params with data.ergo_document as document
	}
}

test_a_count_whose_that_reads_a_root_before_a_key_the_counted_item_holds_takes_the_worst_cause_of_the_root_and_the_items if {
	subj := {"xs": [], "zw": [{"k": 1}]}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": "count of zw whose k is at least $params.m named by key is at most x.n"})
	ergo._walk_root_flaw(check, subj) == "unusable" with input as names with data.ergo_params as {"m": "s"}
	ergo._walk_root_msgs(check, subj) == [`$params.m is "s", which isn't an object; item 1 of zw: key is missing`] with input as names with data.ergo_params as {"m": "s"}
}

test_a_count_whose_that_reads_a_root_before_a_key_the_counted_item_holds_reads_that_root_when_the_counted_list_is_empty if {
	subj := {"xs": [], "zw": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": "count of zw whose k is at least $params.m named by key is at most x.n"})
	ergo._walk_root_flaw(check, subj) == "unusable" with input as names with data.ergo_params as {"m": "s"}
	ergo._walk_root_msgs(check, subj) == [`$params.m is "s", which isn't an object`] with input as names with data.ergo_params as {"m": "s"}
}

test_an_item_a_count_that_cant_decide_is_said_once_when_the_walk_to_its_value_also_fails_on_it if {
	subj := {"xs": []}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	every row in [
		["count of $params.zw.k that is at most zr is at most x.n", [{"k": 1}, 3], ["item 1 of $params.zw: k is 1, which isn't an object; item 2 of $params.zw is 3, which isn't an object"]],
		["count of $params.zw.k that is after zr is at most x.n", [{"k": 1}, {"v": 2}], ["item 1 of $params.zw: k is 1, which isn't an object; item 2 of $params.zw: k is missing"]],
	] {
		[assertion, zw, said] := row
		check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": assertion})
		ergo._walk_root_msgs(check, subj) == said with input as names with data.ergo_params as {"zw": zw}
	}
}

_subject_written(check) := json.unmarshal(replace(json.marshal(ergo._s_written_check(check)), `{"named_by_field":"k"}`, `{"named_by_field":"\u0003pr\u0003key"}`))

test_a_tally_on_a_for_line_reads_a_subject_key_of_its_whose_once_before_any_item_whatever_the_list if {
	every line in ["every xs as x", "every xs, if any, as x"] {
		every xs in [[], [{"n": 1}]] {
			every pair in [[{}, ["pr.key is missing"], "absent"], [{"key": null}, ["pr.key is null"], "null"], [{"key": 3}, ["pr.key is 3, which isn't text"], "unusable"], [{"key": "a"}, [], ""]] {
				read := object.union({"xs": xs, "tests": []}, pair[0])
				names := {"ergo/names": {"ergo/subject": read, "$at": {"names": {}}}}
				every assert in ["count of tests whose m named by k is 1 is at most x.n", "count of tests whose v equals m named by k is at most x.n"] {
					check := _subject_written({"for": line, "assert": assert})
					ergo._walk_root_msgs(check, read) == pair[1] with input as names
					ergo._walk_root_flaw(check, read) == pair[2] with input as names
				}
			}
		}
	}
}

test_a_root_read_through_a_subject_key_holding_text_is_read_with_that_key if {
	every row in [
		[["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}], "b", "absent"],
		[["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}], "a", "value"],
		[["$$params", "n", {"named_by_field": "\u0003pr\u0003key"}], "a", "absent"],
		[["$$params", "z", {"named_by_field": "\u0003pr\u0003key"}], "a", "null"],
		[["$$input", "m", {"named_by_field": "\u0003pr\u0003key"}], "b", "absent"],
		[["$$input", "m", {"named_by_field": "\u0003pr\u0003key"}], "a", "value"],
	] {
		[p, key, state] := row
		pr := {"key": key, "tests": []}
		ergo._root_read_state(pr, p) == state with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"m": {"a": 1}, "z": null} with data.ergo_document as {"m": {"a": 1}}
	}
}

test_a_root_of_the_wrong_type_read_through_a_subject_key_is_said_as_not_an_object if {
	pr := {"key": "a", "tests": []}
	p := ["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}]
	ergo._root_read_state(pr, p) == "unusable" with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"m": 3}
	ergo._m_root_texts(pr, {"op": "compare", "cmp": "eq", "left": ["v"], "right": p}, "unusable") == ["$params.m is 3, which isn't an object"] with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"m": 3}
}

test_the_subject_read_through_its_own_key_is_read_from_the_subject_and_not_from_the_item if {
	pr := {"key": "a", "a": 1, "tests": [{}]}
	p := ["${\"alias\":\"pr\",\"n\":0,\"of\":null,\"old\":true}", {"named_by_field": "\u0003pr\u0003key"}]
	ergo._root_read_state({}, p) == "value" with input as {"ergo/names": {"ergo/subject": pr}}
	ergo._root_read_state({}, p) == "absent" with input as {"ergo/names": {"ergo/subject": object.remove(pr, ["a"])}}
}

test_a_root_read_through_a_subject_key_is_left_to_the_items_when_the_subject_isnt_known if {
	ergo._root_read_state({}, ["$x", "m", {"named_by_field": "\u0003pr\u0003key"}]) == "" with input as {"ergo/names": {"x": {"m": {"a": 1}}}}
}

test_keyed_root_fault_names_a_step_before_the_last_that_isnt_an_object if {
	p := ["$$input", "m", "a", {"named_by_field": "key"}]
	ergo._keyed_root_fault({}, p) == {"cause": "unusable", "text": "$input.m is 3, which isn't an object"} with data.ergo_document as {"m": 3}
	ergo._keyed_root_fault({}, p) == {"cause": "unusable", "text": "$input.m.a is 3, which isn't an object"} with data.ergo_document as {"m": {"a": 3}}
	ergo._keyed_root_fault({}, p) == {"cause": "absent", "text": "$input.m.a is missing"} with data.ergo_document as {"m": {}}
	not ergo._keyed_root_fault({}, p) with data.ergo_document as {"m": {"a": {}}}
}

test_keyed_root_fault_names_a_list_before_a_field_as_a_step_that_isnt_an_object if {
	ergo._keyed_root_fault({}, ["$$input", "m", "d", {"named_by_field": "key"}]) == {"cause": "unusable", "text": "$input.m is [], which isn't an object"} with data.ergo_document as {"m": []}
	ergo._keyed_root_fault({}, ["$$params", "m", "d", {"named_by_field": "key"}]) == {"cause": "unusable", "text": "$params.m is [{\"d\": {}}], which isn't an object"} with data.ergo_params as {"m": [{"d": {}}]}
}

test_keyed_root_fault_names_a_missing_root_from_input_or_params_by_its_whole_path_and_a_null_step_alone if {
	ergo._keyed_root_fault({}, ["$$input", "m", "a", {"named_by_field": "key"}]) == {"cause": "absent", "text": "$input.m.a is missing"} with data.ergo_document as {}
	ergo._keyed_root_fault({}, ["$$input", "d", "m", {"named_by_field": "key"}]) == {"cause": "absent", "text": "$input.d.m is missing"} with data.ergo_document as {}
	ergo._keyed_root_fault({}, ["$$params", "d", "m", {"named_by_field": "key"}]) == {"cause": "absent", "text": "$params.d.m is missing"} with data.ergo_params as {}
	ergo._keyed_root_fault({}, ["$$input", "d", "m", {"named_by_field": "key"}]) == {"cause": "null", "text": "$input.d is null"} with data.ergo_document as {"d": null}
}

test_a_key_from_params_in_front_of_the_items_key_keeps_the_root_read_before_any_item if {
	pr := {"key": "a", "tests": []}
	every p in [
		["$$params", "m", {"ref": ["$$params", "k"]}, {"named_by_field": "key"}],
		["$$params", "m", {"ref": ["$$params", "k"]}, {"named_by_field": "\u0003pr\u0003key"}, {"named_by_field": "key"}],
		["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}, {"ref": ["$$params", "k"]}, {"named_by_field": "key"}],
	] {
		ergo._keyed_root_path(p) with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"k": "a"}
		ergo._keyed_root_fault(pr, p) == {"cause": "absent", "text": "$params.m is missing"} with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"k": "a"}
	}
}

test_keyed_root_fault_reads_the_root_through_the_subjects_key_before_the_items_key if {
	pr := {"key": "a", "tests": []}
	p := ["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}, {"named_by_field": "key"}]
	ergo._keyed_root_fault(pr, p) == {"cause": "absent", "text": "$params.m named by pr.key is missing"} with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"m": {}}
	ergo._keyed_root_fault(pr, p) == {"cause": "null", "text": "$params.m named by pr.key is null"} with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"m": {"a": null}}
	ergo._keyed_root_fault(pr, p) == {"cause": "absent", "text": "$params.m is missing"} with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {}
	not ergo._keyed_root_fault(pr, p) with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"m": {"a": {}}}
}

test_keyed_root_fault_fails_a_prefix_read_through_the_subjects_key_that_isnt_an_object_as_unusable if {
	pr := {"key": "a", "k1": "a", "k2": "c", "tests": []}
	names := {"ergo/names": {"ergo/subject": pr}}
	p := ["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}, {"named_by_field": "key"}]
	ergo._keyed_root_fault(pr, p) == {"cause": "unusable", "text": "$params.m named by pr.key is 3, which isn't an object"} with input as names with data.ergo_params as {"m": {"a": 3}}
	ergo._keyed_root_fault(pr, p) == {"cause": "unusable", "text": "$params.m named by pr.key is [], which isn't an object"} with input as names with data.ergo_params as {"m": {"a": []}}
	ergo._keyed_root_fault(pr, p) == {"cause": "unusable", "text": "$params.m named by pr.key is \"s\", which isn't an object"} with input as names with data.ergo_params as {"m": {"a": "s"}}
	ergo._keyed_root_fault(pr, p) == {"cause": "absent", "text": "$params.m named by pr.key is missing"} with input as names with data.ergo_params as {"m": {}}
	chain := ["$$params", "m", {"named_by_field": "\u0003pr\u0003k1"}, {"named_by_field": "\u0003pr\u0003k2"}, {"named_by_field": "key"}]
	ergo._keyed_root_fault(pr, chain) == {"cause": "unusable", "text": "$params.m named by pr.k1 is 3, which isn't an object"} with input as names with data.ergo_params as {"m": {"a": 3}}
}

test_a_bound_line_alias_in_front_of_the_items_key_reads_the_root_before_any_item_of_the_walked_list if {
	pr := {"key": "a", "tests": []}
	every p in [
		["$$params", "m", {"named_by": "x"}, {"named_by_field": "key"}],
		["$$params", "m", {"named_by": "x"}, {"ref": ["$$params", "k"]}, {"named_by_field": "key"}],
		["$$params", "m", {"ref": ["$$params", "k"]}, {"named_by": "x"}, {"named_by_field": "key"}],
	] {
		ergo._keyed_root_path(p) with input as {"ergo/names": {"ergo/subject": pr, "x": "a"}} with data.ergo_params as {"k": "a"}
		ergo._keyed_root_fault(pr, p) == {"cause": "absent", "text": "$params.m is missing"} with input as {"ergo/names": {"ergo/subject": pr, "x": "a"}} with data.ergo_params as {"k": "a"}
		not ergo._keyed_root_path(p) with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"k": "a"}
	}
}

test_a_root_read_through_a_key_from_params_and_the_items_key_takes_the_roots_cause_and_leaves_a_key_that_cant_be_read_to_the_key if {
	pr := {"key": "a", "tests": []}
	p := ["$$params", "m", {"ref": ["$$params", "k"]}, {"named_by_field": "key"}]
	names := {"ergo/names": {"ergo/subject": pr}}
	ergo._keyed_root_fault(pr, p) == {"cause": "null", "text": "$params.m is null"} with input as names with data.ergo_params as {"k": "a", "m": null}
	ergo._keyed_root_fault(pr, p) == {"cause": "unusable", "text": "$params.m is 3, which isn't an object"} with input as names with data.ergo_params as {"k": "a", "m": 3}
	ergo._keyed_root_fault(pr, p) == {"cause": "absent", "text": "$params.m is missing"} with input as names with data.ergo_params as {"k": ""}
	every params in [{}, {"k": null}, {"k": 3}] {
		not ergo._keyed_root_path(p) with input as names with data.ergo_params as params
	}
}

test_a_root_read_through_two_subject_keys_that_both_fail_takes_the_worst_cause if {
	p := ["$$params", "m", {"named_by_field": "\u0003pr\u0003key"}, {"named_by_field": "\u0003pr\u0003j"}]
	every row in [
		[{"j": 3}, "unusable"],
		[{"key": null, "j": 3}, "unusable"],
		[{"j": null}, "absent"],
		[{"key": {}, "j": null}, "unusable"],
		[{"key": null, "j": null}, "null"],
	] {
		[keys, state] := row
		pr := object.union({"tests": []}, keys)
		ergo._root_read_state(pr, p) == state with input as {"ergo/names": {"ergo/subject": pr}} with data.ergo_params as {"m": {}}
	}
}

test_a_subject_key_after_the_line_alias_in_a_whose_is_read_once_before_any_item_whatever_the_list if {
	every line in ["every xs as x", "every xs, if any, as x"] {
		every xs in [[], [{"m": {"a": 1}}]] {
			every pair in [[{}, [["absent", "pr.key is missing"]]], [{"key": null}, [["null", "pr.key is null"]]], [{"key": 3}, [["unusable", "pr.key is 3, which isn't text"]]], [{"key": "a"}, []]] {
				read := object.union({"xs": xs, "tests": []}, pair[0])
				every assert in ["count of tests whose v equals x named by k is 1", "count of tests whose v equals x.m named by k is 0", "some tests whose v equals x.m named by k exists", "every tests whose v equals x.m named by k, if any, exists"] {
					check := _subject_written({"for": line, "assert": assert})
					ergo._for_root_keys_said(check) == pair[1] with input as {"ergo/names": {"ergo/subject": read}}
				}
			}
		}
	}
}

test_a_parents_name_as_a_key_after_the_line_alias_in_a_whose_is_read_once_before_any_item if {
	art := {"id": "a"}
	every line in ["every xs as x", "every xs, if any, as x"] {
		every assert in ["count of tests whose v equals x.m named by art is 0", "some tests whose v equals x.m named by art exists"] {
			check := json.unmarshal(replace(json.marshal(ergo._s_written_check({"for": line, "assert": assert})), `{"named_by_field":"art"}`, `{"named_by":"art"}`))
			ergo._for_root_keys_said(check) == [["unusable", `art is {"id": "a"}, which isn't text`]] with input as {"ergo/names": {"art": art, "ergo/subject": {"xs": [], "tests": []}}}
			ergo._for_root_keys_said(check) == [] with input as {"ergo/names": {"art": "a", "ergo/subject": {"xs": [], "tests": []}}}
		}
	}
}

test_a_root_read_through_the_items_key_in_a_for_lines_whose_is_read_once_before_any_item if {
	every line in ["every tests whose $params.m named by key is 1, if any, as t", "every tests whose v equals $params.m named by key, if any, as t", "every tests whose $params.m named by key exists as t"] {
		check := ergo._s_written_check({"for": line, "assert": "t exists"})
		every row in [[{}, "absent", "$params.m is missing"], [{"m": null}, "null", "$params.m is null"], [{"m": 3}, "unusable", "$params.m is 3, which isn't an object"]] {
			ergo._walk_root_flaw(check, {"tests": []}) == row[1] with data.ergo_params as row[0]
			ergo._walk_root_msgs(check, {"tests": []}) == [row[2]] with data.ergo_params as row[0]
		}
		ergo._walk_root_flaw(check, {"tests": []}) == "" with data.ergo_params as {"m": {}}
	}
}

test_a_root_read_through_the_items_key_and_a_key_from_the_subject_in_either_order_is_read_once_before_any_item if {
	subj := {"key": "a", "tests": []}
	every line in ["every tests whose v equals $params.m named by key named by k as t", "every tests whose v equals $params.m named by k named by key as t", "every tests whose $params.m named by key named by k exists as t", "every tests whose $params.m named by k named by key is 1 as t"] {
		check := _subject_written({"for": line, "assert": "t exists"})
		every row in [[{}, "absent", "$params.m is missing"], [{"m": null}, "null", "$params.m is null"], [{"m": 3}, "unusable", "$params.m is 3, which isn't an object"]] {
			ergo._walk_root_flaw(check, subj) == row[1] with data.ergo_params as row[0] with input as {"ergo/names": {"ergo/subject": subj}}
			ergo._walk_root_msgs(check, subj) == [row[2]] with data.ergo_params as row[0] with input as {"ergo/names": {"ergo/subject": subj}}
		}
		ergo._walk_root_flaw(check, subj) == "" with data.ergo_params as {"m": {"a": {}}} with input as {"ergo/names": {"ergo/subject": subj}}
	}
}

test_a_path_a_for_line_roots_is_never_asked_for_what_a_plus_adds if {
	ergo._for_rooted_part(["$p", "v"]) == ergo._rooted_side(["$p", "v"])
	ergo._for_rooted_part(["xs"]) == ergo._rooted_side(["xs"])
}

test_a_whose_root_read_through_a_named_by_key_that_is_the_line_alias_holding_text_is_read_with_the_key_the_item_holds if {
	check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": "count of zw whose k is in $params.m named by x is at most 5"})
	subj := {"xs": ["a", "b"], "zw": [{"k": 1}, {"k": 2}]}
	cond := ergo._marked_whose(check.checks[0].left.whose)[0]
	every v in ["a", "b"] {
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", v, "/xs/0")
		ergo._root_read_flaw(subj, cond) == "" with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": [1, 2], "b": [1]}}
	}
}

test_a_sum_that_root_read_through_a_named_by_key_that_is_the_line_alias_holding_text_is_read_with_the_key_the_item_holds if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": "sum of zw.k that is at most $input.m named by x is at most 100"})
	subj := {"xs": ["a", "b"], "zw": [{"k": 1}, {"k": 3}]}
	cond := ergo._marked_whose(check.checks[0].left.whose)[0]
	every v in ["a", "b"] {
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", v, "/xs/0")
		ergo._root_read_flaw(subj, cond) == "" with input as {"ergo/names": names} with data.ergo_document as {"m": {"a": 5, "b": 5}}
	}
}

test_a_whose_root_read_through_a_named_by_key_that_is_an_earlier_line_alias_holding_text_is_read_with_the_key_that_item_holds if {
	check := ergo._s_written_check({"for": "every ws as w, every ys, if any, as y", "assert": "count of zw whose k is in $params.m named by w is at most y.n"})
	subj := {"ws": ["a"], "ys": [{"n": 5}], "zw": [{"k": 1}, {"k": 3}]}
	cond := ergo._marked_whose(check.checks[0].left.whose)[0]
	outer := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "w", "a", "/ws/0")
	names := ergo._bound(outer, "y", {"n": 5}, "/ys/0")
	ergo._root_read_flaw(subj, cond) == "" with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": [1, 2]}}
}

test_a_whose_root_read_through_a_named_by_key_that_is_the_line_alias_holding_a_key_the_params_lack_is_absent if {
	check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": "count of zw whose k is in $params.m named by x is at most 5"})
	subj := {"xs": ["c"], "zw": [{"k": 1}]}
	cond := ergo._marked_whose(check.checks[0].left.whose)[0]
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", "c", "/xs/0")
	ergo._root_read_flaw(subj, cond) == "absent" with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": [1]}}
}

test_a_whose_root_read_through_a_named_by_key_that_is_the_line_alias_holding_text_is_null_when_the_params_hold_null_there if {
	check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": "count of zw whose k is in $params.m named by x is at most 5"})
	subj := {"xs": ["a"], "zw": [{"k": 1}]}
	cond := ergo._marked_whose(check.checks[0].left.whose)[0]
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", "a", "/xs/0")
	ergo._root_read_flaw(subj, cond) == "null" with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": null}}
}

test_a_whose_root_read_through_a_named_by_key_that_is_the_line_alias_holding_a_number_stays_unusable if {
	check := ergo._s_written_check({"for": "every xs, if any, as x", "assert": "count of zw whose k is in $params.m named by x is at most 5"})
	subj := {"xs": [3], "zw": [{"k": 1}]}
	cond := ergo._marked_whose(check.checks[0].left.whose)[0]
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", 3, "/xs/0")
	ergo._root_read_flaw(subj, cond) == "unusable" with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": [1]}}
}

test_a_one_line_walk_reads_a_root_through_the_items_key_before_any_item if {
	every sentence in ["every tests whose $params.m named by key is 1, if any, exists", "some tests whose $params.m named by key is 1 exists"] {
		check := ergo._s_written_check(sentence)
		subj := {"tests": []}
		names := {"ergo/names": {"ergo/subject": subj}}
		ergo._walk_root_flaw(check, subj) == "absent" with input as names with data.ergo_params as {}
		ergo._walk_root_flaw(check, subj) == "null" with input as names with data.ergo_params as {"m": null}
		ergo._walk_root_flaw(check, subj) == "unusable" with input as names with data.ergo_params as {"m": 3}
		ergo._walk_root_flaw(check, subj) == "" with input as names with data.ergo_params as {"m": {}}
	}
}

test_a_one_line_walk_leaves_a_root_on_the_value_side_to_each_item if {
	every sentence in [
		"every tests whose tags contains $params.m named by key, if any, exists",
		"some tests whose tags contains $params.m named by key exists",
		"every tests whose v is one of $params.m named by key, if any, exists",
		"every tests whose v is $params.m named by key, if any, exists",
		"every tests whose v is at least $params.m named by key, if any, exists",
	] {
		check := ergo._s_written_check(sentence)
		subj := {"tests": []}
		names := {"ergo/names": {"ergo/subject": subj}}
		every params in [{}, {"m": null}, {"m": 3}] {
			ergo._walk_root_flaw(check, subj) == "" with input as names with data.ergo_params as params
			ergo._walk_root_said(check, subj) == [] with input as names with data.ergo_params as params
		}
	}
}

test_a_count_of_the_first_lines_alias_holding_null_is_no_failed_root_on_a_two_line_for if {
	subj := {"envs": [null], "xs": [1], "tests": [{"kind": "unit", "d": 1}, {"kind": "unit", "d": 1}]}
	outer := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", null, "/envs/0")
	names := ergo._bound(outer, "x", 1, "/xs/0")
	every sentence in [
		"count of d of tests whose kind is \"unit\" is 2",
		"count of distinct d of tests whose kind is \"unit\" is 1",
		"count of d that is at least 3 of tests whose kind is \"unit\" is 0",
	] {
		check := ergo._s_written_check({"for": "every envs as d, every xs as x", "assert": sentence})
		ergo._root_read_flaw(subj, check.checks[0]) == "" with input as {"ergo/names": names}
	}
}

test_a_sum_of_the_first_lines_alias_holding_null_is_a_null_root_on_a_two_line_for if {
	subj := {"envs": [null], "xs": [1], "tests": [{"kind": "unit", "d": 1}]}
	outer := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", null, "/envs/0")
	names := ergo._bound(outer, "x", 1, "/xs/0")
	check := ergo._s_written_check({"for": "every envs as d, every xs as x", "assert": "sum of d of tests whose kind is \"unit\" is 2"})
	ergo._root_read_flaw(subj, check.checks[0]) == "null" with input as {"ergo/names": names}
}

test_a_count_of_a_field_of_the_first_lines_alias_fails_as_a_root_when_the_field_cant_be_read_on_a_two_line_for if {
	subj := {"envs": [], "xs": [1], "tests": [{"kind": "unit", "d": 1}]}
	check := ergo._s_written_check({"for": "every envs as d, every xs as x", "assert": "count of d.n of tests whose kind is \"unit\" is 1"})
	every alias in [{"n": null}, {}, null, 5, "x", [1]] {
		outer := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", alias, "/envs/0")
		names := ergo._bound(outer, "x", 1, "/xs/0")
		flaw := ergo._root_read_flaw(subj, check.checks[0]) with input as {"ergo/names": names}
		flaw == {{"n": null}: "", {}: "absent", null: "not_an_object", 5: "not_an_object", "x": "not_an_object", [1]: "not_an_object"}[alias]
	}
}

test_a_that_that_reads_an_earlier_alias_fails_the_second_root_on_a_test_it_cant_decide if {
	every sentence in [
		"sum of e that is d of tests whose kind is \"unit\" is x",
		"count of e that is at least d of tests whose kind is \"unit\" is x",
	] {
		check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": sentence})
		c := ergo._for_sentence_conds(check)[0]
		every row in [[{"e": "x"}, "unusable"], [{"e": null}, "null"], [{"e": {}}, "unusable"], [{"e": 7}, ""], [{"kind": "e2e", "e": "x"}, ""]] {
			[test, root] := row
			subj := {"envs": [5], "xs": [], "tests": [object.union({"kind": "unit"}, test)]}
			names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", 5, "/envs/0")
			ergo._second_root(subj, c) == root with input as {"ergo/names": names}
		}
	}
}

test_a_that_that_reads_an_earlier_alias_that_cant_be_used_still_fails_the_second_root_on_the_test if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e that is at least d of tests whose kind is \"unit\" is x"})
	c := ergo._for_sentence_conds(check)[0]
	every row in [[null, {"e": "x"}], ["y", {"e": "x"}], [{}, {"e": "x"}], [5, {"e": true}], [5, {"e": [1, "x"]}]] {
		[alias, test] := row
		subj := {"envs": [alias], "xs": [], "tests": [object.union({"kind": "unit"}, test)]}
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", alias, "/envs/0")
		ergo._second_root(subj, c) == "unusable" with input as {"ergo/names": names}
	}
}

test_a_that_that_reads_an_earlier_alias_names_the_test_it_cant_decide_not_the_check if {
	every sentence in [
		"sum of e that is d of tests whose kind is \"unit\" is x",
		"count of e that is at least d of tests whose kind is \"unit\" is x",
	] {
		check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": sentence})
		c := ergo._for_sentence_conds(check)[0]
		every row in [[{"e": "x"}, "e is \"x\", which isn't a number"], [{"e": null}, "e is null"], [{"e": {}}, "e is {}, which isn't a number"]] {
			[test, text] := row
			subj := {"envs": [5], "xs": [], "tests": [{"kind": "e2e", "e": 1}, object.union({"kind": "unit"}, test)]}
			names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", 5, "/envs/0")
			root := ergo._second_root(subj, c) with input as {"ergo/names": names}
			ergo._second_root_texts(subj, c, root) == [concat("", ["item 2 of tests: ", text])] with input as {"ergo/names": names}
		}
	}
}

test_a_that_that_reads_an_earlier_alias_says_a_test_with_no_field_as_an_item_and_a_missing_list_once if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e that is at least d of tests whose kind is \"unit\" is x"})
	c := ergo._for_sentence_conds(check)[0]
	every row in [
		[{"envs": [5], "xs": [], "tests": [{"kind": "e2e", "e": 1}, {"kind": "unit"}]}, 1, ["item 2 of tests: e is missing"]],
		[{"envs": [5], "xs": []}, 0, ["tests is missing"]],
	] {
		[subj, undecided, texts] := row
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", 5, "/envs/0")
		count(ergo._undecided_paths(subj, c)) == undecided with input as {"ergo/names": names}
		ergo._second_root(subj, c) == "absent" with input as {"ergo/names": names}
		ergo._second_root_texts(subj, c, "absent") == texts with input as {"ergo/names": names}
	}
}

test_a_that_that_keeps_an_earlier_alias_it_cant_read_leaves_the_tests_to_the_alias_and_their_own_read if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e that starts with d of tests whose kind is \"unit\" is x"})
	c := ergo._for_sentence_conds(check)[0]
	every row in [[5, 0], [null, 0], [true, 0], ["a", 1]] {
		[alias, undecided] := row
		subj := {"envs": [alias], "xs": [], "tests": [{"kind": "unit", "e": 5}]}
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", alias, "/envs/0")
		count(ergo._undecided_paths(subj, c)) == undecided with input as {"ergo/names": names}
	}
}

test_a_that_that_reads_an_earlier_alias_leaves_a_test_whose_field_cant_be_read_to_the_lines_own_roots if {
	every row in [
		["count of e.n that is at least d of tests whose kind is \"unit\" is x", [{"e": "x"}, {"e": null}, {"e": 7}], 0],
		["count of e.n that is at least d of tests whose kind is \"unit\" is x", [{"e": {"n": "x"}}, {"e": 7}], 1],
		["count of e.n that is at least d of tests whose kind is \"unit\" is x", [{"e": {"n": 7}}, {"e": {}}], 0],
		["count of e that is at least d of tests whose kind is \"unit\" is x", [{}], 0],
		["count of e that is at least d of tests whose kind is \"unit\" is x", [{"e": "x"}], 1],
	] {
		[sentence, tests, undecided] := row
		check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": sentence})
		c := ergo._for_sentence_conds(check)[0]
		subj := {"envs": [5], "xs": [], "tests": [object.union({"kind": "unit"}, t) | some t in tests]}
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", 5, "/envs/0")
		count(ergo._undecided_paths(subj, c)) == undecided with input as {"ergo/names": names}
	}
}

test_a_sentence_whose_that_keeps_an_earlier_alias_it_cant_read_says_only_the_alias_as_its_second_root if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e that starts with d of tests whose kind is \"unit\" is x"})
	c := ergo._for_sentence_conds(check)[0]
	every row in [[5, "", []], [null, "null", ["\u0002d is null"]]] {
		[alias, root, texts] := row
		subj := {"envs": [alias], "xs": [], "tests": [{"kind": "unit"}]}
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", alias, "/envs/0")
		ergo._second_root(subj, c) == root with input as {"ergo/names": names}
		ergo._second_root_texts(subj, c, root) == texts with input as {"ergo/names": names}
	}
}
