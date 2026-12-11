package ergo_test

import data.ergo
import rego.v1

_unit := [{"path": {"steps": ["kind"]}, "phrase": {"op": "is", "value": "unit"}}]

test_a_field_in_front_of_a_list_with_whose_is_read_on_each_item_the_whose_keeps if {
	ergo._sentence(`every status of tests whose kind is "unit" is "passed"`) == {"assertions": [{
		"every": {"steps": ["tests"]},
		"field_of": {"steps": ["status"]},
		"where": _unit,
		"phrase": {"op": "is", "value": "passed"},
	}]}
	ergo._sentence(`every distinct status of tests whose kind is "unit", if any, exists`).assertions[0].field_of == {"steps": ["status"]}
}

test_a_count_of_or_a_sum_of_with_several_spaces_reads_a_field_in_front_of_its_list_as_with_one_space if {
	ergo._sentence(`count   of  distinct status of tests whose kind is "unit" is 2`) == ergo._sentence(`count of distinct status of tests whose kind is "unit" is 2`)
	ergo._sentence(`sum  of cost of tests whose kind is "unit" is at most 15`) == ergo._sentence(`sum of cost of tests whose kind is "unit" is at most 15`)
	ergo._sentence(`count    of status of tests is 3`) == ergo._sentence(`count of tests.status is 3`)
}

test_a_field_in_front_of_a_list_reads_with_ignoring_and_beside_another_assertion if {
	ergo._sentence(`every name of tests whose kind is "unit" is "a" ignoring case`).assertions[0].field_of == {"steps": ["name"]}
	[a.field_of | some a in ergo._sentence(`sum of cost of tests whose kind is "unit" is at most 15 and every status of tests whose kind is "unit" is "passed"`).assertions] == [{"steps": ["status"]}]
	ergo._sentence(`sum of cost of tests whose kind is "unit" is at most 15 and every status of tests whose kind is "unit" is "passed"`).assertions[0].terms[0].field_of == {"steps": ["cost"]}
}

test_a_field_in_front_of_a_list_with_no_whose_reads_as_the_dot_path if {
	ergo._sentence(`every status of tests is "passed"`) == ergo._sentence(`every tests.status is "passed"`)
	ergo._sentence(`some commits.sha of pull_requests.x exists`) == ergo._sentence(`some pull_requests.x.commits.sha exists`)
	ergo._sentence(`every distinct .count of tests, if any, is 1`) == ergo._sentence(`every distinct tests.count, if any, is 1`)
	ergo._sentence(`count of status of tests is 2`) == ergo._sentence(`count of tests.status is 2`)
	ergo._sentence(`every "member" of tests is 1`) == ergo._sentence(`every tests.member is 1`)
	ergo._sentence(`count of "member" of tests is 2`) == ergo._sentence(`count of tests.member is 2`)
	ergo._sentence(`every "member".x of tests is 1`) == ergo._sentence(`every tests.member.x is 1`)
}

test_a_that_between_the_field_and_of_keeps_the_field_values if {
	a := ergo._sentence(`every status that is not "skipped" of tests whose kind is "unit" is "passed"`).assertions[0]
	a.where == _unit
	a.field_of_where == [{"path": {"steps": ["that"], "that": true}, "phrase": {"op": "is not", "value": "skipped"}}]
	ergo._sentence(`every status that is not "skipped" and that is not "x" of tests is "passed"`) == ergo._sentence(`every tests.status that is not "skipped" and that is not "x" is "passed"`)
}

test_a_count_of_or_a_sum_of_alone_on_the_left_reads_a_field_in_front_of_its_list if {
	ergo._sentence(`sum of cost of tests whose kind is "unit" is at most 15`) == {"assertions": [{
		"terms": [{"sum": {"steps": ["tests"]}, "field_of": {"steps": ["cost"]}}],
		"where": _unit,
		"phrase": {"op": "is at most", "value": 15},
	}]}
	ergo._sentence(`count of distinct status of tests whose kind is "unit" is 2`).assertions[0].terms == [{"count": {"steps": ["tests"]}, "field_of": {"steps": ["status"]}, "distinct": true}]
	ergo._sentence(`sum of .seconds of tests whose kind is "unit" is at most 15`).assertions[0].terms[0].field_of == {"steps": ["seconds"], "dot": true}
}

