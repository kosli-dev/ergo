import glob
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rule_text

FILES = ["semantics.md", "syntax.md"]
WIDTH = 100
MOST = 3
LINE_BREAKS = {ord(c): f"\\u{ord(c):04x}" for c in "\u2028\u2029\u0085"}
LINE_RULES = ("subjects", "parts", "for", "walk", "any_of", "list_items", "message")
NOTE = "Examples leave out the subject when it is the default one: one subject for each item of a list, identified by `id`. Each example is one check. Only under the rules about a subject, a part, a `for` line, a walk, an `any_of`, list items or messages does it show the subject's `from`, `identified_by` and `has` lines, when the subject isn't the default one, the `has` line of a parent its `from` line names, its `for` line and the names of its `any_of` options."


def shown_cases(root):
    shown = {}
    problems = []
    for path in sorted(glob.glob(os.path.join(root, "spec", "cases", "*", "cases.json"))):
        for group in json.load(open(path)):
            for case in group["cases"]:
                if "shown" not in case:
                    continue
                where = f"{os.path.relpath(path, root)}: {group['description']} / {case['description']}"
                names = case["shown"]
                if not isinstance(names, list) or not names or not all(isinstance(n, str) for n in names):
                    problems.append(f"{where}: shown must be a list of the rules the case is an example of")
                    continue
                rows = case.get("results", [])
                if len(rows) != 1 or rows[0]["check"].startswith("$"):
                    problems.append(f"{where}: a shown case is one row of one checked requirement, and this one has {len(rows)} rows, {[r['check'] for r in rows]}")
                    continue
                for name in names:
                    if name not in case.get("rules", []):
                        problems.append(f"{where}: shown names {name}, which the case doesn't cite in rules")
                        continue
                    for why in too_wide(group, case, name):
                        problems.append(f"{where}: {why}")
                    shown.setdefault(name, []).append((group, case))
    for name, found in sorted(shown.items()):
        if len(found) > MOST:
            problems.append(f"{name} has {len(found)} shown cases, at most {MOST} are allowed")
    return shown, problems


def code_text(value):
    return value if isinstance(value, str) else json.dumps(value, ensure_ascii=False).translate(LINE_BREAKS)


def code(value):
    text = code_text(value).replace("|", "\\|")
    return f"`` {text} ``" if "`" in text else f"`{text}`"


def sentences(value):
    return value if isinstance(value, list) else [value]


def default_subject(subject):
    return set(subject) <= {"from", "identified_by"} and re.fullmatch(r"[a-z_][a-z_0-9]*", str(subject.get("from", ""))) is not None and subject.get("identified_by") == "id"


def about_lines(rule):
    return rule.split(".")[0] in LINE_RULES


def check_lines(group, case, rule):
    row = case["results"][0]
    policy = group["policy"]
    lines = []
    for requirement in policy.get("requirements", {}).values():
        if row["check"] in requirement.get("checks", {}):
            entry = requirement["checks"][row["check"]]
            subject = policy.get("subjects", {}).get(requirement.get("subject"), {})
            break
    else:
        return [row["check"]]
    show = about_lines(rule)
    if show:
        for name, parent in sorted(policy.get("subjects", {}).items()):
            if parent is not subject and "has" in parent and re.search(r'(^|\s)"?' + re.escape(name) + r'"?\.', str(subject.get("from", ""))):
                lines.append((json.dumps(name) if " " in name else name) + " has: {" + ", ".join(f"{alias}: {code_text(part)}" for alias, part in sorted(parent["has"].items())) + "}")
    if show and not default_subject(subject):
        lines += [f"{key}: {subject[key]}" for key in ("from", "identified_by") if key in subject]
        if "has" in subject:
            lines.append("has: {" + ", ".join(f"{name}: {code_text(part)}" for name, part in sorted(subject["has"].items())) + "}")
    if isinstance(entry, str):
        return lines + [entry]
    if "for" in entry and show:
        lines.append(f"for: {entry['for']}")
    if "assert" in entry:
        lines += sentences(entry["assert"])
    if "any_of" in entry:
        lines += [f"{name}: {text}" if show else text for name, text in entry["any_of"].items()]
    return lines


def outcome(case, rule):
    row = case["results"][0]
    text = row["cause"]
    if row.get("message"):
        text += ", " + row["message"]
    text = text.replace("|", "\\|")
    if rule.split(".")[-1] == "inputs":
        text += "<br>inputs: " + ", ".join(code(entry["name"]) for entry in row.get("inputs", []))
    return text


def cells(group, case, rule):
    lines = check_lines(group, case, rule)
    check = "<br>".join(code(line) for line in lines)
    given_text = code(case["input"])
    width = len(json.dumps(case["input"], ensure_ascii=False))
    if "params" in group:
        given_text += "<br>params: " + code(group["params"])
        width += len(json.dumps(group["params"], ensure_ascii=False))
    return [check, given_text, outcome(case, rule)], len(" ".join(lines)), width


def too_wide(group, case, rule):
    check, given = cells(group, case, rule)[1:]
    found = []
    if check > WIDTH:
        found.append(f"its Check cell is {check} characters, over {WIDTH}")
    if given > WIDTH:
        found.append(f"its Input cell is {given} characters, over {WIDTH}")
    return found


def table(rule, cases):
    rows = [["Check", "Input", "Result"]] + [cells(group, case, rule)[0] for group, case in cases]
    widths = [max(len(r[i]) for r in rows) for i in range(3)]
    line = lambda r: "| " + " | ".join(c.ljust(w) for c, w in zip(r, widths)) + " |"
    return [line(rows[0]), "|" + "|".join("-" * (w + 2) for w in widths) + "|"] + [line(r) for r in rows[1:]]


def strip_examples(lines):
    out = []
    i = 0
    while i < len(lines):
        if lines[i].startswith("<!-- examples: "):
            while lines[i] != rule_text.END:
                i += 1
            i += 1
            if out and out[-1] == "":
                out.pop()
            continue
        out.append(lines[i])
        i += 1
    return out


def written(text, shown):
    lines = strip_examples(text.split("\n"))
    blocks = rule_text.rule_blocks(lines)
    first = min((n for n in shown if n in blocks), key=lambda n: blocks[n][1], default=None)
    for name in sorted(blocks, key=lambda n: -blocks[n][1]):
        if name in shown:
            note = [NOTE, ""] if name == first else []
            block = ["", rule_text.BEGIN.format(name=name), "", "**Examples**", ""] + note + table(name, shown[name]) + ["", rule_text.END]
            lines[blocks[name][1]:blocks[name][1]] = block
    return "\n".join(lines)


def main(argv):
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    if "--root" in argv:
        root = argv[argv.index("--root") + 1]
    shown, problems = shown_cases(root)
    texts = {f: open(os.path.join(root, "spec", f)).read() for f in FILES}
    known = {name for text in texts.values() for name in rule_text.rule_texts(text)}
    problems += [f"a shown case cites {name}, which isn't a rule" for name in sorted(set(shown) - known)]
    if problems:
        print("\n".join(problems))
        return 1
    stale = []
    for f, text in texts.items():
        want = written(text, shown)
        if want == text:
            continue
        if "--check" in argv:
            stale.append(f"spec/{f} is out of date: run python3 spec/rule_examples.py")
        else:
            open(os.path.join(root, "spec", f), "w").write(want)
    if stale:
        print("\n".join(stale))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
