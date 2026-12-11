mod support;

use ergo_policy_sentences::*;
use support::*;

fn none() -> Vec<String> {
    Vec::new()
}

fn one(message: &str) -> Vec<String> {
    vec![message.to_string()]
}

#[test]
fn is_not_null_is_written_exists() {
    assert_eq!(
        problems("x is not null"),
        one("\"is not null\" is written \"exists\"")
    );
    assert_eq!(problems("x is not \"a\""), none());
    assert_eq!(problems("x is null"), none());
    assert_eq!(problems("x does not equal y"), none());
}

#[test]
fn within_only_compares_numbers() {
    assert_eq!(
        problems("x is \"a\" within 2"),
        one("\"within\" only compares numbers")
    );
    assert_eq!(
        problems("x is true within 2"),
        one("\"within\" only compares numbers")
    );
    assert_eq!(
        problems("x is null within 2"),
        one("\"within\" only compares numbers")
    );
    assert_eq!(problems("x is 1 within 2"), none());
    assert_eq!(problems("x equals y within 2"), none());
}

#[test]
fn within_needs_a_number_of_zero_or_more() {
    assert_eq!(
        problems("x is 1 within -2"),
        one("\"within\" needs a number of 0 or more")
    );
    assert_eq!(
        problems("x equals y within -0.5"),
        one("\"within\" needs a number of 0 or more")
    );
    assert_eq!(
        problems("x is 1 within -1e-5"),
        one("\"within\" needs a number of 0 or more")
    );
    assert_eq!(problems("x is 1 within 0"), none());
    assert_eq!(problems("x is 1 within -0"), none());
    assert_eq!(problems("x is 1 within -0.0e5"), none());
    assert_eq!(problems("x is 1 within 0.5"), none());
}

#[test]
fn order_phrases_take_a_number() {
    for op in ["is at least", "is at most", "is more than", "is less than"] {
        for bad in ["\"a\"", "true", "false", "null"] {
            assert_eq!(
                problems(&format!("x {op} {bad}")),
                one(&format!("\"{op}\" takes a number")),
                "{op} {bad}"
            );
        }
        assert_eq!(problems(&format!("x {op} 3")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} y")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} y plus 1")), none(), "{op}");
    }
}

#[test]
fn text_phrases_take_text() {
    for op in [
        "starts with",
        "ends with",
        "is alphabetically before",
        "is alphabetically after",
    ] {
        for bad in ["1", "true", "false", "null"] {
            assert_eq!(
                problems(&format!("x {op} {bad}")),
                one(&format!("\"{op}\" takes text")),
                "{op} {bad}"
            );
        }
        assert_eq!(problems(&format!("x {op} \"a\"")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} ''")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} y")), none(), "{op}");
    }
}

#[test]
fn time_phrases_take_a_time_or_a_number() {
    for op in ["is before", "is after", "is on or after", "is on or before"] {
        let message = format!("\"{op}\" takes a time or a number");
        for bad in ["\"yesterday\"", "true", "false", "null", "\"\"", "\"2020\""] {
            assert_eq!(
                problems(&format!("x {op} {bad}")),
                one(&message),
                "{op} {bad}"
            );
        }
        for good in [
            "5",
            "-1.5",
            "\"2020-01-01\"",
            "\"2020-01-01T10:00:00Z\"",
            "'2020-01-01'",
            "y",
            "y plus 1",
        ] {
            assert_eq!(problems(&format!("x {op} {good}")), none(), "{op} {good}");
        }
    }
}

fn takes_a_time(written: &str) -> bool {
    problems(&format!("x is before \"{written}\"")).is_empty()
}

#[test]
fn a_written_date_has_years_from_1678_to_2261() {
    assert!(takes_a_time("1678-01-01"));
    assert!(takes_a_time("2261-12-31"));
    assert!(!takes_a_time("1677-12-31"));
    assert!(!takes_a_time("2262-01-01"));
    assert!(!takes_a_time("1650-01-01"));
    assert!(!takes_a_time("1600-01-01"));
    assert!(!takes_a_time("2299-01-01"));
    assert!(!takes_a_time("0999-01-01"));
}

#[test]
fn a_written_date_is_a_real_date() {
    assert!(takes_a_time("2020-02-29"));
    assert!(!takes_a_time("2021-02-29"));
    assert!(!takes_a_time("1900-02-29"));
    assert!(takes_a_time("2000-02-29"));
    assert!(takes_a_time("2020-04-30"));
    assert!(!takes_a_time("2020-04-31"));
    assert!(takes_a_time("2020-01-31"));
    assert!(!takes_a_time("2020-01-32"));
    assert!(!takes_a_time("2020-00-10"));
    assert!(!takes_a_time("2020-13-10"));
    assert!(!takes_a_time("2020-01-00"));
    assert!(!takes_a_time("2020-1-1"));
    assert!(!takes_a_time("20200101"));
    assert!(!takes_a_time("2020/01/01"));
    assert!(!takes_a_time("2020-01-01 "));
    assert!(!takes_a_time(" 2020-01-01"));
}

#[test]
fn a_written_instant_has_a_time_and_an_offset() {
    assert!(takes_a_time("2020-01-01T00:00:00Z"));
    assert!(takes_a_time("2020-01-01T23:59:59Z"));
    assert!(takes_a_time("2020-01-01T10:00:00+00:00"));
    assert!(takes_a_time("2020-01-01T10:00:00-23:59"));
    assert!(takes_a_time("2020-01-01T10:00:00.5Z"));
    assert!(takes_a_time("2020-01-01T10:00:00.123456789012Z"));
    assert!(takes_a_time("2020-02-29T10:00:00Z"));
    assert!(takes_a_time("1678-01-01T00:00:00Z"));
    assert!(takes_a_time("2261-12-31T23:59:59Z"));
}

