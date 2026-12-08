package ergo_test

import data.ergo
import rego.v1

test_a_row_whose_list_after_the_words_holds_text_and_a_number_says_the_list_and_the_root_and_not_that_the_sentence_is_false if {
	c := {"ignoring": "case", "op": "in", "path": ["$$params", "k"], "values": {"ref": ["$$input[]", "cs", "name"]}}
	check := {"check": {"op": "present", "path": ["x"]}, "expression": "every xs whose $params.k is in $input.cs.name ignoring case, if any, exists", "if_any": true, "op": "every", "path": ["xs"], "whose": [c]}
	r := ergo._walk_row(check, {"xs": [{}]}) with data.ergo_document as {"cs": [{"name": "a"}, {"name": 3}]} with data.ergo_params as {} with input as {"ergo/names": {}}
	[m.text | some m in r.other_roots] == ["item 2 of $input.cs: name is 3, which isn't text", "$params.k is missing"]
	not "root_msgs" in object.keys(r)
	[f.item | some f in r.failed] == ["item 1 of xs"]
}

test_a_walk_that_starts_at_a_name_with_no_location_still_walks_its_items if {
	start := ergo._walk_start({"path": ["$x", "a"]}, {}) with input as {"ergo/names": {"x": {"a": [1]}}}
	start.v == {"a": [1]}
	start.a == ""
}

_member_walk(subj, path, if_any) := ergo._walk(ergo._walk_start({"path": path}, subj), ergo._walk_keys({"path": path, "member": true}, subj), if_any)

_member_list_outcome(subj) := object.get(ergo._walk_inputs({"path": ["xs", "ys"], "member": true}, _member_walk(subj, ["xs", "ys"], false))[0], "ergo/outcome", "usable")

test_a_member_walk_whose_every_end_stops_reads_the_list_as_its_worst_stop_in_any_order if {
	_member_list_outcome({"xs": [{"ys": 3}]}) == "unusable"
	_member_list_outcome({"xs": [{"ys": null}, {"ys": 3}]}) == "unusable"
	_member_list_outcome({"xs": [{"ys": 3}, {"ys": null}]}) == "unusable"
	_member_list_outcome({"xs": [{"ys": null}, {}]}) == "absent"
	_member_list_outcome({"xs": [{}, {"ys": null}]}) == "absent"
	_member_list_outcome({"xs": [{"ys": {"a": 1}}, {"ys": 3}]}) == "usable"
	_member_list_outcome({"xs": [{"ys": {}}, {"ys": null}]}) == "usable"
}

test_a_walk_that_ends_with_member_of_reads_each_member_of_the_object_in_key_order if {
	w := _member_walk({"statuses": {"sign-off": "FAILED", "build": "DONE"}}, ["statuses"], false)
	[e.c | some e in w.items] == [["statuses", {"member": "build"}], ["statuses", {"member": "sign-off"}]]
	[e.i | some e in w.items] == [["statuses", {"member": "build"}], ["statuses", {"member": "sign-off"}]]
	[e.v | some e in w.items] == ["DONE", "FAILED"]
	[e.iv | some e in w.items] == ["DONE", "FAILED"]
	w.fails == []
	ergo._walk_stop(w) == []
	ergo._walk_name(["statuses"], w.walked) == "statuses"
	ergo._walk_locations(w) == ["~~/statuses/build", "~~/statuses/sign-off"]
	[ergo._item_at(w, e) | some e in w.items] == ["~~/statuses/build", "~~/statuses/sign-off"]
}

test_a_walk_with_member_of_walks_the_lists_along_its_path_and_marks_only_them if {
	w := _member_walk({"rs": [{"statuses": {"b": 1, "a": "DONE"}}]}, ["rs", "statuses"], false)
	[e.c | some e in w.items] == [["rs", 0, "statuses", {"member": "a"}], ["rs", 0, "statuses", {"member": "b"}]]
	ergo._walk_name(["rs", "statuses"], w.walked) == "rs[].statuses"
	ergo._walk_locations(w) == ["~~/rs/0/statuses/a", "~~/rs/0/statuses/b"]
}

