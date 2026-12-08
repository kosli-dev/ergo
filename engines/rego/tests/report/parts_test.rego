package ergo_test

import data.ergo
import rego.v1

said_of(clauses) := {"message": concat("; ", [c.text | some c in clauses]), "ergo/clauses": clauses, "ergo/joint": "; "}

test_a_for_entry_keeps_its_own_cause_when_it_has_one_and_the_rows_cause_otherwise if {
	ergo._for_entry_cause("null", "absent") == "null"
	ergo._for_entry_cause(null, "absent") == "absent"
}

test_a_sentence_that_reads_the_alias_and_fails_only_on_its_roots_has_the_entries_it_has_alone if {
	where := {"check": ergo._s_written_check({"for": "every xs, if any, as x", "assert": "x.n is at least count of zs plus 1"})}
	ergo._for_entry_alone({"failures": []}, where, 0)
	not ergo._for_entry_alone({"failures": [{"kind": "item"}]}, where, 0)
	ergo._for_tally_texts(where.check.checks[0]) == ["count of zs plus 1", "count of zs"]
}

test_a_sentence_that_reads_the_alias_and_a_named_by_key_keeps_the_entry_that_says_the_key if {
	every assertion in ["count of m named by p is at least row.k", "count of $params.m named by $params.k is at least row.k"] {
		where := {"check": ergo._s_written_check({"for": "every rows as row", "assert": assertion})}
		not ergo._for_entry_alone({"failures": []}, where, 0)
	}
}

test_an_input_outcome_of_missing_is_the_cause_absent if {
	ergo._cause_of_outcome("missing") == "absent"
	ergo._cause_of_outcome("null") == "null"
}

test_a_check_without_a_checks_list_in_its_where_is_its_own_text if {
	ergo._sub_mcheck({"check": {"checks": []}}, "c", {}) == "c"
}

test_a_walked_name_that_is_not_a_path_is_empty if {
	ergo._walked_name("xs") == ""
	ergo._walked_name(["xs"]) != ""
}

test_a_tally_with_no_lists_has_no_list_entries if {
	ergo._tally_list_entries({}, [], set(), []) == []
}

test_an_intermediate_join_with_no_own_entries_takes_the_name_and_value_of_the_item if {
	ergo._ms_join2([], [{"name": "xs", "value": 1, "locations": ["/xs"]}], []).name == "xs"
}

test_an_item_input_named_like_a_parent_keeps_its_dot_and_any_other_name_stays_plain if {
	ergo._item_input_name(["cov", 0]) == ".cov[0]" with data.ergo_parent as {"cov": {"from": "covs"}}
	ergo._item_input_name(["xs", 0]) == "xs[0]" with data.ergo_parent as {"cov": {"from": "covs"}}
}

test_a_counted_field_named_by_a_key_the_subject_lacks_is_found_by_the_whole_path_rule_first if {
	c := ergo._s_written_check("count of xs named by k is 1")
	ergo._tally_unkeyed_list_names(c, {}) == {"xs named by k"}
	ergo._tally_list_paths(c, "xs named by k") == [["xs", {"named_by_field": "k"}]]
}

test_a_from_without_a_path_gives_no_key_reads if {
	ergo._ms_key_reads({}) == []
}

test_a_list_named_in_a_message_but_found_in_no_path_keeps_the_input_it_was_read_from if {
	ergo._tally_list_read("xs", "absent", {}, [{"name": "xs", "value": 1}, {"name": "ys", "value": 2}], []) == [{"name": "xs", "value": 1, "outcome": "absent"}]
}

test_an_item_two_conditions_of_a_count_cant_decide_is_one_entry_that_says_both if {
	check := {
		"op": "compare", "cmp": "eq", "expression": "count of es whose v is 1 and whose w is 1 is 0",
		"left": {"count_of": ["es"], "text": "count of es whose v is 1 and whose w is 1", "whose": [
			{"op": "compare", "cmp": "eq", "left": ["v"], "right": {"literal": 1}},
			{"op": "compare", "cmp": "eq", "left": ["w"], "right": {"literal": 1}},
		]},
		"right": {"literal": 0},
	}
	said := said_of([
		ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: v is missing"),
		ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: w is missing"),
	])
	parts := ergo._tally_item_parts(check, {"es": [{}]}, "absent", "/things/0", said)
	[[p.name, p.cause, p.message] | some p in parts] == [["item 1 of es", "absent", "v is missing; w is missing"]]
}

test_a_counted_list_named_by_a_key_is_never_an_input_of_the_assertion_even_with_no_failed_items if {
	field := ergo._s_written_check("count of m named by p is at least 3")
	ergo._tally_own_read({"name": "m named by p[]", "value": [1, 2]}, field, set(), [])
	param := ergo._s_written_check("q is sum of m named by $params.k")
	ergo._tally_own_read({"name": "m named by $params.k[]", "value": [1, 2]}, param, set(), [])
}

