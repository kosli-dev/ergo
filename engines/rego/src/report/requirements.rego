package ergo

import rego.v1

_described(check) := {"expression": _expression_of(check)} if not is_object(check)

_chain_part(req) if data.ergo_subject_sentences.from_parts[req.subject]

_chain_part_name(req) := concat("", [_s_parent_key(data.ergo_subject_sentences.chains[req.subject]), ".", _s_key_text(alias), _tail_after_part(req, alias)]) if alias := data.ergo_subject_sentences.from_parts[req.subject]

_tail_after_part(req, alias) := concat("", [_step_name(i + 2, rest[i]) | some i in _names(rest)]) if {
	rest := array.slice(_from_of(req), count(data.ergo_subject_sentences.parts[data.ergo_subject_sentences.chains[req.subject]][alias].from.path), count(_from_of(req)))
}

_matching_count_name(req) := concat("", ["count(matching(", _from_text(req), "))"])

_from_text(req) := concat("", [_every_word(req), _with_from_dot(req, _from_name(_from_path(req)))]) if {
	_from_well_formed(req)
	_from_path(req) != []
	not _chained(req)
	not _chain_part(req)
}

_with_from_dot(req, name) := concat("", [at, _from_dot(substring(name, count(at), -1)), substring(name, count(at), -1)]) if {
	object.get(object.get(data.ergo_subject_sentences, "dotted", {}), req.subject, false) == true
	at := regex.find_all_string_submatch_n(`^(?:(?:item [1-9][0-9]*(?: from last)?|first|last) of )?`, name, 1)[0][0]
} else := name

_from_dot(rest) := "" if startswith(rest, ".")

else := "."

_every_word(req) := "every distinct " if _distinct_from(req)

else := "every member of " if _member_from(req)

else := "every " if _every_from(req)

else := ""

_from_text(req) := concat("", [_every_word(req), _chain_part_name(req)]) if {
	_from_well_formed(req)
	_from_path(req) != []
	_chain_part(req)
}

_from_text(req) := concat("", [_every_word(req), _path_name(array.concat([_parent_step(data.ergo_subject_sentences.chains[req.subject])], _from_path(req)))]) if {
	_from_well_formed(req)
	_chained(req)
	not _chain_part(req)
}

_from_text(req) := concat("", [_every_word(req), "$input"]) if {
	_from_well_formed(req)
	_from_path(req) == []
	not _chained(req)
}

_from_text(req) := "<invalid from>" if not _from_well_formed(req)

_from_name(p) := concat("", ["item ", _literal_text(p[count(p) - 1] + 1), " of ", _ref_steps_name(array.slice(p, 0, count(p) - 1))]) if {
	_ref_start(p)
	count(p) > 1
	_index_step(p[count(p) - 1])
}

_from_name(p) := _ref_steps_name(p) if {
	_ref_start(p)
	not _ends_with_index(p)
}

_ends_with_index(p) if {
	count(p) > 1
	_index_step(p[count(p) - 1])
}

_ref_steps_name(p) := concat("", array.concat(["$input"], [_ref_step_name(i + 1, p[i]) | some i in _names(p)]))

_ref_step_name(_, p) := concat("", [" named by ", _ref_name(p.ref)]) if _is_ref(p)

_ref_step_name(i, p) := _step_name(i, p) if not _is_ref(p)

_from_name(p) := _input_path_name(_from_steps(p)) if not _ref_start(p)

_ref_start(p) if _is_ref(p[0])

_from_steps(p) := array.concat([{"literal": p[0]}], array.slice(p, 1, count(p))) if _starts_with_dollar_key(p)

_from_steps(p) := p if not _starts_with_dollar_key(p)

_starts_with_dollar_key(p) if _first_dollar_key(0, p[0])

_min_subjects_def(req) := {"$min_subjects": _with_refs(
	{
		"description": _min_subjects_description(req),
		"expression": _min_subjects_expression(req),
	},
	{"from": _listed_from(req)},
)}

_min_subjects_expression(req) := concat("", [_matching_count_name(req), " >= ", _literal_text(_min_subjects_of(req))]) if not _only_reads_from(req)

_min_subjects_expression(req) := concat("", [_from_text(req), " can be read"]) if _only_reads_from(req)

_only_reads_from(req) if {
	_min_subjects_of(req) == 0
	not _keys_step(req)
}

_listed_from(req) := _from_of(req) if is_array(_from_of(req))

_listed_from(req) := [] if not is_array(_from_of(req))

_min_subjects_description(req) := concat("", ["The ", _subject_count_name(req), " is at least ", _literal_text(_min_subjects_of(req))]) if not _only_reads_from(req)

_min_subjects_description(req) := concat("", ["The ", _text(_subject_type_of(req)), " list can be read"]) if _only_reads_from(req)

_subject_count_name(req) := concat(" ", ["in-scope", _text(_subject_type_of(req)), "count"])

_unique_ids_def(req) := {"$unique_ids": _with_refs(
	{
		"description": _unique_ancestor_description(0, _subject_type_of(req)),
		"expression": _ids_expression(_from_text(req)),
	},
	{"from": _listed_from(req), "id": _id_of(req)},
)}

