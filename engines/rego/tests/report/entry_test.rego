package ergo_test

import data.ergo
import rego.v1

test_a_from_that_cannot_be_printed_is_invalid_even_when_nothing_flagged_it if {
	every def in [{"from": "ds", "applies_to": {}}, {"from": "ds", "of": "b"}, {"from": 1}, {"of": 1}] {
		ergo._subject_from_text("d", def, set()) == "<invalid from>" with data.ergo_resolved as {"d": {"problems": set()}} with data.ergo_subjects as {"d": def, "b": {}}
	}
}

test_a_form_of_identified_by_is_listed_as_its_words if {
	ergo._id_text({"form": "location"}) == "its location"
	ergo._id_text({"form": "position"}) == "its position"
	ergo._id_text({"form": "value"}) == "its value"
	ergo._id_text(["its position"]) == `"its position"`
	ergo._id_text({"form": "order"}) == "<invalid identified_by>"
}

test_a_top_level_field_the_policy_does_not_take_is_named_policy_and_its_name if {
	policy := {"ergo_spec": ergo._spec, "subjects": {}, "requirements": {}, "test": {}, "examples": [], "description": "d", "meta": {"k": 1}, "tests": 5}
	ergo._policy_problem_inputs(policy) == [
		{"name": "policy examples", "value": ["unknown field"], "locations": []},
		{"name": "policy test", "value": ["unknown field"], "locations": []},
	]
}

test_an_unknown_top_level_field_is_listed_when_it_holds_null if {
	policy := {"ergo_spec": ergo._spec, "subjects": {}, "requirements": {}, "notes": null}
	ergo._policy_problem_inputs(policy) == [{"name": "policy notes", "value": ["unknown field"], "locations": []}]
}

test_an_unknown_top_level_field_is_quoted_like_a_requirements_field if {
	policy := {"ergo_spec": ergo._spec, "subjects": {}, "requirements": {}, "a; b": 1, "": 2}
	[i.name | some i in ergo._policy_problem_inputs(policy)] == [`policy ""`, `policy "a; b"`]
}

test_every_top_level_field_the_policy_takes_is_no_problem if {
	policy := {"ergo_spec": ergo._spec, "subjects": {}, "requirements": {}, "description": "d", "meta": {"k": 1}, "tests": {"examples": 5}}
	ergo._policy_problem_inputs(policy) == []
}

test_the_unknown_fields_of_a_policy_sort_by_name_with_its_other_problems if {
	policy := {"meta": "m", "test": {}, "description": 5}
	[i.name | some i in ergo._policy_problem_inputs(policy)] == ["policy description", "policy ergo_spec", "policy meta", "policy test"]
}

test_requirements_that_are_missing_empty_or_not_an_object_say_what_to_write if {
	ergo._requirements_input({}) == [{"name": "requirements", "value": ["missing: write at least one requirement, with its subject and its checks"], "locations": []}]
	ergo._requirements_input({"requirements": null}) == [{"name": "requirements", "value": ["missing: write at least one requirement, with its subject and its checks"], "locations": []}]
	ergo._requirements_input({"requirements": {}}) == [{"name": "requirements", "value": ["empty: write at least one requirement, with its subject and its checks"], "locations": []}]
	ergo._requirements_input({"requirements": []}) == [{"name": "requirements", "value": ["not an object: write each requirement's name, with its subject and checks under it"], "locations": []}]
}

test_a_policy_that_is_not_an_object_says_what_to_write_in_it if {
	ergo._requirements_input("x") == [{"name": "policy", "value": [`not an object: write "ergo_spec", "subjects" and "requirements" in it`], "locations": []}]
}

test_a_missing_ergo_spec_says_to_write_the_spec_version if {
	ergo._spec_problems(null) == {concat("", [`missing: write the spec version, like "`, ergo._spec, `"`])}
}

test_a_policy_meta_that_is_not_an_object_says_what_to_write if {
	ergo._policy_problems_at("meta", {"meta": 3}) == {"not an object: write each field's name, with its value after it"}
}