test_the_word_of_the_language_wins_over_a_field_in_front_of_a_list if {
	not "field_of" in object.keys(ergo._sentence(`count of tests whose kind is "unit" is at least 1`).assertions[0].terms[0])
	ergo._sentence(`every member of tests whose kind is "unit" exists`).assertions[0].member == true
	ergo._sentence(`count of member of tests whose kind is "unit" is 1`).assertions[0].terms[0].member == true
	ergo._sentence(`every first of tests is 1`).assertions[0].every.position == "first"
	ergo._sentence(`every .count of tests whose kind is "unit" is at least 1`).assertions[0].field_of == {"steps": ["count"], "dot": true}
}

test_a_field_in_front_of_a_list_does_not_read_with_a_piece_missing_or_out_of_place if {
	every text in [
		`every of tests whose kind is "unit" is "passed"`,
		`every status of whose kind is "unit" is "passed"`,
		`every status of is "passed"`,
		`every status of tests of builds whose kind is "unit" is "passed"`,
		`every $params.s of tests whose kind is "unit" is "passed"`,
		`every status of first of tests whose kind is "unit" is "passed"`,
		`every status whose a is 1 of tests whose kind is "unit" is "passed"`,
		`x is count of status of tests`,
		`count of xs whose count of status of tests is 1 is 2`,
		`1 plus sum of cost of tests whose kind is "unit" is 2`,
		`status of tests whose kind is "unit" is "passed"`,
		`count of status of tests whose kind is "unit", if any, is 2`,
	] {
		"problems" in object.keys(ergo._sentence(text))
	}
}

test_a_field_in_front_of_a_list_with_whose_prints_in_front_and_without_whose_prints_as_the_dot_path if {
	every pair in [
		[`every  status of tests whose kind is "unit" is "passed"`, `every status of tests whose kind is "unit" is "passed"`],
		[`every distinct status that is not "skipped" of tests whose kind is "unit" and whose x is 1, if any, is "passed"`, `every distinct status that is not "skipped" of tests whose kind is "unit" and whose x is 1, if any, is "passed"`],
		[`some .count of tests whose kind is "unit" equals 2`, `some .count of tests whose kind is "unit" is 2`],
		[`sum of cost of tests whose kind is "unit" is at most 15`, `sum of cost of tests whose kind is "unit" is at most 15`],
		[`count of distinct status of tests whose kind is "unit" is 2`, `count of distinct status of tests whose kind is "unit" is 2`],
		[`every status of tests is "passed"`, `every tests.status is "passed"`],
		[`every .member that is 1 of tests is 1`, `every tests.member that is 1 is 1`],
		[`every ids[2] of tests whose kind is "unit" exists`, `every ids[2] of tests whose kind is "unit" exists`],
		[`every ids[2] of tests exists`, `every item 3 of tests.ids exists`],
	] {
		ergo._s_check_text(ergo._sentence(pair[0])) == pair[1]
	}
}

test_a_sum_of_terms_that_starts_with_a_number_prints_with_no_field_in_front_of_a_list if {
	ergo._s_check_text(ergo._sentence(`1 plus count of xs whose n is 1 is at least 2`)) == `1 plus count of xs whose n is 1 is at least 2`
	ergo._s_check_text(ergo._sentence(`2 plus x is 3`)) == `2 plus x is 3`
}

_that_of := "a \"that\" in front of the list can't have \"of\" on its right side: put the list on a for line"

test_a_that_in_front_of_the_list_with_of_on_its_right_side_is_written_wrong if {
	every text in [
		`every status that is first of build.allowed of tests whose kind is "unit" is "passed"`,
		`every status that is in last of $params.lists of tests whose kind is "unit" is "passed"`,
		`some n that is at least count of xs of tests whose kind is "unit" exists`,
		`count of n that is not sum of member of m of tests whose kind is "unit" is 1`,
		`every status that is first of build.allowed of tests is "passed"`,
		`every n that is item 2 of ys followed by "a" of tests is "a"`,
	] {
		ergo._sentence(text) == {"problems": [_that_of]}
	}
	every text in [
		`every status that is not "skipped" of tests whose kind is "unit" is "passed"`,
		`every status that is one of "a", "b" of tests whose kind is "unit" is "passed"`,
		`every status of tests whose kind is first of build.kinds is "passed"`,
	] {
		"assertions" in object.keys(ergo._sentence(text))
	}
}

