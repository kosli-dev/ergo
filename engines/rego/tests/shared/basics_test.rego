package ergo_test

import data.ergo
import rego.v1

test_a_compiled_identified_by_is_a_path_or_one_of_the_three_forms if {
	every form in ["location", "position", "value"] {
		ergo._has_type("identified_by", {"form": form})
	}
	ergo._has_type("identified_by", ["id"])
	every v in [{"form": "order"}, {"form": "position", "x": 1}, {}, 1, null] {
		not ergo._has_type("identified_by", v)
	}
}

test_first_seen_keeps_the_first_of_each_location_in_the_order_they_came if {
	ergo._first_seen(["b", "a", "b", "c", "a"]) == ["b", "a", "c"]
	ergo._first_seen([]) == []
}