_unique_ancestor_ids_def(req) := {"$unique_ancestor_ids": _with_refs(
	{
		"description": concat(" and ", [_unique_ancestor_description(i, a) | some i, a in levels]),
		"expression": concat(" and ", [_ids_expression(_from_text({"subject": a, "checks": {}})) | some a in levels]),
	},
	[{"from": _listed_from({"subject": a, "checks": {}}), "id": _id_of({"subject": a, "checks": {}})} | some a in levels],
)} if {
	levels := array.reverse(_ancestors_of(req))
	count(levels) > 0
} else := {}

_unique_ancestor_description(0, a) := concat("", ["Every ", _text(a), " has a unique id"])

_unique_ancestor_description(i, a) := concat("", ["every ", _text(a), " has a unique id"]) if i > 0

_ids_expression(f) := concat("", ["count(missing(ids(", f, "))) + count(repeated(ids(", f, "))) == 0"])

_repeated_ids_name(req) := concat(" ", ["repeated", _text(_subject_type_of(req)), "ids"])

_well_formed_def := {"$well_formed": {
	"description": "The requirement is written correctly",
	"expression": "count(problems) == 0",
}}

default _well_formed_with(_, _) := false

_well_formed_with(req, name_inputs) if {
	count(name_inputs) == 0
	_well_formed(req)
}

_name_problem_inputs(name) := [{"name": "requirement name", "value": ["not a string"], "locations": []}] if not is_string(name)

else := [] if not _bad_name(name)

else := [{"name": "requirement name", "value": sort(_written_name_problems(name)), "locations": []}]

_bad_name(name) if _dollar_name(name)

_bad_name(name) if _edge_name(name)

_bad_name(name) if _empty_name(name)

default _well_formed(_) := false

_well_formed(req) if {
	_typed(req)
	_subject_problems(req) == set()
	_req_meta_problems(req) == set()
	_unknown_req_fields(req) == []
	count(_checks_of(req)) > 0
	_require_of(req) in _require_modes
	_from_well_formed(req)
	not _out_of_range([_from_of(req), _id_of(req), _min_subjects_of(req)])
	_wrapped_in_where(_id_of(req)) == set()
	_req_json_problems(req) == set()
	_check_problem_inputs(req) == []
	_policy_problems == []
}

_check_problem_inputs(req) := [{"name": name, "value": sort({p[1] | some p in problems; p[0] == name}), "locations": []} | some name in sort({p[0] | some p in problems})] if {
	problems := (_own_check_problems(req) | _reserved_name_problems(req)) | {p | some a in _ancestors_of(req); some p in _own_check_problems({"subject": a, "checks": {}})}
}

_own_check_problems(req) := {[_field_path_name(_problem_at(req, f, n, p[0])), p[1]] |
	some f in ["applies_to", "checks"]
	some n, check in _req_checks(req, f)
	here := _s_written_here(req, f, n)
	found := _check_problems(check, _from_names(req, here), here)
	some p in found
	not _own_name_problem(req, f, n, p[1])
}

_own_name_problem(req, "applies_to", n, problem) if {
	owner := _resolution_of(req).filter_owners[n]
	_dollar_name(owner)
	problem == concat("", ["unknown alias ", owner])
}

_ancestors_of(req) := _s_ancestors(req.subject, data.ergo_subject_sentences.chains) if _chained(req)

else := []

_req_checks(req, "applies_to") := _applies_to_of(req)

_req_checks(req, "checks") := _checks_of(req)

_problem_at(req, "applies_to", n, _) := ["subjects", _resolution_of(req).filter_owners[n], "from"]

_problem_at(_, "checks", n, at) := array.concat(["checks", n], at)

_from_names(req, here) := ((({n |
	_from_well_formed(req)
	n := _each_step(req).each_as
} | {a | _chained(req); here; some a in _s_ancestors(req.subject, data.ergo_subject_sentences.chains)}) | {a |
	here
	_resolves(req)
	some a in data.ergo_resolved[req.subject].members
}) | {a |
	is_string(object.get(req, "subject", null))
	a := req.subject
}) | {a |
	is_string(object.get(req, "subject", null))
	some a, _ in object.get(object.get(data.ergo_subject_sentences, "parts", {}), req.subject, {})
}

_well_formed_inputs(req) := array.concat(
	array.concat(
		[{"name": "count(checks)", "value": count(_checks_of(req)), "locations": []}],
		_require_input(req),
	),
	array.concat(array.concat(array.concat(_not_an_object_inputs(req), _field_problem_inputs(req)), _check_problem_inputs(req)), _policy_problems),
)

_require_input(req) := [{"name": "require", "value": _require_of(req), "locations": []}] if not _has_problems(req, "require")

_require_input(req) := [{"name": "require", "value": sort({p[1] | some p in _req_problems(req); p[0] == "require"}), "locations": []}] if _has_problems(req, "require")

_applies_description(req) := concat("", ["The ", _text(_subject_type_of(req)), " is in scope"])

