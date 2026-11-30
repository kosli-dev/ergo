import glob
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rule_text

FILES = ["semantics.md", "syntax.md"]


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
                for name in names:
                    if name not in case.get("rules", []):
                        problems.append(f"{where}: shown names {name}, which the case doesn't cite in rules")
                    else:
                        shown.setdefault(name, []).append((group, case))
    return shown, problems


def code(value):
    text = json.dumps(value, ensure_ascii=False).replace("|", "\\|")
    return f"`` {text} ``" if "`" in text else f"`{text}`"


def outcome(case):
    rows = case.get("results", [])
    if not rows:
        return "no rows"
    parts = []
    for row in rows:
        part = f"{row['check']}: {row['cause']}"
        if row.get("message"):
            part += ", " + row["message"].replace("|", "\\|")
        parts.append(part)
    return "<br>".join(parts)


def table(cases):
    rows = [["Policy", "Input", "Result"]]
    for group, case in cases:
        policy = {k: v for k, v in group["policy"].items() if k != "ergo_spec"}
        given = code(case["input"])
        if "params" in group:
            given += "<br>params: " + code(group["params"])
        rows.append([code(policy), given, outcome(case)])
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
    for name in sorted(blocks, key=lambda n: -blocks[n][1]):
        if name in shown:
            block = ["", rule_text.BEGIN.format(name=name), "", "**Examples**", ""] + table(shown[name]) + ["", rule_text.END]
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