test_a_member_walk_fails_each_end_that_is_not_an_object_or_has_no_members if {
	w := _member_walk({"rs": [{"statuses": ["x"]}, {"statuses": {}}, {}, {"statuses": null}]}, ["rs", "statuses"], false)
	w.items == []
	[[f.path, f.cause, f.value, f.msg] | some f in w.fails] == [
		[["rs", 0, "statuses"], "unusable", ["x"], "an object"],
		[["rs", 1, "statuses"], "value", {}, ""],
		[["rs", 2, "statuses"], "absent", null, "an object"],
		[["rs", 3, "statuses"], "null", null, "an object"],
	]
	_member_walk({"rs": [{"statuses": {}}]}, ["rs", "statuses"], true).fails == []
}

test_a_member_walk_with_no_list_on_its_path_stops_where_the_object_should_be if {
	w := _member_walk({"statuses": ["DONE"]}, ["statuses"], false)
	w.walked == set()
	w.fails == []
	[[f.cause, f.msg] | some f in ergo._walk_stop(w)] == [["unusable", "an object"]]
	[[f.cause, f.msg] | some f in ergo._walk_stop(_member_walk({}, ["statuses"], false))] == [["absent", "an object"]]
	[[f.cause, f.msg] | some f in ergo._walk_stop(_member_walk({"a": 5}, ["a", "statuses"], false))] == [["unusable", "a list or an object"]]
	w2 := _member_walk({"statuses": {}}, ["statuses"], false)
	[[f.path, f.cause, f.value] | some f in w2.fails] == [[["statuses"], "value", {}]]
}

test_a_walk_reads_member_of_only_when_the_check_says_member if {
	ergo._walk_keys({"path": ["a", "b"]}, {}) == ["a", "b"]
	ergo._walk_keys({"path": ["a", "b"], "member": false}, {}) == ["a", "b"]
	ergo._walk_keys({"path": ["a", "b"], "member": true}, {}) == ["a", "b", ergo._fm_mark]
}

test_a_tally_of_member_of_walks_each_member_of_the_object_as_an_item if {
	side := {"sum_of": ["costs"], "whose": [], "text": "sum of member of costs", "member": true}
	w := ergo._tally_walk({"costs": {"b": 5, "a": 1}}, side)
	[e.v | some e in w.items] == [1, 5]
	[e.i | some e in w.items] == [["costs", {"member": "a"}], ["costs", {"member": "b"}]]
}

test_a_broken_text_list_after_is_in_ignoring_case_hides_an_empty_list_as_any_root_after_every_does if {
	field := {"op": "compare", "cmp": "in", "left": ["x"], "right": [`${"alias":"","n":-1,"of":null,"old":true}`, "ys"], "ignoring": "case"}
	every_field := {"op": "every", "path": ["xs", "x"], "check": field, "whose": [], "if_any": false}
	row := ergo._walk_row(every_field, {"xs": [], "ys": [3]})
	row.cause == "unusable"
	row.failed == []
	[m.text | some m in row.root_msgs] == ["item 1 of ys is 3, which isn't text"]
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	mixed := ergo._walk_row({"op": "every", "path": ["xs", "x"], "check": ref, "whose": [], "if_any": false}, {"xs": []}) with data.ergo_params as {"l": ["A", 3]}
	mixed.cause == "unusable"
	[m.text | some m in mixed.root_msgs] == ["item 2 of $params.l is 3, which isn't text"]
}

_min_said(sentence, subj) := {"cause": r.cause, "message": ergo._m_walk_outcome(check, subj, r).message} if {
	check := ergo._s_written_check(sentence)
	r := ergo._walk_row(check, subj)
}

