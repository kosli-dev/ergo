package ergo

import rego.v1

_id_form_of(req) := f if f := _id_form(_id_of(req))

else := ""

_entry_subject_ref(entry, req, "") := _entry_ref_of(entry, req)

_entry_subject_ref(entry, req, f) := {"type": _subject_type_of(req), "id": _form_id(entry, req, f)} if {
	f != ""
	not "key" in object.keys(entry)
} else := _entry_ref_of(entry, req) if f != ""

_form_id(entry, _, "location") := _first_located(entry.at)

_form_id(entry, req, "position") := _position_id(_entry_position(entry, req))

_form_id(entry, _, "value") := entry.subject if {
	not is_object(entry.subject)
	not is_array(entry.subject)
	entry.subject != null
} else := null

_first_located(at) := concat("", [first, substring(at, count(token), -1)]) if {
	some token, first in object.get(_at_ctx, "firsts", {})
	startswith(at, token)
} else := at

_position_id(parts) := parts[0] if count(parts) == 1

else := parts

_entry_position(entry, req) := _c_position(entry.c, _id_keys(req)) if "c" in object.keys(entry)

else := [entry.i + 1] if "i" in object.keys(entry)

else := []

_c_position(c, keys) := [_position_part(x) | some t, x in c; not _position_written(c, keys, t)]

_position_part(x) := x + 1 if is_number(x)

_position_part(x) := x if is_string(x)

_position_written(c, keys, t) if {
	is_string(c[t])
	_strings_before(c, t) < count(_line_names(keys))
}

_position_written(c, keys, t) if {
	is_number(c[t])
	t - _last_string_before(c, t) <= _written_after(keys, _strings_before(c, t))
}

_strings_before(c, t) := count([x | some x in array.slice(c, 0, t); is_string(x)])

_last_string_before(c, t) := max({u | some u, x in array.slice(c, 0, t); is_string(x)} | {-1})

_line_names(keys) := [u | some u, k in keys; is_string(k)]

_written_after(keys, s) := count([k | some k in array.slice(keys, _names_start(keys, s), _names_end(keys, s)); is_number(k)])

_names_start(_, 0) := 0

_names_start(keys, s) := _line_names(keys)[s - 1] + 1 if s > 0

_names_end(keys, s) := _line_names(keys)[s] if s < count(_line_names(keys))

else := count(keys)