_applies_def(req) := {"$applies": _with_refs(
	{
		"description": _applies_description(req),
		"expression": concat(" and ", [_expression_of(_applies_to_of(req)[name]) | some name in _applies_to_names(req)]),
	},
	{"$applies": _applies_to_of(req)},
)} if _size(_applies_to_of(req)) > 0

_applies_def(req) := {} if {
	_size(_applies_to_of(req)) == 0
}

_applies_to_names(req) := sort(object.keys(_applies_to_of(req))) if is_object(_applies_to_of(req))

_requirement_check_defs(req) := {name: object.union({"meta": {}}, def) | some name, def in _requirement_checks_written_or_added(req)}

_requirement_checks_written_or_added(req) := object.union(
	object.union(
		{name: def |
			some name, check in _checks_of(req)
			not _dollar_name(name)
			def := _check_def(check, _s_written_here(req, "checks", name))
		},
		object.union(object.union(_min_subjects_def(req), _unique_ids_def(req)), _unique_ancestor_ids_def(req)),
	),
	object.union(_applies_def(req), _well_formed_def),
)

_anchored(row, at) := object.union(row, {"inputs": _tie_sorted(_anchored_all(row.inputs, at))}) if not "failed_items" in object.keys(row)

else := object.union(row, {"inputs": _tie_sorted(_anchored_all(row.inputs, at)), "failed_items": [_anchored_failed(f, at) | some f in row.failed_items]})

_anchored_row(row, at, subj, req, check) := object.union(_anchored(row, at), {"ergo/subj": subj, "ergo/req": req}) if {
	row.passed == false
	_reads_items_later(check)
} else := _anchored(row, at)

_reads_items_later(check) if _all_of_run(check)

_reads_items_later(check) if _any_of_run(check)

_reads_items_later(check) if _tally_worded(check)

_reads_items_later(check) if check.op == "for"

_reads_items_later(check) if {
	check.op in _walk_ops
	object.get(check, "whose", []) != []
}

_reads_items_later(check) if {
	check.op in _walk_ops
	is_array(check.path)
	some seg in check.path
	_field_step(seg)
}

_anchored_failed(f, at) := object.union(_anchored_all([f], at)[0], object.union(_anchored_inner(f, at), _anchored_lines(f, at)))

_anchored_inner(f, at) := {"failed_items": _anchored_all(f.failed_items, at)} if "failed_items" in object.keys(f)

else := {}

_anchored_lines(f, at) := {"failed_assertions": [_anchored_line(l, at) | some l in f.failed_assertions]} if "failed_assertions" in object.keys(f)

else := {}

_anchored_line(l, at) := object.union(l, object.union(_anchored_line_inputs(l, at), _anchored_line_items(l, at)))

_anchored_line_inputs(l, at) := {"inputs": _anchored_inputs(l.inputs, at)} if "inputs" in object.keys(l)

else := {}

_anchored_line_items(l, at) := {"items": [object.union(_anchored_all([x], at)[0], {"inputs": _anchored_inputs(x.inputs, at)}) | some x in l.items]} if "items" in object.keys(l)

else := {}

_tie_sorted(xs) := xs if count(xs) < 2

else := xs if count({x.name | some x in xs}) == count(xs)

else := [xs[t[2]] | some t in sort([[_first_read(xs, xs[i]), xs[i].locations, i] | some i, _ in xs])]

_first_read(xs, x) := min({j | some j, y in xs; y.name == x.name; y.value == x.value; object.get(y, "part", null) == object.get(x, "part", null)})

_anchored_inputs(xs, at) := _once(_tie_sorted(_anchored_all(xs, at)))

_anchored_all(xs, at) := [object.union(x, {"locations": [replace(l, "~~", at) | some l in x.locations]}) | some x in xs] if is_string(at)

else := [object.union(x, {"locations": [m | some l in x.locations; some m in _anchored_copies(l, at)]}) | some x in xs]

_anchored_copies(l, ats) := [replace(l, "~~", a) | some a in ats] if contains(l, "~~")

else := [l]

_entry_anchor(entry) := entry.at if object.get(entry, "ats", null) == null

else := entry.ats

_subject_rows(entry, ref, req, req_name, fixed) := [row |
	anchor := _entry_anchor(entry)
	some check_name in _names(fixed.prepared)
	row := object.union(
		{
			"requirement": req_name,
			"subject": ref,
			"check": check_name,
		},
		_parted_in(_anchored_row(_outcome(req, fixed.prepared[check_name], fixed.check_flaws[check_name], entry.subject), anchor, entry.subject, req, fixed.prepared[check_name]), anchor, fixed.wheres[check_name]),
	)
]

_well_formed_row(req, name, parts) := v if {
	v := parts.well_formed
} else := _well_formed_row_of(req, name)

_well_formed_row_of(req, req_name) := row if {
	name_inputs := _name_problem_inputs(req_name)
	passed := _well_formed_with(req, name_inputs)
	row := {
		"requirement": req_name,
		"subject": _req_subject_ref(req),
		"check": "$well_formed",
		"inputs": array.concat(name_inputs, _well_formed_inputs(req)),
		"passed": passed,
		"cause": _verdict_cause(passed),
	}
}

