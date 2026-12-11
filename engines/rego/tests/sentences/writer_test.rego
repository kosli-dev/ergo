package ergo_test

import data.ergo
import rego.v1

test_an_id_is_a_path_inside_each_subject_so_it_cannot_start_at_the_input_or_the_params if {
	every text in ["$input.x", "$input", "$params.x"] {
		ergo._s_id_read(text) == {"problems": [`identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`]}
	}
	ergo._s_id_read("meta.id") == {"path": ["meta", "id"]}
}

test_its_location_its_position_and_its_value_are_forms_and_quoted_they_are_paths if {
	ergo._s_id_read("its location") == {"form": "location"}
	ergo._s_id_read("its position") == {"form": "position"}
	ergo._s_id_read("its value") == {"form": "value"}
	ergo._s_id_read(" its   position\n") == {"form": "position"}
	ergo._s_id_read(`"its position"`) == {"path": ["its position"]}
	ergo._s_id_read(`"its value"`) == {"path": ["its value"]}
	ergo._s_id_read("its") == {"path": ["its"]}
	ergo._s_id_read("its.value") == {"path": ["its", "value"]}
}

test_a_compiled_form_is_written_back_as_its_words if {
	every form in ["location", "position", "value"] {
		ergo._c_id({"identified_by": {"form": form}}) == {"identified_by": concat(" ", ["its", form])}
	}
	ergo._c_id({"identified_by": ["its position"]}) == {"identified_by": `"its position"`}
}

test_a_near_miss_of_a_form_names_the_three_forms if {
	every text in ["its order", "its  value is", "its\tvalue", "it's value"] {
		ergo._s_id_read(text) == {"problems": [`identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`]}
	}
}
