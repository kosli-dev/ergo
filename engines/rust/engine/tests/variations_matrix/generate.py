import copy
import json
import os
import random

MOST = 100
SHOWN = 12


class Misfit(Exception):
    pass


def same(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a == b
    if type(a) is not type(b):
        return False
    if isinstance(a, list):
        return len(a) == len(b) and all(same(x, y) for x, y in zip(a, b))
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    return a == b


def get(value, place):
    for step in place:
        value = value[step]
    return value


def step(input, place, key):
    value = get(input, place)
    if isinstance(key, str):
        if not isinstance(value, dict) or key not in value:
            raise Misfit()
    elif not isinstance(value, list) or key >= len(value):
        raise Misfit()
    return place + [key]


def start(path, aliases):
    first, steps = path["start"], list(path["steps"])
    if first in aliases:
        return aliases[first], steps
    if first == "$input":
        return [], steps
    return [], [first] + steps


def position(pos, count):
    if pos == "first":
        index = 0
    elif pos == "last":
        index = count - 1
    elif pos.endswith(" from last"):
        index = count - int(pos.split()[1])
    else:
        index = int(pos.split()[1]) - 1
    if index < 0 or index >= count:
        raise Misfit()
    return index


def plain(input, path, aliases):
    place, steps = start(path, aliases)
    for key in steps:
        place = step(input, place, key)
    if path.get("position"):
        value = get(input, place)
        if not isinstance(value, list):
            raise Misfit()
        place = place + [position(path["position"], len(value))]
    return place


def items(input, places, empty):
    out = []
    for place in places:
        value = get(input, place)
        if not isinstance(value, list) or (not value and not empty):
            raise Misfit()
        out += [place + [n] for n in range(len(value))]
    return out


def walk(input, path, aliases, member=False, empty=False):
    place, steps = start(path, aliases)
    places, walked = [place], False
    for key in steps:
        if isinstance(key, str) and any(isinstance(get(input, p), list) for p in places):
            places, walked = items(input, places, empty), True
        places = [step(input, p, key) for p in places]
    if member:
        out = []
        for place in places:
            value = get(input, place)
            if not isinstance(value, dict) or (not value and not empty):
                raise Misfit()
            out += [place + [key] for key in sorted(value)]
        return out
    if any(isinstance(get(input, p), list) for p in places):
        return items(input, places, empty)
    if not walked:
        raise Misfit()
    return places


def read_value(input, value, aliases):
    if "path" in value:
        found = get(input, plain(input, value["path"], aliases))
        if found is None:
            raise Misfit()
        return copy.deepcopy(found)
    return value["value"]


def absent(input, path, aliases):
    place, steps = start(path, aliases)
    if path.get("position") or not steps:
        raise Misfit()
    for key in steps[:-1]:
        place = step(input, place, key)
    parent, last = get(input, place), steps[-1]
    if not isinstance(last, str) or not isinstance(parent, dict) or last in parent:
        raise Misfit()
    return place + [last]


def change(input, when, aliases):
    word, path = when["word"], when["path"]
    if word == "reverse":
        place = plain(input, path, aliases)
        if not isinstance(get(input, place), list):
            raise Misfit()
        return ("leaf", [[("reverse", place)]])
    if word == "appears":
        value = read_value(input, when["value"], aliases)
        return ("leaf", [[("add", absent(input, path, aliases), value)]])
    if word == "gets":
        value = read_value(input, when["value"], aliases)
        place = plain(input, path, aliases)
        if not isinstance(get(input, place), list):
            raise Misfit()
        return ("leaf", [[("insert", place, at, value)] for at in range(len(get(input, place)) + 1)])
    if word == "becomes":
        value = read_value(input, when["value"], aliases)
        edit = lambda place: ("set", place, value)
    else:
        edit = lambda place: ("remove", place)
    if not when.get("choices"):
        return ("leaf", [[edit(plain(input, path, aliases))]])
    places = walk(input, path, aliases, when.get("member", False))
    if when["choices"] == "every":
        return ("leaf", [[edit(place) for place in places]])
    return ("leaf", [[edit(place)] for place in places])


def level(for_items, when):
    paths = [when["path"]]
    if "value" in when and "path" in when["value"]:
        paths.append(when["value"]["path"])
    at = 0
    for n, item in enumerate(for_items):
        if any(reads(path, item["alias"]) for path in paths):
            at = n + 1
    return at


def tree(input, for_items, lines, aliases, at=0, carried=()):
    here = [n for n, when in enumerate(lines) if n in carried or level(for_items, when) == at]
    nodes = []
    if at < len(for_items):
        item = for_items[at]
        if item["kind"] not in ("every", "one of"):
            places = walk(input, item["path"], aliases, empty=True)
            place = places[position(item["kind"], len(places))]
            return tree(input, for_items, lines, {**aliases, item["alias"]: place}, at + 1, here)
        places = walk(input, item["path"], aliases, item.get("member", False))
        once = item["kind"] == "one of" or len(places) == 1
        inner = here if once else []
        inside = [tree(input, for_items, lines, {**aliases, item["alias"]: p}, at + 1, inner) for p in places]
        nodes.append(("all" if item["kind"] == "every" else "any", inside))
        if once:
            here = []
    for n in here:
        nodes.append(change(input, lines[n], aliases))
    return ("all", nodes)


def count(node):
    kind, inside = node
    if kind == "leaf":
        return len(inside)
    if kind == "any":
        return sum(count(n) for n in inside)
    total = 1
    for n in inside:
        total *= count(n)
    return total


def choices(node):
    kind, inside = node
    if kind == "leaf":
        return inside
    if kind == "any":
        return [choice for n in inside for choice in choices(n)]
    made = [[]]
    for n in inside:
        made = [first + second for first in made for second in choices(n)]
    return made


def inside(outer, inner):
    if outer[1] == inner[1]:
        return {outer[0], inner[0]} == {"insert", "reverse"}
    return outer[0] not in ("set", "remove")


TURN = {"set": 0, "add": 0, "insert": 1, "reverse": 2, "remove": 3}


def apply(input, edits):
    for a in edits:
        for b in edits:
            if a is not b and b[1][: len(a[1])] == a[1] and not inside(a, b):
                raise Misfit()
    removed = [edit[1] for edit in edits if edit[0] == "remove"]
    order = sorted(edits, key=lambda e: [(isinstance(s, str), s) for s in e[1]], reverse=True)
    order.sort(key=lambda e: (-len(e[1]), TURN[e[0]]))
    changed = copy.deepcopy(input)
    for edit in order:
        word, place = edit[0], edit[1]
        if word in ("set", "add"):
            get(changed, place[:-1])[place[-1]] = copy.deepcopy(edit[2])
        elif word == "insert":
            gone = [r for r in removed if r[:-1] == place and isinstance(r[-1], int) and r[-1] < edit[2]]
            get(changed, place).insert(edit[2] - len(gone), copy.deepcopy(edit[3]))
        elif word == "reverse":
            get(changed, place).reverse()
        else:
            del get(changed, place[:-1])[place[-1]]
    return changed


def expected(input, for_items, when):
    try:
        node = tree(input, for_items, when if isinstance(when, list) else [when], {})
        total = count(node)
        if total > MOST:
            return {"limit": f"this when makes {total} variations; at most {MOST}"}
        made = [apply(input, edits) for edits in choices(node)]
    except Misfit:
        return {"fit": False}
    if all(same(one, input) for one in made):
        return {"nothing": True}
    if len(made) > SHOWN:
        return {"count": len(made), "first": made[0], "last": made[-1]}
    return {"inputs": made}


def path_text(path):
    text = path["start"]
    for key in path["steps"]:
        text += f".{key}" if isinstance(key, str) else f"[{key}]"
    if path.get("position"):
        text = f"{path['position']} of {text}"
    return text


def value_text(value):
    return path_text(value["path"]) if "path" in value else json.dumps(value["value"])


def when_text(when):
    text = ""
    if when.get("choices"):
        text += when["choices"] + " "
    if when.get("member"):
        text += "member of "
    text += path_text(when["path"])
    if when["word"] == "missing":
        return text + " goes missing"
    if when["word"] == "reverse":
        return text + " goes in reverse order"
    if when["word"] == "appears":
        return f"{text} appears as {value_text(when['value'])}"
    return f"{text} {when['word']} {value_text(when['value'])}"


def for_text(for_items):
    parts = []
    for item in for_items:
        if item["kind"] in ("every", "one of"):
            member = "member of " if item.get("member") else ""
            parts.append(f"{item['kind']} {member}{path_text(item['path'])} as {item['alias']}")
        else:
            parts.append(f"{item['kind']} of {path_text(item['path'])} as {item['alias']}")
    return ", ".join(parts)


def p(first, *steps, position=None):
    return {"start": first, "steps": list(steps), "position": position}


def rows(*lists):
    return [{"id": n + 1, "by": f"u{n + 1}", "xs": xs} for n, xs in enumerate(lists)]


def with_rows(ds):
    return {"ds": ds, "o": {"k2": 2, "k1": 1}, "n": None, "s": "t", "e": [], "eo": {}, "single": [7]}


INPUTS = [
    with_rows(rows([1, 2], [3])),
    with_rows(rows([1, 2, 3])),
    with_rows(rows([], [3])),
    with_rows(rows(None, [3])),
    with_rows(rows("t", [3])),
    with_rows(rows([1], [1.0])),
    with_rows([]),
    with_rows([{"id": 1, "by": "u1"}, {"id": 2, "by": "u2", "xs": [3]}]),
    with_rows(rows([{"v": 1}, {"v": 2}], [{"v": 3}])),
    with_rows(rows(["u1", "u1"], ["u2"])),
]

FOR_LINES = [
    [],
    [{"kind": "every", "path": p("ds"), "alias": "d"}],
    [{"kind": "one of", "path": p("ds"), "alias": "d"}],
    [{"kind": "first", "path": p("ds"), "alias": "d"}],
    [{"kind": "last", "path": p("ds"), "alias": "d"}],
    [{"kind": "item 2", "path": p("ds"), "alias": "d"}],
    [{"kind": "item 3", "path": p("ds"), "alias": "d"}],
    [{"kind": "item 1 from last", "path": p("ds"), "alias": "d"}],
    [{"kind": "item 2", "path": p("ds", "xs"), "alias": "x"}],
    [{"kind": "every", "path": p("ds", "xs"), "alias": "x"}],
    [{"kind": "one of", "path": p("ds", "xs"), "alias": "x"}],
    [{"kind": "every", "path": p("o"), "member": True, "alias": "m"}],
    [{"kind": "one of", "path": p("o"), "member": True, "alias": "m"}],
    [{"kind": "one of", "path": p("eo"), "member": True, "alias": "m"}],
    [{"kind": "every", "path": p("ds"), "alias": "d"}, {"kind": "one of", "path": p("d", "xs"), "alias": "x"}],
    [{"kind": "one of", "path": p("ds"), "alias": "d"}, {"kind": "every", "path": p("d", "xs"), "alias": "x"}],
    [{"kind": "every", "path": p("ds"), "alias": "d"}, {"kind": "last", "path": p("d", "xs"), "alias": "x"}],
    [{"kind": "every", "path": p("ds"), "alias": "d"}, {"kind": "one of", "path": p("o"), "member": True, "alias": "m"}],
    [{"kind": "one of", "path": p("ds"), "alias": "d"}, {"kind": "every", "path": p("single"), "alias": "x"}],
]

VALUES = [
    {"value": "new"},
    {"value": None},
    {"value": 1},
    {"value": "u1"},
]


def whens(aliases):
    last = aliases[-1] if aliases else None
    targets = []
    if last == "d":
        targets = [p("d", "xs"), p("d", "by"), p("d", "zz"), p("d"), p("d", "xs", 0)]
        targets += [p("d", "xs", position=pos) for pos in ("first", "last", "item 2")]
    elif last in ("x", "m"):
        targets = [p(last), p(last, "v")]
    else:
        targets = [p("ds", "xs"), p("ds", "by"), p("ds", 0, "xs"), p("o"), p("o", "k1"), p("n"), p("s")]
        targets += [p("e"), p("single"), p("zz"), p("ds", 1, "xs", position="last"), p("$input", "single")]
    values = list(VALUES)
    if "d" in aliases:
        values.append({"path": p("d", "by")})
        values.append({"path": p("d", "zz")})
    else:
        values.append({"path": p("s")})
        values.append({"path": p("n")})
    out = []
    for target in targets:
        for value in values:
            out.append({"word": "becomes", "path": target, "value": value})
            out.append({"word": "gets", "path": target, "value": value})
            if not target["position"]:
                for word in ("every", "one of"):
                    out.append({"word": "becomes", "choices": word, "path": target, "value": value})
        out.append({"word": "missing", "path": target})
        if not target["position"]:
            for word in ("every", "one of"):
                out.append({"word": "missing", "choices": word, "path": target})
    if not aliases:
        for word in ("every", "one of"):
            for target in (p("o"), p("eo"), p("ds")):
                out.append({"word": "missing", "choices": word, "member": True, "path": target})
                out.append({"word": "becomes", "choices": word, "member": True, "path": target, "value": VALUES[0]})
    return out


def new_forms(aliases):
    out = []
    for when in whens(aliases):
        if when["word"] == "missing" and not when.get("choices") and not when.get("member"):
            out.append({"word": "reverse", "path": when["path"]})
        if when["word"] == "becomes" and not when.get("choices") and not when.get("member"):
            out.append({"word": "appears", "path": when["path"], "value": when["value"]})
    return out


def reads(path, alias):
    return path["start"] == alias


def all_read(for_items, when):
    paths = [when["path"]]
    if "value" in when and "path" in when["value"]:
        paths.append(when["value"]["path"])
    for n, item in enumerate(for_items):
        later = [other["path"] for other in for_items[n + 1 :]]
        if not any(reads(path, item["alias"]) for path in paths + later):
            return False
    return True


def many(when):
    return when.get("choices") == "one of" or when["word"] == "gets"


def near_the_limit():
    out = []
    every = [{"kind": "every", "path": p("ds"), "alias": "d"}]
    one = [{"kind": "one of", "path": p("ds"), "alias": "d"}]
    gets = {"word": "gets", "path": p("d", "xs"), "value": {"value": 0}}
    for size in (98, 99, 100, 101):
        flat = {"xs": list(range(size))}
        out.append((flat, [], {"word": "gets", "path": p("xs"), "value": {"value": -1}}))
        out.append((flat, [], {"word": "becomes", "choices": "one of", "path": p("xs"), "value": {"value": -1}}))
        out.append((flat, [], {"word": "missing", "choices": "one of", "path": p("xs")}))
        out.append((flat, [], {"word": "becomes", "choices": "every", "path": p("xs"), "value": {"value": -1}}))
    for sizes in ((9, 9), (9, 10), (4, 4, 3), (4, 4, 4), (1, 49), (99,), (100,), (0, 0, 0, 0, 0, 0), (1,) * 7):
        ds = {"ds": [{"xs": list(range(size))} for size in sizes]}
        out.append((ds, every, gets))
    for sizes in ((49, 49), (49, 50), (98, 0), (33, 33, 32)):
        ds = {"ds": [{"xs": list(range(size))} for size in sizes]}
        out.append((ds, one, gets))
    for size in (20, 200):
        out.append(({"ds": [{"xs": [0, 0]}] * size}, every, gets))
    out.append(({"ds": [{"xs": [0, 0]}] * 34}, one, gets))
    out.append(({"ds": [{"xs": [0]}] * 101}, every, {"word": "becomes", "path": p("d", "xs"), "value": {"value": 1}}))
    out.append(({"ds": [{"xs": [0]}] * 101}, one, {"word": "becomes", "path": p("d", "xs"), "value": {"value": 1}}))
    return out


def main():
    random.seed(621)
    small = []
    for input in INPUTS:
        for for_items in FOR_LINES:
            for when in whens([item["alias"] for item in for_items]):
                if all_read(for_items, when):
                    small.append((input, for_items, when))
    fits = [one for one in small if "fit" not in expected(*one)]
    misfits = [one for one in small if "fit" in expected(*one)]
    apart = [one for one in small if len(one[1]) == 2 and not reads(one[1][1]["path"], one[1][0]["alias"])]
    picked = random.sample(fits, 300) + random.sample(misfits, 150) + near_the_limit() + random.sample(apart, 40)
    more = random.Random(853)
    new = []
    for input in INPUTS:
        for for_items in FOR_LINES:
            for when in new_forms([item["alias"] for item in for_items]):
                if all_read(for_items, when):
                    new.append((input, for_items, when))
    for word in ("reverse", "appears"):
        same_word = [one for one in new if one[2]["word"] == word]
        word_fits = [one for one in same_word if "fit" not in expected(*one)]
        word_misfits = [one for one in same_word if "fit" in expected(*one)]
        picked += more.sample(word_fits, min(40, len(word_fits))) + more.sample(word_misfits, 20)
    outside = []
    for input in INPUTS:
        for for_items in FOR_LINES[1:]:
            aliases = [item["alias"] for item in for_items]
            anchor = {"word": "becomes", "path": p(aliases[-1]), "value": {"value": "new"}}
            for when in whens(aliases[:-1]) + new_forms(aliases[:-1]):
                outside.append((input, for_items, [anchor, when]))
    outer = random.Random(8530)
    outside_fits = [one for one in outside if "fit" not in expected(*one)]
    outside_misfits = [one for one in outside if "fit" in expected(*one)]
    picked += outer.sample(outside_fits, 60) + outer.sample(outside_misfits, 20)
    several = []
    for input in INPUTS:
        for for_items in FOR_LINES[1:]:
            aliases = [item["alias"] for item in for_items]
            inner = [when for when in whens(aliases) if many(when)]
            for outer_line in [when for when in whens(aliases[:-1]) if many(when)]:
                for inner_line in inner:
                    several.append((input, for_items, [outer_line, inner_line]))
                    several.append((input, for_items, [inner_line, outer_line]))
    mixed = random.Random(8531)
    several_fits = [one for one in several if "fit" not in expected(*one)]
    several_misfits = [one for one in several if "fit" in expected(*one)]
    picked += mixed.sample(several_fits, 60) + mixed.sample(several_misfits, 10)
    cases = []
    for input, for_items, when in picked:
        text = [when_text(line) for line in when] if isinstance(when, list) else when_text(when)
        case = {"input": input, "when": text, "expected": expected(input, for_items, when)}
        if for_items:
            case["for"] = for_text(for_items)
        cases.append(case)
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "cases.json"), "w") as out:
        json.dump(cases, out, separators=(",", ":"))
        out.write("\n")
    kinds = {}
    for case in cases:
        kind = next(iter(case["expected"]))
        kinds[kind] = kinds.get(kind, 0) + 1
    print(len(cases), "cases:", kinds, "from", len(small), "small ones")


main()
