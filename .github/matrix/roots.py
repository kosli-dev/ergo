import json
import sys

M = object()

LINES = {
    "empty": ("every xs, if any, as x", []),
    "one": ("every xs as x", [{"n": 5}]),
    "two": ("every xs as x", [{"n": 5}, {"n": 6}]),
}
ROOTS = ["fine", "bad", "nullk", "missing", "wrong"]
RIGHTS = [("lit", "left")] + [(kind, side) for kind in ("alias", "own", "input", "param") for side in ("left", "right")]
WHOSE_FORMS = {
    "count": ("zw", "count of zw whose {C} is at most {A}"),
    "member": ("zm", "count of member of zm whose {C} is at most {A}"),
    "plus": ("zw", "1 plus count of zw whose {C} is at most {A}"),
    "every": ("zw", "every zw whose {C} exists"),
    "some": ("zw", "some zw whose {C} exists"),
    "everyv": ("zw", "every zw.v whose {C} is at most {A}"),
    "somev": ("zw", "some zw.v whose {C} is at least {A}"),
    "line": ("zw", None),
}
THAT_FORMS = {
    "countthat": ("zk", "count of zw.k that {P} is at most {A}"),
    "sumthat": ("zn", "sum of zn that {P} is at most {A}"),
    "summember": ("zo", "sum of member of zo that {P} is at most {A}"),
    "everythat": ("zn", "every zn that {P} is at most {A}"),
}


def right_text(kind):
    return {"lit": "1", "alias": "x.n", "own": "zr", "subject": "thing.zr", "input": "$input.r", "param": "$params.q"}[kind]


def condition(kind, side):
    r = right_text(kind)
    return f"k is at least {r}" if side == "left" else f"{r} is at most k"


def items(root, state):
    if state == "missing":
        return M
    if state == "null":
        return None
    if state == "wrong":
        return "s"
    bad = {"bad": "z", "nullk": None}.get(state, 2)
    if root == "zw":
        return [{"k": 1, "v": 1}, {"k": bad, "v": 2}]
    if root == "zm":
        return {"a": {"k": 1}, "b": {"k": bad}}
    if root == "zk":
        return [{"k": 1}, {"k": bad}]
    if root == "zn":
        return [1, bad]
    return {"a": 1, "b": bad}


def subject(root, state, xs):
    thing = {"id": "t", "xs": xs, "zr": 1}
    value = items(root, state)
    key = "zw" if root == "zk" else root
    if value is not M:
        thing[key] = value
    if state == "wrong" and root in ("zw", "zk", "zm", "zn", "zo"):
        thing[key] = "s"
    if state == "null":
        thing[key] = None
    return thing


def pair(name, line, sentence, thing):
    return {
        "name": name,
        "policy": {
            "subjects": {"thing": {"from": "things", "identified_by": "id"}},
            "requirements": {"s": {"subject": "thing", "checks": {"c": {"for": line, "assert": sentence}}}},
        },
        "input": {"things": [thing], "r": 1},
        "params": {"q": 1},
    }


def whose_pairs():
    out = []
    for form, (root, text) in WHOSE_FORMS.items():
        for kind, side in RIGHTS:
            if kind == "lit" and side == "right":
                continue
            for state in ROOTS:
                for list_name, (line, xs) in LINES.items():
                    c = condition(kind, side)
                    if text is None:
                        if kind == "alias":
                            continue
                        full = f"{line.removesuffix(' as x')} as x, every zw whose {c}, if any, as z"
                        sentence = "z.v is at most x.n"
                    else:
                        full = line
                        sentence = text.replace("{C}", c).replace("{A}", "x.n")
                    name = f"roots/{form}/{kind}-{side}/{state}/{list_name}"
                    out.append(pair(name, full, sentence, subject(root, state, xs)))
    return out


