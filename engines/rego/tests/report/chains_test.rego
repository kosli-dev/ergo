package ergo_test

import data.ergo
import rego.v1

test_a_row_that_passes_has_no_failures_and_one_that_fails_has_an_empty_list if {
	ergo._no_items(true) == {}
	ergo._no_items(false) == {"failures": []}
}

test_a_copied_failed_item_list_without_items_stays_empty if {
	f := {"locations": [], "failed_items": []}
	ergo._copied_failed(f, []) == f
}

test_the_place_of_a_parent_holds_its_first_copy_for_the_ids_read_below_it if {
	ergo._parent_at_ctx("b", {"at": "/bs/0"}) == {"doc": "/bs/0", "names": {"b": "/bs/0"}, "firsts": {"~p": "/bs/0"}}
	ergo._parent_at_ctx("b", {"at": "/bs/0", "ats": ["/bs/0", "/bs/1"]}) == {"doc": "~p", "names": {"b": "~p"}, "firsts": {"~p": "/bs/0"}}
	ergo._grand_at_ctx("t", {"at": "/ts/0", "ats": ["/ts/0", "/ts/2"]}) == {"doc": "~g", "names": {"t": "~g"}, "firsts": {"~g": "/ts/0"}}
	ergo._grandchild_at_ctx("t", "m", {"at": "/ts/0", "ats": ["/ts/0", "/ts/2"]}, {"at": "~g/ms/1"}) == {"doc": "~g/ms/1", "names": {"t": "~g", "m": "~g/ms/1"}, "firsts": {"~g": "/ts/0", "~p": "/ts/0/ms/1"}}
}
