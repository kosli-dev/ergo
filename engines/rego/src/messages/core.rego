package ergo

import rego.v1

_m_print(v) := _m_text(v) if is_string(v)

_m_print(v) := _m_item(v) if {
	not is_string(v)
	not is_array(v)
}

_m_print_at(v, at, row) := _m_print(v) if {
	not _holds_numbers(v)
	_ = at
	_ = row
}

_m_print_at(v, _, _) := _m_item_of(v, [json.marshal(v)]) if is_object(v)

_m_print_at(v, _, _) := _m_number_text(v, json.marshal(v)) if is_number(v)

_m_print_at(v, _, _) := concat("", ["[", concat(", ", [_m_item_of(x, [json.marshal(x) | _holds_numbers(x)]) | some x in array.slice(v, 0, 3)]), ", and ", _literal_text(count(v) - 3), " more]"]) if {
	is_array(v)
	count(v) > 3
}

_m_print_at(v, _, _) := concat("", ["[", concat(", ", [_m_item_of(x, [json.marshal(x) | _holds_numbers(x)]) | some x in v]), "]"]) if {
	is_array(v)
	count(v) <= 3
}

_m_item_of(x, [t]) := _m_number_text(x, t) if is_number(x)

_m_item_of(x, [t]) := _m_item(x) if {
	not is_number(x)
	not _long_text(t)
}

_m_item_of(x, [t]) := s if {
	not is_number(x)
	_long_text(t)
	s := _m_item(x) with data.ergo_item as t
}

_m_item_of(x, []) := _m_item(x)

_m_number_text(v, _) := "<number out of range>" if _out_of_range(v)

_m_number_text(v, t) := _number_text(t) if not _out_of_range(v)

_m_item(v) := _m_text(v) if is_string(v)

_m_item(true) := "true"

_m_item(false) := "false"

_m_item(null) := "null"

_m_item(v) := _literal_text(v) if is_number(v)

_m_item(v) := _literal_text(v) if is_array(v)

_m_item(v) := _m_object_item(v) if is_object(v)

_m_object_item(v) := _m_keys_text(v) if _m_long_object(v)

else := _m_short_object(v, _m_object_text(v))

_m_long_object(v) if sum([n | some k, _ in v; is_string(k); n := count(k) + 5]) > 80

_m_short_object(_, t) := t if count(t) <= 80

_m_short_object(v, t) := _m_keys_text(v) if count(t) > 80

_m_keys_text(v) := concat("", ["an object with ", _literal_text(count(v)), " ", _m_keys_word(count(v))])

_m_keys_word(1) := "key"

_m_keys_word(n) := "keys" if n != 1

_m_object_text(v) := concat("", ["{", concat(", ", [concat("", [_m_quoted(k), ": ", _m_flat(v[k])]) | some k in sort(object.keys(v))]), "}"]) if _m_flat_object(v)

else := _literal_text(v)

_m_flat_object(v) if {
	every k, x in v {
		is_string(k)
		_m_flat_value(x)
	}
}

_m_flat_value(x) if is_string(x)

_m_flat_value(x) if is_boolean(x)

_m_flat_value(null)

_m_flat(x) := _m_quoted(x) if is_string(x)

_m_flat(true) := "true"

_m_flat(false) := "false"

_m_flat(null) := "null"

_m_text(s) := _m_quoted(s) if count(s) <= 60

_m_text(s) := concat("", [trim_suffix(_m_quoted(substring(s, 0, 60)), `"`), `…"`]) if count(s) > 60

_m_quoted(s) := _m_one_line(concat("", [`"`, s, `"`])) if not regex.match(`["\\\x00-\x1f\x7f]`, s)

_m_quoted(s) := _m_one_line(_json_text(s)) if regex.match(`["\\\x00-\x1f\x7f]`, s)

_m_one_line(t) := strings.replace_n({"\u2028": "\\u2028", "\u2029": "\\u2029", "\u0085": "\\u0085"}, t)

_m_kind(v) := "text" if is_string(v)

_m_kind(v) := "a number" if is_number(v)

_m_kind(v) := "true or false" if is_boolean(v)

_m_kind(v) := "a list" if is_array(v)

_m_kind(v) := "an object" if is_object(v)

_m_kind(null) := "null"

_m_kinds(vs) := concat(" or ", sort({_m_kind(v) | some v in vs; v != null}))

_m_list_of(vs) := concat("", ["a list of ", concat(" or ", sort({_m_plural(v) | some v in vs; v != null}))])

_m_plural(v) := "text" if is_string(v)