test_a_root_after_the_phrase_is_said_first_beside_items_that_fail_on_their_own_and_the_row_takes_the_worst_cause if {
	five := {"xs": [{}, {}, {}, {}, {}]}
	_min_said("every xs.v is at least $params.min", five) == {"cause": "unusable", "message": "$params.min is \"s\", which isn't a number; item 1 of xs: v is missing; item 2 of xs: v is missing; item 3 of xs: v is missing; and 2 more"} with input as {"ergo/names": {"ergo/subject": five}} with data.ergo_params as {"min": "s"}
	two := {"xs": [{}, {}]}
	_min_said("some xs.v is at least $params.min", two) == {"cause": "unusable", "message": "$params.min is \"s\", which isn't a number; item 1 of xs: v is missing; item 2 of xs: v is missing"} with input as {"ergo/names": {"ergo/subject": two}} with data.ergo_params as {"min": "s"}
	mixed := {"xs": [{"v": null}, {"v": 1}]}
	_min_said("every xs.v is at least $params.min", mixed) == {"cause": "unusable", "message": "$params.min is \"s\", which isn't a number; item 1 of xs: v is null"} with input as {"ergo/names": {"ergo/subject": mixed}} with data.ergo_params as {"min": "s"}
}

test_a_named_by_key_after_the_phrase_that_cant_be_read_leaves_the_items_to_say_their_own_problems_as_path_ref_step_says if {
	check := ergo._s_written_check("every rs.zz is m named by $input.k")
	rs := {"m": {"a": "a"}, "rs": [{"v": 1}, {"v": 2}]}
	r := ergo._walk_row(check, rs) with input as {"ergo/names": {"ergo/subject": rs}} with data.ergo_document as {"k": null}
	ergo._leaf_root_flaw(check, rs) != "" with input as {"ergo/names": {"ergo/subject": rs}} with data.ergo_document as {"k": null}
	r.cause == "absent"
	not "root_msgs" in object.keys(r)
}

test_an_every_or_some_reads_an_alias_key_of_its_whose_before_any_item_so_an_empty_list_fails_on_it if {
	whose := [{"op": "compare", "cmp": "eq", "left": ["zz"], "right": ["m", {"named_by": "x"}]}]
	subj := {"es": []}
	every c in [
		[3, "unusable", "x is 3, which isn't text"],
		[{"k": 3}, "unusable", "x is {\"k\": 3}, which isn't text"],
		[null, "null", "x is null"],
	] {
		every pair in [
			[{"op": "every", "path": ["es"], "if_any": true, "whose": whose, "check": {"op": "present", "path": ["x"]}}, [c[2]]],
			[{"op": "some", "path": ["es"], "if_any": false, "whose": whose, "check": {"op": "present", "path": ["x"]}}, [c[2], "es is []"]],
		] {
			r := ergo._walk_row(pair[0], subj) with input as {"ergo/names": {"ergo/subject": subj, "x": c[0]}}
			r.cause == c[1]
			[m.text | some m in r.root_msgs] == pair[1]
		}
	}
}

test_an_every_or_some_reads_a_subject_key_of_its_whose_before_any_item_and_still_says_an_empty_list_without_if_any if {
	every c in [
		[{}, "absent", "pr.key is missing"],
		[{"key": null}, "null", "pr.key is null"],
		[{"key": 3}, "unusable", "pr.key is 3, which isn't text"],
	] {
		pr := object.union({"tests": []}, c[0])
		_subject_keyed_said("every", true, pr) == {"cause": c[1], "message": c[2]} with input as {"ergo/names": {"ergo/subject": pr}}
		every op in ["every", "some"] {
			_subject_keyed_said(op, false, pr) == {"cause": c[1], "message": concat("; ", [c[2], "tests is []"])} with input as {"ergo/names": {"ergo/subject": pr}}
		}
	}
}

_subject_keyed_said(op, if_any, subj) := {"cause": r.cause, "message": ergo._m_walk_outcome(check, subj, r).message} if {
	check := {"check": {"op": "present", "path": ["x"]}, "if_any": if_any, "op": op, "path": ["tests"], "whose": [{"op": "equals", "path": ["m", {"named_by_field": "\u0003pr\u0003key"}], "value": 1}]}
	r := ergo._walk_row(check, subj)
}