test_a_field_in_front_of_a_list_named_like_a_word_of_the_grammar_is_written_wrong if {
	ergo._sentence(`sum of seconds of tests whose kind is "unit" is at most 15`) == {"problems": ["\"seconds\" is a word of the grammar: write \".seconds\""]}
}

test_a_field_in_front_of_a_list_named_like_a_word_of_the_grammar_is_written_wrong_without_whose_too if {
	every pair in [
		[`every count of tests is 1`, "count"],
		[`count of count of tests is 2`, "count"],
		[`some seconds of tests is 1`, "seconds"],
		[`sum of not of tests is 1`, "not"],
		[`every that.x of tests is 1`, "that"],
		[`every distinct null of tests, if any, is 1`, "null"],
	] {
		ergo._sentence(pair[0]) == {"problems": [concat("", [`"`, pair[1], `" is a word of the grammar: write ".`, pair[1], `"`])]}
	}
	ergo._sentence(`every "count" of tests is 1`) == ergo._sentence(`every tests.count is 1`)
}

test_a_field_of_the_items_a_whose_keeps_runs_in_a_tally_after_distinct_and_after_every_or_some if {
	every text in [
		`sum of cost of tests whose kind is "unit" is at most 15`,
		`count of distinct status of tests whose kind is "unit" is 2`,
		`every status of tests whose kind is "unit" is "passed"`,
		`some status that is not "x" of tests whose kind is "unit" is "passed"`,
		`every status of tests is "passed"`,
	] {
		ergo._s_unsupported(ergo._sentence(text)) == set()
	}
}

test_a_named_by_in_front_of_a_list_with_a_whose_runs if {
	every text in [
		`every m named by key of tests whose kind is "unit" is 1`,
		`some m named by $params.k of tests whose kind is "unit" is 1`,
		`every m named by $input.k of tests whose kind is "unit", if any, is 1`,
		`every m[key] of tests whose kind is "unit" is 1`,
		`every m[$params.k].v of tests whose kind is "unit" is 1`,
		`every m named by key that exists of tests whose kind is "unit", if any, is 1`,
		`every m that is not n named by $input.k of tests whose kind is "unit" is 1`,
		`every m that is in $params.ls[$params.k] of tests whose kind is "unit" is 1`,
	] {
		ergo._s_unsupported(ergo._sentence(text)) == set()
	}
	ergo._s_unsupported(ergo._sentence(`sum of m named by key of tests whose kind is "unit" is 1`)) == set()
}

test_a_field_in_front_of_a_list_is_what_the_walk_checks_on_each_item_the_whose_keeps if {
	kept := ergo._s_model(ergo._sentence(`every status of tests whose kind is "unit" is "passed"`).assertions[0])
	items := ergo._s_model(ergo._sentence(`every tests whose kind is "unit" is "passed"`).assertions[0])
	object.remove(kept, ["field"]) == items
	kept.field == {"path": ["status"], "name": `status of tests whose kind is "unit"`, "that": 0}
}

test_the_first_step_of_a_field_in_front_of_a_list_is_a_name_of_the_item_or_a_quoted_key if {
	every pair in [
		[`every status of tests whose kind is "unit" is "passed"`, "status"],
		[`every .count of tests whose kind is "unit" is 1`, "count"],
		[`every "x y" of tests whose kind is "unit" is 1`, "x y"],
		[`every "$x" of tests whose kind is "unit" is 1`, {"literal": "$x"}],
		[`every ."$x" of tests whose kind is "unit" is 1`, {"literal": "$x"}],
		[`every "$m".n named by key of tests whose kind is "unit" is 1`, {"literal": "$m"}],
		[`every m named by $params.k that is 1 of tests whose kind is "unit" is 1`, "m"],
	] {
		ergo._s_model(ergo._sentence(pair[0]).assertions[0]).field.path[0] == pair[1]
	}
}