test_a_summed_field_of_each_item_is_never_an_input_of_the_assertion if {
	c := ergo._s_written_check("sum of xs.n is 1")
	ergo._tally_own_read({"name": "xs[].n", "value": [1, 2]}, c, set(), [])
}

test_a_counted_list_that_failed_under_an_item_is_never_an_input_of_the_assertion if {
	c := ergo._s_written_check("count of y[0].v is 1")
	ergo._tally_own_read({"name": "y[0].v", "value": 1}, c, set(), [{"kind": "item", "name": "item 1 of y"}])
}

test_a_counted_list_that_failed_with_no_entry_of_its_own_stays_on_the_assertion if {
	c := ergo._s_written_check("count of xs.n is 1")
	not ergo._tally_own_read({"name": "xs.n", "value": null}, c, set(), [])
}

test_a_root_an_option_cant_use_is_unusable_on_the_row_as_on_the_assertion if {
	z := {"name": "art.cov.z", "value": "s", "locations": ["/arts/0/c/z"]}
	x := {"name": "x", "value": null, "locations": ["/arts/0/xs/0"], "outcome": "absent"}
	assertion := {"kind": "assertion", "name": "every ys whose n is at least art.cov.z, if any, exists", "cause": "unusable", "inputs": [object.union(z, {"outcome": "unusable"})], "failures": [], "message": "art.cov.z is \"s\", which isn't a number"}
	option := {"kind": "option", "name": "a", "cause": "unusable", "inputs": [], "failures": [assertion], "message": ""}
	row := {"passed": false, "cause": "unusable", "message": "a: art.cov.z is \"s\", which isn't a number; b: x is missing", "inputs": [object.union(z, {"outcome": "usable"}), x], "failures": [option]}
	[[i.name, i.outcome] | some i in ergo._said_outcomes(row).inputs] == [["art.cov.z", "unusable"], ["x", "absent"]]
}

test_a_root_read_fine_by_every_assertion_stays_usable_on_the_row if {
	z := {"name": "z", "value": 1, "locations": ["/z"], "outcome": "usable"}
	assertion := {"kind": "assertion", "name": "z is 2", "cause": "value", "inputs": [z], "failures": [], "message": "z is 1"}
	other := {"kind": "assertion", "name": "y is at least 1", "cause": "unusable", "inputs": [{"name": "y", "value": "s", "locations": ["/y"], "outcome": "unusable"}], "failures": [], "message": "y is \"s\", which isn't a number"}
	row := {"passed": false, "cause": "unusable", "message": "z is 1; y is \"s\", which isn't a number", "inputs": [z, {"name": "y", "value": "s", "locations": ["/y"], "outcome": "usable"}], "failures": [assertion, other]}
	[[i.name, i.outcome] | some i in ergo._said_outcomes(row).inputs] == [["z", "usable"], ["y", "unusable"]]
}

_tag_each(inputs, check, req, subj) := [object.union(i, {"part": {"id": null, "name": "lock"}}) | some i in inputs] if {
	is_object(check)
	is_object(req)
	is_object(subj)
}

test_a_walk_in_an_option_or_among_several_assertions_tags_the_parts_it_reads_and_a_for_line_is_left_as_it_was if {
	c := ergo._s_written_check("every xs.k is 1")
	subj := {"id": "t1", "xs": [{"k": 5}]}
	scope := {"ergo/names": {"$at": {"names": {}}}}
	option := ergo._scoped_walk_outcome(c, {}, subj, "sentence_any_of") with ergo._scoped as true with ergo._scope_of as scope with ergo._tagged as _tag_each
	[[i.name, i.part] | some i in option.inputs] == [["xs[].k", {"id": null, "name": "lock"}]]
	line := ergo._scoped_walk_outcome(c, {}, subj, "for") with ergo._scoped as true with ergo._scope_of as scope with ergo._tagged as _tag_each
	[i.name | some i in line.inputs; not i.part] == ["xs[].k"]
}

test_a_count_item_is_said_when_a_clause_of_the_message_is_its_text_not_when_a_quoted_value_holds_it if {
	check := ergo._s_written_check("count of es whose v is 1 is 0")
	subj := {"es": [{}, {}]}
	said := {
		"message": `item 1 of es: v is missing; z is "item 2 of es: v is missing", which isn't a number`,
		"ergo/clauses": [
			ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: v is missing"),
			ergo._m_clause("root", "z", "unusable", `z is "item 2 of es: v is missing", which isn't a number`),
		],
		"ergo/joint": "; ",
	}
	ergo._tally_item_texts(check, subj, "absent", said) == {"item 1 of es: v is missing"}
	[p.name | some p in ergo._tally_item_parts(check, subj, "absent", "/things/0", said)] == ["item 1 of es"]
}