def that_pairs():
    out = []
    for form, (root, text) in THAT_FORMS.items():
        for kind in ("lit", "alias", "subject", "input", "param"):
            for state in ROOTS:
                for list_name, (line, xs) in LINES.items():
                    sentence = text.replace("{P}", f"is at least {right_text(kind)}").replace("{A}", "x.n")
                    name = f"roots/{form}/{kind}/{state}/{list_name}"
                    out.append(pair(name, line, sentence, subject(root, state, xs)))
    return out


OUTSIDE_FORMS = {
    "count": "count of {R} whose k is 1 is at most {A}",
    "member": "count of member of {R} whose k is 1 is at most {A}",
    "countthat": "count of {R}.k that is 1 is at most {A}",
    "sumthat": "sum of {R}.k that is at least 1 is at most {A}",
}
OUTSIDE_ROOTS = {
    "params": "$params.zw",
    "input": "$input.zw",
    "part": "p.zw",
    "parent": "pa.zw",
    "keyed": "mm named by $params.key",
    "earlier": "y.zw",
}
ITEM_STATES = {
    "fine": 1,
    "text": "z",
    "null": None,
    "missing": M,
    "object": {"a": 1},
}


def outside_items(state, member):
    second = {} if ITEM_STATES[state] is M else {"k": ITEM_STATES[state]}
    if state == "object" and not member:
        second = 3
    if member:
        return {"a": {"k": 1}, "b": second}
    return [{"k": 1}, second]


def outside_pair(name, line, sentence, alone, root, value, xs):
    thing = {"id": "t", "xs": xs, "pd": {}, "mm": {}, "ys": [{}]}
    things = {"things": [thing]}
    params = {"key": "zw"}
    subjects = {"thing": {"from": "things", "identified_by": "id", "has": {"p": "pd"}}}
    subject = "thing"
    if root == "params":
        params["zw"] = value
    elif root == "input":
        things["zw"] = value
    elif root == "part":
        thing["pd"] = {"zw": value}
    elif root == "keyed":
        thing["mm"] = {"zw": value}
    elif root == "earlier":
        thing["ys"] = [{"zw": value}]
    elif root == "parent":
        subjects = {"pa": {"from": "pas", "identified_by": "id"}, "thing": {"from": "every pa.things", "identified_by": "id"}}
        things = {"pas": [{"id": "P", "zw": value, "things": [thing]}]}
    checks = {"c": {"for": line, "assert": sentence}, "alone": {"assert": alone}}
    if root == "earlier":
        checks["alone"]["for"] = "every ys as y"
    return {
        "name": name,
        "policy": {"subjects": subjects, "requirements": {"s": {"subject": subject, "checks": checks}}},
        "input": things,
        "params": params,
    }


def outside_pairs():
    out = []
    for form, text in OUTSIDE_FORMS.items():
        for root, path in OUTSIDE_ROOTS.items():
            for state in ITEM_STATES:
                for list_name, xs in (("empty", []), ("two", [{"n": 5}, {"n": 6}])):
                    if root == "earlier":
                        line = "every ys as y, every xs, if any, as x" if xs == [] else "every ys as y, every xs as x"
                    else:
                        line = "every xs, if any, as x" if xs == [] else "every xs as x"
                    value = outside_items(state, form == "member")
                    sentence = text.replace("{R}", path).replace("{A}", "x.n")
                    alone = text.replace("{R}", path).replace("{A}", "5")
                    name = f"roots/outside/{form}/{root}/{state}/{list_name}"
                    out.append(outside_pair(name, line, sentence, alone, root, value, xs))
    return out


PHRASES = {
    "is": ("k is $params.v", 1),
    "isnot": ("k is not $params.v", 1),
    "in": ("k is in $params.v", [1, 2]),
    "notin": ("k is not in $params.v", [1, 2]),
    "insubject": ("k is in thing.zl", None),
    "before": ("k is before $params.v", "2020-06-01T00:00:00Z"),
    "onafter": ("k is on or after $params.v", "2020-06-01T00:00:00Z"),
    "atleast": ("k is at least $params.v", 1),
    "oneof": ("k is one of 1, 2", None),
}
PHRASE_ITEMS = {
    "fine": None,
    "text": "z",
    "null": None,
    "missing": M,
    "object": {"a": 1},
}
PARAM_STATES = ["fine", "missing", "null", "wrong"]