_m_plural(v) := "numbers" if is_number(v)

_m_plural(v) := "true or false values" if is_boolean(v)

_m_plural(v) := "lists" if is_array(v)

_m_plural(v) := "objects" if is_object(v)

_m_is(name, v) := concat("", [name, " is ", _m_print_at(v, name, null)])

_m_isnt(name, v, kind) := _m_text_items(name, v) if kind == _text_items_kind

else := concat("", [name, " is ", _m_print_at(v, name, null), ", which isn't ", kind])

_m_isnt_piece(name, v, kind, cause) := _m_clause(_m_isnt_kind(kind), name, cause, _m_isnt(name, v, kind))

_m_isnt_kind(kind) := "list" if kind == _text_items_kind

else := "root"

_m_text_items(name, v) := _m_joined([_m_text_item(concat("", ["item ", format_int(i + 1, 10), " of ", name]), x) |
	some i, x in v
	not is_string(x)
])

_m_text_item(name, null) := concat("", [name, " is null"])

_m_text_item(name, x) := concat("", [name, " is ", _m_print_at(x, name, null), ", which isn't text"]) if x != null

_m_text_list_said(subj, check, cause) := [_m_clause("list", s.name, _text_items_state(s.value), _m_text_items(s.name, s.value))] if {
	check.ignoring
	s := _m_shown(subj, _m_text_list_side(check))
	s.state == "value"
	is_array(s.value)
	_m_text_state_said(check, _text_items_state(s.value), cause)
} else := []

_m_text_state_said(_, st, cause) if st == cause

_m_text_state_said(check, st, cause) if {
	_m_says_all(check)
	st != cause
	st in _no_value_states
}

_m_says_all(check) if object.get(check, "ergo/row", false) == true

_m_says_all(check) if object.get(check, "ergo/line", false) == true

_m_text_side_said(subj, check) := [_m_state_piece(s)] if {
	check.ignoring
	_list_flawed(check, subj)
	s := _m_shown(subj, _m_text_side(check))
	s.state in _no_value_states
} else := []

_m_text_side(check) := check.left if check.op == "compare"

else := check.path

_m_text_list_side(check) := check.right if {
	_list_cmp(check)
	is_array(check.right)
}

_m_text_list_side(check) := check.values if _is_ref(check.values)

_m_state_word("absent") := "missing"

_m_state_word("null") := "null"

_m_sides(check) := check["$sides"] if _m_has_sides(check)

_m_sides(check) := _m_found_sides(check) if not _m_has_sides(check)

_m_has_sides(check) if is_array(check["$sides"])

_m_with_sides(check) := object.union(check, {"$sides": sides}) if {
	is_object(check)
	sides := _m_found_sides(check)
}

_message(check, subj, cause) := concat("; ", [_m_pieces_text(ps) | some ps in said]) if said := _message_said(check, subj, cause)

_message_said(check, subj, cause) := [[p] | some p in ps] if {
	cause in _value_fault_causes
	ps := _m_null_key_parts(subj, check)
	ps != []
} else := [_m_message_pieces(_m_with_sides(_m_walked(check, subj)), subj, cause)]

_m_message(check, subj, cause) := _m_pieces_text(_m_message_pieces(check, subj, cause))

_m_pieces_text(ps) := concat(", and ", [_m_piece_text(p) | some p in ps])

_m_pieces_texts(ps) := _m_clause_texts(_m_clauses_shown(ps[0])) if {
	count(ps) == 1
	is_array(ps[0])
} else := [_m_pieces_text(ps)]

_m_piece_text(p) := p if is_string(p)

else := p.text if is_object(p)

else := _m_clauses_text(_m_clauses_shown(p))

_m_piece_string(p) := p if is_string(p)

else := p.text if is_object(p)

else := p

_m_pieces_once(ps) := [ps[i] | some i, t in ts; not t in array.slice(ts, 0, i)] if ts := [_m_piece_text(p) | some p in ps]

_m_null_key_parts(subj, check) := _m_pieces_once([x |
	some [p, mode] in _m_key_paths(check)
	some x in _m_path_said(subj, p, mode)
]) if {
	some [p, mode] in _m_key_paths(check)
	_key_step_later(p)
	_m_null_key_pair(subj, p, mode)
} else := []

_m_key_paths(check) := [[p, _key_base_mode(piece)] |
	some side in _m_key_sides(check)
	some piece in _side_pieces(side)
	some p in _m_side_paths(piece)
	is_array(p)
]