test_a_count_item_left_out_of_a_message_cut_short_is_said_by_the_clause_that_counts_the_rest if {
	check := ergo._s_written_check("count of es whose v is 1 is 0")
	subj := {"es": [{}, {}]}
	said := {
		"message": "item 1 of es: v is missing; and 1 more",
		"ergo/clauses": [ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: v is missing"), ergo._m_clause_more(1)],
		"ergo/joint": "; ",
	}
	ergo._tally_item_texts(check, subj, "absent", said) == {"item 1 of es: v is missing", "item 2 of es: v is missing"}
}

test_a_counted_list_written_with_a_dot_is_never_an_input_of_an_assertion_in_an_option_or_among_several if {
	c := {"cmp": "eq", "left": {"count_of": [{"literal": "lock"}, "pkgs"], "text": "count of .lock.pkgs", "whose": []}, "op": "compare", "right": {"literal": 1}}
	e := {"kind": "assertion", "name": "count of .lock.pkgs is 1", "cause": "value", "inputs": [{"name": "count of .lock.pkgs", "value": 2}, {"name": ".lock.pkgs[]", "outcome": "usable", "value": [{"n": 1}, {"n": 2}]}], "failures": [], "message": "count of .lock.pkgs is 2"}
	row := {"ergo/subj": {"id": "t1", "lock": {"pkgs": [{"n": 1}, {"n": 2}]}}, "ergo/req": {}}
	[i.name | some i in ergo._tallied_entry(e, {"message": e.message}, c, {"cause": "value"}, "/repos/0", {"check": {"op": "sentence_any_of"}}, row).inputs] == ["count of .lock.pkgs"]
}

test_a_count_gives_an_item_entry_for_each_item_beside_a_key_it_cant_read if {
	check := ergo._s_written_check("count of es whose zz is m named by $params.k is 0")
	said := said_of(array.concat(
		[ergo._m_clause("root", "$params.k", "absent", "$params.k is missing")],
		array.concat([ergo._m_clause("item", concat("", ["item ", n, " of es"]), "absent", concat("", ["item ", n, " of es: m is missing"])) | some n in ["1", "2", "3"]], [ergo._m_clause_more(1)]),
	))
	parts := ergo._tally_item_parts(check, {"es": [{"zz": 1}, {"zz": 1}, {"zz": 1}, {"zz": 1}]}, "absent", "/things/0", said) with data.ergo_params as {}
	[[p.name, p.cause, p.message] | some p in parts] == [["item 1 of es", "absent", "m is missing"], ["item 2 of es", "absent", "m is missing"], ["item 3 of es", "absent", "m is missing"], ["item 4 of es", "absent", "m is missing"]]
	ergo._tally_rest_of(said, set(), ergo._tally_item_texts(check, {"es": [{"zz": 1}, {"zz": 1}, {"zz": 1}, {"zz": 1}]}, "absent", said)) == "$params.k is missing" with data.ergo_params as {}
}

test_a_count_item_beside_a_key_it_cant_read_reads_the_value_before_the_key_as_an_every_item_does if {
	check := ergo._s_written_check("count of es whose zz is m named by $params.k is 0")
	said := said_of([
		ergo._m_clause("root", "$params.k", "absent", "$params.k is missing"),
		ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: m is missing"),
		ergo._m_clause("item", "item 2 of es", "null", "item 2 of es: m is null"),
		ergo._m_clause("item", "item 3 of es", "unusable", "item 3 of es: m is 3, which isn't an object"),
	])
	parts := ergo._tally_item_parts(check, {"es": [{"zz": 1}, {"zz": 1, "m": null}, {"zz": 1, "m": 3}]}, "unusable", "/things/0", said) with data.ergo_params as {}
	[[p.name, p.cause, p.inputs] | some p in parts] == [
		["item 1 of es", "absent", [{"name": "es[0].m", "value": null, "locations": ["/things/0/es/0"], "outcome": "absent"}]],
		["item 2 of es", "null", [{"name": "es[1].m", "value": null, "locations": ["/things/0/es/1/m"], "outcome": "absent"}]],
		["item 3 of es", "unusable", [{"name": "es[2].m", "value": 3, "locations": ["/things/0/es/2/m"], "outcome": "unusable"}]],
	]
}

test_a_member_nests_under_the_items_of_the_lists_before_it_like_an_item if {
	ergo._level_names("member b of rs[0].statuses", 1) == ["item 1 of rs", "member b of statuses"]
	ergo._level_names(`member "a; b" of rs[1].statuses`, 1) == ["item 2 of rs", `member "a; b" of statuses`]
	ergo._level_names("item 2 of rs[0].statuses", 1) == ["item 1 of rs", "item 2 of statuses"]
}

test_a_tally_entry_keeps_a_member_name_whole_when_its_key_holds_a_colon if {
	e := {"kind": "item", "name": `member "a: b" of statuses`, "cause": "unusable", "inputs": [], "locations": ["~~/statuses/a: b"], "message": `member "a: b" of statuses is "x", which isn't a number`}
	x := ergo._tally_leveled(e, ["statuses", {"member": "a: b"}], {"trail": []}, "/things/0")
	[x.name, x.message] == [`member "a: b" of statuses`, `member "a: b" of statuses is "x", which isn't a number`]
	not x["ergo/levels"]
	y := ergo._tally_leveled(object.union(e, {"name": `member "a; b: c" of statuses`, "message": "kind is missing"}), ["statuses", {"member": "a; b: c"}], {"trail": []}, "/things/0")
	[y.name, y.message] == [`member "a; b: c" of statuses`, "kind is missing"]
}

test_the_list_of_a_member_is_what_follows_its_key if {
	ergo._list_base("member b of statuses") == "statuses"
	ergo._list_base(`member "x of y" of r.evidence`) == "r.evidence"
	ergo._list_base("item 2 of xs[0].ys") == "xs"
	ergo._list_base("xs") == "xs"
}

test_a_text_beside_a_member_that_names_no_item_is_a_root_text if {
	row := {"failed_items": [{"item": "member b of xs"}, {"item": "member c of xs"}, {"item": "member d of xs"}]}
	clauses := [
		ergo._m_clause("root", "$params.k", "absent", "$params.k is missing"),
		ergo._m_clause("item", ["xs", "c"], "value", "member c of xs is 1"),
		ergo._m_clause("root", "", "value", ""),
	]
	ergo._walk_root_texts(row, clauses) == ["$params.k is missing"]
	ergo._walk_owned_texts(row, clauses) == ["", "member c of xs is 1", ""]
}

test_a_list_entry_of_a_walk_with_no_items_takes_its_name_and_cause_from_its_clause if {
	row := {"ergo/subj": {"xs": "s", "ys": null}, "ergo/heads": [
		ergo._m_clause("list", "xs", "absent", "xs is gone"),
		ergo._m_clause("root", "$params.k", "unusable", "$params.k is 3, which isn't text"),
	]}
	[[e.kind, e.name, e.cause, e.message] | some e in ergo._walk_flaw_lists(row, "s", {"path": ["xs"]}, [])] == [["list", "xs", "absent", "xs is gone"]]
	ergo._walk_flaw_lists(row, "s", {"path": ["xs"]}, [{"kind": "item"}]) == []
}

test_an_item_clause_is_the_items_own_text_whatever_its_words_say if {
	row := {"failed_items": [{"item": "item 1 of xs"}, {"item": "xs"}]}
	clauses := [ergo._m_clause("item", ["xs", 0], "absent", "cov.z is missing"), ergo._m_clause("list", "xs", "absent", "xs is missing")]
	ergo._walk_root_texts(row, clauses) == []
	ergo._walk_owned_texts(row, clauses) == ["cov.z is missing", "xs is missing"]
}

test_a_member_read_by_its_key_is_its_list_and_its_key if {
	ergo._whose_item_name({"item": "member b of xs"}) == "xs.b"
	ergo._whose_item_name({"item": `member "a b" of r.evidence`}) == `r.evidence."a b"`
	ergo._whose_item_name({"item": "item 2 of xs"}) == "xs[1]"
}

test_the_object_a_count_of_member_of_reads_is_its_own_read_as_a_walked_list_is if {
	members := ergo._s_written_check("sum of member of costs is at most 3")
	ergo._tally_own_read({"name": "costs", "value": [1, 5]}, members, set(), [{"kind": "item"}])
	ergo._tally_own_read({"name": "costs", "value": []}, members, set(), [])
	not ergo._tally_own_read({"name": "costs", "value": 5}, members, set(), [])
	not ergo._tally_own_read({"name": "costs.x", "value": [1]}, members, set(), [])
	ergo._tally_own_read({"name": "costs[]", "value": [1]}, members, set(), [{"kind": "item"}])
	items := ergo._s_written_check("sum of costs is at most 3")
	ergo._tally_own_read({"name": "costs[]"}, items, set(), [{"kind": "item"}])
	ergo._tally_own_read({"name": "costs"}, items, set(), [{"kind": "item"}])
}

test_a_list_after_is_in_ignoring_case_that_holds_an_item_that_isnt_text_is_an_unusable_input_even_when_the_row_fails_as_null if {
	ergo._with_outcome({"name": "ys", "value": ["a", null]}) == {"name": "ys", "value": ["a", null], "outcome": "unusable"} with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "ys", "value": [3]}).outcome == "unusable" with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "ys", "value": ["a"]}).outcome == "usable" with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "zs", "value": [null]}).outcome == "usable" with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "ys", "value": null}) == {"name": "ys", "value": null} with data.ergo_text_lists as {"ys"}
}

