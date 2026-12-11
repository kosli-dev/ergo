import glob, json, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rule_text

docs = {f: open(f).read() for f in ["spec/semantics.md", "spec/syntax.md"]}
rules = {}
for f, text in docs.items():
    for name in re.findall(r"\*\*\[([a-z_.]+)\]\*\*", text):
        if name in rules:
            sys.exit(f"rule {name} is in both {rules[name]} and {f}")
        rules[name] = f
cited = set()
problems = []
for f in sorted(glob.glob("spec/cases/*/cases.json")):
    for group in json.load(open(f)):
        for case in group["cases"]:
            for name in case["rules"]:
                cited.add(name)
                if name not in rules:
                    problems.append(f"{f}: {group['description']} / {case['description']} cites {name}")
section = open("spec/OPEN.md").read().split("\n## Rules without cases\n", 1)[1].split("\n## ", 1)[0]
waiting = set(re.findall(r"^- `([a-z_.]+)`$", section, re.M))
problems += [f"{rules[name]}: no case cites {name}" for name in sorted(set(rules) - cited - waiting)]
problems += [f"spec/OPEN.md: {name} is listed without cases, but it isn't a rule" for name in sorted(waiting - set(rules))]
problems += [f"spec/OPEN.md: {name} is listed without cases, but a case cites it" for name in sorted(waiting & cited)]
allowed = [l.strip() for l in open("spec/rules-long-allowed.txt").read().split("\n") if l.strip()]
texts = {}
for f in docs:
    texts.update(rule_text.rule_texts(docs[f]))
failing = {name: rule_text.problems_of(text) for name, text in texts.items()}
for name in sorted(failing):
    if failing[name] and name not in allowed:
        problems.append(f"{rules[name]}: {name} {' and '.join(failing[name])}")
for name in allowed:
    if name not in texts:
        problems.append(f"spec/rules-long-allowed.txt: {name} isn't a rule")
    elif not failing[name]:
        problems.append(f"spec/rules-long-allowed.txt: {name} is short and holds no example value now: remove it from the list")
unconverted = [l.strip() for l in open("spec/rules-unconverted.txt").read().split("\n") if l.strip()]
out_of_format = {name: ["doesn't start a line of its own"] for name in rules if name not in texts}
out_of_format.update({name: rule_text.format_problems(text) for name, text in texts.items()})
for name in sorted(out_of_format):
    if out_of_format[name] and name not in unconverted:
        problems.append(f"{rules[name]}: {name} {' and '.join(out_of_format[name])}")
for name in unconverted:
    if name not in rules:
        problems.append(f"spec/rules-unconverted.txt: {name} isn't a rule")
    elif not out_of_format[name]:
        problems.append(f"spec/rules-unconverted.txt: {name} is in the format now: remove it from the list")
for f in docs:
    for row, word in rule_text.keywords_outside(docs[f]):
        problems.append(f"{f}:{row}: {word} is outside a rule's statement")
for line in problems:
    print(line)
sys.exit(1 if problems else 0)
