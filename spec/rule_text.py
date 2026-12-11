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


def statement_lines(lines):
    kept = []
    in_list = False
    for i, line in enumerate(lines):
        if line == "Follows from:":
            in_list = True
            continue
        if in_list and (line.startswith("- ") or line.strip() == ""):
            continue
        in_list = False
        if line.startswith("Known gaps: "):
            continue
        kept.append(i)
    while kept and lines[kept[-1]].strip() == "":
        kept.pop()
    return kept


def counted(text):
    lines = text.split("\n")
    return "\n".join(lines[i] for i in statement_lines(lines))


KEYWORD = re.compile(r"\b(MUST|SHOULD|MAY)\b")
FOLLOWS = re.compile(r"- \[[^\]]+\]\([^)]+\)(, \[[^\]]+\]\([^)]+\))*: \S")
READING = "## How to read this spec"


def follows_from_problems(lines):
    if "Follows from:" not in lines:
        return []
    i = lines.index("Follows from:") + 1
    if i + 1 >= len(lines) or lines[i] != "" or not lines[i + 1].startswith("- "):
        return ["has a Follows from list that isn't a list of links, each with a colon and what it gives"]
    i += 1
    while i < len(lines) and lines[i].startswith("- "):
        if not FOLLOWS.match(lines[i]):
            return ["has a Follows from list that isn't a list of links, each with a colon and what it gives"]
        i += 1
    if any(line.strip() and not line.startswith("Known gaps: ") for line in lines[i:]):
        return ["has text after its Follows from list"]
    return []


def format_problems(text):
    why = []
    if not KEYWORD.search(counted(text)):
        why.append("has no MUST, SHOULD or MAY in its statement")
    if "```" in text:
        why.append("has a code block")
    return why + follows_from_problems(text.split("\n"))


def keywords_outside(text):
    lines = text.split("\n")
    allowed = set()
    for start, end in rule_blocks(lines).values():
        allowed.update(start + i for i in statement_lines(lines[start:end]))
    found = []
    reading = False
    for i, line in enumerate(lines):
        if line.startswith("## "):
            reading = line == READING
        if reading or i in allowed:
            continue
        found += [(i + 1, word) for word in KEYWORD.findall(line)]
    return found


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