test_a_walked_part_list_after_is_in_ignoring_case_is_named_with_its_walked_steps_and_is_an_unusable_input_when_an_item_isnt_text if {
	ergo._with_outcome({"name": "pl[].name", "value": [3]}).outcome == "unusable" with data.ergo_text_lists as {"pl.name"}
	ergo._with_outcome({"name": "pl[].name", "value": ["a", null]}).outcome == "unusable" with data.ergo_text_lists as {"pl.name"}
	ergo._with_outcome({"name": "pl[].name", "value": ["a"]}).outcome == "usable" with data.ergo_text_lists as {"pl.name"}
	ergo._with_outcome({"name": "pl[].name", "value": [3]}).outcome == "usable" with data.ergo_text_lists as {"pl.id"}
	ergo._with_outcome({"name": "$input.cs[].name", "value": [3]}).outcome == "unusable" with data.ergo_text_lists as {"$input.cs[].name"}
}

test_the_lists_a_check_compares_ignoring_case_are_named_as_its_inputs_name_them if {
	field := {"op": "compare", "left": ["x"], "cmp": "in", "right": ["ys"], "ignoring": "case"}
	ergo._text_list_names(field) == {"ys"}
	ergo._text_list_names(object.remove(field, ["ignoring"])) == set()
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	ergo._text_list_names({"op": "every", "path": ["xs"], "check": {"op": "present", "path": ["x"]}, "whose": [ref]}) == {"$params.l"}
	parent := {"op": "compare", "left": ["v"], "cmp": "in", "right": [`${"alias":"thing","n":0,"of":null,"old":true}`, "ys"], "ignoring": "case"}
	ergo._text_list_names({"op": "compare", "cmp": "eq", "left": {"count_of": ["xs"], "whose": [parent]}, "right": {"literal": 0}}) == {"thing.ys"}
	root := {"op": "compare", "left": ["x"], "cmp": "not_in", "right": [`${"alias":"","n":-1,"of":null,"old":true}`, "ys"], "ignoring": "case"}
	ergo._text_list_names({"op": "every", "path": ["xs", "v"], "check": root}) == {"ys"}
}

