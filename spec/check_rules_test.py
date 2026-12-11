import os
import subprocess
import sys
import tempfile
import unittest

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
import rule_text

SEMANTICS = """# Title

## Section

**[a.short]** A short rule with no example.

**[a.long]** {long}

**[a.valued]** A rule with an example like `{{"a": 1}}` in it.

**[a.listed]** A rule that is fine.
"""


def tree(directory, semantics, allowed):
    os.makedirs(os.path.join(directory, "spec", "cases", "one"))
    with open(os.path.join(directory, "spec", "semantics.md"), "w") as f:
        f.write(semantics)
    with open(os.path.join(directory, "spec", "syntax.md"), "w") as f:
        f.write("# Syntax\n")
    with open(os.path.join(directory, "spec", "rules-long-allowed.txt"), "w") as f:
        f.write(allowed)
    with open(os.path.join(directory, "spec", "OPEN.md"), "w") as f:
        f.write("# Open\n\n## Rules without cases\n\n")
    names = '["a.short", "a.long", "a.valued", "a.listed"]'
    with open(os.path.join(directory, "spec", "cases", "one", "cases.json"), "w") as f:
        f.write('[{"description": "g", "cases": [{"description": "c", "rules": %s}]}]' % names)


def run(semantics, allowed):
    with tempfile.TemporaryDirectory() as directory:
        tree(directory, semantics, allowed)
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


if __name__ == "__main__":
    unittest.main()