_m_path_said(subj, p, mode) := xs if {
	_key_step_later(p)
	xs := _m_null_key_pair(subj, p, mode)
} else := [_m_state_piece(s)] if {
	not _key_step_later(p)
	s := _m_shown(subj, p)
	s.state in _no_value_states
} else := []

_m_key_sides(check) := check["$sides"] if _m_has_sides(check)

_m_key_sides(check) := [check.left, check.right] if {
	not _m_has_sides(check)
	_two_sided(check)
}

_m_key_sides(check) := [check.path] if {
	not _m_has_sides(check)
	not _two_sided(check)
	is_array(check.path)
}

_key_step_later(p) if {
	some k, step in p
	k > 0
	is_object(step)
}

_m_null_key_pair(subj, p, mode) := _m_key_first(_m_clause("root", n, "null", concat("", [n, " is null"])), _m_key_piece(subj, p[i])) if {
	i := min({k | some k, step in p; _m_key_text(subj, step)})
	i > 0
	j := min({m | some m in numbers.range(1, i); _resolved(subj, array.slice(p, 0, m)) == null})
	n := _input_name(array.slice(p, 0, j))
	n != "$params"
} else := [_m_key_piece(subj, p[i]), _m_key_list_piece(_input_name(f.prefix), f)] if {
	i := min({k | some k, step in p; _m_key_text(subj, step)})
	some f in _key_base_flaws(subj, p, mode)
}

_m_key_first(base, key) := [key] if _m_aliased(base.text) == key.text

else := [x | some t in _m_root_sorted([key.text, base.text]); some x in [key, base]; x.text == t]

_m_key_text(subj, step) := _m_key_piece(subj, step).text

_m_key_list_piece(name, f) := _m_clause("root", name, f.cause, _m_key_list_text(name, f))

_m_key_piece(subj, step) := c if {
	c := _m_key_fault_piece(subj, step)
} else := _m_clause("root", _m_key_name(step), st, concat("", [_m_key_name(step), " is ", _m_state_word(st)])) if {
	st := _m_key_state(subj, step)
	st in _no_value_states
}

_m_walked(check, subj) := object.union(check, {"right": {"walked": check.right}}) if {
	_right_walks(check, subj)
} else := check

_m_found_sides(check) := [check.left, check.right] if _two_sided(check)

_m_found_sides(check) := array.concat([check.path], [{"ref": r} | some r in sort(_check_refs(check))]) if {
	not _two_sided(check)
	is_array(check.path)
}

_m_found_sides(check) := [{"ref": r} | some r in sort(_check_refs(check))] if {
	not _two_sided(check)
	not is_array(check.path)
}

_m_shown(subj, side) := {"name": w.name, "state": w.state, "value": w.value} if {
	_walked_side(side)
	w := _rwalk(subj, side.walked)
	not w.failed
}

_m_shown(subj, side) := {"name": w.name, "state": w.state, "value": w.value, "text": _rwalk_text(subj, side.walked)} if {
	_walked_side(side)
	w := _rwalk(subj, side.walked)
	w.failed
}

_m_shown(_, side) := {"name": _m_ref_null_name(side.ref), "state": _ref_state(side.ref), "value": _ref_shown(side.ref)} if {
	_is_ref(side)
	not _ref_failed_walk(side.ref)
}

_m_ref_null_name(r) := _ref_name(array.slice(r, 0, j)) if {
	_ref_state(r) == "null"
	j := min({i | some i, _ in r; i > 1; _ref_read(array.slice(r, 0, i)) == null})
} else := _ref_label(r)

_m_shown(_, side) := {"name": _ref_label(side.ref), "state": _ref_state(side.ref), "value": _ref_shown(side.ref), "text": _ref_walk_text(side.ref)} if {
	_is_ref(side)
	_ref_failed_walk(side.ref)
}

default _ref_failed_walk(_) := false

_ref_failed_walk(r) if {
	_ref_walks(r)
	_ref_walk(r).failed
}

_m_state_piece(s) := _m_clause("root", s.name, s.state, _m_state_clause(s))

_m_state_clause(s) := s.text if "text" in object.keys(s)

_m_state_clause(s) := concat("", [s.name, " is ", _m_state_word(s.state)]) if not "text" in object.keys(s)

_m_shown(subj, side) := {"name": _m_null_name(subj, side, state), "state": state, "value": object.get({"v": _value_at(subj, side)}, "v", null), "side": side} if {
	is_array(side)
	state := _side_state(subj, side)
}

_m_ref_read_state(subj, path) := s if {
	s := _unread_ref_state(path)
} else := _any_read_state(subj, path)

_m_side_said(s, cause, _) if s.state == cause

