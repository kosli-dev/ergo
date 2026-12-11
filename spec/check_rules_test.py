import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
import rule_text

SEMANTICS = """# Title

## Section

**[a.short]** A short rule with no example MUST pass.

**[a.long]** It MUST pass. {long}

**[a.valued]** A rule with an example like `{{"a": 1}}` in it MUST pass.

**[a.listed]** A rule that is fine MUST pass.
"""


def tree(directory, semantics, allowed, unconverted=""):
    os.makedirs(os.path.join(directory, "spec", "cases", "one"))
    with open(os.path.join(directory, "spec", "semantics.md"), "w") as f:
        f.write(semantics)
    with open(os.path.join(directory, "spec", "syntax.md"), "w") as f:
        f.write("# Syntax\n")
    with open(os.path.join(directory, "spec", "rules-long-allowed.txt"), "w") as f:
        f.write(allowed)
    with open(os.path.join(directory, "spec", "rules-unconverted.txt"), "w") as f:
        f.write(unconverted)
    with open(os.path.join(directory, "spec", "OPEN.md"), "w") as f:
        f.write("# Open\n\n## Rules without cases\n\n")
    names = json.dumps(re.findall(r"\*\*\[([a-z_.]+)\]\*\*", semantics))
    with open(os.path.join(directory, "spec", "cases", "one", "cases.json"), "w") as f:
        f.write('[{"description": "g", "cases": [{"description": "c", "rules": %s}]}]' % names)


def run(semantics, allowed, unconverted=""):
    with tempfile.TemporaryDirectory() as directory:
        tree(directory, semantics, allowed, unconverted)
        done = subprocess.run([sys.executable, os.path.join(here, "check_rules.py")], cwd=directory, stdout=subprocess.PIPE, text=True)
        return done.returncode, done.stdout


class RuleTextTest(unittest.TestCase):
    def test_a_rule_is_its_lines_up_to_the_next_rule_or_heading(self):
        texts = rule_text.rule_texts("# H\n\n**[a.b]** one\ntwo\n\nmore\n\n**[a.c]** three\n\n## Next\n\ntail\n")
        self.assertEqual(texts, {"a.b": "**[a.b]** one\ntwo\n\nmore", "a.c": "**[a.c]** three"})

    def test_an_examples_block_is_not_part_of_a_rule(self):
        texts = rule_text.rule_texts("**[a.b]** one\n\n<!-- examples: a.b -->\nx\n<!-- end examples -->\n")
        self.assertEqual(texts, {"a.b": "**[a.b]** one"})

    def test_a_json_looking_literal_in_backticks_is_an_example_value(self):
        for text in ['like `{"a": 1}`', "like `[1, 2]`", 'like `"x"`', 'like `"k": 3`', "like `[[1]]`"]:
            self.assertTrue(rule_text.example_values(text), text)

    def test_names_paths_and_empty_literals_are_not_example_values(self):
        for text in ["`$params.a is missing`", "`x[0].y`", "`xs[]`", "an empty list `[]` or `{}`", 'a number 3 and "text"', 'says `not allowed with "x y": the key is the id`']:
            self.assertEqual(rule_text.example_values(text), [], text)

    def test_a_rule_over_the_limit_is_too_long(self):
        self.assertFalse(rule_text.too_long("x" * rule_text.LIMIT))
        self.assertTrue(rule_text.too_long("x" * (rule_text.LIMIT + 1)))

    def test_a_follows_from_list_and_a_known_gaps_line_do_not_count_toward_the_limit(self):
        rule = "**[a.b]** " + "x" * (rule_text.LIMIT - 40) + "\n\nMore text.\n\nFollows from:\n\n- [a.c](#a): " + "y" * 400 + "\n- [a.d](#a): z\n\nKnown gaps: [OPEN.md](OPEN.md#" + "w" * 300 + ")"
        self.assertEqual(rule_text.counted(rule), "**[a.b]** " + "x" * (rule_text.LIMIT - 40) + "\n\nMore text.")
        self.assertEqual(rule_text.problems_of(rule), [])

    def test_text_after_a_follows_from_list_still_counts(self):
        rule = "**[a.b]** one\n\nFollows from:\n\n- [a.c](#a): two\n\nThree " + "x" * rule_text.LIMIT
        self.assertIn("Three", rule_text.counted(rule))
        self.assertTrue(rule_text.problems_of(rule))