#[test]
fn a_written_instant_that_breaks_a_bound_is_not_a_time() {
    assert!(!takes_a_time("2020-01-01T24:00:00Z"));
    assert!(!takes_a_time("2020-01-01T23:60:00Z"));
    assert!(!takes_a_time("2020-01-01T23:59:60Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00.Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00+24:00"));
    assert!(!takes_a_time("2020-01-01T10:00:00-00:60"));
    assert!(!takes_a_time("2020-01-01T10:00:00+0000"));
    assert!(!takes_a_time("2020-01-01T10:00:00"));
    assert!(!takes_a_time("2020-01-01t10:00:00Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00z"));
    assert!(!takes_a_time("2020-01-01 10:00:00Z"));
    assert!(!takes_a_time("2021-02-29T10:00:00Z"));
    assert!(!takes_a_time("1677-12-31T23:59:59Z"));
    assert!(!takes_a_time("2262-01-01T00:00:00Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00Zx"));
}

#[test]
fn a_time_is_read_from_the_decoded_string() {
    assert_eq!(
        problems("x is before \"2020-01-01\\n\""),
        one("\"is before\" takes a time or a number")
    );
    assert_eq!(problems("x is before \"\\u0032020-01-01\""), none());
}

#[test]
fn an_out_of_range_number_is_exempt_from_the_takes_rules() {
    assert_eq!(
        problems("x is at least 1e999"),
        one("number out of range: 1e999")
    );
    assert_eq!(
        problems("x is before 1e999"),
        one("number out of range: 1e999")
    );
    assert_eq!(
        problems("x is at most -1e999"),
        one("number out of range: -1e999")
    );
}

#[test]
fn between_is_min_above_max_compared_on_the_digits() {
    assert_eq!(problems("x is between 2 and 1"), one("min above max"));
    assert_eq!(problems("x is between 1 and 2"), none());
    assert_eq!(problems("x is between 1 and 1"), none());
    assert_eq!(problems("x is between 1.0 and 1"), none());
    assert_eq!(problems("x is between 1e2 and 99"), one("min above max"));
    assert_eq!(problems("x is between 100 and 1e2"), none());
    assert_eq!(problems("x is between -1 and -2"), one("min above max"));
    assert_eq!(problems("x is between -2 and -1"), none());
    assert_eq!(problems("x is between -0 and 0"), none());
    assert_eq!(
        problems("x is between 0.5 and 0.499999999999999"),
        one("min above max")
    );
    assert_eq!(
        problems("x is between 123456789012346 and 123456789012345"),
        one("min above max")
    );
    assert_eq!(
        problems("x is between 123456789012345 and 123456789012346"),
        none()
    );
    assert_eq!(problems("x is between 1e-5 and 1e-6"), one("min above max"));
    assert_eq!(problems("x is between -1e5 and 1e-6"), none());
}

#[test]
fn a_number_with_more_than_15_significant_digits_is_written_wrong() {
    for written in [
        "1234567890.1209567890",
        "1234567890123456",
        "12345678901234567890",
        "1234567890123456000000",
        "-0.1234567890123456",
        "1.7976931348623157e308",
        "2.2250738585072014e-308",
    ] {
        assert_eq!(
            problems(&format!("x is {written}")),
            one(&format!(
                "number with more than 15 significant digits: {written}"
            )),
            "{written}"
        );
    }
    for written in [
        "123456789012345",
        "1.50000000000000000000",
        "1e20",
        "0.000000000000000000001",
        "123456789012345000",
    ] {
        assert_eq!(problems(&format!("x is {written}")), none(), "{written}");
    }
    assert_eq!(
        problems("x is at least 1.2345678901234567e400"),
        one("number out of range: 1.2345678901234567e400")
    );
}

#[test]
fn a_number_outside_what_a_float_holds_is_out_of_range() {
    for written in [
        "1e309",
        "1e999",
        "-1e999",
        "1e-999",
        "1.7976931348623158e308",
        "2.2250738585072013e-308",
        "1e99999999999999999999",
    ] {
        assert_eq!(
            problems(&format!("x is {written}")),
            one(&format!("number out of range: {written}")),
            "{written}"
        );
    }
    for written in [
        "1.79769313486231e308",
        "2.22507385850721e-308",
        "1e308",
        "1e-307",
        "0e999",
        "0.000e5",
        "0",
        "-0",
        "1e0",
    ] {
        assert_eq!(problems(&format!("x is {written}")), none(), "{written}");
    }
}

#[test]
fn an_out_of_range_number_is_found_in_every_place_a_number_is_read() {
    let message = one("number out of range: 1e999");
    assert_eq!(problems("x is one of 1, 1e999"), message);
    assert_eq!(problems("x equals y plus 1e999"), message);
    assert_eq!(problems("x is between 1 and 1e999"), message);
    assert_eq!(problems("x is 1 within 1e999"), message);
    assert_eq!(problems("x contains 1e999"), message);
    assert_eq!(problems("every items whose k is 1e999 exists"), message);
    assert_eq!(problems("count of items whose k is 1e999 is 1"), message);
}

#[test]
fn a_pattern_that_re2_rejects_is_invalid() {
    assert_eq!(problems("x matches \"(\""), one("invalid pattern \"(\""));
    assert_eq!(
        problems("x does not match \"[a\""),
        one("invalid pattern \"[a\"")
    );
    assert_eq!(
        problems("x matches \"a\", \"(\""),
        one("invalid pattern \"(\"")
    );
    assert_eq!(problems("x matches \"^a.*\""), none());
    assert_eq!(problems("x does not match \"\""), none());
}