test_distinct_over_a_field_in_front_of_a_list_without_whose_is_the_dot_path_with_no_field if {
	ergo._s_model(ergo._sentence(`every distinct status of tests is "passed"`).assertions[0]) == ergo._s_model(ergo._sentence(`every distinct tests.status is "passed"`).assertions[0])
	ergo._s_model(ergo._sentence(`some distinct status of tests is "passed"`).assertions[0]) == ergo._s_model(ergo._sentence(`some distinct tests.status is "passed"`).assertions[0])
}

test_a_that_in_front_of_the_list_keeps_the_items_by_their_field if {
	that := ergo._s_model(ergo._sentence(`every status that is not "skipped" of tests whose kind is "unit" is "passed"`).assertions[0])
	items := ergo._s_model(ergo._sentence(`every tests whose kind is "unit" is "passed"`).assertions[0])
	dotted := ergo._s_model(ergo._sentence(`every tests.status that is not "skipped" is "passed"`).assertions[0])
	that.whose == array.concat(items.whose, dotted.whose)
	that.field.that == 1
	that.field.name == `status that is not "skipped" of tests whose kind is "unit"`
}

test_a_sum_of_a_field_of_the_items_a_whose_keeps_reads_the_whose_on_the_items_not_on_the_numbers if {
	ergo._s_self_problems(ergo._sentence(`sum of cost of tests whose kind is "unit" is at most 15`).assertions) == set()
}

test_a_sum_of_a_field_in_front_of_a_list_is_written_wrong_as_the_dot_path_when_its_that_reads_a_name_against_the_number if {
	every pair in [
		[`sum of m that is not n of tests whose kind is "unit" is 1`, `sum of tests.m that is not n is 1`],
		[`sum of m that is not n named by key of tests whose kind is "unit" is 1`, `sum of tests.m that is not n named by key is 1`],
		[`sum of distinct m that is at least lo of tests whose kind is "unit" is 1`, `sum of distinct tests.m that is at least lo is 1`],
	] {
		ergo._s_self_problems(ergo._sentence(pair[1]).assertions) != set()
		ergo._s_self_problems(ergo._sentence(pair[0]).assertions) == ergo._s_self_problems(ergo._sentence(pair[1]).assertions)
	}
	every text in [
		`sum of m that is not 2 of tests whose kind is "unit" is 1`,
		`sum of m that is at least $params.lo of tests whose kind is "unit" is 1`,
		`sum of m of tests whose kind is k is 1`,
		`count of m that is not n of tests whose kind is "unit" is 1`,
	] {
		ergo._s_self_problems(ergo._sentence(text).assertions) == set()
	}
	ergo._s_line_self(`sum of m that is not t.n of tests whose kind is "unit" is 1`, ergo._s_names({"t"}, set())) == set()
}

test_the_gate_that_runs_a_check_lets_a_field_of_the_items_a_whose_keeps_run_in_a_tally_and_after_distinct if {
	every text in [
		`every status of tests is "passed"`,
		`every status of tests whose kind is "unit" is "passed"`,
		`count of distinct status of tests whose kind is "unit" is 2`,
		`sum of n that is at least 2 of tests whose kind is "unit" is 2`,
		`every distinct status of tests whose kind is "unit" is "passed"`,
	] {
		ergo._s_assertion_unsupported(ergo._sentence(text).assertions[0]) == set()
		not "$sentence" in object.keys(ergo._s_check([text], {}, set(), set()))
		not "$sentence" in object.keys(ergo._s_check_for([text], "every builds as b", {}, set(), set()))
	}
}

test_every_distinct_before_a_field_of_the_items_a_whose_keeps_runs_as_a_distinct_walk_of_the_field if {
	every text in [
		`every distinct status of tests whose kind is "unit" is "passed"`,
		`every distinct status that is not "x" of tests whose kind is "unit", if any, is "passed"`,
		`some distinct commits.sha of prs whose state is "merged" is "ok"`,
	] {
		ergo._s_assertion_unsupported(ergo._sentence(text).assertions[0]) == set()
		model := ergo._s_model(ergo._sentence(text).assertions[0])
		model.distinct == true
		model.field.path != []
	}
}