class FormatTest(unittest.TestCase):
    def test_a_rule_with_a_keyword_in_its_statement_is_in_the_format(self):
        for word in ["MUST", "MUST NOT", "SHOULD", "SHOULD NOT", "MAY"]:
            self.assertEqual(rule_text.format_problems(f"**[a.b]** It {word} pass."), [], word)

    def test_a_rule_with_no_keyword_is_not_in_the_format(self):
        self.assertEqual(rule_text.format_problems("**[a.b]** It passes."), ["has no MUST, SHOULD or MAY in its statement"])

    def test_a_keyword_in_lowercase_is_no_keyword(self):
        self.assertTrue(rule_text.format_problems("**[a.b]** It must pass, and it may say so."))

    def test_a_keyword_only_in_the_follows_from_list_or_the_known_gaps_line_is_not_in_the_statement(self):
        rule = "**[a.b]** It passes.\n\nFollows from:\n\n- [a.c](#a): it MUST pass.\n\nKnown gaps: [OPEN.md](OPEN.md#MUST)"
        self.assertEqual(rule_text.format_problems(rule), ["has no MUST, SHOULD or MAY in its statement"])

    def test_a_code_block_in_a_rule_is_not_in_the_format(self):
        rule = "**[a.b]** It MUST pass:\n\n```yaml\nx: 1\n```"
        self.assertEqual(rule_text.format_problems(rule), ["has a code block"])

    def test_a_follows_from_list_is_links_a_colon_and_words(self):
        rule = "**[a.b]** It MUST pass.\n\nFollows from:\n\n- [a.c](#a): one.\n- [`in`](#in), [Reading a path](#reading-a-path): two.\n\nKnown gaps: [OPEN.md](OPEN.md#x)"
        self.assertEqual(rule_text.format_problems(rule), [])

    def test_a_follows_from_line_that_is_not_links_and_a_colon_is_not_in_the_format(self):
        for line in ["- a.c says so.", "- [a.c](#a) says so.", "- see [a.c](#a): one."]:
            rule = "**[a.b]** It MUST pass.\n\nFollows from:\n\n" + line
            self.assertEqual(rule_text.format_problems(rule), ["has a Follows from list that isn't a list of links, each with a colon and what it gives"], line)

    def test_a_follows_from_with_no_list_is_not_in_the_format(self):
        for rule in ["**[a.b]** It MUST pass.\n\nFollows from:", "**[a.b]** It MUST pass.\n\nFollows from:\n- [a.c](#a): one."]:
            self.assertEqual(rule_text.format_problems(rule), ["has a Follows from list that isn't a list of links, each with a colon and what it gives"], rule)

    def test_text_after_the_follows_from_list_other_than_known_gaps_is_not_in_the_format(self):
        for tail in ["More words.", "Follows from:\n\n- [a.d](#a): two."]:
            rule = "**[a.b]** It MUST pass.\n\nFollows from:\n\n- [a.c](#a): one.\n\n" + tail
            self.assertEqual(rule_text.format_problems(rule), ["has text after its Follows from list"], tail)


class KeywordsOutsideTest(unittest.TestCase):
    def test_a_keyword_in_a_rule_statement_is_allowed(self):
        self.assertEqual(rule_text.keywords_outside("# T\n\n**[a.b]** It MUST pass.\n\nIt SHOULD say so.\n"), [])

    def test_a_keyword_under_how_to_read_this_spec_is_allowed(self):
        self.assertEqual(rule_text.keywords_outside("# T\n\n## How to read this spec\n\n### Keywords\n\nMUST and MAY.\n\n## Next\n"), [])

    def test_a_keyword_outside_a_rule_statement_is_found_with_its_line(self):
        document = "\n".join([
            "# T",
            "",
            "## Section",
            "",
            "An intro that MUST be read.",
            "",
            "**[a.b]** It MUST pass.",
            "",
            "Follows from:",
            "",
            "- [a.c](#a): it SHOULD say so.",
            "",
            "Known gaps: [OPEN.md](OPEN.md#MAY)",
            "",
            "<!-- examples: a.b -->",
            "| MAY |",
            "<!-- end examples -->",
            "",
        ])
        self.assertEqual(rule_text.keywords_outside(document), [(5, "MUST"), (11, "SHOULD"), (13, "MAY"), (16, "MAY")])