#[test]
fn a_pattern_that_is_not_text_is_invalid() {
    assert_eq!(problems("x matches 1"), one("invalid pattern 1"));
    assert_eq!(problems("x matches 1.50"), one("invalid pattern 1.5"));
    assert_eq!(problems("x matches true"), one("invalid pattern true"));
    assert_eq!(problems("x matches false"), one("invalid pattern false"));
    assert_eq!(problems("x matches null"), one("invalid pattern null"));
}

#[test]
fn a_pattern_in_a_path_is_not_checked() {
    assert_eq!(problems("x matches $params.p"), none());
    assert_eq!(problems("x matches p"), none());
}

#[test]
fn an_invalid_pattern_is_named_as_written_in_json() {
    assert_eq!(
        problems("x matches \"(\\\\\""),
        one("invalid pattern \"(\\\\\"")
    );
    assert_eq!(
        problems("x matches \"\\\\q\""),
        one("invalid pattern \"\\\\q\"")
    );
}

#[test]
fn contains_after_every_or_some_checks_each_item_of_the_last_list() {
    for op in [
        "contains",
        "does not contain",
        "contains all of",
        "contains none of",
    ] {
        let message = format!(
            "\"{op}\" after \"every\" or \"some\" would check each item of the last list, not the list: put the walk on a for line"
        );
        assert_eq!(
            problems(&format!("every items {op} 1")),
            one(&message),
            "{op}"
        );
        assert_eq!(
            problems(&format!("some items {op} 1")),
            one(&message),
            "{op}"
        );
        assert_eq!(problems(&format!("items {op} 1")), none(), "{op}");
    }
    assert_eq!(problems("every items matches \"a\""), none());
    assert_eq!(problems("every items is empty"), none());
}

#[test]
fn if_any_cannot_go_with_some() {
    assert_eq!(
        problems("some items, if any, exists"),
        one("\"if any\" can't go with \"some\"")
    );
    assert_eq!(problems("every items, if any, exists"), none());
    assert_eq!(problems("some items exists"), none());
    assert_eq!(
        for_problems(&for_line("some items, if any, as i"), &[]),
        one("\"if any\" can't go with \"some\"")
    );
    assert_eq!(
        for_problems(&for_line("every items, if any, as i"), &[]),
        none()
    );
    assert_eq!(
        from_problems(&from("x whose some y, if any, exists")),
        one("\"if any\" can't go with \"some\"")
    );
    assert_eq!(
        from_problems(&from("x whose every y, if any, exists")),
        none()
    );
}

#[test]
fn a_list_position_is_at_most_9007199254740991() {
    let message = one("9007199254740992 can't be a list position");
    assert_eq!(problems("item 9007199254740992 of x exists"), message);
    assert_eq!(problems("x[9007199254740992] exists"), message);
    assert_eq!(problems("x.y[9007199254740992].z exists"), message);
    assert_eq!(problems("x equals y[9007199254740992]"), message);
    assert_eq!(problems("item 9007199254740991 of x exists"), none());
    assert_eq!(problems("x[9007199254740991] exists"), none());
    assert_eq!(problems("x[0] exists"), none());
    assert_eq!(
        for_problems(&for_line("item 9007199254740992 of items as t"), &[]),
        message
    );
    assert_eq!(
        from_problems(&from("x whose y[9007199254740993] exists")),
        one("9007199254740993 can't be a list position")
    );
}

#[test]
fn a_word_of_the_grammar_is_not_a_first_key_in_a_tree() {
    let tree = Check {
        assertions: vec![Assertion::Plain {
            path: key("empty"),
            phrase: Phrase::Exists { not: false },
        }],
    };
    assert_eq!(
        check_problems(&tree, &[]),
        one("\"empty\" is a word of the grammar: write \".empty\"")
    );
    let dotted_tree = Check {
        assertions: vec![Assertion::Plain {
            path: dotted("empty"),
            phrase: Phrase::Exists { not: false },
        }],
    };
    assert_eq!(check_problems(&dotted_tree, &[]), none());
}

#[test]
fn a_word_after_named_by_cannot_be_an_alias() {
    assert_eq!(
        problems("x named by empty exists"),
        one("empty can't be an alias")
    );
    assert_eq!(
        problems("x named by params exists"),
        one("params can't be an alias")
    );
    assert_eq!(
        problems("x named by input exists"),
        one("input can't be an alias")
    );
    assert_eq!(problems("x[of] exists"), one("of can't be an alias"));
    assert_eq!(problems("x named by k exists"), none());
    assert_eq!(problems("x named by $params.empty exists"), none());
}

#[test]
fn it_can_name_a_key_because_it_is_an_ordinary_field() {
    assert_eq!(problems("x named by it exists"), none());
    assert_eq!(problems("x[it] exists"), none());
    assert_eq!(problems("x named by itx exists"), none());
}

#[test]
fn an_alias_of_a_for_item_cannot_be_a_word() {
    for word in ["empty", "params", "input", "every"] {
        assert_eq!(
            for_problems(&for_line(&format!("every items as {word}")), &[]),
            one(&format!("{word} can't be an alias")),
            "{word}"
        );
    }
    assert_eq!(
        for_problems(&for_line("every items as item_1"), &[]),
        none()
    );
}

#[test]
fn an_alias_of_a_for_item_can_be_called_it() {
    assert_eq!(for_problems(&for_line("every items as it"), &[]), none());
}

#[test]
fn an_alias_given_twice_is_reported() {
    assert_eq!(
        for_problems(&for_line("every items as i, some other as i"), &[]),
        one("i is given twice")
    );
    assert_eq!(
        for_problems(&for_line("every items as i, some other as j"), &[]),
        none()
    );
}