_min_subjects_row(doc, req, req_name, matching, at) := _ms_parted(doc, req, _m_from_row(doc, req, {
	"requirement": req_name,
	"subject": _req_subject_ref(req),
	"check": "$min_subjects",
	"inputs": array.concat([{"name": _subject_count_name(req), "value": matching, "locations": at}], data.ergo_unreadable),
	"passed": _enough_subjects(doc, req, matching),
	"cause": _min_subjects_cause(doc, req, matching),
}))

_m_from_row(doc, req, row) := object.union(row, _m_from_message(doc, req, row.passed, row.cause))

_ms_parted(_, _, row) := row if row.passed == true

_ms_parted(doc, req, row) := object.union(row, {
	"inputs": _once(array.concat(array.concat(row.inputs, _ms_key_reads(req)), array.concat([x | some e in es; e.kind == "list"; some x in e.inputs], _ms_path_reads(doc, req)))),
	"failures": es,
}) if {
	row.passed == false
	es := _ms_entries(doc, req)
}

_ms_target_cause(doc, req) := c if {
	c := _target_cause(doc, req)
} else := c if {
	_keys_step(req)
	c := _target_state(doc, req)
	c != "value"
}

_ms_rooted(req, name, p) := replace(name, "the subject", _m_from_root(req)) if contains(name, "the subject")

else := concat("", [_m_from_root(req), " named by ", _ref_label(p[0].ref)]) if {
	_chained(req)
	name == ""
	count(p) == 1
	_is_ref(p[0])
} else := concat("", [m[1], _m_from_root(req), ".", m[2]]) if {
	_chained(req)
	m := regex.find_all_string_submatch_n(`^(item [0-9]+ of )(.*)$`, name, 1)[0]
} else := concat(".", [_m_from_root(req), name]) if _chained(req)

else := name

_ms_key_reads(req) := _key_flaw_entries(p) if {
	p := _from_path(req)
	is_array(p)
} else := []

_ms_path_reads(doc, req) := [object.union(object.remove(i, _input_stash_keys), {"name": _ms_rooted(req, i.name, p), "outcome": object.get(i, "ergo/outcome", _key_list_outcome(c)), "locations": [replace(l, "~~", _doc_at) | some l in i.locations]})] if {
	not _every_from(req)
	not _fl_plain_typed(doc, req)
	c := _ms_target_cause(doc, req)
	p := _from_path(req)
	p != []
	_key_flaw_entries(p) == []
	i := _path_input(doc, p)
} else := [{"name": "$input", "value": doc, "locations": [""], "outcome": _key_list_outcome(c)}] if {
	not _every_from(req)
	c := _ms_target_cause(doc, req)
	_from_path(req) == []
	not _chained(req)
	not _keys_step(req)
	_m_from_root(req) == "$input"
} else := []

_ms_entries(doc, req) := [_entry("list", _m_from_root(req), row_cause, [{"name": _ms_read_name(req, _from_keys(req)), "value": null, "locations": [_doc_at], "outcome": _key_list_outcome(row_cause)}], [], text)] if {
	_every_from(req)
	_chained(req)
	_starts_at_position(req)
	_fl_parent_unread(doc, req)
	_from_well_formed(req)
	not _from_unreadable(req)
	row_cause := _target_cause(doc, req)
	text := _m_from_message(doc, req, false, row_cause).message
} else := _ms_tree(req, doc, _ms_places(req, w), _from_keys(req)) if {
	_every_from(req)
	not _fl_parent_unread(doc, req)
	_from_well_formed(req)
	not _from_unreadable(req)
	w := _fl_broken(doc, _fl_keys(req))
} else := _ms_tree(req, doc, _ms_note_places(req, n), _from_keys(req)) if {
	not _every_from(req)
	n := _fl_plain_typed(doc, req)
} else := []

_ms_flat(req, _, p, keys) := {"levels": [], "entry": object.union(_entry("item", _fl_type_name(req, {"plain": true}, p.c), p.cause, [_ms_item_read(req, p, keys)], [], p.text), {"value": p.value, "locations": [p.at]}), "key": [1, [x | some x in p.c; is_number(x)], 1]} if p.plain

_ms_places(req, w) := array.concat(
	[{"c": f.path, "at": f.at, "cause": f.cause, "value": f.value, "text": _fl_fail_text(req, f), "note": false, "plain": false} | some p in sort({f.path | some f in w.fails}); some f in w.fails; f.path == p],
	[x | some n in w.notes; some x in _ms_note_places(req, n)],
)

_ms_note_places(req, n) := [{"c": it.path, "at": it.at, "cause": "unusable", "value": it.value, "text": t, "note": true, "plain": object.get(n, "plain", false)} |
	some k, it in n.items
	t := _fl_note_clauses(req, n)[k]
]