class AllowListTest(unittest.TestCase):
    def semantics(self):
        return SEMANTICS.replace("{long}", "word " * 300)

    def test_a_failing_rule_that_is_not_on_the_list_fails_the_check(self):
        code, out = run(self.semantics(), "a.valued\n")
        self.assertEqual(code, 1)
        self.assertIn("a.long", out)
        self.assertIn("1200", out)
        self.assertNotIn("a.valued", out)

    def test_an_example_value_not_on_the_list_fails_the_check(self):
        code, out = run(self.semantics(), "a.long\n")
        self.assertEqual(code, 1)
        self.assertIn("a.valued", out)
        self.assertIn("example value", out)

    def test_a_rule_on_the_list_that_passes_fails_the_check(self):
        code, out = run(self.semantics(), "a.long\na.valued\na.listed\n")
        self.assertEqual(code, 1)
        self.assertIn("a.listed", out)
        self.assertIn("remove it from the list", out)

    def test_a_name_on_the_list_that_is_no_rule_fails_the_check(self):
        code, out = run(self.semantics(), "a.long\na.valued\nno.such\n")
        self.assertEqual(code, 1)
        self.assertIn("no.such", out)

    def test_the_check_passes_when_the_list_is_exactly_the_failing_rules(self):
        code, out = run(self.semantics(), "a.long\na.valued\n")
        self.assertEqual((code, out), (0, ""))


class UnconvertedListTest(unittest.TestCase):
    SEMANTICS = "# T\n\n## S\n\n**[a.done]** It MUST pass.\n\n**[a.old]** It passes.\n\n**[a.line]** It MUST pass. **[a.inline]** It MUST pass too.\n"

    def test_a_rule_out_of_the_format_that_is_not_on_the_list_fails_the_check(self):
        code, out = run(self.SEMANTICS, "", "a.inline\n")
        self.assertEqual(code, 1)
        self.assertIn("spec/semantics.md: a.old has no MUST, SHOULD or MAY in its statement", out)
        self.assertNotIn("a.done", out)

    def test_a_rule_that_does_not_start_a_line_of_its_own_is_out_of_the_format(self):
        code, out = run(self.SEMANTICS, "", "a.old\n")
        self.assertEqual(code, 1)
        self.assertIn("spec/semantics.md: a.inline doesn't start a line of its own", out)

    def test_a_rule_on_the_list_that_is_in_the_format_fails_the_check(self):
        code, out = run(self.SEMANTICS, "", "a.done\na.inline\na.old\n")
        self.assertEqual(code, 1)
        self.assertIn("spec/rules-unconverted.txt: a.done is in the format now: remove it from the list", out)

    def test_a_name_on_the_list_that_is_no_rule_fails_the_check(self):
        code, out = run(self.SEMANTICS, "", "a.inline\na.old\nno.such\n")
        self.assertEqual(code, 1)
        self.assertIn("spec/rules-unconverted.txt: no.such isn't a rule", out)

    def test_a_keyword_outside_a_rule_statement_fails_the_check(self):
        code, out = run(self.SEMANTICS + "\n## Other\n\nAn outro that MAY help.\n", "", "a.inline\na.old\n")
        self.assertEqual(code, 1)
        self.assertIn("spec/semantics.md:13: MAY is outside a rule's statement", out)

    def test_the_check_passes_when_the_list_is_exactly_the_rules_out_of_the_format(self):
        code, out = run(self.SEMANTICS, "", "a.inline\na.old\n")
        self.assertEqual((code, out), (0, ""))


if __name__ == "__main__":
    unittest.main()