test_a_walk_lists_its_failed_items_in_list_order_even_when_a_later_item_failed_on_a_read_outside_it if {
	fails := [
		{"path": ["$$input", "m"], "item": ["xs", 2], "cause": "absent", "value": null, "at": "~~/m"},
		{"path": ["xs", 0, "tags"], "item": ["xs", 0], "cause": "not_an_object", "value": null, "at": "~~/xs/0"},
	]
	[f.item | some f in ergo._walk_failed("not_an_object", fails, ["xs"])] == ["item 1 of xs", "item 3 of xs"]
}

test_a_walk_through_a_for_alias_leaves_a_root_after_the_phrase_to_the_for_line_so_each_item_keeps_its_own_cause_as_for_roots_says if {
	check := ergo._s_written_check({"for": "every ws as w", "assert": "every w.xs.v is at least $params.min"}).checks[0]
	w := {"xs": [{}, {}]}
	subj := {"ws": [w]}
	names := {"ergo/subject": subj, "w": w, "$at": {"names": {"w": "/ws/0"}}}
	ergo._leaf_root_flaw(check, subj) == "unusable" with input as {"ergo/names": names} with data.ergo_params as {"min": "s"}
	r := ergo._walk_row(check, subj) with input as {"ergo/names": names} with data.ergo_params as {"min": "s"}
	r.cause == "absent"
	not "root_msgs" in object.keys(r)
}

test_an_item_whose_walked_field_is_missing_reads_as_absent_even_when_the_check_fails_it_with_value if {
	r := ergo._walk_row(ergo._s_written_check("every xs.v exists"), {"xs": [{"v": 1}, {}, {"v": null}]})
	[[f.cause, object.get(f, "read_outcome", "")] | some f in r.fails] == [["value", "absent"], ["value", ""]]
}

test_an_exists_condition_that_finds_its_field_missing_leaves_the_item_out_whatever_the_other_conditions_give if {
	every s in ["every xs whose v exists and whose v is 1 exists", "every xs whose v is 1 and whose v exists exists"] {
		r := ergo._walk_row(ergo._s_written_check(s), {"xs": [{"v": 1}, {"v": null}, {"w": 2}]})
		r.cause == "satisfied"
		r.fails == []
	}
}

test_an_exists_condition_does_not_leave_out_an_item_it_cannot_read if {
	every s in ["every xs whose v exists and whose v is 1 exists", "every xs whose v is 1 and whose v exists exists"] {
		r := ergo._walk_row(ergo._s_written_check(s), {"xs": [{"v": 1}, "s", null]})
		[f.cause | some f in r.fails] == ["not_an_object", "not_an_object"]
	}
}

test_an_exists_condition_on_the_value_walked_leaves_out_an_item_where_the_value_is_missing if {
	every s in ["every xs.v that exists is 1", "every xs.v that is 1 and that exists is 1"] {
		r := ergo._walk_row(ergo._s_written_check(s), {"xs": [{"v": 1}, {}, {"v": null}]})
		r.cause == "satisfied"
		r.fails == []
	}
}

test_an_exists_condition_on_one_field_does_not_leave_out_an_item_another_condition_cannot_read if {
	r := ergo._walk_row(ergo._s_written_check("every xs whose w exists and whose v is 1 exists"), {"xs": [{"v": 1, "w": 1}, {"v": null, "w": 1}]})
	[f.cause | some f in r.fails] == ["null"]
}

_kept_model(text) := ergo._s_model(ergo._sentence(text).assertions[0])

_kept_row(text, subj) := r if {
	r := ergo._walk_row(_kept_model(text), subj) with data.ergo_document as {} with data.ergo_params as {} with input as {"ergo/names": {}}
}