#[test]
fn it_is_an_ordinary_field_everywhere_in_a_check() {
    for line in [
        "it is empty",
        "every it is 1",
        "some it is 1",
        "count of it is 1",
        "sum of it is 1",
        "count of it plus 1 is 1",
        "first of it is 1",
        "every item 2 of it is 1",
        "it is 1 and it is 2",
        "it.name is 1",
        "x equals it",
        "x equals it plus 1",
        "x is one of it",
        "every items whose it is 1 is empty",
        "every items whose count of it is 1 is empty",
        "days elapsed from it to y is 1",
        "it plus 1 is 1",
        "x contains it",
    ] {
        match parse_check(line) {
            Ok(read) => assert_eq!(check_problems(&read, &[]), none(), "{line}"),
            Err(_) => panic!("{line} should parse"),
        }
    }
}

#[test]
fn it_in_a_for_line_is_an_ordinary_field() {
    assert_eq!(for_problems(&for_line("every it as i"), &[]), none());
    assert_eq!(
        for_problems(&for_line("last of items sorted by it as i"), &[]),
        none()
    );
    assert_eq!(
        for_problems(&for_line("every items whose it is 1 as i"), &[]),
        none()
    );
}

#[test]
fn it_in_a_from_line_is_an_ordinary_field() {
    for line in [
        "x whose it is 1",
        "x whose some it is 1",
        "x whose count of it is 1",
        "x whose first of it exists",
        "x whose y equals it",
        "x whose days elapsed from it to y is 1",
    ] {
        assert_eq!(from_problems(&from(line)), none(), "{line}");
    }
}