_ms_walked(c, keys, i) if {
	is_number(c[i])
	s := count([x | some x in array.slice(c, 0, i); is_string(x)])
	cs := [j | some j, x in c; is_string(x)]
	ks := [j | some j, x in keys; is_string(x)]
	seg := _ms_seg_start(cs, s)
	kseg := _ms_seg_start(ks, s)
	kend := _ms_seg_end(ks, s, count(keys))
	i - seg >= kend - kseg
}

_ms_seg_start(_, 0) := 0

_ms_seg_start(starts, s) := starts[s - 1] + 1 if s > 0

_ms_seg_end(starts, s, n) := starts[s] if s < count(starts)

else := n

_ms_level_name(req, c, prev, i) := concat(": ", array.slice(segs, count(before), count(segs))) if {
	segs := split(_m_from_item_name(req, array.slice(c, 0, i + 1)), ": ")
	before := _ms_before_segs(req, c, prev)
}

_ms_before_segs(_, _, -1) := []

_ms_before_segs(req, c, prev) := split(_m_from_item_name(req, array.slice(c, 0, prev + 1)), ": ") if prev >= 0

_ms_read_name(req, path) := _rooted_steps_name(path, _m_from_root(req)) if path != []

else := _m_from_root(req)

_ms_place_name(req, p) := name if name := p.name

else := _ms_read_name(req, p.c)

_ms_flat(req, doc, p, keys) := {"levels": [], "entry": _entry("list", _m_from_item_name(req, p.c), p.cause, [{"name": _ms_list_name(req, p.c, keys), "value": _ms_list_value(doc, p, keys), "locations": [p.at], "outcome": _ms_list_outcome(p)}], [], p.text), "key": [0, [], 0]} if {
	not p.plain
	ws := [i | some i, _ in p.c; _ms_walked(p.c, keys, i)]
	ws == []
}

_ms_flat(req, doc, p, keys) := {"levels": [_ms_level(req, doc, p.c, ws, j) | some j, _ in ws; j < count(ws) - 1], "entry": e, "key": [1, [x | some x in p.c; is_number(x)], 1]} if {
	not p.plain
	ws := [i | some i, _ in p.c; _ms_walked(p.c, keys, i)]
	ws != []
	i := ws[count(ws) - 1]
	name := _ms_level_name(req, p.c, _ms_prev(ws, count(ws) - 1), i)
	outer := [_ms_level_name(req, p.c, _ms_prev(ws, j), ws[j]) | some j, _ in ws; j < count(ws) - 1]
	e := _ms_item_entry(req, doc, p, i, name, outer, keys)
}

_ms_prev(_, 0) := -1

_ms_prev(ws, j) := ws[j - 1] if j > 0

_ms_level(req, doc, c, ws, j) := {"name": _ms_level_name(req, c, _ms_prev(ws, j), ws[j]), "value": _tally_read_value(doc, array.slice(c, 0, ws[j] + 1)), "locations": [_pointer(_doc_at, doc, array.slice(c, 0, ws[j] + 1))]}

_ms_item_entry(req, doc, p, i, name, outer, keys) := object.union(_entry("item", name, p.cause, [_ms_item_read(req, p, keys)], [], _ms_text_after(p.text, outer, name, true)), {"value": p.value, "locations": [p.at]}) if i == count(p.c) - 1

else := object.union(_entry("item", name, p.cause, [_ms_item_read(req, p, keys)], [], _ms_text_after(p.text, outer, name, false)), {"value": _tally_read_value(doc, array.slice(p.c, 0, i + 1)), "locations": [_pointer(_doc_at, doc, array.slice(p.c, 0, i + 1))]})

_ms_item_read(req, p, keys) := {"name": _ms_read_name(req, array.concat(p.c, [k])), "value": null, "locations": [p.at], "outcome": "not_an_object"} if {
	not p.note
	_ms_walked(p.c, keys, count(p.c) - 1)
	ks := [x | some x in keys; is_string(x)]
	k := ks[count([x | some x in p.c; is_string(x)])]
} else := {"name": _ms_place_name(req, p), "value": p.value, "locations": [p.at], "outcome": _ms_read_outcome(p)}

_ms_list_outcome(p) := "usable" if p.note

else := _key_list_outcome(p.cause)

_ms_read_outcome(p) := "usable" if p.note

else := _key_list_outcome(p.cause)

_ms_list_name(req, c, keys) := _ms_read_name(req, keys) if is_number(c[count(c) - 1])

else := _ms_read_name(req, c)

_ms_list_value(doc, p, keys) := _ms_value_at(doc, p) if p.c == keys

else := _ms_value_at(doc, p) if not is_number(p.c[count(p.c) - 1])

else := null

_ms_value_at(doc, p) := p.value if p.value != null

else := _tally_read_value(doc, p.c)

_ms_text_after(text, outer, name, own) := _ms_cut(_ms_cut(text, concat("", [concat(": ", outer), ": "])), concat("", [name, ": "])) if not own

else := _ms_cut(text, concat("", [concat(": ", outer), ": "]))

_ms_cut(text, p) := substring(text, count(p), -1) if {
	p != ": "
	startswith(text, p)
} else := text

