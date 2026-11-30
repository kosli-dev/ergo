package ergo

import rego.v1

compile(policy) := policy if _compiled_wrapper(policy)

else := {"ergo/compiled": object.union({"policy": policy, "engine": _engine}, _to_compiled(rd))} if rd := _read_ahead(policy, _read(policy), false)

else := policy

_compiled_wrapper(x) if {
	is_object(x)
	object.keys(x) == {"ergo/compiled"}
}

_read(policy) := _read_with(policy, s, _p_requirements(_object_or_empty(_section(policy, "requirements")), s.subject_sentences.chains, s.parts)) if {
	s := _read_subjects(policy)
}

_read_given(policy, given) := _read_with(policy, s, _given_requirements(_object_or_empty(_section(policy, "requirements")), given)) if {
	s := _read_subjects(policy)
}

_read_subjects(policy) := {"subjects": subjects, "subject_sentences": subject_sentences, "parts": parts, "resolved": resolved} if {
	written_subjects := _section(policy, "subjects")
	parts := _p_parts(written_subjects)
	reads := _s_from_reads(written_subjects, parts)
	subjects := _s_subjects(_s_new_subjects(written_subjects), reads, parts)
	subject_sentences := _s_subject_sentences(written_subjects, reads, parts)
	resolved := _resolved_subjects with data.ergo_subjects as subjects with data.ergo_subject_sentences as subject_sentences
}

_read_with(policy, s, reqs) := {
	"subjects": s.subjects,
	"subject_sentences": s.subject_sentences,
	"reqs": reqs,
	"sentences": _s_sentences(_section(policy, "requirements"), reqs),
	"resolved": s.resolved,
	"ahead": {},
}

_given_requirements(written, given) := {name: _given_requirement(req, object.get(_object_or_empty(given), name, null)) | some name, req in written}

_given_requirement(req, got) := object.union(object.remove(req, ["checks"]), {"checks": {name: _given_check(check, object.get(checks, name, null)) | some name, check in req.checks}}) if {
	is_object(req)
	is_object(object.get(req, "checks", null))
	checks := _object_or_empty(object.get(_object_or_empty(got), "checks", null))
} else := req

_given_check(check, got) := got if is_string(check)

else := got if is_object(check)

else := check

_s_new_subjects(subjects) := {name: _s_new_subject(def) | some name, def in subjects} if is_object(subjects)

else := subjects

_s_new_subject(def) := object.union(object.remove(def, _subject_def_keys), {f: _s_new_field(def[f]) | some f in _subject_field_keys; f in object.keys(def)}) if is_object(def)

else := def

_s_new_field(v) := v if is_string(v)

else := false

_read_ahead(policy, rd, rows) := object.union(rd, {"ahead": ahead}) if {
	ahead := {
		"policy_problems": _policy_problem_inputs(policy),
		"listed": _reported_subjects(_section(policy, "subjects"), rd.reqs),
		"requirements": object.union(
			{name: {"well_formed": _well_formed_row_of(req, name), "defs": _requirement_check_defs(req)} | rows == false; some name, req in rd.reqs},
			{name: {"well_formed": object.get(rows, name, null), "defs": _requirement_check_defs(req)} | is_object(rows); some name, req in rd.reqs},
		),
	}
		with data.ergo_policy_problems as _policy_problem_inputs(policy)
		with data.ergo_document as {}
		with data.ergo_params as {}
		with data.ergo_subjects as rd.subjects
		with data.ergo_resolved as rd.resolved
		with data.ergo_reading as true
		with data.ergo_unreadable as []
		with data.ergo_sentences as rd.sentences
		with data.ergo_subject_sentences as rd.subject_sentences
		with input as {"ergo/names": {}}
}

_to_compiled(rd) := {
	"subjects": rd.subjects,
	"subject_sentences": object.union(object.remove(rd.subject_sentences, ["lines", "distinct", "member"]), object.union(object.union({"distinct": sort(rd.subject_sentences.distinct) | count(rd.subject_sentences.distinct) > 0}, {"member": sort(rd.subject_sentences.member) | count(rd.subject_sentences.member) > 0}), {
		"every": sort(rd.subject_sentences.every),
		"narrowed": sort(rd.subject_sentences.narrowed),
		"filters": sort(rd.subject_sentences.filters),
		"has_problems": {n: sort(ps) | some n, ps in rd.subject_sentences.has_problems},
	})),
	"requirements": rd.reqs,
	"sentences": sort(rd.sentences),
	"resolved": {n: object.union(r, {"members": sort(r.members), "problems": sort(r.problems)}) | some n, r in rd.resolved},
	"ahead": rd.ahead,
}