#[test]
fn a_count_cannot_take_a_phrase_that_is_not_a_comparison() {
    assert_eq!(
        check_failure("count of items exists"),
        one("\"exists\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        check_failure("sum of items.p is empty"),
        one("\"is empty\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        check_failure("1 plus y matches \"a\""),
        one("\"matches\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        failure("x whose count of y exists"),
        one("\"exists\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    for ok in [
        "is 1",
        "is not 1",
        "is at least 1",
        "is at most 1",
        "is more than 1",
        "is less than 1",
        "is between 1 and 2",
    ] {
        assert_eq!(problems(&format!("count of items {ok}")), none(), "{ok}");
    }
}

#[test]
fn a_number_cannot_start_a_sentence() {
    assert_eq!(
        check_failure("5 is 1"),
        one("a number can't start a sentence")
    );
    assert_eq!(problems("5 plus y is 1"), none());
    assert_eq!(
        check_failure("1e999 is 1"),
        one("number out of range: 1e999")
    );
}

#[test]
fn a_walk_compared_with_itself_names_the_path() {
    assert_eq!(problems("x equals x"), one("x is compared with itself"));
    assert_eq!(
        problems("x.y is not x.y"),
        one("x.y is compared with itself")
    );
    assert_eq!(
        problems("x is at least x"),
        one("x is compared with itself")
    );
    assert_eq!(
        problems("x starts with x"),
        one("x is compared with itself")
    );
    assert_eq!(problems("x is before x"), one("x is compared with itself"));
    assert_eq!(
        problems("x is alphabetically after x"),
        one("x is compared with itself")
    );
    assert_eq!(problems("x equals .x"), one("x is compared with itself"));
    assert_eq!(
        problems("x[1] equals item 2 of x"),
        one("item 2 of x is compared with itself")
    );
    assert_eq!(problems("x equals y"), none());
    assert_eq!(problems("x equals x plus 1"), none());
    assert_eq!(problems("x contains x"), none());
    assert_eq!(problems("x is one of x"), none());
    assert_eq!(problems("x.y equals x"), none());
    assert_eq!(
        problems("$params.x equals $params.x"),
        one("$params.x is compared with itself")
    );
    assert_eq!(problems("$params.x equals $input.x"), none());
}

#[test]
fn an_alias_and_the_field_with_its_name_are_different_paths() {
    assert_eq!(
        problems_with("pr equals pr", &["pr"]),
        one("pr is compared with itself")
    );
    assert_eq!(problems_with("pr equals .pr", &["pr"]), none());
    assert_eq!(problems_with(".pr equals pr", &["pr"]), none());
    assert_eq!(
        problems_with(".pr equals .pr", &["pr"]),
        one(".pr is compared with itself")
    );
    assert_eq!(
        problems_with("pr equals .pr", &[]),
        one("pr is compared with itself")
    );
    assert_eq!(
        problems_with("pr.q equals pr.q", &["pr"]),
        one("pr.q is compared with itself")
    );
}

#[test]
fn after_every_or_some_a_field_on_the_right_is_the_subjects_so_it_is_not_compared_with_itself() {
    assert_eq!(problems("every items.x equals x"), none());
    assert_eq!(problems("some items.x.y equals x.y"), none());
    assert_eq!(problems("every items.x.y equals y"), none());
    assert_eq!(problems("every items.x is at least x"), none());
    assert_eq!(problems("every x equals x"), none());
    assert_eq!(problems("every x.y equals x"), none());
    assert_eq!(problems("every items.x equals y"), none());
    assert_eq!(problems("every items.x equals x plus 1"), none());
    assert_eq!(
        problems("every items.x contains x"),
        one(
            "\"contains\" after \"every\" or \"some\" would check each item of the last list, not the list: put the walk on a for line"
        )
    );
    assert_eq!(problems("every items.x equals $params.x"), none());
    assert_eq!(problems_with("every items.pr equals pr", &["pr"]), none());
    assert_eq!(problems_with("every items.pr equals .pr", &["pr"]), none());
}

#[test]
fn in_a_whose_the_left_is_the_item_and_the_right_is_the_subject() {
    let message = |path: &str| {
        one(&format!(
            "{path} is compared with itself, because in a \"whose\" it's read from the item: to read the subject's {path}, write \"\u{1}.{path}\""
        ))
    };
    assert_eq!(
        problems("every items whose x equals x is empty"),
        message("x")
    );
    assert_eq!(
        problems("every items whose x equals .x is empty"),
        message("x")
    );
    assert_eq!(
        problems("every items whose x.y equals x.y is empty"),
        message("x.y")
    );
    assert_eq!(problems("every items whose x equals y is empty"), none());
    assert_eq!(problems("every items whose x contains x is empty"), none());
    assert_eq!(
        problems_with("every items whose pr equals pr is empty", &["pr"]),
        none()
    );
    assert_eq!(
        problems_with("every items whose pr equals .pr is empty", &["pr"]),
        message("pr")
    );
    assert_eq!(
        problems_with("every items whose .pr equals pr is empty", &["pr"]),
        none()
    );
}

#[test]
fn the_subjects_path_to_write_escapes_line_separators_and_next_line() {
    for (ch, escaped) in [
        ('\u{2028}', "\\u2028"),
        ('\u{2029}', "\\u2029"),
        ('\u{85}', "\\u0085"),
    ] {
        let path = format!("x.\"a{ch}b\"");
        let example = format!("\"\u{1}.x.\\\"a{escaped}b\\\"\"");
        assert_eq!(
            problems(&format!("every items whose {path} equals {path} is empty")),
            one(&format!(
                "{path} is compared with itself, because in a \"whose\" it's read from the item: to read the subject's {path}, write {example}"
            ))
        );
        assert_eq!(
            problems(&format!("sum of xs.v that is at least {path} is 3")),
            one(&format!(
                "that {path}: \"sum of\" adds up numbers, which have no fields, so {path} can't be read from one: to read the subject's {path}, write {example}"
            ))
        );
    }
}

#[test]
fn a_count_with_a_whose_that_compares_a_field_with_itself_says_to_write_the_subjects_name() {
    assert_eq!(
        problems("count of items whose x equals x is 1"),
        one(
            "x is compared with itself, because in a \"whose\" it's read from the item: to read the subject's x, write \"\u{1}.x\""
        )
    );
    assert_eq!(problems("count of items whose x equals y is 1"), none());
}

#[test]
fn a_sum_whose_whose_reads_a_name_against_the_focus_names_the_first_one() {
    let message = |name: &str| {
        one(&format!(
            "whose {name}: \"sum of\" adds up numbers, which have no fields: to keep numbers by their value, write \"that\" instead of \"whose\""
        ))
    };
    assert_eq!(problems("sum of xs.v whose k is 1 is 3"), message("k"));
    assert_eq!(problems("sum of xs whose k is 1 is 3"), message("k"));
    assert_eq!(
        problems("sum of xs.v whose $params.k is lo is 3"),
        message("lo")
    );
    assert_eq!(
        problems("sum of xs.v whose count of ys is 1 is 3"),
        message("ys")
    );
    assert_eq!(
        problems("sum of xs.v whose $params.k is in ls is 3"),
        message("ls")
    );
    assert_eq!(problems("sum of xs.v that is 1 is 3"), none());
    assert_eq!(
        problems("sum of xs.v that is at least lo is 3"),
        one(
            "that lo: \"sum of\" adds up numbers, which have no fields, so lo can't be read from one: to read the subject's lo, write \"\u{1}.lo\""
        )
    );
    assert_eq!(
        problems("sum of xs.v that is at least $params.lo is 3"),
        none()
    );
    assert_eq!(problems("sum of xs.v whose $params.k is 1 is 3"), none());
    assert_eq!(
        problems_with("sum of xs.v whose $params.k is pr is 3", &["pr"]),
        none()
    );
    assert_eq!(
        problems_with("sum of xs.v whose $params.k is .pr is 3", &["pr"]),
        message("pr")
    );
    assert_eq!(problems("count of xs whose k is 1 is 3"), none());
}

#[test]
fn a_sum_of_a_field_in_front_of_a_list_is_written_wrong_as_the_dot_path_when_its_that_reads_a_name_against_the_number()
 {
    for (field, dotted) in [
        (
            "sum of m that is not n of tests whose kind is \"unit\" is 1",
            "sum of tests.m that is not n is 1",
        ),
        (
            "sum of m that is not n named by key of tests whose kind is \"unit\" is 1",
            "sum of tests.m that is not n named by key is 1",
        ),
        (
            "sum of distinct m that is at least lo of tests whose kind is \"unit\" is 1",
            "sum of distinct tests.m that is at least lo is 1",
        ),
    ] {
        assert_ne!(problems(dotted), none(), "{dotted}");
        assert_eq!(problems(field), problems(dotted), "{field}");
    }
    for fine in [
        "sum of m that is not 2 of tests whose kind is \"unit\" is 1",
        "sum of m that is at least $params.lo of tests whose kind is \"unit\" is 1",
        "sum of m of tests whose kind is k is 1",
        "count of m that is not n of tests whose kind is \"unit\" is 1",
    ] {
        assert_eq!(problems(fine), none(), "{fine}");
    }
    assert_eq!(
        problems_with(
            "sum of m that is not t.n of tests whose kind is \"unit\" is 1",
            &["t"]
        ),
        none()
    );
}

#[test]
fn a_for_item_whose_is_compared_with_the_aliases_before_it() {
    let message = one(
        "x is compared with itself, because in a \"whose\" it's read from the item: to read the subject's x, write \"\u{1}.x\"",
    );
    assert_eq!(
        for_problems(&for_line("every items whose x equals x as i"), &[]),
        message
    );
    assert_eq!(
        for_problems(
            &for_line("every items as pr, every other whose pr equals pr as j"),
            &[]
        ),
        none()
    );
    assert_eq!(
        for_problems(
            &for_line("every items as pr, every other whose pr equals .pr as j"),
            &[]
        ),
        one(
            "pr is compared with itself, because in a \"whose\" it's read from the item: to read the subject's pr, write \"\u{1}.pr\""
        )
    );
    assert_eq!(
        for_problems(&for_line("every items whose pr equals pr as j"), &["pr"]),
        none()
    );
}

#[test]
fn sorted_by_reads_a_field_of_each_item() {
    let message = one("\"sorted by\" reads a field of each item");
    assert_eq!(
        for_failure("last of items sorted by $params.x as l"),
        message
    );
    assert_eq!(
        for_failure("last of items sorted by $input.x as l"),
        message
    );
    assert_eq!(
        for_failure("last of items sorted by first of x as l"),
        message
    );
    assert_eq!(
        for_problems(&for_line("last of items sorted by created as l"), &[]),
        none()
    );
}

#[test]
fn sorted_by_does_not_read_an_alias_without_a_dot() {
    assert_eq!(
        for_problems(&for_line("last of items sorted by l as l"), &[]),
        one("\"sorted by\" reads a field of the item, not l: write \".l\"")
    );
    assert_eq!(
        for_problems(
            &for_line("every items as i, last of other sorted by i.x as l"),
            &[]
        ),
        one("\"sorted by\" reads a field of the item, not i: write \".i\"")
    );
    assert_eq!(
        for_problems(&for_line("last of items sorted by .l as l"), &[]),
        none()
    );
    assert_eq!(
        for_problems(&for_line("last of items sorted by m as l"), &[]),
        none()
    );
}

#[test]
fn a_for_item_without_every_some_or_a_position_is_reported() {
    assert_eq!(
        for_failure("items as i"),
        vec!["an item starts with \"every\", \"some\" or a position, like \"last of\""]
    );
    assert_eq!(
        for_failure("every items as i, other as j"),
        vec!["an item starts with \"every\", \"some\" or a position, like \"last of\""]
    );
}

#[test]
fn sorted_by_after_every_or_some_is_reported() {
    assert_eq!(
        for_failure("every items sorted by k as i"),
        vec![
            "\"sorted by\" goes after a position, like \"last of\", not after \"every\" or \"some\""
        ]
    );
}

#[test]
fn if_any_after_a_position_is_reported() {
    assert_eq!(
        for_failure("last of items, if any, as i"),
        vec!["\"if any\" can't go with a position"]
    );
}

#[test]
fn a_whose_after_a_plain_path_is_reported() {
    let message = "a \"whose\" goes after \"every\", \"some\", \"count of\" or \"sum of\"";
    assert_eq!(check_failure("items whose k is 1 is empty"), vec![message]);
    assert_eq!(check_failure("y plus 1 whose k is 1 is 3"), vec![message]);
    assert_eq!(
        check_failure("days elapsed from a1 to b1 whose k is 1 is 3"),
        vec![message]
    );
}

#[test]
fn problems_are_sorted_and_listed_once() {
    let found = problems("x is not null and y is not null and z starts with 1");
    let mut sorted = found.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(found, sorted);
    assert_eq!(found.len(), 2);
}

#[test]
fn a_problem_in_a_whose_is_found() {
    assert_eq!(
        problems("every items whose k matches \"(\" is empty"),
        one("invalid pattern \"(\"")
    );
    assert_eq!(
        problems("count of items whose k is between 2 and 1 is 1"),
        one("min above max")
    );
}

#[test]
fn from_lines_report_the_same_rules() {
    assert_eq!(
        from_problems(&from("x whose y is between 2 and 1")),
        one("min above max")
    );
    assert_eq!(
        from_problems(&from("x whose y matches \"(\"")),
        one("invalid pattern \"(\"")
    );
    assert_eq!(
        from_problems(&from("x whose y is not null")),
        one("\"is not null\" is written \"exists\"")
    );
    assert_eq!(from_problems(&from("x whose y is 1")), none());
}

#[test]
fn a_parse_failure_lists_the_tree_problems_of_the_lenient_reading_too() {
    assert_eq!(
        check_failure("empty matches \"(\" and y is not null"),
        vec![
            "\"empty\" is a word of the grammar: write \".empty\"",
            "\"is not null\" is written \"exists\"",
            "invalid pattern \"(\"",
        ]
    );
    assert_eq!(
        failure("empty whose y is between 2 and 1"),
        vec![
            "\"empty\" is a word of the grammar: write \".empty\"",
            "min above max"
        ]
    );
}

#[test]
fn a_quoted_first_key_is_not_a_bare_word_of_the_grammar() {
    assert_eq!(problems("\"every\" is 1"), none());
    assert_eq!(problems("\"and\".x is 1"), none());
    assert_eq!(
        print_check(&parse_check("\"every\" is 1").unwrap(), &[]),
        ".every is 1"
    );
    assert_eq!(
        from_problems(&parse_from("\"every\".y").unwrap()),
        Vec::<String>::new()
    );
}

#[test]
fn compared_with_itself_is_only_named_when_nothing_else_is_wrong() {
    assert_eq!(
        problems("x is at least x and y is between 5 and 1"),
        one("min above max")
    );
    assert_eq!(
        problems("x equals x and y is not null"),
        one("\"is not null\" is written \"exists\"")
    );
    assert_eq!(
        problems("x equals x and y matches \"(\""),
        one("invalid pattern \"(\"")
    );
    assert_eq!(problems("x equals x"), one("x is compared with itself"));
    assert_eq!(
        for_problems(
            &parse_for("some conditions whose type equals type as every").unwrap(),
            &[]
        ),
        vec!["every can't be an alias".to_string()]
    );
}

#[test]
fn a_comparison_with_itself_is_listed_next_to_an_unknown_name_and_next_to_no_other_problem() {
    assert_eq!(
        problems("x is x and y is $foo"),
        vec![
            "unknown name $foo".to_string(),
            "x is compared with itself".to_string()
        ]
    );
    assert_eq!(
        problems("$foo is $foo"),
        vec![
            "$foo is compared with itself".to_string(),
            "unknown name $foo".to_string()
        ]
    );
    assert_eq!(
        problems("x is x and x is not null and y is $foo"),
        vec![
            "\"is not null\" is written \"exists\"".to_string(),
            "unknown name $foo".to_string()
        ]
    );
}

#[test]
fn followed_by_takes_text_and_goes_where_text_goes() {
    assert_eq!(problems("x is \"a\" followed by y"), none());
    assert_eq!(problems("x starts with y followed by \"a\""), none());
    assert_eq!(
        problems("x is \"a\" followed by 1"),
        one("\"followed by\" takes text")
    );
    assert_eq!(
        problems("x is null followed by y"),
        one("\"followed by\" takes text")
    );
    assert_eq!(
        problems("x is at least \"a\" followed by y"),
        one("\"is at least\" can't take \"followed by\"")
    );
    assert_eq!(
        problems("x is before \"a\" followed by y"),
        one("\"is before\" can't take \"followed by\"")
    );
    assert_eq!(
        problems("x is \"a\" followed by y within 1"),
        one("\"within\" can't take \"followed by\"")
    );
    assert_eq!(
        problems("count of xs is \"a\" followed by y"),
        one("\"followed by\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        problems("x is y plus 1 followed by \"a\""),
        one("\"followed by\" can't take a \"count of\", a \"sum of\" or a \"plus\"")
    );
}

#[test]
fn ignoring_words_go_after_is_and_is_one_of() {
    for line in [
        "x is \"a\" ignoring case",
        "x is not \"a\" ignoring surrounding spaces",
        "x equals y ignoring case and surrounding spaces",
        "x does not equal y ignoring case",
        "x is \"a\" followed by y ignoring case",
        "x is one of \"a\", \"b\" ignoring case",
        "x is in \"a\", \"b\" ignoring case",
        "every xs is \"a\" ignoring case",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn ignoring_words_after_a_list_read_from_a_path_are_read() {
    for line in [
        "x is in $params.l ignoring case",
        "x is one of $params.l ignoring case",
        "x is in ys ignoring surrounding spaces",
        "x is one of $input.ys ignoring case and surrounding spaces",
        "x is not in $params.l ignoring case",
        "x is not one of ys ignoring case",
        "x is in $input[0] ignoring case",
        "x is in .ys ignoring case",
        "x is in it ignoring case",
        "x is in $params[k] ignoring case",
        "every xs.v is in $params.l ignoring case",
        "some xs.v is not in ys ignoring case",
        "count of xs whose v is in ys ignoring case is 1",
        "every xs whose v is in ys ignoring case, if any, exists",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        for_problems(
            &for_line("every xs whose v is not in $params.l ignoring case as x"),
            &[]
        ),
        none()
    );
    assert_eq!(
        problems("x is in ys ignoring surrounding spaces and case"),
        one(
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
        )
    );
}

#[test]
fn ignoring_words_after_a_list_from_a_path_of_more_than_one_step_are_written_wrong_for_now() {
    for (line, problem) in [
        (
            "x is in pl.name ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in xs[0] ignoring surrounding spaces",
            "\"is in\" can't take \"ignoring surrounding spaces\" yet",
        ),
        (
            "x is in item 2 of xs ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in first of xs ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in $input.cs named by k ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in $input.cs.name ignoring case and surrounding spaces",
            "\"is in\" can't take \"ignoring case and surrounding spaces\" yet",
        ),
        (
            "x is one of $params.cs.name ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is not in $input.cs[0] ignoring case",
            "\"is not in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is not one of it.x ignoring case",
            "\"is not in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in $params[k].l ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "count of xs whose v is in thing.ys ignoring case is 1",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "every xs.v is in .a.b ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
    ] {
        assert_eq!(problems(line), one(problem), "{line}");
    }
    assert_eq!(
        for_problems(
            &for_line("every xs whose v is not in $params.a.l ignoring case as x"),
            &[]
        ),
        one("\"is not in\" can't take \"ignoring case\" yet")
    );
    assert_eq!(
        problems("x is in ps.b ignoring surrounding spaces and case"),
        vec![
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
                .to_string(),
            "\"is in\" can't take \"ignoring surrounding spaces and case\" yet".to_string(),
        ]
    );
}

#[test]
fn ignoring_words_in_the_wrong_order_are_written_wrong() {
    assert_eq!(
        problems("x is \"a\" ignoring surrounding spaces and case"),
        one(
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
        )
    );
}

#[test]
fn other_phrases_cant_take_ignoring_words() {
    for (line, op) in [
        ("x is at least 3 ignoring case", "is at least"),
        ("x is before \"2020-01-01\" ignoring case", "is before"),
        ("x is between 1 and 2 ignoring case", "is between"),
        ("x matches \"a\" ignoring case", "matches"),
        ("x is empty ignoring case", "is empty"),
        ("x exists ignoring case", "exists"),
        ("x is a string ignoring case", "is a"),
        (
            "x is a non-empty string ignoring case",
            "is a non-empty string",
        ),
    ] {
        assert_eq!(
            problems(line),
            one(&format!("\"{op}\" can't take \"ignoring case\"")),
            "{line}"
        );
    }
    assert_eq!(
        problems("x is 1 within 2 ignoring surrounding spaces"),
        one("\"within\" can't take \"ignoring surrounding spaces\"")
    );
}

#[test]
fn ignoring_words_take_text() {
    for line in [
        "x is 1 ignoring case",
        "x is null ignoring case",
        "x is not true ignoring case",
        "x is one of \"a\", 1 ignoring case",
        "x is one of \"a\", null ignoring case",
    ] {
        assert!(
            problems(line).contains(&"\"ignoring case\" takes text".to_string()),
            "{line}"
        );
    }
    assert_eq!(
        problems("x is y plus 1 ignoring case"),
        one("\"ignoring case\" can't take a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        problems("count of xs is \"a\" ignoring case"),
        one("\"ignoring case\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        problems("x is y ignoring case and y is 1 ignoring surrounding spaces"),
        one("\"ignoring surrounding spaces\" takes text")
    );
}

#[test]
fn ignoring_is_a_word_of_the_grammar() {
    assert_eq!(
        check_failure("ignoring is 1"),
        one("\"ignoring\" is a word of the grammar: write \".ignoring\"")
    );
    assert_eq!(problems(".ignoring is 1"), none());
}

#[test]
fn a_field_compared_with_itself_ignoring_case_is_written_wrong() {
    assert_eq!(
        problems("x equals x ignoring case"),
        one("x is compared with itself")
    );
}

const THAT_OF: &str = "a \"that\" in front of the list can't have \"of\" on its right side: put the list on a for line";

#[test]
fn a_that_in_front_of_the_list_with_of_on_its_right_side_is_written_wrong() {
    for line in [
        r#"every status that is first of build.allowed of tests whose kind is "unit" is "passed""#,
        r#"every status that is in last of $params.lists of tests whose kind is "unit" is "passed""#,
        r#"some n that is at least count of xs of tests whose kind is "unit" exists"#,
        r#"count of n that is not sum of member of m of tests whose kind is "unit" is 1"#,
        r#"every status that is first of build.allowed of tests is "passed""#,
        r#"every n that is item 2 of ys followed by "a" of tests is "a""#,
    ] {
        assert_eq!(problems(line), one(THAT_OF), "{line:?}");
    }
    for line in [
        r#"every status that is not "skipped" of tests whose kind is "unit" is "passed""#,
        r#"every status that is one of "a", "b" of tests whose kind is "unit" is "passed""#,
        r#"every status of tests whose kind is first of build.kinds is "passed""#,
    ] {
        assert_eq!(problems(line), none(), "{line:?}");
    }
}

const PICK_PLACE: &str =
    r#"a pick goes on a for line, like "for: first of items whose ok is true as x""#;

#[test]
fn a_pick_in_front_of_a_field_says_an_unknown_name_too() {
    assert_eq!(
        problems(r#"first of status of tests whose kind is $nope is "passed""#),
        vec![PICK_PLACE.to_string(), "unknown name $nope".to_string()]
    );
}

#[test]
fn a_pick_in_front_of_a_field_of_a_list_with_a_whose_is_written_wrong() {
    for line in [
        r#"first of status of tests whose kind is "unit" is "passed""#,
        r#"last of status of tests whose kind is "unit" is "passed""#,
        r#"item 2 of status of tests whose kind is "unit" is "passed""#,
        r#"item 2 from last of status of tests whose kind is "unit" is "passed""#,
        r#"first of status that is "passed" of tests whose kind is "unit" is "passed""#,
        r#"first of status of tests whose kind is "unit" and whose cost is at least 1 is "passed""#,
        r#"last of detail.status of tests whose kind is "unit" is "passed""#,
        r#"last of "status" of tests whose kind is "unit" is "passed""#,
    ] {
        assert_eq!(problems(line), one(PICK_PLACE), "{line:?}");
    }
}

#[test]
fn a_pick_beside_no_whose_no_field_or_item_0_keeps_its_old_reading() {
    assert_eq!(
        check_failure(r#"first of status of tests is "passed""#),
        one("doesn't parse")
    );
    assert_eq!(
        check_failure(r#"first of tests whose kind is "unit" exists"#),
        one("a \"whose\" goes after \"every\", \"some\", \"count of\" or \"sum of\"")
    );
    assert_eq!(problems(r#"first of tests.status is "passed""#), none());
    for line in [
        r#"first of status of tests whose kind is "unit" is "passed" and every y is 1"#,
        r#"every y is 1 and last of status of tests whose kind is "unit" is "passed""#,
    ] {
        assert_eq!(check_failure(line), one("doesn't parse"), "{line:?}");
    }
    assert_eq!(
        check_failure(r#"item 0 of status of tests whose kind is "unit" is "passed""#),
        one("doesn't parse")
    );
    assert_eq!(
        check_failure(r#"first of status of tests whose kind is "unit" is"#),
        one("doesn't parse")
    );
}

#[test]
fn a_field_in_front_of_a_list_named_like_a_word_of_the_grammar_is_written_wrong() {
    assert_eq!(
        check_failure(r#"sum of seconds of tests whose kind is "unit" is at most 15"#),
        one("\"seconds\" is a word of the grammar: write \".seconds\"")
    );
}

#[test]
fn a_sum_of_a_field_of_the_items_a_whose_keeps_reads_the_whose_on_the_items_not_on_the_numbers() {
    assert_eq!(
        problems(r#"sum of cost of tests whose kind is "unit" is at most 15"#),
        none()
    );
}
