import re

LIMIT = 1200
BEGIN = "<!-- examples: {name} -->"
END = "<!-- end examples -->"
RULE = re.compile(r"^\*\*\[([a-z_.]+)\]\*\*")


def rule_blocks(lines):
    blocks = {}
    i = 0
    while i < len(lines):
        m = RULE.match(lines[i])
        if not m:
            i += 1
            continue
        start = i
        i += 1
        while i < len(lines) and not RULE.match(lines[i]) and not lines[i].startswith("#") and not lines[i].startswith("<!-- examples: "):
            i += 1
        end = i
        while end > start + 1 and lines[end - 1].strip() == "":
            end -= 1
        blocks[m.group(1)] = (start, end)
    return blocks


def rule_texts(text):
    lines = text.split("\n")
    return {name: "\n".join(lines[s:e]) for name, (s, e) in rule_blocks(lines).items()}


def example_values(text):
    found = []
    for span in re.findall(r"`([^`]+)`", text):
        if re.fullmatch(r"[\[{].*[\]}]", span) and span not in ("[]", "{}"):
            found.append(span)
        elif re.fullmatch(r'"[^"]*"', span) or re.search(r'(?:^|[{,]\s*)"[^"]*"\s*:', span):
            found.append(span)
    return found


def counted(text):
    kept = []
    in_list = False
    for line in text.split("\n"):
        if line == "Follows from:":
            in_list = True
            continue
        if in_list and (line.startswith("- ") or line.strip() == ""):
            continue
        in_list = False
        if line.startswith("Known gaps: "):
            continue
        kept.append(line)
    while kept and kept[-1].strip() == "":
        kept.pop()
    return "\n".join(kept)


def too_long(text):
    return len(counted(text)) > LIMIT


def problems_of(text):
    why = []
    if too_long(text):
        why.append(f"is {len(counted(text))} characters long without its Follows from list, over {LIMIT}")
    values = example_values(text)
    if values:
        why.append(f"holds an example value, like {values[0]}")
    return why