test_an_item_record_that_only_repeats_what_the_row_already_says_gives_no_entry if {
	ergo._tally_unrooted(["null", "item 1 of xs: $input.m is null", {}], {"$input.m is null"}) == null
	ergo._tally_unrooted(["focus absent", "item 1 of xs: $input.m is null; key is missing", {}], {"$input.m is null"}) == ["focus absent", "item 1 of xs: key is missing", {}]
}

test_an_item_keeps_what_its_own_clause_says_after_a_semicolon_though_the_row_text_cut_there_says_it_too if {
	check := {"op": "compare", "cmp": "eq", "expression": "count of xs whose $input.m named by key is 1 is 0", "left": {"count_of": ["xs"], "text": "count of xs whose $input.m named by key is 1", "whose": [{"op": "equals", "path": ["$$input", "m", {"named_by_field": "key"}], "value": 1}]}, "right": {"literal": 0}}
	subj := {"id": "a", "xs": [{"key": "a", "v": 1}, {"v": 1}]}
	said := said_of([
		ergo._m_clause("item", "item 1 of xs", "null", "item 1 of xs: $input.m is null"),
		ergo._m_clause("item", "item 2 of xs", "absent", "item 2 of xs: $input.m is null; key is missing"),
	])
	parts := ergo._tally_item_parts(check, subj, "absent", "/things/0", said) with data.ergo_document as {"m": null}
	[[p.name, p.cause, p.message] | some p in parts] == [["item 1 of xs", "null", "$input.m is null"], ["item 2 of xs", "absent", "$input.m is null; key is missing"]]
}