test_a_whose_after_the_list_that_does_not_read_is_never_dropped if {
	every text in [
		`sum of x of .status that is not 1 followed by ..env does not equal 2`,
		`every x of tests whose kind is 1 followed by ..env exists`,
	] {
		"problems" in object.keys(ergo._sentence(text))
	}
}

test_the_subjects_name_as_a_key_is_allowed_in_a_that_in_front_of_the_list_and_not_in_the_field if {
	ergo._p_named_by_problems([`every m that is not n named by build.key of tests whose kind is "unit" is 1`], "", {"build"}, "build") == set()
	ergo._p_named_by_problems([`every tests.m that is not n named by build.key is 1`], "", {"build"}, "build") == set()
	ergo._p_named_by_problems([`every m named by build.key of tests whose kind is "unit" is 1`], "", {"build"}, "build") == {"named by build: build is the whole subject, so it can't name a key"}
}

test_the_subjects_name_on_the_right_of_a_that_in_front_of_the_list_reads_the_subject_as_in_a_whose if {
	every text in [
		`every status that is not build.k of tests whose kind is "unit" is "passed"`,
		`every tests whose kind is "unit" and whose status is not build.k is "passed"`,
	] {
		ergo._p_subject_follow_problems({"assert": text}, [text], "", {"subject": "build"}) == set()
	}
}

test_a_tally_of_a_field_of_the_items_a_whose_keeps_counts_the_dot_path_of_the_field_over_the_kept_items if {
	kept := ergo._s_leaf_model(ergo._sentence(`count of status that is "passed" of tests whose kind is "unit" is 1`).assertions[0]).left
	dotted := ergo._s_leaf_model(ergo._sentence(`count of tests.status that is "passed" is 1`).assertions[0]).left
	items := ergo._s_leaf_model(ergo._sentence(`count of tests whose kind is "unit" is 1`).assertions[0]).left
	kept.count_of == dotted.count_of
	kept.whose == dotted.whose
	kept.kept == {"path": items.count_of, "whose": items.whose, "name": `status that is "passed" of tests whose kind is "unit"`}
	kept.text == `count of status that is "passed" of tests whose kind is "unit"`
	not "kept" in object.keys(dotted)
	summed := ergo._s_leaf_model(ergo._sentence(`sum of distinct costs.usd of prs whose state is "merged" is 1`).assertions[0]).left
	summed.distinct == true
	summed.sum_of == ergo._s_leaf_model(ergo._sentence("sum of prs.costs.usd is 1").assertions[0]).left.sum_of
	ergo._s_assertion_unsupported(ergo._sentence(`count of status of tests whose kind is "unit" is 2`).assertions[0]) == set()
}

test_a_quoted_field_that_starts_with_a_dollar_in_front_of_a_list_is_a_key_after_the_list_in_a_tally_as_in_the_dot_path if {
	every pair in [
		[`count of "$m" named by $params.k of tests whose kind is "unit" is 1`, `count of tests."$m" named by $params.k is 1`],
		[`sum of "$c".sha of prs whose state is "merged" is 1`, `sum of prs."$c".sha is 1`],
		[`count of ."$c" of prs whose state is "merged" is 1`, `count of prs."$c" is 1`],
	] {
		kept := ergo._s_leaf_model(ergo._sentence(pair[0]).assertions[0]).left
		dotted := ergo._s_leaf_model(ergo._sentence(pair[1]).assertions[0]).left
		kept[ergo._basic_form(kept)] == dotted[ergo._basic_form(dotted)]
	}
}

test_a_field_in_front_of_a_list_with_a_whose_counts_the_steps_of_the_list_and_the_field_together if {
	every text in [
		`count of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1`,
		`sum of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1`,
		`count of distinct k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1`,
		`count of m of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 whose kind is "unit" is 1`,
		`every distinct k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1`,
		`every k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1`,
		`some k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1`,
		`every m of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10.k11 whose kind is "unit" is 1`,
	] {
		ergo._s_unsupported(ergo._sentence(text)) == {"\"every\" and \"some\" over more than ten steps aren't supported yet"}
	}
	every text in [
		`count of k1.k2.k3.k4.k5.k6.k7.k8.k9 of tests whose kind is "unit" is 1`,
		`every distinct k1.k2.k3.k4.k5.k6.k7.k8.k9 of tests whose kind is "unit" is 1`,
		`some m of k1.k2.k3.k4.k5.k6.k7.k8.k9 whose kind is "unit" is 1`,
	] {
		ergo._s_unsupported(ergo._sentence(text)) == set()
	}
}