_ms_tree(req, doc, places, keys) := _ms_sorted_group([_ms_flat(req, doc, p, keys) | some p in places])

_ms_sorted_group(flat) := _ms_group([x | some t in sort([[f.key[0], f.key[1], k] | some k, f in flat]); x := flat[t[2]]])

_ms_group(fs) := [_ms_node([fs[j] | some j in run]) | some run in _ms_runs(fs)]

_ms_head(f) := f.levels[0].name if count(f.levels) > 0

else := f.entry.name

_ms_runs(fs) := [runs[x[1]] | some x in sort([[run[0], r] | some r, run in runs])] if {
	s := sort([[_ms_head(f), k] | some k, f in fs])
	starts := [i | some i, _ in s; _ms_run_start(s, i)]
	runs := [[t[1] | some t in array.slice(s, at, _ms_run_end(starts, r, count(s)))] | some r, at in starts]
}

_ms_run_start(_, 0)

_ms_run_start(s, i) if {
	i > 0
	s[i - 1][0] != s[i][0]
}

_ms_run_end(starts, r, n) := starts[r + 1] if r + 1 < count(starts)

else := n

_ms_node(same) := _ms_join(own, kids, lv) if {
	own := [f.entry | some f in same; count(f.levels) == 0]
	kids := [{"levels": array.slice(f.levels, 1, count(f.levels)), "entry": f.entry, "key": f.key} | some f in same; count(f.levels) > 0]
	lv := [f.levels[0] | some f in same; count(f.levels) > 0]
}

_ms_join(own, kids, lv) := object.union(own[0], {
	"cause": _worst_or_value({e.cause | some e in own} | {e.cause | some e in under}),
	"inputs": _once([i | some e in own; some i in e.inputs]),
	"message": concat("; ", _once([e.message | some e in own; e.message != ""])),
	"failures": under,
}) if {
	count(own) > 0
	under := _ms_group2(kids)
} else := {"kind": "item", "name": lv[0].name, "cause": _worst_or_value({e.cause | some e in under}), "inputs": [], "failures": under, "message": "", "value": lv[0].value, "locations": lv[0].locations} if {
	under := _ms_group2(kids)
}

_ms_group2(fs) := [_ms_node2([fs[j] | some j in run]) | some run in _ms_runs(fs)]

_ms_node2(same) := _ms_join2(own, [f.levels[0] | some f in same; count(f.levels) > 0], [f.entry | some f in same; count(f.levels) > 0]) if {
	own := [f.entry | some f in same; count(f.levels) == 0]
}

_ms_join2(own, lv, deeper) := object.union(own[0], {
	"cause": _worst_or_value({e.cause | some e in own} | {e.cause | some e in deeper}),
	"inputs": _once([i | some e in own; some i in e.inputs]),
	"message": concat("; ", _once([e.message | some e in own; e.message != ""])),
	"failures": deeper,
}) if {
	count(own) > 0
	_ = lv
} else := {"kind": "item", "name": lv[0].name, "cause": _worst_or_value({e.cause | some e in deeper}), "inputs": [], "failures": deeper, "message": "", "value": lv[0].value, "locations": lv[0].locations}

default _enough_subjects(_, _, _) := false

_enough_subjects(doc, req, matching) if {
	not _from_unreadable(req)
	not _target_cause(doc, req)
	is_number(_min_subjects_of(req))
	matching >= _min_subjects_of(req)
}

_min_subjects_cause(doc, req, matching) := _verdict_cause(_enough_subjects(doc, req, matching)) if {
	not _from_unreadable(req)
	not _target_cause(doc, req)
}

_min_subjects_cause(doc, req, _) := _target_cause(doc, req)

_min_subjects_cause(doc, req, _) := _from_cause(doc, req) if {
	_from_well_formed(req)
	_from_unreadable(req)
}

_unique_ids_row(doc, raw, refs, req, req_name) := _with_id_faults(_unique_ids_base(raw, refs, req, req_name), _id_fault_places(doc, raw, refs, req), doc, req)

_unique_ids_base(raw, refs, req, req_name) := {
	"requirement": req_name,
	"subject": _req_subject_ref(req),
	"check": "$unique_ids",
	"inputs": [{"name": _repeated_ids_name(req), "value": [p[1] | some p in repeated], "locations": [l |
		some p in repeated
		some i, entry in raw
		refs[i].id == p[1]
		_exact_key(refs[i].id, [json.marshal(refs[i].id) | p[2]; _has_number(refs[i].id)]) == p[0]
		some l in _copied_id_locations(entry, req)
	]}],
	"passed": count(repeated) == 0,
	"cause": _verdict_cause(count(repeated) == 0),
} if {
	repeated := _repeated_ids(refs)
}

_with_id_faults(row, [], _, _) := row if row.passed == true

_with_id_faults(row, [], _, _) := object.union(row, {"failures": []}) if row.passed == false