test_a_list_after_is_in_ignoring_case_that_walks_a_subject_that_is_a_list_or_a_part_is_unusable_when_an_item_isnt_text if {
	walked := {"name": "thing[].states[]", "value": ["A", null], "locations": []}
	ergo._with_outcome(walked).outcome == "unusable" with data.ergo_text_lists as {"states"} with data.ergo_unfit as set()
	ergo._with_outcome(object.union(walked, {"value": ["A"]})).outcome == "usable" with data.ergo_text_lists as {"states"} with data.ergo_unfit as set()
	part := {"op": "compare", "cmp": "in", "left": ["$e", "v"], "right": [`${"alias":"pl","n":2,"of":null,"old":false}`, "items", "allowed"], "ignoring": "case"}
	"items.allowed" in ergo._text_list_names(part)
}

test_the_text_lists_of_a_check_name_a_list_from_a_part_and_one_from_the_params_together if {
	part := {"op": "compare", "cmp": "in", "left": ["$e", "v"], "right": [`${"alias":"pl","n":2,"of":null,"old":false}`, "items", "allowed"], "ignoring": "case"}
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params", "l"]}, "ignoring": "case"}
	{"items.allowed", "$params.l"} - ergo._text_list_names({"op": "for", "checks": [part, ref]}) == set()
}

test_a_list_read_through_an_alias_after_is_in_ignoring_case_is_named_as_the_item_entry_names_it if {
	alias := {"op": "compare", "cmp": "in", "left": ["$e", "v"], "right": ["$g"], "ignoring": "case"}
	"g" in ergo._text_list_names(alias)
	"g.ls" in ergo._text_list_names(object.union(alias, {"right": ["$g", "ls"]}))
	ergo._with_outcome({"name": "g", "value": ["a", null]}).outcome == "unusable" with data.ergo_text_lists as ergo._text_list_names(alias)
}

test_a_message_clause_whose_quoted_key_holds_is_is_dropped_by_its_whole_name if {
	said := {
		"message": "", "ergo/clauses": [
			ergo._m_clause("root", `$input."a is b"`, "absent", `$input."a is b" is missing`),
			ergo._m_clause("root", "v", "unusable", `v is "x; y, and item 1", which isn't a number`),
			ergo._m_clause("list", "xs", "absent", "xs is missing"),
		],
		"ergo/joint": "; ",
	}
	ergo._tally_rest_of(said, {`$input."a is b"`, "xs"}, set()) == `v is "x; y, and item 1", which isn't a number`
	ergo._tally_rest_of(said, set(), set()) == ""
}

test_a_for_line_text_is_read_as_clauses_and_a_quoted_key_holding_is_keeps_its_whole_name if {
	said := ergo._for_text_said(`$input."a is b" is missing; xs is null`)
	[[c.name, c.cause] | some c in said["ergo/clauses"]] == [[`$input."a is b"`, "absent"], ["xs", "null"]]
	said["ergo/joint"] == "; "
	ergo._tally_rest_of(said, {`$input."a is b"`}, set()) == "xs is null"
	[[c.name, c.cause] | some c in ergo._for_text_said(`xs is 3, which isn't a list`)["ergo/clauses"]] == [["xs", "unusable"]]
}

test_a_count_says_what_its_items_and_lists_leave_clause_by_clause_even_when_an_item_clause_holds_a_semicolon if {
	said := {
		"message": "v is missing, and item 1 of xs: w is null; key is missing, and ys is null",
		"ergo/clauses": [
			ergo._m_clause("root", "v", "absent", "v is missing"),
			ergo._m_clause("item", "item 1 of xs", "null", "item 1 of xs: w is null; key is missing"),
			ergo._m_clause("list", "ys", "null", "ys is null"),
		],
		"ergo/joint": ", and ",
	}
	ergo._tally_rest_of(said, {"ys"}, {"item 1 of xs: w is null; key is missing"}) == "v is missing"
	cut := said_of([ergo._m_clause("root", "v", "absent", "v is missing"), ergo._m_clause("item", "item 1 of xs", "null", "item 1 of xs: w is null"), ergo._m_clause_more(2)])
	ergo._tally_rest_of(cut, set(), {"item 1 of xs: w is null"}) == "v is missing"
}

test_a_for_line_text_that_counts_the_items_it_leaves_out_is_read_as_that_clause if {
	[c.kind | some c in ergo._for_text_said("item 1 of xs: v is missing; and 2 more")["ergo/clauses"]] == ["list", "more"]
}

test_a_for_line_text_says_each_item_of_a_second_sum_joined_after_the_items_of_the_first if {
	check := ergo._s_written_check("sum of xs.v plus sum of ys.v is 0")
	subj := {"xs": [{"v": "s"}, null], "ys": [{"v": null}]}
	said := ergo._for_text_said(`item 1 of xs: v is "s", which isn't a number; item 2 of xs is null, which isn't an object, and item 1 of ys: v is null`)
	texts := ergo._tally_item_texts(check, subj, "unusable", said)
	texts == {`item 1 of xs: v is "s", which isn't a number`, "item 2 of xs is null, which isn't an object", "item 1 of ys: v is null"}
	[p.name | some p in ergo._tally_item_parts(check, subj, "unusable", "/things/0", said)] == ["item 1 of xs", "item 2 of xs", "item 1 of ys"]
	ergo._tally_rest_of(said, set(), texts) == ""
}

