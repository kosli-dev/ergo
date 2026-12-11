package ergo_test

import data.ergo
import rego.v1

test_a_check_problem_quotes_the_words_of_the_grammar_it_names if {
	every sentence, problem in {
		"xs whose k is 1 is 1": `a "whose" goes after "every", "some", "count of" or "sum of"`,
		`ws that is "a" is "a"`: `a "that" goes after "every", "some", "count of" or "sum of"`,
		"x is distinct y": `"distinct" goes after "every", "some", "count of" or "sum of"`,
		"every distinct member of xs is 1": `"distinct" can't go with "every member of"`,
		`every ws that is "a" and is "b"`: `a condition after "and" starts with "whose" or "that"`,
		`n is "x" followed by t within 1`: `"within" can't take "followed by"`,
		`x is at least "a" followed by y`: `"is at least" can't take "followed by"`,
		`v is y plus 1 followed by "a"`: `"followed by" can't take a "count of", a "sum of" or a "plus"`,
		"1 plus y contains 1": `"contains" can't follow a "count of", a "sum of" or a "plus"`,
		"every xs.ys contains 1": `"contains" after "every" or "some" would check each item of the last list, not the list: put the walk on a for line`,
		"every cost that is at least count of $params.allowed of tests is 1": `a "that" in front of the list can't have "of" on its right side: put the list on a for line`,
		`sum of seconds of tests whose kind is "unit" is at most 15`: `"seconds" is a word of the grammar: write ".seconds"`,
		"x is at least 1 ignoring case": `"is at least" can't take "ignoring case"`,
	} {
		problem in ergo._sentence(sentence).problems
	}
}

test_a_check_problem_for_a_list_ignoring_case_quotes_the_words_of_the_grammar_it_names if {
	ergo._sentence("count of xs is in ps.b ignoring case").problems == [`"is in" can't take "ignoring case" yet`, `"is one of" can't follow a "count of", a "sum of" or a "plus"`]
}

test_a_for_line_problem_quotes_the_words_of_the_grammar_it_names if {
	every line, problem in {
		"every ts sorted by k as t": `"sorted by" goes after a position, like "last of", not after "every" or "some"`,
		"first of ys, if any, as y": `"if any" can't go with a position`,
		"last of ts sorted by i as i": `"sorted by" reads a field of the item, not i: write ".i"`,
	} {
		problem in ergo._for_line(line).problems
	}
}

test_a_from_line_problem_quotes_the_words_of_the_grammar_it_names if {
	every line, problem in {
		"x whose count of y whose z is 1 is 1": `a condition after "whose" can't have a "whose" of its own`,
		"x whose y is 1 and z": `a condition after "and" starts with "whose" or "that"`,
	} {
		problem in ergo._from_line(line).problems
	}
}

test_a_sentence_that_is_not_supported_yet_quotes_the_words_of_the_grammar_it_names if {
	every sentence, problem in {
		"every xs is y plus 1": `"count of", "sum of" and "plus" after "every" or "some" aren't supported yet`,
		"last of xs is 1": `"last of" isn't supported yet here: pick the item on a for line, like "for: last of commits as commit"`,
		`every xs is "a" followed by y`: `"followed by" isn't supported yet after "every" or "some", or in a "whose"`,
		"count of xs whose y is z plus 1 is 1": `a "sum of" or a "plus" in the "whose" of a "count of" or a "sum of" isn't supported yet`,
		"every p1.p2.p3.p4.p5.p6.p7.p8.p9.p10.p11 is 1": `"every" and "some" over more than ten steps aren't supported yet`,
		"some xs is days elapsed from p to q": `an elapsed time isn't supported yet after "every" or "some", or in a from line`,
	} {
		problem in ergo._s_unsupported(ergo._sentence(sentence))
	}
}

test_a_sum_or_a_self_comparison_in_a_whose_quotes_the_words_of_the_grammar_and_what_to_write if {
	every sentence, problem in {
		"sum of tests.v that equals $params.m named by k is 0": concat("", [`that k: "sum of" adds up numbers, which have no fields, so k can't be read from one: to read the subject's k, write "`, "\u0001", `.k"`]),
		"sum of tests.v whose k is 1 is 0": `whose k: "sum of" adds up numbers, which have no fields: to keep numbers by their value, write "that" instead of "whose"`,
		"count of items whose x equals x is 1": concat("", [`x is compared with itself, because in a "whose" it's read from the item: to read the subject's x, write "`, "\u0001", `.x"`]),
	} {
		problem in ergo._s_self_problems([ergo._s_aliased(a, ergo._s_names(set(), set())) | some a in ergo._sentence(sentence).assertions])
	}
}

test_what_to_write_after_the_subjects_name_is_quoted_and_escaped_after_the_mark if {
	ergo._s_marked_example("x") == concat("", [`"`, "\u0001", `.x"`])
	ergo._s_marked_example(`"a b"`) == concat("", [`"`, "\u0001", `.\"a b\""`])
}
