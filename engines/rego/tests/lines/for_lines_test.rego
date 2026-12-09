package ergo_test

import data.ergo
import rego.v1

test_a_for_row_with_no_failed_item_says_what_the_empty_list_found if {
	ergo._for_item_parts({"items": [{"path": ["xs"]}]}, {"xs": []}, {"cause": "value", "failed": []}, []) == ["xs is []"]
}

test_a_root_message_said_inside_another_is_not_said_again if {
	ergo._with_roots(["x is 1"], ["y is missing"]) == ["y is missing", "x is 1"]
	ergo._with_roots(["y is missing", "x is 1"], ["y is missing"]) == ["y is missing", "x is 1"]
	ergo._with_roots(["item 1 of xs: y is missing"], ["y is missing"]) == ["item 1 of xs: y is missing"]
}

test_a_for_row_that_only_names_roots_has_no_item_text if {
	ergo._for_item_parts({}, {}, {"root_msgs": ["a"], "failed": []}, ["a"]) == []
}

test_a_second_for_roots_problem_is_added_to_the_row_in_every_state_the_row_can_be_in if {
	xs := [{"fl": "absent", "ms": ["m"]}]
	ergo._for_second_rooted({"cause": "value", "failed": [{}]}, xs) == {"cause": "absent", "failed": [{}], "other_roots": ["m"]}
	ergo._for_second_rooted({"cause": "value", "failed": [{"failed_assertions": [1]}]}, xs) == {"cause": "absent", "failed": [], "root_msgs": ["m"]}
	ergo._for_second_rooted({"cause": "unusable", "failed": [{"failed_assertions": [1]}]}, xs) == {"cause": "unusable", "failed": [{"failed_assertions": [1]}], "other_roots": ["m"]}
}

test_a_root_said_once_is_not_said_again_under_an_item_and_its_count_of_more_goes_with_it if {
	ergo._for_deduped("item 2 of pos: name is missing; item 1 of ms: item 2 of pos: name is missing; item 1 of ms: and 2 more") == "item 2 of pos: name is missing"
	ergo._for_deduped("item 1 of ms: v is missing; item 1 of ms: and 2 more") == "item 1 of ms: v is missing; item 1 of ms: and 2 more"
}

test_a_for_line_keeps_that_a_member_walk_wanted_an_object if {
	ergo._for_failed_flags({"msg": "an object"}).wants == "an object"
	not ergo._for_failed_flags({"msg": "a list"}).wants
	not ergo._for_failed_flags({}).wants
}

test_a_for_line_drops_a_member_clause_that_only_repeats_a_text_or_says_how_many_more if {
	not ergo._for_led_once("member a of xs: $params.k is missing", ["member b of ys: $params.k is missing"])
	ergo._for_led_once("member a of xs: member b of ys is 1", ["member b of ys is 1"])
	ergo._for_led_more("member a of xs: and 2 more")
	not ergo._for_led_more("member a of xs: v is 1")
}

test_an_item_of_the_second_list_keeps_that_a_member_walk_wanted_an_object if {
	check := {"items": [{"as": "r", "path": ["rs"]}, {"as": "y", "path": ["$r", "s"]}]}
	f := {"path": ["$r", "s"], "item": ["$r", "s"], "cause": "unusable", "value": [1], "msg": "an object"}
	ergo._for_unchecked_item(check, f).wants == "an object"
	not ergo._for_unchecked_item(check, object.union(f, {"msg": "a list"})).wants
}

_second_list_outcome(line, subj) := object.get([i | some i in ergo._for_inputs(check, subj, {}, check.items[0], ergo._for_walk(check.items[0], subj, {})); startswith(i.name, "x.ys")][0], "ergo/outcome", "usable") if {
	check := ergo._s_written_check({"for": line, "assert": "y is 1"})
}

test_a_second_member_walk_that_finds_no_object_at_any_end_says_its_worst_stop_in_any_order if {
	member := "every xs as x, every member of x.ys as y"
	_second_list_outcome(member, {"xs": [{"ys": [1]}]}) == "unusable"
	_second_list_outcome(member, {"xs": [{"ys": 3}, {"ys": null}]}) == "unusable"
	_second_list_outcome(member, {"xs": [{"ys": null}, {"ys": 3}]}) == "unusable"
	_second_list_outcome(member, {"xs": [{"ys": null}, {}]}) == "absent"
	_second_list_outcome(member, {"xs": [{"ys": {"a": 1}}, {"ys": 3}]}) == "usable"
	_second_list_outcome(member, {"xs": [{"ys": {}}, {"ys": 3}]}) == "usable"
	_second_list_outcome(member, {"xs": [null, {"ys": 3}]}) == "usable"
}

_root_clauses_of(line, sentences, subj, params) := cs if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	cs := ergo._for_root_clauses(check, subj) with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as params
}