test_a_for_line_text_cut_short_before_a_second_sum_says_every_item_it_leaves_out if {
	check := ergo._s_written_check("sum of xs.v plus sum of ys.v is 0")
	subj := {"xs": [{"v": "s"}, null, {"v": "t"}, {"v": "u"}, {}], "ys": [{"v": null}]}
	said := ergo._for_text_said(`item 1 of xs: v is "s", which isn't a number; item 2 of xs is null, which isn't an object; item 3 of xs: v is "t", which isn't a number; and 2 more, and item 1 of ys: v is null`)
	texts := ergo._tally_item_texts(check, subj, "unusable", said)
	[p.name | some p in ergo._tally_item_parts(check, subj, "unusable", "/things/0", said)] == ["item 1 of xs", "item 2 of xs", "item 3 of xs", "item 4 of xs", "item 5 of xs", "item 1 of ys"]
	ergo._tally_rest_of(said, set(), texts) == ""
}

test_a_count_finds_an_item_whose_key_names_a_field_outside_it_from_the_item_clauses_of_its_message if {
	pr := `${"alias":"pr","n":0,"of":null,"old":true}`
	check := {"op": "compare", "cmp": "eq", "expression": "count of xs whose v equals pr named by k is 1", "left": {"count_of": ["xs"], "text": "count of xs whose v equals pr named by k", "whose": [{"op": "compare", "cmp": "eq", "left": ["v"], "right": [pr, {"named_by_field": "k"}]}]}, "right": {"literal": 1}}
	null_key := {"id": "p", "a": 5, "xs": [{"v": 5, "k": "a"}, {"v": 5, "k": null}]}
	said := {
		"message": "$params.z is missing, and item 2 of xs: k is null",
		"ergo/clauses": [
			ergo._m_clause("root", "$params.z", "absent", "$params.z is missing"),
			ergo._m_clause("item", "item 2 of xs", "null", "item 2 of xs: k is null"),
		],
		"ergo/joint": ", and ",
	}
	[[p.name, p.cause, p.message] | some p in ergo._tally_item_parts(check, null_key, "null", "/things/0", said)] == [["item 2 of xs", "null", "k is null"]]
	ergo._tally_item_texts(check, null_key, "null", said) == {"item 2 of xs: k is null"}
	number_key := {"id": "p", "a": 5, "xs": [{"v": 5, "k": "a"}, {"v": 5, "k": 3}]}
	text := said_of([ergo._m_clause("item", "item 2 of xs", "not_an_object", "item 2 of xs: k is 3, which isn't text")])
	[[p.name, p.cause] | some p in ergo._tally_item_parts(check, number_key, "unusable", "/things/0", text)] == [["item 2 of xs", "unusable"]]
}

test_a_count_reads_its_list_entries_from_the_clauses_of_its_message_not_from_its_text if {
	said := {
		"message": "", "ergo/clauses": [
			ergo._m_clause("list", "xs", "null", "xs is null"),
			ergo._m_clause("item", "ys", "not_an_object", `ys is "a; b, and item 1 of ys", which isn't a list`),
			ergo._m_clause("root", "z", "absent", "z is missing"),
		],
		"ergo/joint": "; ",
	}
	es := ergo._tally_list_entries(said, "/things/0", {"xs", "ys"}, [{"name": "xs", "value": null}, {"name": "ys", "value": "a"}])
	[[e.name, e.cause, e.message] | some e in es] == [["xs", "null", "xs is null"], ["ys", "unusable", `ys is "a; b, and item 1 of ys", which isn't a list`]]
}

test_a_counted_list_takes_the_outcome_of_its_clause if {
	check := ergo._s_written_check("count of xs is 1")
	row := {"message": "", "ergo/clauses": [ergo._m_clause("list", "xs", "null", "xs is null")], "ergo/joint": "; "}
	ergo._tally_outcomes([{"name": "xs", "outcome": "usable"}, {"name": "ys", "outcome": "usable"}], row, check) == [{"name": "xs", "outcome": "null"}, {"name": "ys", "outcome": "usable"}]
}

