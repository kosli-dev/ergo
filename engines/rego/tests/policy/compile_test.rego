package ergo_test

import data.ergo
import rego.v1

well_formed_or_not := array.concat(
	[object.union(object.remove(typed_req, object.keys(fields)), fields) | some [fields, _] in badly_written_requirements],
	array.concat(
		[object.union(typed_req, {f: v}) | some [f, v] in wrong_types],
		[
			typed_req,
			object.union(typed_req, {"require": "some", "subject_type": "item", "from": "items whose id exists"}),
			object.union(typed_req, {"from": "every groups.items"}),
			object.union(typed_req, {"zz": 1}),
			object.union(typed_req, {"checks": {"c": {"op": "nope"}}}),
			{"from": "items"},
			{"from": "items", "checks": {}},
			5,
		],
	),
)

test_a_requirement_fails_well_formed_exactly_when_its_row_says_what_is_wrong if {
	lifted_reqs := [lifted({"s": req}) | some req in well_formed_or_not]
	well_formed := {i |
		some i, l in lifted_reqs
		rd := ergo._read(l)
		ergo._well_formed(rd.reqs.s) with data.ergo_subjects as rd.subjects with data.ergo_resolved as rd.resolved with data.ergo_sentences as rd.sentences with data.ergo_subject_sentences as rd.subject_sentences
	}
	nothing_listed := {i |
		some i, l in lifted_reqs
		rd := ergo._read(l)
		req := rd.reqs.s
		problems := (count(ergo._req_problems(req)) + count(ergo._check_problem_inputs(req))) + count(ergo._not_an_object_inputs(req)) with data.ergo_subjects as rd.subjects with data.ergo_resolved as rd.resolved with data.ergo_sentences as rd.sentences with data.ergo_subject_sentences as rd.subject_sentences
		problems == 0
	}
	well_formed == nothing_listed
	count(well_formed) > 2
	count(well_formed_or_not) - count(well_formed) > 30
}

narrowed_chain_subjects := {
	"art": {"from": "arts", "identified_by": "id"},
	"b": {"from": "every art.bs whose y exists", "identified_by": "k"},
	"nb": {"from": "b whose x exists"},
	"nnb": {"from": "nb whose art.ok is true"},
	"c": {"from": "nnb.cs"},
	"d": {"from": "c.ds"},
}

test_a_subject_that_narrows_a_child_is_read_inside_the_childs_parent if {
	rd := ergo._read({"subjects": narrowed_chain_subjects, "requirements": {}})
	rd.subject_sentences.chains == {"b": "art", "nb": "art", "nnb": "art", "c": "nnb"}
}

test_narrowing_a_child_does_not_count_as_a_level_of_a_chain if {
	rd := ergo._read({"subjects": narrowed_chain_subjects, "requirements": {}})
	not "c" in object.keys(rd.subject_sentences.problems)
	rd.subject_sentences.problems.d.from == ["a chain of more than three subjects isn't supported yet"]
}

test_a_subject_that_narrows_a_child_resolves_to_the_childs_path_and_both_conditions if {
	rd := ergo._read({"subjects": narrowed_chain_subjects, "requirements": {}})
	rd.resolved.nb.problems == set()
	rd.resolved.nb.def.from == rd.resolved.b.def.from
	count(rd.resolved.nb.def.applies_to) == 2
	rd.resolved.nnb.problems == set()
}

_compiled_form := ergo.compile(_sentence_policy({"c": "x is 1"}))["ergo/compiled"]

_compiled_with(f, v) := {"ergo/compiled": object.union(object.remove(_compiled_form, [f]), {f: v})}

_not_compiled(x) if not ergo._compiled(x)

test_a_compiled_policy_whose_policy_is_not_the_one_its_requirements_came_from_is_not_read_as_compiled if {
	ergo._compiled({"ergo/compiled": _compiled_form}) == _compiled_form
	every v in [7, null, "x", [], true, {}, object.remove(_sentence_policy({"c": "x is 1"}), ["requirements"])] {
		_not_compiled(_compiled_with("policy", v))
	}
}

test_a_compiled_policy_whose_subjects_or_requirements_are_not_objects_is_not_read_as_compiled if {
	every f in ["subjects", "requirements"] {
		every v in [7, null, "x", [], true] {
			_not_compiled(_compiled_with(f, v))
		}
	}
}

test_a_compiled_policy_whose_requirements_are_not_the_policys_is_not_read_as_compiled if {
	_not_compiled(_compiled_with("requirements", {}))
	_not_compiled(_compiled_with("requirements", object.union(_compiled_form.requirements, {"t": _compiled_form.requirements.s})))
}

test_a_compiled_policy_with_any_field_inside_it_edited_is_not_read_as_compiled if {
	ergo._compiled({"ergo/compiled": _nested_form}) == _nested_form
	every e in _compiled_edits {
		_not_compiled(_edited_form(e))
	}
}

test_a_compiled_policy_whose_well_formed_row_passes_a_check_it_could_not_read_is_not_read_as_compiled if {
	form := ergo.compile(_sentence_policy({"c": "x is 1", "d": "x is"}))["ergo/compiled"]
	ergo._compiled({"ergo/compiled": form}) == form
	_not_compiled({"ergo/compiled": _edit(form, ["ahead", "requirements", "s", "well_formed", "passed"], ["set", true])})
}