_with_id_faults(row, places, doc, req) := object.union(row, {
	"passed": false,
	"cause": _worst_of({p.cause | some p in places} | {row.cause | row.passed == false}),
	"message": _id_joined(array.concat([_m_is(row.inputs[0].name, row.inputs[0].value) | row.passed == false], [p.text | some p in places])),
	"inputs": array.concat(row.inputs, [{"name": _ms_place_name(req, p), "value": p.value, "locations": [p.at], "outcome": p.cause} | some p in places; not p.listed]),
	"failures": _id_failures(req, doc, places, [k | some k in _id_keys(req); is_string(k)]),
}) if {
	places != []
}

_id_failures(req, doc, places, keys) := _ms_sorted_group([object.union(f, {"entry": _id_copies(f.entry, copies)}) | some p in places; p.listed; f := _ms_flat(req, doc, p, keys)]) if {
	copies := {p.item_at: p.ats | some p in places; p.listed; count(p.ats) > 1}
}

_id_joined(texts) := concat("; ", array.concat([m | some m in ms; _m_shown_clause(m, array.slice(leads, 0, 3))], [concat("", ["and ", _literal_text(count(leads) - 3), " more"]) | count(leads) > 3])) if {
	ms := _sorted_once(texts)
	leads := _sorted_once([_m_item_lead(m) | some m in ms; startswith(m, "item ")])
}

_sorted_once(xs) := [xs[i] | some i in sort({t[1] | some k, t in s; _ms_run_start(s, k)})] if s := sort([[x, i] | some i, x in xs])

_id_copies(e, copies) := object.union(e, {"locations": ats}) if ats := copies[e.locations[0]]

else := e

_entry_c(entry, req) := entry.c if "c" in object.keys(entry)

else := array.concat(_id_keys(req), [entry.i]) if "i" in object.keys(entry)

else := _id_keys(req)

_id_fault_places(doc, raw, refs, req) := [p |
	some i, entry in raw
	refs[i].id == null
	not "key" in object.keys(entry)
	p := _id_fault_place(entry, req, doc)
]

default _id_listed(_) := false

_id_listed(c) if {
	some x in c
	is_number(x)
}

_id_item_len(c) := max({j | some i, x in c; is_number(x); j := i + 1}) if _id_listed(c)

else := count(c)

_id_tail(c) := array.slice(c, _id_item_len(c), count(c))

_id_item_at(at, n) := at if n == 0

else := concat("/", array.slice(parts, 0, count(parts) - n)) if parts := split(at, "/")

_id_place(entry, req, doc) := {"listed": _id_listed(ec), "item_at": _id_item_at(entry.at, n), "ats": [_id_item_at(a, n) | some a in object.get(entry, "ats", [entry.at])], "item": _tally_read_value(doc, array.slice(ec, 0, _id_item_len(ec)))} if {
	ec := _entry_c(entry, req)
	n := count(_id_tail(ec))
}

_id_present(value, path) := _message({"op": "present", "path": path}, value, _row_cause({"op": "present", "path": path}, value, ""))

_id_fault_place(entry, req, doc) := object.union(object.remove(place, ["item"]), {"c": c, "at": at, "cause": cause, "value": null, "text": text, "note": false, "plain": false, "name": _id_read_name(req, ec, c)}) if {
	_id_read_inside(entry.subject, _entry_c(entry, req))
	not _by_value(req)
	id := _id_of(req)
	ec := _entry_c(entry, req)
	c := array.concat(ec, _plain_keys(id))
	place := _id_place(entry, req, doc)
	cause := _read_state(entry.subject, id) with input as _id_input(entry, req)
	at := _id_stop(entry, req)
	said := _id_said_on(req, ec, entry.subject, place.item, id, doc) with input as _id_input(entry, req)
	text := _id_said(req, ec, said)
}

_id_fault_place(entry, req, doc) := object.union(object.remove(place, ["item"]), {"c": ec, "at": entry.at, "cause": "null", "value": null, "text": text, "note": false, "plain": false}) if {
	entry.subject == null
	ec := _entry_c(entry, req)
	_id_listed(ec)
	place := _id_place(entry, req, doc)
	text := concat("", [_m_from_item_name(req, ec), " is null"])
}

_id_fault_place(entry, req, doc) := object.union(object.remove(place, ["item"]), {"c": ec, "at": entry.at, "cause": "null", "value": null, "text": concat("", [_ms_read_name(req, ec), " is null"]), "note": false, "plain": false}) if {
	entry.subject == null
	ec := _entry_c(entry, req)
	not _id_listed(ec)
	place := _id_place(entry, req, doc)
}

_id_fault_place(entry, req, doc) := object.union(object.remove(place, ["item"]), {"c": ec, "at": entry.at, "cause": "unusable", "value": entry.subject, "text": _m_isnt(_id_subject_name(req, ec), entry.subject, "text, a number or true or false"), "note": false, "plain": false}) if {
	_by_value(req)
	_whole_value(entry.subject)
	ec := _entry_c(entry, req)
	place := _id_place(entry, req, doc)
}