test_a_filter_with_one_condition_reads_the_clauses_of_that_condition if {
	row := {"message": "xs is null", "passed": false}
	e := {"message": "xs is null", "ergo/clauses": [ergo._m_clause("list", "xs", "null", "xs is null")], "ergo/joint": ", and "}
	ergo._applies_said(row, {"c": e}) == {"message": "xs is null", "passed": false, "ergo/clauses": e["ergo/clauses"], "ergo/joint": ", and "}
	ergo._applies_said(row, {"c": e, "d": e}) == row
}

test_a_walk_says_its_own_texts_without_the_lists_it_gives_entries_of if {
	ergo._walk_rest(["xs is missing", `item 1 of ys: v is "a; b, and zs is null"`, "zs is null"], {"xs", "zs"}) == `item 1 of ys: v is "a; b, and zs is null"`
}

test_no_row_of_a_report_its_violations_or_a_compiled_policy_holds_the_clauses_of_a_message if {
	doc := {"things": [{"id": "t1", "xs": [{"v": 1}, {"v": "a"}], "prs": [{"es": [{"v": 1}]}], "n": null}]}
	every check in [
		{"checks": {"c": "count of xs whose v is at least 2 is 0"}},
		{"checks": {"c": "sum of xs.v is 9"}},
		{"checks": {"c": {"for": "every prs as p", "assert": ["count of p.es.v that is at least 2 is 3"]}}},
		{"checks": {"c": "n is at least $params.m"}},
		{"checks": {"c": "id is 3"}},
		{"checks": {"c": ["count of ys is 1", "n is 3"]}},
		{"checks": {"c": {"any_of": {"one": "count of ys is 1", "two": "n is 3"}}}},
		{"from": "every things whose count of ys is 1", "checks": {"c": "id is 3"}},
	] {
		policy := lifted({"r": object.union({"from": "every things", "identified_by": "id"}, check)})
		compiled := ergo.compile(policy)
		rep := ergo.report(doc, compiled, {})
		count(rep.results) > 0
		some row in rep.results
		row.passed == false
		every out in [rep, ergo.violations(rep), compiled, ergo.report(doc, policy, {})] {
			count([1 | walk(out, [_, y]); is_object(y); some k in ["ergo/clauses", "ergo/joint", "ergo/text_said"]; k in object.keys(y)]) == 0
		}
	}
}

test_the_entry_of_the_kept_fields_belongs_to_the_walk_and_not_to_its_assertion if {
	check := ergo._s_model(ergo._sentence(`every status of tests whose kind is "unit" is "passed"`).assertions[0])
	ergo._kept_field_input({"name": `status of tests whose kind is "unit"`}, check)
	not ergo._kept_field_input({"name": "tests[]"}, check)
	not ergo._kept_field_input({"name": `status of tests whose kind is "unit"`}, object.remove(check, ["field"]))
}

test_the_entry_of_the_kept_values_of_a_tally_is_read_by_the_tally_and_not_an_input_of_its_assertion if {
	c := ergo._s_written_check(`count of status of tests whose kind is "unit" is 2`)
	ergo._tally_own_read({"name": `status of tests whose kind is "unit"`, "value": ["a"]}, c, set(), [])
	not ergo._tally_own_read({"name": `count of status of tests whose kind is "unit"`, "value": 1}, c, set(), [])
}

test_an_item_of_a_for_line_that_isnt_an_object_is_bound_to_its_alias_when_the_sentence_walks_any_list if {
	c := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of runs whose name is suite is "success"`}).checks[0]
	every v in ["e2e", 3, true, null, {"n": "e2e"}] {
		ergo._for_bindable(v, c, "suite")
	}
	p := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of $params.runs whose name is suite is "success"`}).checks[0]
	ergo._for_bindable("e2e", p, "suite")
}

test_an_item_of_a_for_line_that_is_a_list_is_not_bound_for_a_walk_it_doesnt_start_as_its_items_are_read_one_by_one_as_a_root if {
	c := ergo._s_written_check({"for": "every groups as g", "assert": "every rows whose n is at most sum of g is a list"}).checks[0]
	not ergo._for_bindable([1, 1], c, "g")
}

test_an_item_of_a_for_line_that_isnt_an_object_is_not_bound_for_a_walk_that_starts_at_its_alias_as_the_walk_fails_on_the_item_itself if {
	c := ergo._s_written_check({"for": "every ws as w", "assert": "every w.items.lo is 1"}).checks[0]
	every v in [3, null, "s"] {
		not ergo._for_bindable(v, c, "w")
	}
}

test_an_item_of_a_for_line_that_isnt_an_object_is_not_bound_when_the_sentence_walks_no_list if {
	c := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `suite is "e2e"`}).checks[0]
	every v in ["e2e", 3, null, ["e2e"]] {
		not ergo._for_bindable(v, c, "suite")
	}
	ergo._for_bindable({"n": "e2e"}, c, "suite")
}
