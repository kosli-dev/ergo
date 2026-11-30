import json
import os
import subprocess
import sys
import tempfile
import unittest

here = os.path.dirname(os.path.abspath(__file__))

SEMANTICS = """# Title

## Section

**[a.one]** First rule.

**[a.two]** Second rule.
"""

CASES = [
    {
        "description": "group",
        "policy": {"ergo_spec": "{{spec}}", "subjects": {"t": {"from": "ts", "identified_by": "id"}}, "requirements": {"r": {"subject": "t", "checks": {"c": "x is 1"}}}},
        "cases": [
            {
                "description": "shown case",
                "shown": ["a.one"],
                "rules": ["a.one"],
                "input": {"ts": [{"id": "t1", "x": 2}]},
                "results": [{"check": "c", "cause": "value", "passed": False, "message": "x is 2 | not 1"}],
            },
            {"description": "hidden case", "rules": ["a.one", "a.two"], "input": {}, "results": []},
        ],
    }
]


def tree(directory, semantics=SEMANTICS, cases=CASES):
    os.makedirs(os.path.join(directory, "spec", "cases", "one"))
    with open(os.path.join(directory, "spec", "semantics.md"), "w") as f:
        f.write(semantics)
    with open(os.path.join(directory, "spec", "syntax.md"), "w") as f:
        f.write("# Syntax\n")
    with open(os.path.join(directory, "spec", "cases", "one", "cases.json"), "w") as f:
        json.dump(cases, f)


def run(directory, *args):
    done = subprocess.run([sys.executable, os.path.join(here, "rule_examples.py"), "--root", directory, *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return done.returncode, done.stdout


def read(directory):
    with open(os.path.join(directory, "spec", "semantics.md")) as f:
        return f.read()


class RuleExamplesTest(unittest.TestCase):
    def test_with_no_shown_case_the_file_is_left_as_it_is_and_check_passes(self):
        cases = [{**CASES[0], "cases": [CASES[0]["cases"][1]]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            self.assertEqual(run(directory, "--check"), (0, ""))
            self.assertEqual(run(directory), (0, ""))
            self.assertEqual(read(directory), SEMANTICS)

    def test_a_shown_case_is_written_under_the_rule_it_cites_and_no_other(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            self.assertEqual(run(directory), (0, ""))
            text = read(directory)
        one, two = text.split("**[a.two]**")
        self.assertIn("<!-- examples: a.one -->", one)
        self.assertIn("<!-- end examples -->", one)
        self.assertIn("| Policy", one)
        self.assertNotIn("hidden case", text)
        self.assertNotIn("examples", two)

    def test_the_table_shows_policy_without_the_version_input_and_the_outcome(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            run(directory)
            text = read(directory)
        self.assertNotIn("ergo_spec", text)
        self.assertIn('"x is 1"', text)
        self.assertIn('{"ts": [{"id": "t1", "x": 2}]}', text)
        self.assertIn("c: value, x is 2 \\| not 1", text)

    def test_the_table_rows_are_padded_to_the_same_width(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            run(directory)
            lines = [l for l in read(directory).split("\n") if l.startswith("|")]
        self.assertEqual(len(lines), 3)
        self.assertEqual(len({len(l) for l in lines}), 1)

    def test_check_fails_when_the_file_has_no_examples_the_cases_call_for(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            code, out = run(directory, "--check")
            self.assertEqual(code, 1)
            self.assertIn("spec/semantics.md is out of date", out)
            self.assertEqual(read(directory), SEMANTICS)

    def test_check_passes_after_the_script_wrote_the_file(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            run(directory)
            self.assertEqual(run(directory, "--check"), (0, ""))

    def test_check_fails_when_an_example_was_edited_by_hand(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            run(directory)
            path = os.path.join(directory, "spec", "semantics.md")
            edited = read(directory).replace("x is 2", "x is 3")
            with open(path, "w") as f:
                f.write(edited)
            self.assertEqual(run(directory, "--check")[0], 1)

    def test_running_twice_gives_the_same_file(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            run(directory)
            first = read(directory)
            run(directory)
            self.assertEqual(read(directory), first)

    def test_a_block_whose_case_lost_its_mark_is_removed(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            run(directory)
            path = os.path.join(directory, "spec", "cases", "one", "cases.json")
            with open(path, "w") as f:
                json.dump([{**CASES[0], "cases": [CASES[0]["cases"][1]]}], f)
            run(directory)
            self.assertEqual(read(directory), SEMANTICS)

    def test_a_shown_mark_that_is_not_true_fails(self):
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "shown": "yes"}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("shown", out)

    def test_a_shown_mark_of_true_fails(self):
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "shown": True}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("shown case", out)

    def test_a_case_is_shown_only_under_the_rules_its_mark_names(self):
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "rules": ["a.one", "a.two"], "shown": ["a.two"]}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            self.assertEqual(run(directory), (0, ""))
            text = read(directory)
        one, two = text.split("**[a.two]**")
        self.assertNotIn("examples", one)
        self.assertIn("<!-- examples: a.two -->", two)

    def test_a_mark_naming_a_rule_the_case_does_not_cite_fails_naming_both(self):
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "shown": ["a.two"]}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("shown case", out)
            self.assertIn("a.two", out)

    def test_a_shown_case_that_cites_no_rule_of_the_spec_fails(self):
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "rules": ["no.such"]}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("no.such", out)


if __name__ == "__main__":
    unittest.main()