def phrase_pairs():
    out = []
    for phrase, (cond, good) in PHRASES.items():
        for item in PHRASE_ITEMS:
            for param in PARAM_STATES:
                if good is None and param != "fine":
                    continue
                for list_name, xs in (("empty", []), ("two", [{"n": 5}, {"n": 6}])):
                    first = "2020-01-01T00:00:00Z" if phrase in ("before", "onafter") else 1
                    second = {"fine": first, "text": "z", "null": None, "object": {"a": 1}}.get(item)
                    if phrase in ("before", "onafter") and item == "text":
                        second = 5
                    zw = [{"k": first}, {} if item == "missing" else {"k": second}]
                    params = {} if param == "missing" else {"v": {"fine": good, "null": None, "wrong": "s" if not isinstance(good, str) else 7}[param]}
                    if phrase in ("in", "notin") and param == "wrong":
                        params = {"v": 3}
                    thing = {"id": "t", "xs": xs, "zw": zw, "zl": [1, 2]}
                    line = "every xs, if any, as x" if xs == [] else "every xs as x"
                    checks = {"c": {"for": line, "assert": f"count of zw whose {cond} is at most x.n"}, "alone": {"assert": f"count of zw whose {cond} is at most 5"}}
                    out.append({
                        "name": f"roots/phrase/{phrase}/{item}/{param}/{list_name}",
                        "policy": {"subjects": {"thing": {"from": "things", "identified_by": "id"}}, "requirements": {"s": {"subject": "thing", "checks": checks}}},
                        "input": {"things": [thing]},
                        "params": params,
                    })
    bad = [{"k": 1}, {"k": "z"}]
    nulls = [{"k": 1}, {"k": None}]
    for list_name, xs in (("empty", []), ("two", [{"n": 5}, {"n": 6}])):
        line = "every xs, if any, as x" if xs == [] else "every xs as x"
        for name, asserts, thing in [
            ("twice", ["count of za whose k is 1 is at most x.n", "count of za whose k is 1 is at least 0"], {"za": bad}),
            ("order-ab", ["count of za whose k is 1 is at most x.n", "count of zb whose k is 1 is at most x.n"], {"za": nulls, "zb": bad}),
            ("order-ba", ["count of zb whose k is 1 is at most x.n", "count of za whose k is 1 is at most x.n"], {"za": nulls, "zb": bad}),
            ("plus-null", ["x.n plus count of zw whose k is 1 is at most zq"], {"zw": bad, "zq": None}),
            ("plus-text", ["x.n plus count of zw whose k is 1 is at most zq"], {"zw": nulls, "zq": "s"}),
        ]:
            out.append({
                "name": f"roots/phrase/{name}/{list_name}",
                "policy": {"subjects": {"thing": {"from": "things", "identified_by": "id"}}, "requirements": {"s": {"subject": "thing", "checks": {"c": {"for": line, "assert": asserts}}}}},
                "input": {"things": [dict({"id": "t", "xs": xs}, **thing)]},
                "params": {},
            })
    return out


def main():
    which = sys.argv[2] if len(sys.argv) > 2 else "all"
    pairs = []
    if which in ("all", "whose"):
        pairs += whose_pairs()
    if which in ("all", "that"):
        pairs += that_pairs()
    if which in ("all", "outside"):
        pairs += outside_pairs()
    if which in ("all", "phrase"):
        pairs += phrase_pairs()
    with open(sys.argv[1], "w") as handle:
        json.dump(pairs, handle, indent=1)
    print(len(pairs))


main()