test_for_root_clauses_give_each_sentence_its_own_group if {
	_root_clauses_of("every xs as x", ["x.v is at least $params.b", "x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}) == [
		ergo._m_root_in("$params.b", "absent", "$params.b is missing", 3),
		ergo._m_root_in("$params.a", "unusable", `$params.a is "s", which isn't a number`, 4),
	]
}

test_for_root_clauses_put_the_lines_whose_roots_first if {
	_root_clauses_of("every xs whose v is at least $params.min as x", ["x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}) == [
		ergo._m_root_in("$params.min", "absent", "$params.min is missing", 1),
		ergo._m_root_in("$params.a", "unusable", `$params.a is "s", which isn't a number`, 2),
	]
}

test_for_root_clauses_put_the_sentences_that_read_no_alias_before_the_lines_whose if {
	_root_clauses_of("every xs whose v is at least $params.min as x", ["x.w is at least $params.a", "$params.b is 1"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}) == [
		ergo._m_root_in("$params.min", "absent", "$params.min is missing", 2),
		ergo._m_root_in("$params.a", "unusable", `$params.a is "s", which isn't a number`, 3),
		ergo._m_root_in("$params.b", "absent", "$params.b is missing", 1),
	]
}

test_for_root_clauses_say_a_root_the_whose_and_a_sentence_without_an_alias_read_in_the_sentences_group if {
	_root_clauses_of("every xs whose v is at least $params.min as x", ["$params.min is at least 1", "x.w is 1"], {"xs": [{"v": 1, "w": 1}]}, {}) == [ergo._m_root_in("$params.min", "absent", "$params.min is missing", 0)]
}

test_for_root_clauses_keep_a_value_that_holds_a_semicolon_whole if {
	_root_clauses_of("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": "a; b"}]}, {"min": "s; t"}) == [ergo._m_root_in("$params.min", "unusable", `$params.min is "s; t", which isn't a number`, 2)]
}

_roots_said_today(line, sentences, subj, params) := {x[1] | some x in said} if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	said := ergo._walk_root_said(check, subj) with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as params
}

_said_parts_match(line, sentences, subj, params) if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	parts := ergo._for_said_parts(check, subj) with input as names with data.ergo_params as params
	parts.all == ergo._walk_root_said(check, subj) with input as names with data.ergo_params as params
	parts.said == [ergo._walk_root_said(ergo._for_one_sentence(check, c), subj) | some c in check.checks] with input as names with data.ergo_params as params
	parts.all != []
}

test_a_for_line_reads_its_roots_once_for_the_line_and_for_each_sentence if {
	_said_parts_match("every xs as x", ["x.v is $params.a", "x.v is $params.b"], {"xs": [{"v": 1}]}, {"a": null})
	_said_parts_match("every xs whose v is at least $params.min as x", ["x.w is 1", "z is 1", "approved_by is a non-empty string"], {"xs": [{"v": 1, "w": 2}]}, {"min": "s"})
	_said_parts_match("every xs as x", ["count of x.ys whose k is $params.k is 1", "every x.ys whose n is $params.n exists"], {"xs": [{"ys": [{"k": 1}]}]}, {})
}

test_a_for_line_says_a_subject_key_of_its_second_whose_that_isnt_text_among_the_roots_it_read if {
	every row in [
		["every xs as x, every tests whose v equals x.m named by k, if any, as t", [{"v": 1}]],
		["every xs as x, first of tests whose v equals x.m named by k as t", [{"v": 1}]],
		["every xs as x, first of tests whose v equals x.m named by k as t", []],
	] {
		every pair in [[3, "pr.key is 3, which isn't text"], [true, "pr.key is true, which isn't text"], [{"o": 1}, `pr.key is {"o": 1}, which isn't text`]] {
			subj := {"key": pair[0], "xs": [{}], "tests": row[1]}
			names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
			check := _subject_written({"for": row[0], "assert": "t exists"})
			parts := ergo._for_said_parts(check, subj) with input as names
			["unusable", pair[1]] in parts.all
			parts.all == ergo._walk_root_said(check, subj) with input as names
		}
	}
}

test_a_for_row_hands_the_roots_it_read_to_its_message if {
	check := ergo._s_written_check({"for": "every tests as t", "assert": ["t.ok is true", "approved_by is a non-empty string"]})
	subj := {"tests": [{"ok": false}]}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as names
	r["ergo/root_said"] == [[], [["absent", "approved_by is missing"]]]
	ergo._for_row_said(check, subj, object.union(r, {"ergo/root_said": [[["absent", "a is missing"]], []]})) == {0: [["absent", "a is missing"]], 1: []} with input as names
	approved := {"tests": [{"ok": false}], "approved_by": "a"}
	approved_names := {"ergo/names": {"ergo/subject": approved, "$at": {"names": {}}}}
	plain := ergo._for_freed(check, approved, ergo._for_row_raw(check, approved)) with input as approved_names
	ergo._for_row_said(check, approved, object.union(plain, {"ergo/root_said": [[["absent", "a is missing"]], []]})) == {0: [["absent", "a is missing"]]} with input as approved_names
}

_on_tree(line, sentences, subj, params) if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as {"ergo/names": names} with data.ergo_params as params
	ergo._for_on_tree(check, r) with input as {"ergo/names": names} with data.ergo_params as params
}

test_a_one_list_for_row_with_nothing_read_outside_it_that_fails_takes_its_message_from_the_tree if {
	_on_tree("every xs as x", ["x.v is 1", "z is 1"], {"xs": [{"v": 2}], "z": 2}, {})
	_on_tree("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": 0}]}, {"min": 1})
	_on_tree("first of xs sorted by t as x", ["x.v is 1"], {"xs": [{"t": 1, "v": 2}]}, {})
	_on_tree("every xs[0].ys as y", ["y.v is 1"], {"xs": [{"ys": [{"v": 2}]}]}, {})
}

test_a_for_row_keeps_its_message_off_the_tree_while_the_tree_cant_say_its_roots_keys_or_second_list if {
	not _on_tree("every xs as x, every x.ys as y", ["y.v is 1"], {"xs": [{"ys": [{"v": 2}]}]}, {})
	not _on_tree("every xs as x", ["every x.ys.n is 1", "every x.ys.m is 1"], {"xs": [{"ys": [{"n": 2, "m": 2}]}]}, {})
	not _on_tree("every xs as x", ["every x.ys exists", "sum of x.ys.n is 3"], {"xs": [{"ys": [{"n": 1}, null]}]}, {})
}