test_an_item_that_fails_on_its_field_is_said_and_listed_as_the_dot_path_says_and_lists_it if {
	subj := {"tests": [{"kind": "unit", "status": "passed"}, {"kind": "unit", "status": "failed"}, {"kind": "unit"}]}
	kept := _kept_row(`every status of tests whose kind is "unit" is "passed"`, subj)
	dotted := _kept_row(`every tests.status is "passed"`, subj)
	kept.cause == dotted.cause
	kept.failed == dotted.failed
}

test_the_row_shows_the_field_of_each_item_the_whose_keeps_under_the_words_of_the_sentence if {
	subj := {"tests": [{"kind": "unit", "status": "passed"}, {"kind": "e2e", "status": "failed"}, {"kind": "unit"}, {"kind": "unit", "status": "failed"}]}
	r := _kept_row(`every status of tests whose kind is "unit" is "passed"`, subj)
	[i.name | some i in r.inputs] == [`status of tests whose kind is "unit"`, "tests[]"]
	r.inputs[0].value == ["passed", null, "failed"]
	r.inputs[0].locations == ["~~/tests/0/status", "~~/tests/2", "~~/tests/3/status"]
}

_kept_row_on(text, subj, params) := r if {
	r := ergo._walk_row(ergo._rooted(ergo._s_written_check(text)), subj) with data.ergo_document as {} with data.ergo_params as params with input as {"ergo/names": {"ergo/subject": subj}}
}

test_a_that_in_front_of_the_list_reads_both_sides_of_its_condition_on_the_field_as_the_dot_path_does if {
	every pair in [
		[`every status that is not k of tests whose kind is "unit" is "passed"`, `every tests.status that is not k is "passed"`, [{"kind": "unit", "status": "passed", "k": "skipped"}]],
		[`every v.n that is at least m of tests whose kind is "unit" exists`, `every tests.v.n that is at least m exists`, [{"kind": "unit", "v": {"n": 1, "m": 1}, "m": 5}]],
	] {
		kept := _kept_row_on(pair[0], {"tests": pair[2]}, {})
		dotted := _kept_row_on(pair[1], {"tests": pair[2]}, {})
		kept.cause == dotted.cause
		[f.msg | some f in kept.fails] == [f.msg | some f in dotted.fails]
	}
}

test_a_field_in_front_of_the_list_named_like_a_name_on_the_right_is_said_as_the_walked_path if {
	subj := {"status": "passed", "tests": [{"kind": "unit", "status": "passed"}, {"kind": "unit", "status": "failed"}]}
	kept := _kept_row_on(`every status of tests whose kind is "unit" is status`, subj, {})
	dotted := _kept_row_on(`every tests.status is status`, subj, {})
	[f.msg | some f in kept.fails] == [`item 2 of tests: tests.status is "failed", and status is "passed"`]
	[f.msg | some f in kept.fails] == [f.msg | some f in dotted.fails]
}

_left_out_prs := [{"state": "open", "commits": [{"sha": "bad"}, 3, []]}]

test_a_list_along_the_field_is_walked_in_each_item_the_whose_keeps_as_the_dot_path_walks_it if {
	every c in [
		[`every commits.sha of prs whose state is "merged" is "ok"`, `every prs.commits.sha is "ok"`, [{"state": "merged", "commits": [{"sha": "ok"}, {"sha": "bad"}]}, {"state": "merged", "commits": [{}, {"sha": null}, {"sha": 3}, null]}]],
		[`every commits.sha of prs whose state is "merged" is "ok"`, `every prs.commits.sha is "ok"`, [{"state": "merged", "commits": [{"sha": "ok"}]}, {"state": "merged", "commits": []}, {"state": "merged", "commits": null}, {"state": "merged"}, {"state": "merged", "commits": "x"}]],
		[`some commits.sha of prs whose state is "merged" is "ok"`, `some prs.commits.sha is "ok"`, [{"state": "merged", "commits": [{"sha": "bad"}]}, {"state": "merged", "commits": [{}]}]],
		[`every commits.sha of prs whose state is "merged" exists`, `every prs.commits.sha exists`, [{"state": "merged", "commits": [{"sha": "a"}, {}, {"sha": null}]}]],
		[`every costs of prs whose state is "merged" is at least 5`, `every prs.costs is at least 5`, [{"state": "merged", "costs": [7, 1]}, {"state": "merged", "costs": [8]}]],
	] {
		kept := _kept_row(c[0], {"prs": array.concat(c[2], _left_out_prs)})
		dotted := _kept_row(c[1], {"prs": c[2]})
		kept.cause == dotted.cause
		kept.failed == dotted.failed
		[f.msg | some f in kept.fails] == [f.msg | some f in dotted.fails]
	}
}

