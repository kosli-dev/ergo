package ergo_test

import data.ergo
import rego.v1

test_a_from_that_cannot_be_printed_is_invalid_even_when_nothing_flagged_it if {
	every def in [{"from": "ds", "applies_to": {}}, {"from": "ds", "of": "b"}, {"from": 1}, {"of": 1}] {
		ergo._subject_from_text("d", def, set()) == "<invalid from>" with data.ergo_resolved as {"d": {"problems": set()}} with data.ergo_subjects as {"d": def, "b": {}}
	}
}

test_a_top_level_field_the_policy_does_not_take_is_listed_under_policy if {
	policy := {"ergo_spec": ergo._spec, "subjects": {}, "requirements": {}, "test": {}, "examples": [], "description": "d", "meta": {"k": 1}, "tests": 5}
	ergo._policy_problem_inputs(policy) == [{"name": "policy", "value": ["unknown field examples", "unknown field test"], "locations": []}]
}

test_every_top_level_field_the_policy_takes_is_no_problem if {
	policy := {"ergo_spec": ergo._spec, "subjects": {}, "requirements": {}, "description": "d", "meta": {"k": 1}, "tests": {"examples": 5}}
	ergo._policy_problem_inputs(policy) == []
}

test_the_unknown_fields_of_a_policy_come_before_its_other_problems if {
	policy := {"meta": "m", "test": {}}
	[i.name | some i in ergo._policy_problem_inputs(policy)] == ["policy", "policy ergo_spec", "policy meta"]
}
