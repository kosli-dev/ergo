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

**[for.each]** Third rule.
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
        self.assertIn("| Check", one)
        self.assertNotIn("hidden case", text)
        self.assertNotIn("examples", two)

    def test_the_table_shows_the_check_sentence_the_input_and_the_outcome_and_no_policy(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory)
            run(directory)
            text = read(directory)
        self.assertIn("| Check", text)
        self.assertIn("| Input", text)
        self.assertIn("| Result", text)
        self.assertNotIn("ergo_spec", text)
        self.assertNotIn("subjects", text)
        self.assertIn("`x is 1`", text)
        self.assertIn('{"ts": [{"id": "t1", "x": 2}]}', text)
        self.assertIn("value, x is 2 \\| not 1", text)

    def test_the_default_subject_is_left_out_and_said_once_above_the_first_table_of_the_file(self):
        shown = {**CASES[0]["cases"][0], "rules": ["a.one", "a.two"], "shown": ["a.one", "a.two"]}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "cases": [shown]}])
            run(directory)
            text = read(directory)
        self.assertEqual(text.count("leave out the subject"), 1)
        self.assertLess(text.index("leave out the subject"), text.index("| Check"))

    def test_params_are_shown_beside_the_input_when_the_group_has_them(self):
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "params": {"p": 1}}])
            run(directory)
            self.assertIn('params: `{"p": 1}`', read(directory))

    def test_for_and_from_lines_are_shown_only_under_a_rule_about_them(self):
        policy = {"ergo_spec": "{{spec}}", "subjects": {"t": {"from": "$input"}}, "requirements": {"r": {"subject": "t", "checks": {"c": {"for": "every xs as x", "assert": "x is 1"}}}}}
        about = {**CASES[0], "policy": policy, "cases": [{**CASES[0]["cases"][0], "rules": ["for.each", "a.one"], "shown": ["for.each", "a.one"]}]}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[about])
            run(directory)
            text = read(directory)
        before, rest = text.split("**[a.two]**")
        self.assertIn("for: every xs as x", rest)
        self.assertIn("from: $input", rest)
        self.assertIn("`x is 1`", before)
        self.assertNotIn("every xs as x", before)
        self.assertNotIn("from: $input", before)

    def test_a_subject_with_parts_shows_its_has_line_under_a_rule_about_lines(self):
        policy = {"ergo_spec": "{{spec}}", "subjects": {"t": {"from": "ts", "identified_by": "id", "has": {"pl": "c", "q": {"from": "d"}}}}, "requirements": {"r": {"subject": "t", "checks": {"c": "pl is 1"}}}}
        about = {**CASES[0], "policy": policy, "cases": [{**CASES[0]["cases"][0], "rules": ["for.each"], "shown": ["for.each"]}]}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[about])
            self.assertEqual(run(directory), (0, ""))
            self.assertIn('`from: ts`<br>`identified_by: id`<br>`has: {pl: c, q: {"from": "d"}}`<br>`pl is 1`', read(directory))

    def test_a_rule_about_parts_shows_the_subject_and_its_has_line(self):
        semantics = SEMANTICS + "\n**[parts.swap]** Fourth rule.\n"
        policy = {"ergo_spec": "{{spec}}", "subjects": {"t": {"from": "ts", "identified_by": "id", "has": {"pl": "c"}}}, "requirements": {"r": {"subject": "t", "checks": {"c": "pl is 1"}}}}
        about = {**CASES[0], "policy": policy, "cases": [{**CASES[0]["cases"][0], "rules": ["parts.swap"], "shown": ["parts.swap"]}]}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, semantics=semantics, cases=[about])
            self.assertEqual(run(directory), (0, ""))
            text = read(directory)
        self.assertIn("`from: ts`<br>`identified_by: id`<br>`has: {pl: c}`<br>`pl is 1`", text)
        self.assertIn("a part,", text)

    def test_a_child_subject_shows_the_has_line_of_the_parent_its_from_line_names(self):
        semantics = SEMANTICS + "\n**[parts.swap]** Fourth rule.\n"
        subjects = {"x y": {"from": "ts", "identified_by": "id", "has": {"pa": "meta"}}, "kid": {"from": 'every "x y".pa.items', "identified_by": "n"}, "other": {"from": "os", "identified_by": "id", "has": {"zz": "q"}}}
        policy = {"ergo_spec": "{{spec}}", "subjects": subjects, "requirements": {"r": {"subject": "kid", "checks": {"c": '"x y".pa.k is 1'}}}}
        about = {**CASES[0], "policy": policy, "cases": [{**CASES[0]["cases"][0], "rules": ["parts.swap"], "shown": ["parts.swap"]}]}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, semantics=semantics, cases=[about])
            self.assertEqual(run(directory), (0, ""))
            text = read(directory)
        self.assertIn("`\"x y\" has: {pa: meta}`<br>`from: every \"x y\".pa.items`<br>`identified_by: n`", text)
        self.assertNotIn("zz", text)

    def test_a_line_separator_in_the_input_is_written_as_an_escape(self):
        shown = {**CASES[0]["cases"][0], "input": {"ts": [{"id": "t1", "x": "a\u2028b\u2029c\u0085d"}]}}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "cases": [shown]}])
            self.assertEqual(run(directory), (0, ""))
            text = read(directory)
        self.assertIn('"x": "a\\u2028b\\u2029c\\u0085d"', text)
        self.assertFalse(any(c in text for c in "\u2028\u2029\u0085"))

    def test_under_a_rule_about_inputs_the_result_shows_the_row_inputs_in_order(self):
        row = {**CASES[0]["cases"][0]["results"][0], "inputs": [{"name": "x"}, {"name": "x named by p"}, {"name": "p"}]}
        semantics = SEMANTICS + "\n**[a.inputs]** Fourth rule.\n"
        shown = {**CASES[0]["cases"][0], "rules": ["a.one", "a.inputs"], "shown": ["a.one", "a.inputs"], "results": [row]}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, semantics=semantics, cases=[{**CASES[0], "cases": [shown]}])
            self.assertEqual(run(directory), (0, ""))
            text = read(directory)
        before, rest = text.split("**[a.inputs]**")
        self.assertIn("value, x is 2 \\| not 1<br>inputs: `x`, `x named by p`, `p`", rest)
        self.assertNotIn("inputs: ", before)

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
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "rules": ["no.such"], "shown": ["no.such"]}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("no.such", out)

    def test_a_shown_case_with_more_than_one_row_fails_naming_it(self):
        rows = CASES[0]["cases"][0]["results"] * 2
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "results": rows}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("shown case", out)
            self.assertIn("one row", out)

    def test_a_shown_case_whose_row_is_not_a_checked_requirement_fails_naming_it(self):
        row = {**CASES[0]["cases"][0]["results"][0], "check": "$min_subjects"}
        cases = [{**CASES[0], "cases": [{**CASES[0]["cases"][0], "results": [row]}]}]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=cases)
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("shown case", out)
            self.assertIn("$min_subjects", out)

    def test_a_rule_with_more_than_three_shown_cases_fails_naming_it(self):
        many = [{**CASES[0]["cases"][0], "description": f"shown {n}"} for n in range(4)]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "cases": many}])
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("a.one", out)
            self.assertIn("at most 3", out)

    def test_three_shown_cases_for_a_rule_are_fine(self):
        many = [{**CASES[0]["cases"][0], "description": f"shown {n}"} for n in range(3)]
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "cases": many}])
            self.assertEqual(run(directory), (0, ""))

    def test_a_check_cell_wider_than_100_characters_fails_naming_the_case_and_the_cell(self):
        policy = {**CASES[0]["policy"], "requirements": {"r": {"subject": "t", "checks": {"c": "x is " + "1" * 100}}}}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "policy": policy}])
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("shown case", out)
            self.assertIn("Check cell", out)
            self.assertIn("100", out)

    def test_a_check_cell_of_exactly_100_characters_is_fine(self):
        policy = {**CASES[0]["policy"], "requirements": {"r": {"subject": "t", "checks": {"c": "x is " + "1" * 95}}}}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "policy": policy}])
            self.assertEqual(run(directory), (0, ""))

    def test_an_input_cell_wider_than_100_characters_fails_naming_the_case_and_the_cell(self):
        wide = {**CASES[0]["cases"][0], "input": {"ts": [{"id": "t1", "x": "y" * 100}]}}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "cases": [wide]}])
            code, out = run(directory)
            self.assertEqual(code, 1)
            self.assertIn("shown case", out)
            self.assertIn("Input cell", out)

    def test_a_case_without_the_mark_may_be_as_wide_as_it_likes(self):
        wide = {**CASES[0]["cases"][1], "input": {"ts": [{"id": "t1", "x": "y" * 300}]}}
        with tempfile.TemporaryDirectory() as directory:
            tree(directory, cases=[{**CASES[0], "cases": [wide]}])
            self.assertEqual(run(directory), (0, ""))


if __name__ == "__main__":
    unittest.main()