_from_compiled(c) := {
	"subjects": c.subjects,
	"subject_sentences": object.union(c.subject_sentences, {
		"every": {x | some x in c.subject_sentences.every},
		"distinct": {x | some x in object.get(c.subject_sentences, "distinct", [])},
		"member": {x | some x in object.get(c.subject_sentences, "member", [])},
		"narrowed": {x | some x in c.subject_sentences.narrowed},
		"filters": {x | some x in c.subject_sentences.filters},
		"has_problems": {n: {p | some p in ps} | some n, ps in c.subject_sentences.has_problems},
	}),
	"reqs": c.requirements,
	"sentences": {x | some x in c.sentences},
	"resolved": {n: object.union(r, {"members": {m | some m in r.members}, "problems": {p | some p in r.problems}}) | some n, r in c.resolved},
	"ahead": c.ahead,
}

_stale_compiled(x) := c if {
	is_object(x)
	object.keys(x) == {"ergo/compiled"}
	c := x["ergo/compiled"]
	is_object(c)
	"policy" in object.keys(c)
	object.get(c, "engine", null) != _engine
}

_stale_read(c) := object.union(_read(c.policy), {"ahead": {"policy_problems": array.concat([_engine_problem(object.get(c, "engine", null))], _policy_problem_inputs(c.policy))}})

_engine_problem(null) := {"name": "ergo/compiled engine", "value": ["missing"], "locations": []}

_engine_problem(e) := {"name": "ergo/compiled engine", "value": [concat("", ["compiled by another engine, expected ", _engine.name, " ", _engine.version])], "locations": []} if e != null

_compiled(x) := c if {
	_compiled_wrapper(x)
	c := x["ergo/compiled"]
	is_object(c)
	object.get(c, "engine", null) == _engine
	"policy" in object.keys(c)
	c == _compiled_expected(c)
	count(_compiled_part_problems(c)) == 0
}

_compiled_expected(c) := object.union({"policy": c.policy, "engine": _engine}, _to_compiled(_read_ahead(c.policy, _read_given(c.policy, object.get(c, "requirements", null)), _given_rows(c))))

_given_rows(c) := {name: object.get(_object_or_empty(r), "well_formed", null) | some name, r in _object_or_empty(object.get(_object_or_empty(object.get(c, "ahead", null)), "requirements", null))}

_compiled_wrong := "not what ergo.compile gives"

_compiled_fields := {"policy", "engine", "subjects", "subject_sentences", "requirements", "sentences", "resolved", "ahead"}

_compiled_part_problems(c) := {[["requirements", name, "checks", k], _compiled_wrong] |
	written := _object_or_empty(_section(c.policy, "requirements"))
	some name, req in _object_or_empty(object.get(c, "requirements", null))
	checks := _object_or_empty(object.get(_object_or_empty(written[name]), "checks", null))
	some k, got in _object_or_empty(object.get(_object_or_empty(req), "checks", null))
	_string_or_object(checks[k])
	not _compiled_check(got)
} | {[["ahead", "requirements", name, "well_formed"], _compiled_wrong] |
	some name, a in _object_or_empty(object.get(_object_or_empty(object.get(c, "ahead", null)), "requirements", null))
	"well_formed" in object.keys(_object_or_empty(a))
	not _compiled_row(a.well_formed, name, object.get(_object_or_empty(object.get(c, "requirements", null)), name, null))
}

_string_or_object(x) if is_string(x)

_string_or_object(x) if is_object(x)

_compiled_check(got) if {
	is_object(got)
	is_string(object.get(got, "expression", null))
	object.keys(got) - {"$sentence", "expression", "description", "meta"} == set()
	is_array(got["$sentence"])
	count(got["$sentence"]) > 0
	every p in got["$sentence"] {
		is_string(p)
	}
}

_compiled_check(got) if {
	is_object(got)
	is_string(object.get(got, "expression", null))
	not "$sentence" in object.keys(got)
	every node in _static_nodes(got, set()) {
		_compiled_node(node[0])
	}
}

_compiled_ops := object.keys(_required_fields) - {"all", "any", "any_of"}

_compiled_node_keys := {"op", "expression", "description", "meta"}

_compiled_field_kinds := {
	"path": "list",
	"checks": "checks",
	"check": "object",
	"whose": "list",
	"if_any": "boolean",
	"items": "list",
	"assertions": "list",
	"option_of": "list",
	"cmp": "string",
	"type": "string",
}

_compiled_node(node) if {
	is_object(node)
	node.op in _compiled_ops
	(object.keys(node) - (_op_fields[node.op] | _compiled_node_keys)) - {"max" | node.op == "compare"} == set()
	_required_fields[node.op] - object.keys(node) == set()
	every f in object.keys(node) & object.keys(_compiled_field_kinds) {
		_compiled_kind(_compiled_field_kinds[f], node[f])
	}
	_compiled_value_keys(node)
}

_compiled_kind("list", v) if is_array(v)