test_a_one_list_for_row_with_a_root_that_fails_takes_its_message_from_the_tree if {
	_on_tree("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": 0}]}, {"min": "s"})
	_on_tree("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": 0}]}, {})
	_on_tree("every xs whose v is at least $params.min as x", ["x.w is 1"], {"xs": [{"v": 1, "w": 2}, {"w": 1}]}, {"min": "s"})
	_on_tree("every xs as x", ["x.v is $params.a", "x.v is $params.b"], {"xs": [{"v": 1}]}, {"a": null})
}

test_a_for_row_run_again_to_read_its_walked_roots_takes_its_message_from_the_tree_when_a_root_fails if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": "x.v is at least $params.min"})
	subj := {"xs": [{"v": 0}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as {"ergo/names": names} with ergo._walk_roots_on as true
	ergo._for_on_tree(check, r) with input as {"ergo/names": names} with ergo._walk_roots_on as true
	_on_tree("every xs as x", ["x.v is 1"], {"xs": [{"v": 0}]}, {}) with ergo._walk_roots_on as true
}

test_a_for_row_whose_named_by_key_is_its_alias_keeps_its_message_off_the_tree_while_its_whose_reads_a_list_outside_the_item if {
	not _on_tree("every xs whose v is in $params.os.name, if any, as x", ["x.v named by x.k is 1"], {"xs": [null]}, {})
	not _on_tree("every xs whose v is in $params.os.name as x", ["count of x.v named by x.k is 1"], {"xs": ["s", {"v": 1}]}, {})
	_on_tree("every xs whose v is in $params.os.name as x", ["x.w is 1"], {"xs": [null]}, {})
	_on_tree("every xs whose v is at least $params.min as x", ["x.v named by x.k is 1"], {"xs": [null]}, {})
}

test_a_whose_that_compares_with_a_list_read_from_a_parent_subject_reads_a_list_outside_the_item if {
	whose := {"cmp": "in", "left": ["v"], "op": "compare", "right": ["$commit", "ys"]}
	ergo._for_reads_a_list_outside(whose)
	not ergo._for_reads_a_list_outside(object.union(whose, {"right": ["ys"]}))
	check := {"items": [{"as": "x", "if_any": false, "path": ["xs"], "q": "every", "whose": [whose]}], "checks": [{"op": "equals", "path": ["$x", "v", {"named_by": "x"}, "k"], "value": 1}]}
	ergo._for_alias_key_beside_a_list_outside(check)
}

test_a_for_row_whose_list_or_sort_key_has_a_step_from_params_takes_its_message_from_the_tree if {
	_on_tree("every o named by $params.k as x", ["x is 1"], {"o": {"a": [2]}}, {"k": "a"})
	_on_tree("first of xs sorted by m named by $params.k as x", ["x.v is 1"], {"xs": [{"m": {"a": 1}, "v": 2}]}, {"k": "a"})
}

test_a_for_row_whose_whose_key_from_params_cant_be_read_takes_its_message_from_the_tree if {
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v exists", "z is 1"], {"z": 2, "es": [{"zz": 2, "m": {"a": 1}, "v": 1}]}, {})
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v exists", "z is 1"], {"z": 2, "es": [{"zz": 2, "m": {"a": 1}, "v": 1}]}, {"k": null})
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v is 1"], {"es": [{"zz": 1}]}, {"k": 3})
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v is 2"], {"es": [{"zz": 2, "m": {"a": 2}, "v": 1}]}, {"k": "a"})
}

test_a_for_row_on_the_tree_leaves_its_message_to_the_tree if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": "x.v is 1"})
	subj := {"xs": [{"v": 2}]}
	row := ergo._for_row(check, subj) with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	row.message == ""
	row["ergo/for_raw"].tree == true
	not "once" in object.keys(row["ergo/for_raw"])
}

test_a_for_row_whose_line_reads_its_item_whole_keeps_its_message_off_the_tree if {
	not _on_tree(`every ws that starts with "b" as w`, ["w is not empty"], {"ws": ["b", 3]}, {})
	not _on_tree("every xs that is at least c as x", ["x.n is 1"], {"c": 0, "xs": [1, {"c": 0, "n": 1}]}, {})
	_on_tree("every xs whose n is at least c as x", ["x.n is 1"], {"c": 0, "xs": [1, {"c": 0, "n": 2}]}, {})
}

test_a_for_row_whose_named_by_key_is_its_alias_read_whole_takes_its_message_from_the_tree if {
	_on_tree("every xs as m", ["m.k named by m.k is 1"], {"xs": [{"k": null}, {}, {"k": 1}]}, {})
	_on_tree("every xs as m", ["m is $params.l", "m.v named by m.v is 1"], {"xs": [null]}, {"l": 1})
	_on_tree("every xs as m", ["m.k is 2", "m.v named by m.k is 1"], {"xs": [{"k": null}]}, {})
	_on_tree("every xs as m", ["m.v named by z is 1"], {"z": "a", "xs": [{"v": {"a": 2}}]}, {})
}