test_every_distinct_over_a_field_of_the_kept_items_checks_each_value_of_the_field_once_as_the_dot_path_does if {
	every c in [
		[`every distinct sha of prs whose state is "merged" is "ok"`, `every distinct prs.sha is "ok"`, [{"state": "merged", "sha": "ok"}, {"state": "merged", "sha": "bad"}, {"state": "merged", "sha": "bad"}, {"state": "merged", "sha": "ok"}, {"state": "merged", "sha": "worse"}]],
		[`every distinct commits.sha of prs whose state is "merged" is "ok"`, `every distinct prs.commits.sha is "ok"`, [{"state": "merged", "commits": [{"sha": "bad"}, {"sha": "ok"}]}, {"state": "merged", "commits": [{"sha": "bad"}, {}]}]],
	] {
		kept := _kept_row(c[0], {"prs": array.concat(c[2], [{"state": "open", "sha": "bad", "commits": [{"sha": "bad"}]}])})
		dotted := _kept_row(c[1], {"prs": c[2]})
		kept.cause != "satisfied"
		kept.cause == dotted.cause
		kept.failed == dotted.failed
		[f.msg | some f in kept.fails] == [f.msg | some f in dotted.fails]
	}
}

test_the_entry_of_the_kept_fields_under_every_distinct_holds_each_copy if {
	subj := {"tests": [{"kind": "unit", "status": "passed"}, {"kind": "e2e", "status": "x"}, {"kind": "unit", "status": "passed"}]}
	r := _kept_row(`every distinct status of tests whose kind is "unit" is "passed"`, subj)
	r.inputs[0].value == ["passed", "passed"]
	r.inputs[0].locations == ["~~/tests/0/status", "~~/tests/2/status"]
}

test_an_item_the_whose_cant_decide_fails_with_its_cause_when_the_field_walks_a_list if {
	every c in [
		[[{"state": "merged", "commits": [{"sha": "ok"}]}, {"commits": [{"sha": "ok"}]}], "absent"],
		[[{"state": "merged", "commits": [{"sha": "ok"}]}, {"state": null, "commits": []}], "null"],
		[[{"state": "merged", "commits": [{"sha": "ok"}]}, 3], "not_an_object"],
	] {
		r := _kept_row(`every commits.sha of prs whose state is "merged" is "ok"`, {"prs": c[0]})
		r.cause == c[1]
		[f.item | some f in r.fails] == [["prs", 1]]
	}
}

test_the_entry_of_the_kept_fields_holds_each_end_of_a_list_along_the_field_in_list_order if {
	r := _kept_row(`every commits.sha of prs whose state is "merged" is "ok"`, {"prs": [
		{"state": "merged", "commits": [{"sha": "ok"}, {}]},
		{"state": "open", "commits": [{"sha": "no"}]},
		{"state": "merged", "commits": []},
		{"state": "merged", "commits": [{"sha": "ok"}]},
	]})
	[i.name | some i in r.inputs] == [`commits.sha of prs whose state is "merged"`, "prs[]"]
	r.inputs[0].value == ["ok", null, "ok"]
	r.inputs[0].locations == ["~~/prs/0/commits/0/sha", "~~/prs/0/commits/1", "~~/prs/3/commits/0/sha"]
	count(r.inputs[1].value) == 4
}