test_a_compiled_policy_whose_well_formed_row_passes_while_it_lists_a_problem_is_not_read_as_compiled if {
	broken := ergo.compile(object.union(_sentence_policy({"c": "x is 1"}), {"requirements": {"s": {"subject": "thing", "checks": {"c": "x is 1"}, "zz": 1}}}))["ergo/compiled"]
	ergo._compiled({"ergo/compiled": broken}) == broken
	_not_compiled({"ergo/compiled": _edit(_edit(broken, ["ahead", "requirements", "s", "well_formed", "passed"], ["set", true]), ["ahead", "requirements", "s", "well_formed", "cause"], ["set", "satisfied"])})
	_not_compiled({"ergo/compiled": _edit(_edit(_compiled_form, ["ahead", "requirements", "s", "well_formed", "passed"], ["set", false]), ["ahead", "requirements", "s", "well_formed", "cause"], ["set", "value"])})
}

test_a_compiled_policy_ergo_cant_read_names_each_field_that_is_not_what_compile_gives if {
	every e in _compiled_edits {
		e[2] in {trim_prefix(i.name, "ergo/compiled ") | some i in ergo._compiled_problem_inputs(_edited_form(e))}
	}
}

test_a_compiled_policy_ergo_cant_read_says_missing_unknown_or_not_what_compile_gives if {
	ergo._compiled_problem_inputs(_edited_form([["subjects"], ["set", {}]])) == [{"name": "ergo/compiled subjects.thing", "value": ["missing"], "locations": []}]
	ergo._compiled_problem_inputs(_edited_form([["zz"], ["set", 1]])) == [{"name": "ergo/compiled zz", "value": ["unknown field"], "locations": []}]
	ergo._compiled_problem_inputs(_edited_form([["ahead", "requirements", "s", "well_formed"], ["drop"]])) == [{"name": "ergo/compiled ahead.requirements.s.well_formed", "value": ["missing"], "locations": []}]
	ergo._compiled_problem_inputs(_edited_form([["requirements", "s", "checks", "c", "path"], ["set", ["y"]]])) == [{"name": "ergo/compiled sentences", "value": ["not what ergo.compile gives"], "locations": []}]
	ergo._compiled_problem_inputs(_edited_form([["subjects", "thing"], ["set", 7]])) == [{"name": "ergo/compiled subjects.thing", "value": ["not what ergo.compile gives"], "locations": []}]
	ergo._compiled_problem_inputs(_edited_form([["requirements", "s", "checks", "c", "path"], ["set", 7]])) == [{"name": "ergo/compiled requirements.s.checks.c", "value": ["not what ergo.compile gives"], "locations": []}]
	ergo._compiled_problem_inputs({"ergo/compiled": 7}) == [{"name": "ergo/compiled", "value": ["not an object"], "locations": []}]
	ergo._compiled_problem_inputs({"ergo/compiled": object.remove(_nested_form, ["policy", "engine"])}) == [
		{"name": "ergo/compiled engine", "value": ["missing"], "locations": []},
		{"name": "ergo/compiled policy", "value": ["missing"], "locations": []},
	]
}

test_a_compiled_policy_ergo_cant_read_quotes_a_name_the_way_a_well_formed_row_does if {
	form := ergo.compile({"ergo_spec": ergo._spec, "subjects": {"a.b": {"from": "things", "identified_by": "id"}}, "requirements": {"r s": {"subject": "a.b", "checks": {"c d": "x is 1"}}}})["ergo/compiled"]
	ergo._compiled_problem_inputs({"ergo/compiled": _edit(form, ["requirements", "r s", "checks", "c d"], ["set", 7])}) == [{"name": "ergo/compiled requirements.\"r s\".checks.\"c d\"", "value": ["not what ergo.compile gives"], "locations": []}]
	ergo._compiled_problem_inputs({"ergo/compiled": _edit(form, ["subjects", "a.b"], ["set", 7])}) == [{"name": "ergo/compiled subjects.\"a.b\"", "value": ["not what ergo.compile gives"], "locations": []}]
}

test_compiling_a_compiled_policy_ergo_cant_read_gives_it_back if {
	every e in _compiled_edits {
		ergo.compile(_edited_form(e)) == _edited_form(e)
	}
	ergo.compile({"ergo/compiled": 7}) == {"ergo/compiled": 7}
}

test_a_policy_with_a_wrong_type_still_compiles_to_a_form_read_as_compiled if {
	every policy in [
		7, null, "x", [], true, {}, {"requirements": 7}, {"requirements": null},
		object.union(_sentence_policy({"c": "x is 1"}), {"subjects": 7}),
		object.union(_sentence_policy({"c": "x is 1"}), {"subjects": null}),
		object.union(_sentence_policy({"c": "x is 1"}), {"subjects": []}),
		object.union(_sentence_policy({"c": "x is 1"}), {"requirements": {"r": 7}}),
		object.remove(_sentence_policy({"c": "x is 1"}), ["subjects"]),
	] {
		ergo._compiled(ergo.compile(policy)) == ergo.compile(policy)["ergo/compiled"]
	}
}