_m_side_said(s, "absent", check) if {
	object.get(check, "op", null) == "present"
	s.state == "null"
}

_m_side_said(s, cause, check) if {
	object.get(check, "ergo/row", false) == true
	s.state != cause
	s.state in _no_value_states
	is_array(object.get(s, "side", null))
	not _m_off_path(s.side)
}

_m_side_said(s, cause, check) if {
	object.get(check, "ergo/row", false) == true
	check.ignoring
	check.op in _membership_ops
	_is_ref(check.values)
	_text_ref_state(check.values.ref)
	s.state != cause
	s.state in _no_value_states
}

_m_side_said(s, cause, check) if {
	object.get(check, "ergo/row", false) == true
	check.ignoring
	check.cmp in _membership_ops
	_walked_side(check.right)
	s.state != cause
	s.state in _no_value_states
}

_m_null_name(subj, side, "null") := _input_name(array.slice(side, 0, j)) if {
	j := min({i | some i, _ in side; i > _first_key_at(side); _resolved(subj, array.slice(side, 0, i)) == null})
} else := _input_name(array.slice(side, 0, _first_key_at(side))) if {
	_position_first(side)
	_start_of(subj, side) == null
} else := _input_name(side)

_m_null_name(_, side, state) := _input_name(side) if state != "null"

_m_shown(subj, side) := {"name": side.text, "state": "value", "value": v} if {
	_side_form(side) in _derived_forms
	[v] := _side_eval(subj, side).v
}

_m_value_clauses(subj, side) := [c] if {
	s := _m_shown(subj, side)
	c := _m_value_piece(s, subj)
} else := [c | some p in [side.elapsed_from, side.elapsed_to]; c := _m_value_piece(_m_shown(subj, p), subj)] if _side_form(side) == "elapsed"

else := [c | some e in sort({x | walk(side, [_, x]); _side_form(x) == "elapsed"}); some p in [e.elapsed_from, e.elapsed_to]; c := _m_value_piece(_m_shown(subj, p), subj)] if _side_form(side) == "add"

else := []

_m_value_piece(s, subj) := _m_clause("root", s.name, s.state, _m_value_clause(s, subj))

_m_value_clause(s, subj) := concat("", [s.name, " is ", _m_print_at(s.value, s, subj)]) if {
	s.state == "value"
	not "text" in object.keys(s)
}

_m_value_clause(s, _) := s.text if {
	s.state == "value"
	"text" in object.keys(s)
}

_m_value_clause(s, _) := _m_state_clause(s) if s.state in _no_value_states

_m_sources(subj, check) := _once([x | some side in _m_sides(check); some x in _m_side_sources(subj, side)])

_m_side_sources(_, side) := [_m_shown(null, side)] if _is_ref(side)

_m_side_sources(subj, side) := [_m_shown(subj, side)] if is_array(side)

_m_side_sources(subj, side) := [_m_shown(subj, side)] if _walked_side(side)

_m_side_sources(subj, side) := [_m_shown(subj, p) | some p in _m_plain_paths(side)] if {
	not _is_ref(side)
	not is_array(side)
	not _walked_side(side)
	not _m_tally_side(side)
}

_m_side_sources(_, side) := [] if _m_tally_side(side)

_m_tally_side(side) if _basic_form(side) in _tally_forms

_m_message_pieces(check, subj, "value") := clauses if {
	clauses := _m_pieces_once([c | some side in _m_sides(check); some c in _m_value_clauses(subj, side)])
	count(clauses) > 0
} else := tallies if {
	tallies := _m_tally_lists(subj, check, "value")
	count(tallies) > 0
} else := _m_fallback(check)

_m_message_pieces(check, subj, cause) := ps if {
	cause in _no_value_states
	keys := _m_key_pieces(subj, check, cause)
	count(keys) > 0
	ps := _m_pieces_once(array.concat(keys, _m_unkeyed_said(subj, check, cause)))
} else := clauses if {
	cause in _no_value_states
	clauses := _m_pieces_once(array.concat(array.concat([_m_state_piece(s) | some s in _m_sources(subj, check); _m_side_said(s, cause, check)], _m_tally_lists(subj, check, cause)), _m_text_list_said(subj, check, cause)))
	count(clauses) > 0
} else := _m_fallback(check) if cause in _no_value_states

_m_unusable_before_faults(subj, check, kf) := array.concat(array.concat(array.concat(kf, _m_blocked_early(subj, check)), _m_params_faults_early(subj, check)), _m_text_side_said(subj, check))