test_a_compiled_for_row_whose_item_leaves_whose_out_says_what_the_written_row_says_on_the_tree if {
	written := ergo._s_written_check({"for": "every xs as x", "assert": ["x.v is 1", "z is 1"]})
	compiled := object.union(written, {"items": [object.remove(written.items[0], ["whose"])]})
	subj := {"xs": [{"v": 2}, {"v": 1}], "z": 3}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	said := [ergo._for_said(row) |
		some check in [written, compiled]
		row := ergo._for_row(check, subj) with input as {"ergo/names": names}
		row["ergo/for_raw"].tree == true
	] with input as {"ergo/names": names}
	[s.message | some s in said] == ["z is 3; item 1 of xs: x.v is 2", "z is 3; item 1 of xs: x.v is 2"]
}

test_a_for_row_whose_item_walks_one_list_takes_its_message_from_the_tree if {
	_on_tree("every xs as x", ["every x.ys.n is 1", "x.v is 1"], {"xs": [{"v": 2, "ys": [{"n": 2}]}]}, {})
	_on_tree("every xs as x", ["count of x.ys is 1", "every es.n is 1"], {"xs": [{"ys": []}], "es": [{"n": 2}]}, {})
}

test_for_root_clauses_name_the_roots_the_row_names_today if {
	rows := [
		["every xs as x", ["x.v is at least $params.b", "x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}],
		["every xs whose v is at least $params.min as x", ["x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}],
		["every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": "a; b"}]}, {"min": "s; t"}],
		["every xs as x", ["x.v is in $params.l", "count of x.ys whose n is at least $params.m is 0"], {"xs": [{"v": 1, "ys": [{"n": 1}]}]}, {"l": 3}],
		["every xs as x, every x.ys as y", ["y.n is at least $params.m", "x.v is $params.a"], {"xs": [{"v": 1, "ys": [{"n": 1}]}]}, {"a": null}],
		["every xs whose v is at least $params.min as x", ["every x.ys whose n is at least $params.k exists", "x.w is at least $params.min"], {"xs": [{"v": 1, "w": 1, "ys": [{"n": 1, "m": 1}]}]}, {"min": [1]}],
		["every xs whose v is at least $params.min as x", ["x.w is at least $params.a", "$params.b is 1", "$params.min is at least 1"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}],
	]
	every row in rows {
		texts := {c.text | some c in _root_clauses_of(row[0], row[1], row[2], row[3])}
		count(texts) > 0
		texts == _roots_said_today(row[0], row[1], row[2], row[3])
	}
}

test_for_root_clauses_say_a_root_two_sentences_read_once_in_the_first_of_their_groups if {
	_root_clauses_of("every xs as x", ["x.v is at least $params.b", "x.w is at least $params.a", "x.u is at least $params.b"], {"xs": [{"v": 1, "w": 1, "u": 1}]}, {"a": null}) == [
		ergo._m_root_in("$params.b", "absent", "$params.b is missing", 4),
		ergo._m_root_in("$params.a", "null", "$params.a is null", 5),
	]
}

test_an_empty_list_read_through_an_earlier_alias_fails_the_second_line_when_the_walked_roots_are_read_again if {
	subj := {"rows": [], "vs": [{"v": 1}], "ms": [{"v": 1, "ys": [], "ws": []}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	lines := [
		["every ms as m, every rows, if any, as r", "r.v is in m.ys.name"],
		["some ms as m, every rows, if any, as r", "r.v is in m.ys.name"],
		["every ms as m, every m.ws, if any, as w", "w.v is in m.ys.name"],
		["every ms as m, every vs whose v is 9, if any, as r", "r.v is in m.ys.name"],
		["every ms as m, every rows, if any, as r", "r.tags contains all of m.ys.name"],
	]
	every l in lines {
		check := ergo._s_written_check({"for": l[0], "assert": l[1]})
		ergo._for_row(check, subj).cause == "satisfied" with input as {"ergo/names": names}
		ergo._for_row(check, subj).cause == "value" with input as {"ergo/names": names} with ergo._walk_roots_on as true
	}
}

test_a_list_the_whose_leaves_nothing_of_is_said_after_a_sentence_that_reads_no_alias_beside_two_that_walk_the_item if {
	check := ergo._s_written_check({"for": "every xs whose v is 1 as x", "assert": ["every x.ys.n is 1", "every x.zs.ok is true", "z is 1"]})
	subj := {"xs": [{"v": 2}], "z": 2}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as {"ergo/names": names}
	"unfreed" in object.keys(r)
	ergo._for_item_parts(check, subj, r, ["z is 2"]) == [`xs is [{"v": 2}]`] with input as {"ergo/names": names}
	ergo._for_row(check, subj).message == `z is 2; xs is [{"v": 2}]` with input as {"ergo/names": names}
}

test_a_named_by_key_that_is_the_first_lines_alias_in_the_second_lines_whose_is_read_for_each_item_of_the_first_list_even_when_the_second_list_is_empty if {
	check := ergo._s_written_check({"for": "every xs as x, every es whose zz is m named by x, if any, as e", "assert": "e.v is 1"})
	every c in [
		[["q", 3], [["unusable", ["item 2 of xs: x is 3, which isn't text"]]]],
		[[{"k": 3}], [["unusable", [`item 1 of xs: x is {"k": 3}, which isn't text`]]]],
		[[null], [["null", ["item 1 of xs: x is null"]]]],
		[["q"], []],
	] {
		subj := {"xs": c[0], "es": []}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names}
	}
}

test_a_tally_root_a_key_names_in_the_lines_own_whose_is_said_once_and_under_no_item if {
	check := ergo._s_written_check({"for": "every xs whose n is at least count of member of $params.m named by $params.k, if any, as x", "assert": "x.n exists"})
	every xs in [[], [{"n": 5}, {"n": 1}]] {
		subj := {"xs": xs}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_said(ergo._for_row(check, subj)).message == `$params.m named by $params.k is "s", which isn't an object` with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": "s"}, "k": "a"}
	}
}

test_a_tally_of_the_first_lines_alias_in_the_second_lines_whose_is_said_once_for_the_item_of_the_first_list if {
	check := ergo._s_written_check({"for": "every ws as w, every w.ys whose n is at least count of w.v, if any, as y", "assert": "y.n exists"})
	subj := {"ws": [{"v": "s", "ys": [{"n": 5}, {"n": 1}]}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	ergo._for_said(ergo._for_row(check, subj)).message == `item 1 of ws: w.v is "s", which isn't a list or an object` with input as {"ergo/names": names}
}

test_a_tally_of_the_first_lines_alias_in_the_second_lines_whose_is_read_for_each_item_of_the_first_list_even_when_the_second_list_is_empty if {
	every c in [
		["count of", "s", [["unusable", [`item 1 of ws: w.z is "s", which isn't a list or an object`]]]],
		["count of", {"a": 1}, [["unusable", [`item 1 of ws: w.z is {"a": 1}, which isn't a list`]]]],
		["count of member of", [1], [["unusable", ["item 1 of ws: w.z is [1], which isn't an object"]]]],
		["sum of", [1, "x"], [["unusable", [`item 1 of ws: item 2 of w.z is "x", which isn't a number`]]]],
		["sum of member of", {"a": 1}, []],
		["count of", [1], []],
	] {
		check := ergo._s_written_check({"for": concat("", ["every ws as w, every w.ys whose n is at least ", c[0], " w.z, if any, as y"]), "assert": "y.n exists"})
		subj := {"ws": [{"z": c[1], "ys": []}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[2] with input as {"ergo/names": names}
	}
}

test_an_item_a_count_whose_cant_decide_over_the_first_lines_alias_is_said_for_each_item_of_the_first_list_even_when_the_second_list_is_empty if {
	check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": "count of y.zw whose k is 1 is at most x.n"})
	every c in [
		[{"k": "z"}, [["unusable", [`item 1 of ys: item 2 of y.zw: k is "z", which isn't a number`]]]],
		[{"k": null}, [["null", ["item 1 of ys: item 2 of y.zw: k is null"]]]],
		[{}, [["absent", ["item 1 of ys: item 2 of y.zw: k is missing"]]]],
		[3, [["not_an_object", ["item 1 of ys: item 2 of y.zw is 3, which isn't an object"]]]],
		[{"k": 2}, []],
	] {
		subj := {"ys": [{"zw": [{"k": 1}, c[0]]}], "xs": []}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names}
	}
}

test_the_first_lines_alias_of_the_wrong_type_on_the_right_of_a_count_whose_is_said_for_each_item_of_the_first_list_even_when_the_second_list_is_empty if {
	every c in [
		["count of zw whose k is at most y.rv is at most x.n", {"o": 1}, [["unusable", [`item 1 of ys: y.rv is {"o": 1}, which isn't a number`]]]],
		["count of zw whose k is at most y.rv is at most x.n", "s", [["unusable", [`item 1 of ys: y.rv is "s", which isn't a number`]]]],
		["sum of zw.k that is at most y.rv is at most x.n", {"o": 1}, [["unusable", [`item 1 of ys: y.rv is {"o": 1}, which isn't a number`]]]],
		["count of zw whose k starts with y.rv is at most x.n", {"o": 1}, [["unusable", [`item 1 of ys: y.rv is {"o": 1}, which isn't text`]]]],
		["count of zw whose k is in y.rv is at most x.n", "s", [["unusable", [`item 1 of ys: y.rv is "s", which isn't a list`]]]],
		["count of zw whose k is at most y.rv is at most x.n", null, [["null", ["item 1 of ys: y.rv is null"]]]],
		["count of zw whose k is at most y.rv is at most x.n", 1, []],
	] {
		check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": c[0]})
		subj := {"ys": [{"rv": c[1]}], "xs": [], "zw": [{"k": 1}, {"k": 2}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[2] with input as {"ergo/names": names}
	}
	check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": "count of zw whose k is at most y.rv is at most x.n"})
	subj := {"ys": [{}], "xs": [], "zw": [{"k": 1}, {"k": 2}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == [["absent", ["item 1 of ys: y.rv is missing"]]] with input as {"ergo/names": names}
}

test_a_sentence_that_reads_the_first_alias_still_says_the_missing_second_list_for_each_item_beside_the_key_of_the_second_lines_whose if {
	line := "every xs as x, every es whose zz is m named by x as e"
	every c in [
		["every es whose zz is m named by x, if any, exists", {"xs": [3, "s"]}, "es is missing; item 1 of xs: x is 3, which isn't text; item 1 of xs: es is missing; item 2 of xs: es is missing"],
		["every es whose zz is m named by x, if any, exists", {"xs": [3, "s"], "es": null}, "es is null; item 1 of xs: x is 3, which isn't text; item 1 of xs: es is null; item 2 of xs: es is null"],
		["every es, if any, exists", {"xs": [3, "s"]}, "es is missing; item 1 of xs: x is 3, which isn't text"],
	] {
		check := ergo._s_written_check({"for": line, "assert": c[0]})
		names := {"ergo/subject": c[1], "$at": {"names": {}}}
		ergo._for_row(check, c[1]).message == c[2] with input as {"ergo/names": names}
	}
}

test_a_count_that_reads_the_first_alias_says_the_missing_list_once_beside_a_root_of_the_second_line if {
	every c in [
		["every xs as x, every es as e", {"xs": [3, "q"], "es": null}, "es is null; item 1 of xs: x is 3, which isn't text"],
		["some xs as x, every es whose zz is m named by x, if any, as e", {"xs": ["q"], "es": null}, "es is null"],
	] {
		check := ergo._s_written_check({"for": c[0], "assert": "count of es whose zz is m named by x is 0"})
		names := {"ergo/subject": c[1], "$at": {"names": {}}}
		ergo._for_row(check, c[1]).message == c[2] with input as {"ergo/names": names}
	}
}

test_a_named_by_key_that_is_the_first_lines_alias_in_the_second_lines_whose_is_left_to_the_items_of_the_second_list_when_it_has_some if {
	every c in [
		["every xs as x, every es whose zz is m named by x as e", {"xs": ["q", 3], "es": [{"zz": 1, "v": 1, "m": {"q": 1}}]}],
		["every xs as x, some es whose zz is m named by x as e", {"xs": ["q", 3], "es": [{"zz": 1, "v": 1, "m": {"q": 1}}]}],
		["every xs, if any, as x, first of es whose zz is m named by x sorted by v as e", {"xs": [3], "es": [3]}],
		["every xs as x, every es whose zz is m named by x, if any, as e", {"xs": [null], "es": [{"zz": 1, "v": 1}]}],
	] {
		check := ergo._s_written_check({"for": c[0], "assert": "e.v is 1"})
		names := {"ergo/subject": c[1], "$at": {"names": {}}}
		ergo._for_second_roots(check, c[1]) == [] with input as {"ergo/names": names}
	}
}

test_a_sort_key_on_the_second_for_line_named_by_the_first_lines_alias_reads_the_key_that_alias_holds_for_each_item_of_the_first_list if {
	every c in [
		["every xs as x, first of es sorted by m named by x as e", ["q"]],
		["some xs as x, first of es sorted by m named by x as e", ["q"]],
		["some xs as x, first of es sorted by m named by x as e", [3, "q"]],
		["every xs as x, last of es sorted by m named by x as e", ["q"]],
	] {
		check := ergo._s_written_check({"for": c[0], "assert": "e.v is 1"})
		subj := {"xs": c[1], "es": [{"v": 1, "m": {"q": 1}}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_row(check, subj).cause == "satisfied" with input as {"ergo/names": names}
	}
}

test_a_sort_key_named_by_the_first_lines_alias_is_picked_for_each_item_of_the_first_list_as_a_whose_that_reads_it_is if {
	every c in [
		["every xs as x", [], "value", "xs is []"],
		["some xs as x", [], "value", "xs is []"],
		["every xs as x", null, "null", "xs is null"],
		["some xs as x", null, "null", "xs is null"],
		["every xs, if any, as x", [], "satisfied", null],
	] {
		every pick in ["first of", "last of"] {
			check := ergo._s_written_check({"for": concat("", [c[0], ", ", pick, " es sorted by m named by x as e"]), "assert": "e.v is 1"})
			subj := {"xs": c[1], "es": [{"v": 1, "m": {"q": 1}}]}
			names := {"ergo/subject": subj, "$at": {"names": {}}}
			r := ergo._for_row(check, subj) with input as {"ergo/names": names}
			[r.cause, object.get(r, "message", null)] == [c[2], c[3]]
		}
	}
}

test_a_sort_key_named_by_the_first_lines_alias_that_cannot_be_read_is_said_under_its_item_of_the_first_list if {
	every c in [
		[[3], "unusable", "item 1 of xs: item 1 of es: x is 3, which isn't text"],
		[[null], "null", "item 1 of xs: item 1 of es: x is null"],
	] {
		check := ergo._s_written_check({"for": "every xs as x, first of es sorted by m named by x as e", "assert": "e.v is 1"})
		subj := {"xs": c[0], "es": [{"v": 1, "m": {"q": 1}}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		r := ergo._for_row(check, subj) with input as {"ergo/names": names}
		[r.cause, r.message] == [c[1], c[2]]
	}
}

test_a_tie_on_a_sort_key_named_by_the_first_lines_alias_is_said_under_its_item_of_the_first_list if {
	check := ergo._s_written_check({"for": "every xs as x, first of es sorted by m named by x as e", "assert": "e.v is 1"})
	subj := {"xs": ["q", "r"], "es": [{"v": 1, "m": {"q": 1, "r": 1}}, {"v": 2, "m": {"q": 1, "r": 2}}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_row(check, subj) with input as {"ergo/names": names}
	[r.cause, r.message] == ["ambiguous", "item 1 of xs: item 1 and item 2 of es tie on m named by x"]
}

test_an_exists_condition_on_a_for_line_that_finds_its_field_missing_leaves_the_item_out_whatever_the_other_conditions_give if {
	every line in ["every xs whose v exists and whose v is 1 as x", "every xs whose v is 1 and whose v exists as x"] {
		check := ergo._s_written_check({"for": line, "assert": "x.v is 1"})
		subj := {"xs": [{"v": 1}, {"v": null}, {"w": 2}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		w := ergo._for_walk(check.items[0], subj, names) with input as {"ergo/names": names}
		[ergo._for_whose(check.items[0], e, names) | some e in w.items] == [{"undecided": [], "kept": true}, {"undecided": [], "kept": false}, {"undecided": [], "kept": false}]
	}
}

test_a_path_a_plus_adds_is_a_path_a_for_line_sentence_reads if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": "x.n is at least zs plus 1"})
	["zs"] in ergo._for_read_paths(check.checks[0])
}

test_a_path_a_plus_adds_is_left_to_the_params_when_they_arent_an_object if {
	check := ergo._s_written_check({"for": "every rs as r", "assert": "count of xs is r.n plus $params.q"})
	not ["$$params", "q"] in ergo._for_read_paths(check.checks[0]) with data.ergo_unreadable as [{"name": "$params", "value": ["not an object"]}]
	ergo._for_tally_texts(check.checks[0]) == [] with data.ergo_unreadable as [{"name": "$params", "value": ["not an object"]}]
}

test_a_sentence_key_from_the_first_lines_alias_is_said_on_the_row_and_not_under_an_item_when_the_second_list_is_empty if {
	check := ergo._s_written_check({"for": "every ks as k, every xs, if any, as m", "assert": "m.t named by k is 1"})
	subj := {"ks": [3], "xs": []}
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "k", 3, "/ks/0")
	ergo._for_inner_result(check, subj, names, [], [], "satisfied").passed
	[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == [["unusable", ["item 1 of ks: k is 3, which isn't text"]]] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
}

test_a_count_whose_key_from_the_first_lines_alias_is_said_for_each_item_of_the_first_list_even_when_the_second_list_is_empty if {
	every line in ["every ys as y, every xs, if any, as x", "every ys as y, every xs as x"] {
		check := ergo._s_written_check({"for": line, "assert": "count of zw.k that is in $params.m named by y named by x is at most 5"})
		every c in [
			[3, [["unusable", ["item 1 of ys: y is 3, which isn't text"]]]],
			[null, [["null", ["item 1 of ys: y is null"]]]],
			[{"o": 1}, [["unusable", [`item 1 of ys: y is {"o": 1}, which isn't text`]]]],
			["a", []],
		] {
			subj := {"ys": [c[0]], "xs": [], "zw": [{"k": 1}]}
			names := {"ergo/subject": subj, "$at": {"names": {}}}
			[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": {"a": [1]}}}
		}
	}
}

test_a_count_whose_key_from_the_first_lines_alias_is_left_to_the_items_when_the_whose_of_the_second_list_fails_one_condition_and_leaves_another_undecided if {
	check := ergo._s_written_check({"for": "every ys as y, every xs whose v is 1 and whose w is 1, if any, as x", "assert": "count of zw.k that is in $params.m named by y named by x is at most 5"})
	subj := {"ys": [3], "xs": [{"v": 2}], "zw": [{"k": 1}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	ergo._for_second_has_items(check, subj) with input as {"ergo/names": names}
	[x | some x in ergo._for_second_roots(check, subj)] == [] with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": {"a": [1]}}}
}

test_a_count_whose_key_from_the_first_lines_alias_is_said_for_each_item_of_the_first_list_when_the_whose_of_the_second_list_leaves_no_item if {
	every line in ["every ys as y, every xs whose v is 1, if any, as x", "some ys as y, every xs whose v is 1, if any, as x"] {
		check := ergo._s_written_check({"for": line, "assert": "count of zw.k that is in $params.m named by y named by x is at most 5"})
		every c in [
			[3, [["unusable", ["item 1 of ys: y is 3, which isn't text"]]]],
			[null, [["null", ["item 1 of ys: y is null"]]]],
			[{"o": 1}, [["unusable", [`item 1 of ys: y is {"o": 1}, which isn't text`]]]],
			["a", []],
		] {
			subj := {"ys": [c[0]], "xs": [{"v": 2}], "zw": [{"k": 1}]}
			names := {"ergo/subject": subj, "$at": {"names": {}}}
			[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": {"a": [1]}}}
		}
	}
}

test_a_tally_of_a_field_named_like_a_for_alias_shows_no_number_or_list_of_its_own_on_the_for_row if {
	check := ergo._s_written_check({"for": "every envs as d", "assert": `count of d of tests whose kind is "unit" is 2`})
	side := check.checks[0].left
	subj := {"envs": ["passed"], "tests": [{"kind": "unit"}, {"kind": "unit"}]}
	ergo._tally_named(check, side)
	[i.name | some i in ergo._tally_kept_inputs(check, subj, side)] == ["tests[]"] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
}

test_a_for_row_leaves_out_the_kept_fields_of_a_walk_whose_whose_reads_the_alias_as_they_change_with_each_item if {
	check := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of runs whose name is suite is "success"`})
	subj := {"runs": [{"name": "unit", "conclusion": "success"}, {"name": "e2e", "conclusion": "failure"}]}
	names := {i.name | some i in ergo._for_inputs(check, subj, {}, check.items[0], ergo._for_walk(check.items[0], subj, {}))} with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}} with data.ergo_params as {"suites": ["unit", "e2e"]}
	"runs[]" in names
	every n in names {
		not startswith(n, "conclusion of")
	}
}

test_a_for_row_keeps_the_kept_fields_of_a_walk_whose_whose_reads_no_alias if {
	check := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of runs whose name is "e2e" is suite`})
	subj := {"runs": [{"name": "unit", "conclusion": "success"}, {"name": "e2e", "conclusion": "failure"}]}
	names := {i.name | some i in ergo._for_inputs(check, subj, {}, check.items[0], ergo._for_walk(check.items[0], subj, {}))} with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}} with data.ergo_params as {"suites": ["unit", "e2e"]}
	`conclusion of runs whose name is "e2e"` in names
}

test_a_sum_of_a_field_named_like_a_for_alias_shows_no_number_or_list_of_its_own_on_the_for_row if {
	check := ergo._s_written_check({"for": "every envs as d", "assert": `sum of d of tests whose kind is "unit" is 2`})
	side := check.checks[0].left
	subj := {"envs": [5], "tests": [{"kind": "unit", "d": 1}, {"kind": "unit", "d": 1}]}
	ergo._tally_named(check, side)
	[i.name | some i in ergo._tally_kept_inputs(check, subj, side)] == ["tests[]"] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
}

test_a_tally_of_a_field_of_a_list_whose_whose_reads_the_alias_shows_only_the_whole_list_on_the_for_row if {
	tests := [{"kind": "unit", "n": 1}, {"kind": "e2e", "n": 3}]
	subj := {"envs": [{"k": "unit"}], "tests": tests}
	every sentence in [
		"count of n of tests whose kind is d.k is 1",
		"count of distinct n of tests whose kind is d.k is 1",
		"sum of n of tests whose kind is d.k is 1",
		"sum of distinct n of tests whose kind is d.k is 1",
	] {
		check := ergo._s_written_check({"for": "every envs as d", "assert": sentence})
		side := check.checks[0].left
		ergo._tally_named(check, side)
		[[i.name, i.value] | some i in ergo._tally_kept_inputs(check, subj, side)] == [["tests[]", tests]] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	}
}

test_a_tally_of_a_field_of_a_list_whose_whose_reads_the_alias_shows_the_input_its_whose_reads_too if {
	subj := {"envs": [{"k": "unit"}], "tests": [{"kind": "unit", "n": 1, "v": 3}]}
	every sentence in [
		"count of n of tests whose kind is d.k and whose v is at least $input.min is 1",
		"sum of n of tests whose kind is d.k and whose v is at least $input.min is 1",
	] {
		check := ergo._s_written_check({"for": "every envs as d", "assert": sentence})
		side := check.checks[0].left
		{i.name | some i in ergo._tally_kept_inputs(check, subj, side)} == {"$input.min", "tests[]"} with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}, "min": 2}
	}
}

test_an_alias_root_a_count_whose_cant_use_is_unusable_on_the_item_and_one_it_can_use_is_usable if {
	every row in [
		["count of tests whose n is at least d.min is 1", {"min": "s"}, "unusable"],
		["count of tests whose n is at least d.min is 1", {"min": 0}, "usable"],
	] {
		subj := {"envs": [row[1]], "tests": [{"n": 1}]}
		check := ergo._s_written_check({"for": "every envs as d", "assert": row[0]})
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", row[1], "/envs/0")
		read := ergo._for_read(check.checks[0], subj) with input as {"ergo/names": names}
		[ergo._with_outcome(i).outcome | some i in read; endswith(i.name, "d.min")] == [row[2]]
	}
}

test_a_test_a_that_cant_decide_beside_an_earlier_alias_it_cant_use_is_said_once_in_the_row if {
	every row in [
		["every envs as d, every xs, if any, as x", [5], [], "item 1 of tests: e is missing; item 1 of envs: d is 5, which isn't text"],
		["every envs as d, every xs, if any, as x", [5], [1], "item 1 of tests: e is missing; item 1 of envs: d is 5, which isn't text"],
		["every envs as d, every xs, if any, as x", [null], [1], "item 1 of tests: e is missing; item 1 of envs: d is null"],
		["some envs as d, every xs, if any, as x", [5], [], "item 1 of tests: e is missing; item 1 of envs: d is 5, which isn't text"],
		["some envs as d, every xs, if any, as x", [null], [1], "item 1 of tests: e is missing; item 1 of envs: d is null"],
	] {
		[line, envs, xs, message] := row
		check := ergo._s_written_check({"for": line, "assert": "count of e that starts with d of tests whose kind is \"unit\" is x"})
		subj := {"envs": envs, "xs": xs, "tests": [{"kind": "unit"}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_said(ergo._for_row(check, subj)).message == message with input as {"ergo/names": names}
	}
}

test_a_test_whose_field_cant_be_read_beside_a_that_that_reads_an_earlier_alias_is_said_once_in_the_row if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e.n that is at least d of tests whose kind is \"unit\" is x"})
	tests := [{"kind": "unit", "e": "x"}, {"kind": "unit", "e": null}, {"kind": "unit", "e": 7}]
	said := "item 1 of tests: e is \"x\", which isn't an object; item 3 of tests: e is 7, which isn't an object"
	every row in [[[], said], [[1], concat("; ", [said, "item 1 of envs: item 2 of tests: e is null"])]] {
		[xs, message] := row
		subj := {"envs": [5], "xs": xs, "tests": tests}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_said(ergo._for_row(check, subj)).message == message with input as {"ergo/names": names}
	}
}

test_the_second_roots_of_an_item_of_the_first_list_come_worst_cause_first_and_then_by_name if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e that is at least d of tests whose kind is \"unit\" is x"})
	d := "item 1 of envs: d is \"x\", which isn't a number"
	every row in [
		[[], null, [["unusable", [d]], ["null", ["item 1 of envs: item 1 of tests: e is null"]]]],
		[[1], null, [["unusable", [d]], ["null", ["item 1 of envs: item 1 of tests: e is null"]]]],
		[[], "x", [["unusable", [d]], ["unusable", ["item 1 of envs: item 1 of tests: e is \"x\", which isn't a number"]]]],
		[[1], "x", [["unusable", [d]], ["unusable", ["item 1 of envs: item 1 of tests: e is \"x\", which isn't a number"]]]],
	] {
		[xs, e, roots] := row
		subj := {"envs": ["x"], "xs": xs, "tests": [{"kind": "unit", "e": e}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == roots with input as {"ergo/names": names}
		ergo._for_said(ergo._for_row(check, subj)).message == concat("; ", [m | some r in roots; some m in r[1]]) with input as {"ergo/names": names}
	}
}