_id_fault_place(entry, req, doc) := object.union(object.remove(place, ["item"]), {"c": c, "at": entry.at, "cause": "not_an_object", "value": null, "text": _m_isnt(_id_subject_name(req, ec), entry.subject, "an object"), "note": false, "plain": false, "name": _id_read_name(req, ec, c)}) if {
	entry.subject != null
	not is_object(entry.subject)
	id := _id_of(req)
	is_array(id)
	ec := _entry_c(entry, req)
	_id_tail(ec) == []
	c := array.concat(ec, _plain_keys(id))
	place := _id_place(entry, req, doc)
}

_id_read_inside(subject, _) if is_object(subject)

_id_read_inside(subject, ec) if {
	subject != null
	not is_object(subject)
	_id_tail(ec) != []
}

_by_value(req) if _id_form(_id_of(req)) == "value"

_whole_value(v) if is_object(v)

_whole_value(v) if is_array(v)

_id_subject_name(req, ec) := _m_from_item_name(req, ec) if _id_listed(ec)

else := _ms_read_name(req, ec)

_id_said_on(req, ec, subject, item, id, doc) := _id_present(item, array.concat(_id_tail(ec), id)) if _id_listed(ec)

else := _id_present(subject, array.concat(["$$input"], id)) if {
	ec == []
	not _chained(req)
}

else := _id_present(doc, array.concat(ec, id)) if ec != []

else := _id_present(subject, id)

_id_read_name(req, ec, c) := _input_name(array.concat(["$$input"], c)) if {
	ec == []
	not _chained(req)
}

else := _visible_path_name(_visible(c), _m_from_root(req))

_id_stop(entry, req) := array.concat(_id_locations(entry, req), [entry.at])[0]

_id_said(req, c, said) := concat(": ", [_m_from_item_name(req, array.slice(c, 0, _id_item_len(c))), said]) if _id_listed(c)

else := said

_copied_id_locations(entry, req) := _id_locations(entry, req) if object.get(entry, "ats", null) == null

else := [l | some a in entry.ats; some l in _id_locations(object.union(entry, {"at": a}), req)]

_id_locations(entry, req) := ls if ls := _locations_of(entry.subject, _id_of(req)) with input as _id_input(entry, req)

_id_input(entry, req) := scope if {
	_scoped(req)
	scope := _scope_of(req, entry.subject) with input as _row_input(entry.at)
} else := _row_input(entry.at)

_repeated_ids(given) := _repeated_of([ref | some ref in given; ref.id != null])

_repeated_of(refs) := [] if count({ref.id | some ref in refs}) == count(refs)

else := _repeated_keys(refs, [x | some x in {ref.id | some ref in refs}; _has_number(x)] != [])

_repeated_keys(refs, exact) := [[t[1], t[2], exact] | some t in sort({[_literal_text(p[1]), p[0], p[1]] | some p in _repeats(sort([[_exact_key(ref.id, [json.marshal(ref.id) | exact; _has_number(ref.id)]), ref.id] | some ref in refs]))})]

_repeats(sorted) := {x |
	some i, x in sorted
	i > 0
	x[0] == sorted[i - 1][0]
}

_applies_rows(raw, refs, evals, req, req_name, conds) := [row |
	some i, entry in raw
	row := _applies_row(refs[i], entry, evals[i], req, req_name, conds)
] if {
	_size(_applies_to_of(req)) > 0
}

_applies_rows(_, _, _, req, _, _) := [] if {
	_size(_applies_to_of(req)) == 0
}

_applies_row(ref, entry, evals, req, req_name, conds) := _parted_applies_in(_applies_raw_row(ref, entry, evals, req, req_name), _entry_anchor(entry), evals, req, conds, entry.subject)

_applies_raw_row(ref, entry, evals, req, req_name) := object.union(
	{
		"requirement": req_name,
		"subject": ref,
		"check": "$applies",
		"inputs": _tie_sorted(_anchored_all(_applies_inputs(evals, req), _entry_anchor(entry))),
		"passed": matched,
		"cause": _applies_cause(evals, matched),
	},
	object.union(_applies_failures(evals, req, _entry_anchor(entry)), _m_applies(evals, req, matched)),
) if {
	matched := _subject_matches(evals, req)
}

_applies_failures(evals, req, at) := {"failed_items": [_anchored_failed(f, at) | some f in e.failed_items]} if {
	count(evals) == 1
	some e in evals
	"failed_items" in object.keys(e)
} else := {"failed_assertions": [{"assertion": _expression_of(_applies_to_of(req)[name]), "cause": evals[name].assertion_cause} |
	some name in _applies_to_names(req)
	evals[name].assertion_cause != "satisfied"
]} if {
	count(evals) > 1
} else := {}

_applies_inputs(evals, req) := _merged_inputs([inp |
	some name in _applies_to_names(req)
	some inp in evals[name].inputs
]) if count(evals) != 1

_applies_inputs(evals, _) := [inputs[t[4]] | some t in sort([[i.name, i.value, object.get(i, "part", null), i.locations, idx] | some idx, i in inputs])] if {
	count(evals) == 1
	some e in evals
	inputs := e.inputs
}
