use ergo_policy_sentences::*;

fn messages(read: Result<Vec<String>, Vec<SyntaxError>>) -> Vec<String> {
    match read {
        Ok(problems) => problems,
        Err(errors) => errors.into_iter().map(|error| error.message).collect(),
    }
}

fn check_messages(line: &str) -> Vec<String> {
    messages(parse_check(line).map(|check| check_problems(&check, &[])))
}

#[test]
fn a_check_problem_quotes_the_words_of_the_grammar_it_names() {
    for (line, problem) in [
        (
            "xs whose k is 1 is 1",
            r#"a "whose" goes after "every", "some", "count of" or "sum of""#,
        ),
        (
            r#"ws that is "a" is "a""#,
            r#"a "that" goes after "every", "some", "count of" or "sum of""#,
        ),
        (
            "x is distinct y",
            r#""distinct" goes after "every", "some", "count of" or "sum of""#,
        ),
        (
            "every distinct member of xs is 1",
            r#""distinct" can't go with "every member of""#,
        ),
        (
            r#"every ws that is "a" and is "b""#,
            r#"a condition after "and" starts with "whose" or "that""#,
        ),
        (
            r#"n is "x" followed by t within 1"#,
            r#""within" can't take "followed by""#,
        ),
        (
            r#"x is at least "a" followed by y"#,
            r#""is at least" can't take "followed by""#,
        ),
        (
            r#"v is y plus 1 followed by "a""#,
            r#""followed by" can't take a "count of", a "sum of" or a "plus""#,
        ),
        (
            "1 plus y contains 1",
            r#""contains" can't follow a "count of", a "sum of" or a "plus""#,
        ),
        (
            "every xs.ys contains 1",
            r#""contains" after "every" or "some" would check each item of the last list, not the list: put the walk on a for line"#,
        ),
        (
            "every cost that is at least count of $params.allowed of tests is 1",
            r#"a "that" in front of the list can't have "of" on its right side: put the list on a for line"#,
        ),
        (
            r#"sum of seconds of tests whose kind is "unit" is at most 15"#,
            r#""seconds" is a word of the grammar: write ".seconds""#,
        ),
        (
            "x is at least 1 ignoring case",
            r#""is at least" can't take "ignoring case""#,
        ),
        (
            "count of xs is in ps.b ignoring case",
            r#""is in" can't take "ignoring case" yet"#,
        ),
        (
            "count of xs is in ps.b ignoring case",
            r#""is one of" can't follow a "count of", a "sum of" or a "plus""#,
        ),
    ] {
        let found = check_messages(line);
        assert!(
            found.iter().any(|message| message == problem),
            "{line:?} gave {found:?}, not {problem:?}"
        );
    }
}

#[test]
fn a_for_line_problem_quotes_the_words_of_the_grammar_it_names() {
    for (line, problem) in [
        (
            "every ts sorted by k as t",
            r#""sorted by" goes after a position, like "last of", not after "every" or "some""#,
        ),
        (
            "first of ys, if any, as y",
            r#""if any" can't go with a position"#,
        ),
        (
            "last of ts sorted by i as i",
            r#""sorted by" reads a field of the item, not i: write ".i""#,
        ),
    ] {
        let found = messages(parse_for(line).map(|read| for_problems(&read, &[])));
        assert!(
            found.iter().any(|message| message == problem),
            "{line:?} gave {found:?}, not {problem:?}"
        );
    }
}

#[test]
fn a_from_line_problem_quotes_the_words_of_the_grammar_it_names() {
    for (line, problem) in [
        (
            "x whose count of y whose z is 1 is 1",
            r#"a condition after "whose" can't have a "whose" of its own"#,
        ),
        (
            "x whose y is 1 and z",
            r#"a condition after "and" starts with "whose" or "that""#,
        ),
    ] {
        let found = messages(parse_from(line).map(|read| from_problems(&read)));
        assert!(
            found.iter().any(|message| message == problem),
            "{line:?} gave {found:?}, not {problem:?}"
        );
    }
}