test_a_named_by_key_in_the_field_is_read_from_the_subject_as_the_dot_path_reads_it if {
	tests := [
		{"kind": "unit", "k": "b", "m": {"a": 1, "b": 2}, "n": {"a": 2, "b": 1}},
		{"kind": "unit", "k": "b", "m": {"a": 2, "b": 1}, "n": {"a": 1, "b": 2}},
		{"kind": "unit", "m": {}},
	]
	subj := {"key": "a", "tests": array.concat(tests, [{"kind": "e2e", "m": {"a": 9, "key": "a"}}]), "units": tests}
	every pair in [
		[`every m named by key of tests whose kind is "unit" is 1`, `every units.m named by key is 1`],
		[`some m named by $params.k of tests whose kind is "unit" is 1`, `some units.m named by $params.k is 1`],
		[`every m named by key that is not 2 of tests whose kind is "unit" is 1`, `every units.m named by key that is not 2 is 1`],
	] {
		kept := _kept_row_on(pair[0], subj, {"k": "a"})
		dotted := _kept_row_on(pair[1], subj, {"k": "a"})
		kept.cause == dotted.cause
		[replace(f.msg, "units", "tests") | some f in kept.fails] == [replace(f.msg, "units", "tests") | some f in dotted.fails]
	}
}

test_a_quoted_field_that_starts_with_a_dollar_is_walked_and_keyed_in_each_kept_item_as_the_dot_path_does if {
	prs := [{"state": "merged", "$c": [{"sha": "ok"}, {"sha": "bad"}]}, {"state": "merged", "$c": [{"sha": "ok"}]}]
	tests := [{"kind": "unit", "$m": {"a": 1}}, {"kind": "unit", "$m": {"a": 1}}]
	subj := {"key": "a", "prs": array.concat(prs, [{"state": "open", "$c": 3}]), "merged": prs, "tests": array.concat(tests, [{"kind": "e2e", "$m": 5}]), "units": tests}
	every pair in [
		[`every "$c".sha of prs whose state is "merged" is "ok"`, `every merged."$c".sha is "ok"`],
		[`some "$c".sha of prs whose state is "merged" is "bad"`, `some merged."$c".sha is "bad"`],
		[`every "$c".sha that is "ok" of prs whose state is "merged", if any, is "ok"`, `every merged."$c".sha that is "ok", if any, is "ok"`],
		[`every "$m" named by key of tests whose kind is "unit", if any, is 2`, `every units."$m" named by key, if any, is 2`],
		[`every "$m" named by key that is 1 of tests whose kind is "unit", if any, is 2`, `every units."$m" named by key that is 1, if any, is 2`],
	] {
		kept := _kept_row_on(pair[0], subj, {})
		dotted := _kept_row_on(pair[1], subj, {})
		kept.cause == dotted.cause
		[replace(f.msg, "merged", "prs") | some f in kept.fails] == [replace(replace(f.msg, "merged", "prs"), "units", "tests") | some f in dotted.fails]
	}
}

test_a_key_of_an_item_that_starts_with_a_dollar_is_read_as_a_key_and_not_as_a_name if {
	subj := {"key": "a", "tests": [{"$x": 1, "$m": {"a": 1}}, {"$x": 1, "$m": {"a": 1}}]}
	every c in [
		[`every tests."$x" is 1`, "satisfied", []],
		[`every tests."$x" is 2`, "value", [`item 1 of tests: "$x" is 1`, `item 2 of tests: "$x" is 1`]],
		[`every tests."$m" named by key is 1`, "satisfied", []],
		[`every tests."$m" named by key, if any, is 2`, "value", [`item 1 of tests: "$m".a is 1`, `item 2 of tests: "$m".a is 1`]],
	] {
		r := _kept_row_on(c[0], subj, {})
		r.cause == c[1]
		[f.msg | some f in r.fails] == c[2]
	}
}

test_the_entry_of_the_kept_fields_holds_the_field_of_each_kept_item_when_the_field_is_quoted_and_starts_with_a_dollar if {
	r := _kept_row(`every "$x" of tests whose kind is "unit" is 1`, {"tests": [{"kind": "unit", "$x": 1}, {"kind": "e2e", "$x": 3}, {"kind": "unit", "$x": 1}]})
	r.cause == "satisfied"
	r.inputs[0].name == `"$x" of tests whose kind is "unit"`
	r.inputs[0].value == [1, 1]
}