_compiled_kind("checks", v) if {
	is_array(v)
	count(v) > 0
}

_compiled_kind("object", v) if is_object(v)

_compiled_kind("boolean", v) if is_boolean(v)

_compiled_kind("string", v) if is_string(v)

_compiled_value_keys(node) if not node.op in _contain_ops

_compiled_value_keys(node) if {
	node.op in _contain_ops
	count(_value_keys & object.keys(node)) == 1
}

_compiled_row(row, name, req) if {
	is_object(row)
	object.keys(row) == {"requirement", "subject", "check", "inputs", "passed", "cause"}
	row.requirement == name
	row.check == "$well_formed"
	row.subject == {"type": _subject_type_of(req), "id": null}
	is_boolean(row.passed)
	row.cause == _verdict_cause(row.passed)
	is_array(row.inputs)
	every i in row.inputs {
		is_object(i)
		object.keys(i) == {"name", "value", "locations"}
		is_string(i.name)
		is_array(i.locations)
	}
	row.passed == _compiled_lists_nothing(row.inputs)
	_compiled_row_fits(row.passed, req)
}

default _compiled_lists_nothing(_) := false

_compiled_lists_nothing(inputs) if {
	every i in inputs {
		_compiled_not_a_problem(i)
	}
}

_compiled_not_a_problem(i) if i.name == "count(checks)"

_compiled_not_a_problem(i) if {
	i.name == "require"
	is_string(i.value)
}

_compiled_row_fits(false, _)

_compiled_row_fits(true, req) if {
	is_object(req)
	is_object(object.get(req, "checks", null))
	count(req.checks) > 0
	every check in req.checks {
		is_object(check)
		not "$sentence" in object.keys(check)
	}
}

_compiled_problems(x) := {[[], "not an object"]} if not is_object(x["ergo/compiled"])

_compiled_problems(x) := {[[f], "missing"] | some f in (_compiled_fields - object.keys(c))} | {[[f], "unknown field"] | some f in (object.keys(c) - _compiled_fields)} if {
	c := x["ergo/compiled"]
	is_object(c)
	not "policy" in object.keys(c)
}

_compiled_problems(x) := {p | some p in ps; not _compiled_follows(p[0], ps)} if {
	c := x["ergo/compiled"]
	is_object(c)
	"policy" in object.keys(c)
	ps := _compiled_diff(c, _compiled_expected(c)) | _compiled_part_problems(c)
}

_compiled_follows(p, ps) if {
	p[0] == "sentences"
	some q in ps
	q[0][0] == "requirements"
}

_compiled_follows(p, ps) if {
	array.slice(p, 0, 2) == ["ahead", "listed"]
	some q in ps
	q[0][0] == "requirements"
}

_compiled_follows(p, ps) if {
	array.slice(p, 0, 2) == ["ahead", "requirements"]
	count(p) > 2
	some q in ps
	q[0][0] == "requirements"
	_compiled_same_requirement(q[0], p[2])
}

_compiled_same_requirement(q, _) if count(q) == 1

_compiled_same_requirement(q, name) if q[1] == name

_compiled_diff(c, e) := ({[p, "unknown field"] |
	some p, _ in got
	count(p) > 0
	not p in object.keys(want)
	is_object(want[array.slice(p, 0, count(p) - 1)])
} | {[p, "missing"] |
	some p, _ in want
	count(p) > 0
	not p in object.keys(got)
	is_object(got[array.slice(p, 0, count(p) - 1)])
}) | {[p, _compiled_wrong] |
	some p, v in got
	p in object.keys(want)
	v != want[p]
	not _both_objects(v, want[p])
} if {
	got := _keyed_paths(c)
	want := _keyed_paths(e)
}

_keyed_paths(x) := {p: v |
	walk(x, [p, v])
	every s in p {
		is_string(s)
	}
}

_both_objects(a, b) if {
	is_object(a)
	is_object(b)
}

_compiled_problem_inputs(x) := ps if {
	problems := _compiled_problems(x)
	names := {_compiled_problem_name(p[0]) | some p in problems}
	ps := [{"name": n, "value": sort({p[1] | some p in problems; _compiled_problem_name(p[0]) == n}), "locations": []} | some n in sort(names)]
	count(ps) > 0
} else := [{"name": "ergo/compiled", "value": [_compiled_wrong], "locations": []}]

_compiled_problem_name([]) := "ergo/compiled"

_compiled_problem_name(p) := concat(" ", ["ergo/compiled", _field_path_name(p)]) if count(p) > 0

_listed_of(policy, rd) := v if {
	v := rd.ahead.listed
} else := _reported_subjects(_section(policy, "subjects"), rd.reqs)

_policy_problems_of(policy, rd) := v if {
	v := rd.ahead.policy_problems
} else := _policy_problem_inputs(policy)