_m_unusable_after_faults(subj, check) := array.concat(array.concat(array.concat(array.concat(_m_blocked_late(subj, check), _m_walk_ref_faults(subj, check)), _m_tally_lists(subj, check, "unusable")), _m_params_beside_input(check)), _m_text_list_said(subj, check, "null"))

_m_params_beside_input(check) := array.concat([_m_isnt_piece("$input", data.ergo_document, "an object", "unusable")], [x[1] | some x in sort({[c.text, c] | walk(check, [_, v]); some c in _m_params_break_pieces(v)})]) if {
	_reads_input_key(check)
	_m_params_unread(check)
} else := []

_m_unkeyed_said(subj, check, cause) := [] if {
	object.get(check, "ergo/row", false) != true
} else := array.concat(
	[_m_state_piece(s) | some s in _m_sources(subj, check); _m_side_said(s, cause, check); not _m_keyed_unread(subj, s.side)],
	[c |
		some side in _m_tally_parts(check)
		not _m_keyed_unread(subj, side[_basic_form(side)])
		c := _m_tally_said(subj, side, cause)
		count(c) > 0
	],
)

_m_keyed_unread(subj, side) if {
	is_array(side)
	some step in side
	_m_key_state(subj, step) in _no_value_states
}

_m_keyed_unread(subj, side) if {
	is_array(side)
	some step in side
	_m_key_fault(subj, step)
}

_m_unusable_beside_keys(_, _, []) := []

_m_unusable_beside_keys(subj, check, kf) := [_m_state_piece(s) |
	kf != []
	some s in _m_sources(subj, check)
	s.state in _no_value_states
	_m_side_said(s, "unusable", check)
	not _m_keyed_unread(subj, s.side)
]

_m_message_pieces(check, subj, "unusable") := clauses if {
	kf := _m_key_fault_pieces(subj, check)
	clauses := _m_pieces_once(array.concat(array.concat(array.concat(_m_unusable_before_faults(subj, check, kf), _m_faults(subj, check)), _m_unusable_after_faults(subj, check)), _m_unusable_beside_keys(subj, check, kf)))
	count(clauses) > 0
} else := clauses if {
	count(_m_tally_parts(check)) > 0
	clauses := _m_ref_blocked(check)
	count(clauses) > 0
} else := clauses if {
	clauses := [_m_clause("root", side.text, "unusable", concat("", [side.text, " needs more than 15 digits"])) |
		some side in _m_sides(check)
		_side_form(side) in {"add", "sum_of"}
		_side_eval(subj, side).v == []
		not _m_params_unread(check)
	]
	count(clauses) > 0
} else := _m_fallback(check)

_m_message_pieces(check, subj, "not_an_object") := [_m_isnt_piece(_m_label(check), subj, "an object", "not_an_object")] if {
	not is_object(subj)
	not _m_list_items(check, subj)
	_m_input_one_refs(check) == []
}

_m_message_pieces(check, subj, "not_an_object") := _m_input_one_refs(check) if {
	not is_object(subj)
	not _m_list_items(check, subj)
	_m_input_one_refs(check) != []
}

_m_message_pieces(check, subj, "not_an_object") := _m_tally_lists(subj, check, "not_an_object") if {
	_m_list_items(check, subj)
}

_m_message_pieces(check, subj, "not_an_object") := clauses if {
	is_object(subj)
	clauses := _m_pieces_once(array.concat(array.concat(_m_aliases_blocked(check), _m_input_one_refs(check)), _m_tally_lists(subj, check, "not_an_object")))
	count(clauses) > 0
} else := _m_fallback(check) if is_object(subj)

_m_list_names(check) := _m_tally_list_names(check) | _m_text_list_names(check)

_m_text_list_names(check) := {_input_name(check.right)} | {_input_name(_as_subject_part(array.slice(check.right, 0, i))) | _part_start(check.right); some i in numbers.range(1, count(check.right)); i < count(check.right)} if {
	check.ignoring
	_list_cmp(check)
	is_array(check.right)
} else := {_ref_name(array.slice(check.values.ref, 0, i)) | some i in numbers.range(1, count(check.values.ref) - 1)} | {_ref_label(check.values.ref)} if {
	check.ignoring
	_is_ref(check.values)
	_ref_walks(check.values.ref)
} else := {_ref_label(check.values.ref)} if {
	check.ignoring
	_is_ref(check.values)
} else := set()

_m_tally_list_names(check) := {_input_name(array.slice(p, 0, i)) |
	some side in _m_tally_parts(check)
	p := side[_basic_form(side)]
	is_array(p)
	some i in numbers.range(1, count(p))
}