test_a_quoted_field_that_starts_with_a_dollar_fails_on_a_key_that_cant_be_read_as_a_bare_field_does if {
	every key in [null, 3] {
		subj := {"key": key, "tests": [{"kind": "unit", "$m": {"a": 1}, "m": {"a": 1}}]}
		quoted := _kept_row_on(`every "$m" named by key of tests whose kind is "unit" is 1`, subj, {})
		bare := _kept_row_on(`every m named by key of tests whose kind is "unit" is 1`, subj, {})
		quoted.cause == bare.cause
	}
}

test_each_item_the_whose_keeps_reads_the_field_in_front_of_the_list_from_itself_along_the_steps_of_the_field if {
	every pair in [
		[`every status of tests whose kind is "unit" is "passed"`, ["status"]],
		[`every v.n of tests whose kind is "unit" exists`, ["v", "n"]],
		[`every "$c".sha of tests whose kind is "unit" is "ok"`, [{"literal": "$c"}, "sha"]],
	] {
		check := ergo._rooted(ergo._s_written_check(pair[0]))
		ergo._walk_field_source(check) == {"from": "item", "path": check.path, "steps": pair[1]}
	}
}

_aliased_kept_row(line, text, subj, names) := r if {
	check := ergo._rooted(ergo._s_written_check({"for": line, "assert": text}).checks[0])
	r := ergo._walk_row(check, subj) with data.ergo_document as {} with data.ergo_params as {} with input as {"ergo/names": names}
}

test_each_item_the_whose_keeps_reads_the_field_in_front_of_the_list_from_the_for_alias_of_the_same_name if {
	subj := {"envs": [{"sha": "ok"}], "prs": [{"state": "merged", "commits": {"sha": "bad"}}, {"state": "open"}], "tests": [{"kind": "unit", "e": "failed"}, {"kind": "e2e"}]}
	at := {"names": {"e": "~~/envs/0", "commits": "~~/envs/0"}}
	bare := _aliased_kept_row("every envs as e", `every e of tests whose kind is "unit" is "passed"`, subj, {"ergo/subject": subj, "e": "passed", "$at": at})
	bare.cause == "satisfied"
	dotted := _aliased_kept_row("every envs as commits", `every commits.sha of prs whose state is "merged" is "ok"`, subj, {"ergo/subject": subj, "commits": {"sha": "ok"}, "$at": at})
	dotted.cause == "satisfied"
}

test_a_field_in_front_of_the_list_read_from_the_for_alias_lists_no_entry_because_an_alias_value_is_never_listed if {
	subj := {"envs": [{"sha": "ok"}], "prs": [{"state": "merged", "commits": {"sha": "bad"}}], "tests": [{"kind": "unit", "e": "failed"}]}
	at := {"names": {"e": "~~/envs/0", "commits": "~~/envs/0"}}
	bare := _aliased_kept_row("every envs as e", `every e of tests whose kind is "unit" is "passed"`, subj, {"ergo/subject": subj, "e": "passed", "$at": at})
	[i | some i in bare.inputs; i.name == `e of tests whose kind is "unit"`] == []
	dotted := _aliased_kept_row("every envs as commits", `every commits.sha of prs whose state is "merged" is "ok"`, subj, {"ergo/subject": subj, "commits": {"sha": "ok"}, "$at": at})
	[i | some i in dotted.inputs; i.name == `commits.sha of prs whose state is "merged"`] == []
}

test_an_item_that_carries_an_alias_location_is_located_there_and_not_from_the_trail if {
	ergo._walk_at({"trail": [{"a": "$input.xs", "c": ["xs"], "v": []}]}, {"c": ["xs", 0, "v"], "v": 1, "alias_at": "$input.ys[0].v"}) == "$input.ys[0].v"
}
