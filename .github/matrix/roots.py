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


def main():
    which = sys.argv[2] if len(sys.argv) > 2 else "all"
    pairs = []
    if which in ("all", "whose"):
        pairs += whose_pairs()
    if which in ("all", "that"):
        pairs += that_pairs()
    with open(sys.argv[1], "w") as handle:
        json.dump(pairs, handle, indent=1)
    print(len(pairs))


main()