test_a_plus_in_the_that_of_a_tally_of_a_field_in_front_of_a_list_is_not_supported_yet_as_in_the_dot_path if {
	every pair in [
		[`count of m that is n plus 1 of tests whose kind is "unit" is 1`, `count of tests.m that is n plus 1 is 1`],
		[`sum of m that is $params.q plus 1 of tests whose kind is "unit" is 1`, `sum of tests.m that is $params.q plus 1 is 1`],
	] {
		ergo._s_unsupported(ergo._sentence(pair[0])) == {"a \"sum of\" or a \"plus\" in the \"whose\" of a \"count of\" or a \"sum of\" isn't supported yet"}
		ergo._s_unsupported(ergo._sentence(pair[0])) == ergo._s_unsupported(ergo._sentence(pair[1]))
	}
	ergo._s_unsupported(ergo._sentence(`count of m that is days elapsed from x to y of tests whose kind is "unit" is 1`)) == set()
}

_pick_place := `a pick goes on a for line, like "for: first of items whose ok is true as x"`

test_a_pick_in_front_of_a_field_of_a_list_with_a_whose_is_written_wrong_for_each_pick_word if {
	every pick in ["first of", "last of", "item 2 of", "item 12 of", "item 2 from last of"] {
		ergo._sentence(concat(" ", [pick, `status of tests whose kind is "unit" is "passed"`])) == {"problems": [_pick_place]}
	}
}

test_a_pick_in_front_of_a_field_with_that_and_whose_dots_or_quotes_is_written_wrong if {
	every text in [
		`first of status that is "passed" of tests whose kind is "unit" is "passed"`,
		`first of status of tests whose kind is "unit" and whose cost is at least 1 is "passed"`,
		`last of detail.status of tests whose kind is "unit" is "passed"`,
		`last of "status" of tests whose kind is "unit" is "passed"`,
	] {
		ergo._sentence(text) == {"problems": [_pick_place]}
	}
}

test_a_pick_in_front_of_a_field_keeps_the_problems_the_rest_of_the_sentence_has if {
	ergo._sentence(`first of status of tests whose kind is "unit" is not null`) == {"problems": [`"is not null" is written "exists"`, _pick_place]}
}

test_a_pick_with_no_whose_after_the_list_still_doesnt_parse if {
	ergo._sentence(`first of status of tests is "passed"`) == {"problems": ["doesn't parse"]}
}

test_a_pick_of_a_list_with_a_whose_and_no_field_still_says_where_the_whose_goes if {
	ergo._sentence(`first of tests whose kind is "unit" exists`) == {"problems": ["a \"whose\" goes after \"every\", \"some\", \"count of\" or \"sum of\""]}
}

test_item_0_in_front_of_a_field_of_a_list_with_a_whose_still_doesnt_parse if {
	ergo._sentence(`item 0 of status of tests whose kind is "unit" is "passed"`) == {"problems": ["doesn't parse"]}
}

test_a_pick_after_a_field_with_nothing_after_the_list_still_doesnt_parse if {
	ergo._sentence(`first of status of tests whose kind is "unit"`) == {"problems": ["doesn't parse"]}
}

test_a_pick_in_front_of_a_field_beside_another_assertion_still_doesnt_parse if {
	ergo._sentence(`first of status of tests whose kind is "unit" is "passed" and every y is 1`) == {"problems": ["doesn't parse"]}
	ergo._sentence(`every y is 1 and last of status of tests whose kind is "unit" is "passed"`) == {"problems": ["doesn't parse"]}
}

test_a_pick_in_front_of_a_field_says_an_unknown_name_too if {
	ergo._sentence(`first of status of tests whose kind is $nope is "passed"`) == {"problems": [_pick_place, "unknown name $nope"]}
}

