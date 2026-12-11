package ergo_test

import data.ergo
import rego.v1

test_the_paths_of_an_inputs_list_are_the_paths_a_model_check_reads_for_its_names if {
	ergo._own_paths({"op": "present", "path": ["x"], "inputs": [["y"], ["$zz", "c"], {"z": 1}]}, "inputs") == [["y"], ["$zz", "c"]]
}

test_a_list_after_the_words_that_holds_text_and_other_values_names_each_item_and_does_not_break_the_check if {
	words := {"op": "in", "path": ["v"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	not ergo._node_param_broken(words) with data.ergo_document as {"cs": [{"name": "a"}, {"name": 3}]}
	ergo._node_param_broken(object.remove(words, ["ignoring"])) with data.ergo_document as {"cs": [{"name": "a"}, {"name": 3}]}
}

test_a_walk_with_a_field_in_front_of_its_list_has_no_unknown_field if {
	node := ergo._s_model(ergo._sentence(`every status of tests whose kind is "unit" is "passed"`).assertions[0])
	ergo._unknown_fields_problem(node, true) == set()
}

test_a_requirement_with_no_subject_says_to_write_the_first_subject_by_name if {
	ergo._subject_ref_problems({"checks": {}}) == {["subject", `missing: write the name of a subject, like "able"`]} with data.ergo_subjects as {"zed": {}, "able": {}}
}

test_a_requirement_with_no_subject_and_no_subject_to_borrow_says_what_to_write_without_an_example if {
	every subjects in [{}, "things", {3: {}}] {
		ergo._subject_ref_problems({"checks": {}}) == {["subject", "missing: write the name of a subject"]} with data.ergo_subjects as subjects
	}
}

test_a_subject_not_in_subjects_names_every_subject_sorted_and_quoted_and_says_to_define_the_name if {
	every subjects, text in {
		{}: `not in subjects: define "lo\nad" under subjects`,
		{"loan": {}}: `not in subjects: write "loan", or define "lo\nad" under subjects`,
		{"loan": {}, "borrower": {}}: `not in subjects: write one of "borrower" or "loan", or define "lo\nad" under subjects`,
		{"x\"y": {}, "loan": {}, "borrower": {}}: `not in subjects: write one of "borrower", "loan" or "x\"y", or define "lo\nad" under subjects`,
	} {
		ergo._subject_ref_problems({"subject": "lo\nad"}) == {["subject", text]} with data.ergo_subjects as subjects
	}
}

test_subjects_that_are_not_an_object_say_what_to_write_under_subjects if {
	ergo._subject_ref_problems({"subject": "loan"}) == {[["subjects"], "not an object: write each subject's name, with its fields under it"]} with data.ergo_subjects as "loans"
}

test_a_subject_written_as_text_puts_the_text_back_as_a_from_line if {
	every def, text in {
		"loans": `not an object: write "from" and "identified_by" under it, like "from: loans"`,
		`loans whose k is "a"`: `not an object: write "from" and "identified_by" under it, like "from: loans whose k is \"a\""`,
		3: `not an object: write "from" and "identified_by" under it`,
		[]: `not an object: write "from" and "identified_by" under it`,
	} {
		ergo._subject_ref_problems({"subject": "loan"}) == {[["subjects", "loan"], text]} with data.ergo_subjects as {"loan": def}
	}
}

test_checks_that_are_missing_or_empty_say_what_to_write if {
	ergo._checks_problems({"subject": "s"}) == {["checks", "missing: write at least one check, a name and then a sentence"]}
	ergo._checks_problems({"subject": "s", "checks": {}}) == {["checks", "empty: write at least one check, a name and then a sentence"]}
}

test_checks_that_are_not_an_object_say_what_to_write if {
	ergo._type_problems({"subject": "s", "checks": "x exists"}) == {["checks", "not an object: write each check's name, with its sentence after it"]}
}

test_a_requirement_that_is_not_an_object_says_what_to_write_under_it if {
	every req in ["x", [1], 5, true] {
		ergo._not_an_object_inputs(req) == [{"name": "requirement", "value": [`not an object: write "subject" and "checks" under it`], "locations": []}]
	}
}

test_a_meta_that_is_not_an_object_says_what_to_write if {
	ergo._type_problems({"subject": "s", "checks": {"c": "x exists"}, "meta": 3}) == {["meta", "not an object: write each field's name, with its value after it"]}
}

test_a_subject_that_is_empty_or_not_a_string_says_to_write_the_name_of_a_subject if {
	every subjects, text in {
		{"zed": {}, "able": {}}: `empty or not a string: write the name of a subject, like "able"`,
		{}: "empty or not a string: write the name of a subject",
		"things": "empty or not a string: write the name of a subject",
	} {
		every subject in ["", " ", 3, null] {
			ergo._type_problems({"subject": subject, "checks": {"c": "x exists"}}) == {["subject", text]} with data.ergo_subjects as subjects
		}
	}
}
