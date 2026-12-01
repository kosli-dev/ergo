use super::*;

fn check_stop(text: &str) -> Stop {
    let parser = Parser::probe(text);
    assert!(parser.read_check().is_none(), "{text:?} reads");
    parser.stop()
}

fn words(expected: &[&str]) -> Vec<String> {
    expected.iter().map(|word| word.to_string()).collect()
}

#[test]
fn a_check_stops_at_the_word_no_reading_takes_and_lists_the_words_it_could_take() {
    assert_eq!(
        check_stop("approved_by is a non empty string"),
        Stop {
            column: 18,
            expected: words(&["boolean", "list", "non-empty", "number", "object", "string"]),
        }
    );
}

#[test]
fn a_check_that_stops_after_a_value_lists_what_can_follow_the_value() {
    assert_eq!(
        check_stop("deployed_at is at most 7 days after built_at"),
        Stop {
            column: 26,
            expected: words(&["and", "followed", "ignoring", "plus"]),
        }
    );
}

#[test]
fn a_check_that_stops_after_every_and_a_path_lists_the_phrases_and_whose() {
    assert_eq!(
        check_stop("every pull_requests has at least 2 approvers"),
        Stop {
            column: 21,
            expected: words(&[
                "contains", "does", "ends", "equals", "exists", "is", "matches", "named", "of",
                "starts", "that", "whose",
            ]),
        }
    );
}

#[test]
fn a_check_that_stops_after_a_whose_lists_what_ends_the_condition_and_the_phrases() {
    assert_eq!(
        check_stop(r#"every tests whose kind is "unit" has status equal to "passed""#),
        Stop {
            column: 34,
            expected: words(&[
                "and", "contains", "does", "ends", "equals", "exists", "followed", "ignoring",
                "is", "matches", "starts", "within",
            ]),
        }
    );
}

#[test]
fn a_check_that_ends_too_early_stops_after_its_last_word_and_names_what_reads_there() {
    assert_eq!(
        check_stop("x is at least"),
        Stop {
            column: 14,
            expected: words(&[
                "a number", "a path", "a string", "count", "days", "false", "first", "hours",
                "item", "last", "minutes", "null", "seconds", "sum", "true", "weeks",
            ]),
        }
    );
}

#[test]
fn a_word_glued_to_more_letters_is_not_taken_so_the_reading_stops_before_it() {
    assert_eq!(
        check_stop("x isnt 1"),
        Stop {
            column: 3,
            expected: words(&[
                "contains", "does", "ends", "equals", "exists", "is", "matches", "named", "plus",
                "starts",
            ]),
        }
    );
}

#[test]
fn a_reading_that_ends_before_a_sign_stops_at_the_sign() {
    assert_eq!(
        check_stop("x$z"),
        Stop {
            column: 2,
            expected: Vec::new(),
        }
    );
}

#[test]
fn the_stop_after_a_chain_of_whose_conditions_is_the_same_when_the_memo_answers() {
    let text = "every xs whose b is 1 and whose c is 2 has 3";
    let parser = Parser::probe(text);
    parser.read_check();
    let first = parser.stop();
    parser.read_check();
    assert_eq!(parser.stop(), first);
    assert_eq!(
        first,
        Stop {
            column: 40,
            expected: words(&[
                "and", "contains", "does", "ends", "equals", "exists", "followed", "ignoring",
                "is", "matches", "plus", "starts", "within",
            ]),
        }
    );
}

fn read(text: &str) -> Vec<Assertion> {
    let parser = Parser::new(text, false);
    let (check, _) = parser
        .read_check()
        .unwrap_or_else(|| panic!("{text:?} doesn't read"));
    check.assertions
}

fn one(text: &str) -> Assertion {
    let mut assertions = read(text);
    assert_eq!(assertions.len(), 1, "{text:?}");
    assertions.remove(0)
}

fn field(key: &str) -> Path {
    Path {
        position: None,
        start: Start::Field {
            key: key.to_string(),
            dot: false,
        },
        steps: Vec::new(),
    }
}

#[test]
fn a_field_in_front_of_a_list_with_whose_is_read_on_each_item_the_whose_keeps() {
    let Assertion::Quantified {
        quantifier,
        path,
        whose,
        field: Some(kept),
        ..
    } = one(r#"every status of tests whose kind is "unit" is "passed""#)
    else {
        panic!("no field in front of the list");
    };
    assert_eq!(quantifier, Quantifier::Every);
    assert_eq!(path, field("tests"));
    assert_eq!(whose.len(), 1);
    assert_eq!(whose[0].left, Left::Path(field("kind")));
    assert_eq!(kept.path, field("status"));
    assert!(kept.that.is_empty());
}

#[test]
fn a_field_in_front_of_a_list_with_no_whose_reads_as_the_dot_path() {
    assert_eq!(
        read(r#"every status of tests is "passed""#),
        read(r#"every tests.status is "passed""#)
    );
    assert_eq!(
        read(r#"some commits.sha of pull_requests.x exists"#),
        read(r#"some pull_requests.x.commits.sha exists"#)
    );
    assert_eq!(
        read(r#"every distinct .count of tests, if any, is 1"#),
        read(r#"every distinct tests.count, if any, is 1"#)
    );
}

#[test]
fn a_that_between_the_field_and_of_keeps_the_field_values() {
    let Assertion::Quantified {
        whose,
        field: Some(kept),
        ..
    } = one(r#"every status that is not "skipped" of tests whose kind is "unit" is "passed""#)
    else {
        panic!("no field in front of the list");
    };
    assert_eq!(whose.len(), 1);
    assert_eq!(kept.that.len(), 1);
    assert!(kept.that[0].that);
    assert_eq!(
        read(r#"every status that is not "skipped" and that is not "x" of tests is "passed""#),
        read(r#"every tests.status that is not "skipped" and that is not "x" is "passed""#)
    );
}