test_a_field_in_front_of_a_list_named_like_a_for_alias_reads_the_alias_and_a_dot_in_front_reads_the_field if {
	every pair in [
		["every envs as e", `every e of tests whose kind is "unit" is "passed"`, ["$e"]],
		["every envs as commits", `every commits.sha of prs whose state is "merged" is "ok"`, ["$commits", "sha"]],
		["every envs as commits", `every .commits.sha of prs whose state is "merged" is "ok"`, ["commits", "sha"]],
		["every envs as e", `every status of tests whose kind is "unit" is "passed"`, ["status"]],
	] {
		ergo._s_written_check({"for": pair[0], "assert": pair[1]}).checks[0].field.path == pair[2]
	}
}

test_a_tally_of_a_field_in_front_of_a_list_named_like_a_for_alias_counts_the_kept_items_and_a_dot_in_front_reads_the_field if {
	every pair in [
		["every envs as d", `count of d of tests whose kind is "unit" is 2`, ["tests"]],
		["every envs as d", `count of .d of tests whose kind is "unit" is 2`, ["tests", "d"]],
		["every envs as e", `count of d of tests whose kind is "unit" is 2`, ["tests", "d"]],
	] {
		ergo._s_written_check({"for": pair[0], "assert": pair[1]}).checks[0].left.count_of == pair[2]
	}
}

test_a_sum_of_a_field_in_front_of_a_list_named_like_a_for_alias_adds_up_the_alias_for_each_kept_item_and_a_dot_in_front_reads_the_field if {
	every pair in [
		["every envs as d", `sum of d of tests whose kind is "unit" is 2`, ["tests"], ["$d"]],
		["every envs as d", `sum of d.n of tests whose kind is "unit" is 2`, ["tests"], ["$d", "n"]],
		["every envs as d", `sum of .d of tests whose kind is "unit" is 2`, ["tests", "d"], null],
		["every envs as e", `sum of d of tests whose kind is "unit" is 2`, ["tests", "d"], null],
	] {
		left := ergo._s_written_check({"for": pair[0], "assert": pair[1]}).checks[0].left
		left.sum_of == pair[2]
		object.get(left, "alias_of", null) == pair[3]
	}
}

test_a_count_of_a_field_in_front_of_a_list_named_like_a_for_alias_counts_the_alias_for_each_kept_item_and_a_dot_in_front_reads_the_field if {
	every pair in [
		["every envs as d", `count of d of tests whose kind is "unit" is 2`, ["tests"], ["$d"]],
		["every envs as d", `count of d.n of tests whose kind is "unit" is 2`, ["tests"], ["$d", "n"]],
		["every envs as d", `count of distinct d of tests whose kind is "unit" is 1`, ["tests"], ["$d"]],
		["every envs as d", `count of d that is at least 3 of tests whose kind is "unit" is 2`, ["tests"], ["$d"]],
		["every envs as d", `count of .d of tests whose kind is "unit" is 2`, ["tests", "d"], null],
		["every envs as e", `count of d of tests whose kind is "unit" is 2`, ["tests", "d"], null],
	] {
		left := ergo._s_written_check({"for": pair[0], "assert": pair[1]}).checks[0].left
		left.count_of == pair[2]
		object.get(left, "alias_of", null) == pair[3]
	}
}

test_a_named_by_key_that_is_a_for_alias_in_the_whose_of_a_tally_of_a_field_is_read_as_the_alias if {
	every row in [
		["count of n of tests whose kind is $params.m named by d is 1", ["$$params", "m", {"named_by": "d"}]],
		["count of distinct n of tests whose kind is $params.m named by d is 1", ["$$params", "m", {"named_by": "d"}]],
		["sum of n of tests whose kind is $params.m named by d is 1", ["$$params", "m", {"named_by": "d"}]],
		["count of n of tests whose kind is $params.m named by d.k is 1", ["$$params", "m", {"named_by": "d"}, "k"]],
	] {
		left := ergo._s_written_check({"for": "every envs as d", "assert": row[0]}).checks[0].left
		[c.right | some c in left.kept.whose] == [row[1]]
	}
}

test_a_named_by_key_that_is_a_for_alias_in_the_field_in_front_of_a_list_is_read_as_the_alias if {
	m := ergo._s_model(ergo._sentence(`every vals named by e of tests whose kind is "unit" is 1`).assertions[0])
	ergo._s_named_model_leaf(m, {"e"}).field.path == ["vals", {"named_by": "e"}]
}
