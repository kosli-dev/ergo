mod support;

use ergo_policy_sentences::*;
use support::*;

fn when(line: &str) -> WhenLine {
    match parse_when(line) {
        Ok(read) => read,
        Err(errors) => panic!("{line:?} did not parse: {errors:?}"),
    }
}

fn when_failure(line: &str) -> Vec<String> {
    match parse_when(line) {
        Ok(read) => panic!("{line:?} parsed as {read:?}"),
        Err(errors) => errors.into_iter().map(|e| e.message).collect(),
    }
}

fn d(name: &str) -> Path {
    with_steps(key("d"), vec![dot(name)])
}

#[test]
fn every_path_becomes_a_path_changes_every_item_to_the_value_read() {
    assert_eq!(
        when("every d.approvers becomes d.author"),
        WhenLine::Becomes {
            choices: Some(Choices::Every),
            member: false,
            path: d("approvers"),
            value: WhenValue::Path(d("author")),
        }
    );
}

#[test]
fn one_of_path_becomes_a_value_changes_one_item_at_a_time() {
    assert_eq!(
        when("one of d.approvers becomes \"ann\""),
        WhenLine::Becomes {
            choices: Some(Choices::OneOf),
            member: false,
            path: d("approvers"),
            value: WhenValue::Value(text("ann")),
        }
    );
}

#[test]
fn a_path_becomes_null_on_its_own() {
    assert_eq!(
        when("d.approvers becomes null"),
        WhenLine::Becomes {
            choices: None,
            member: false,
            path: d("approvers"),
            value: WhenValue::Value(Value::Null),
        }
    );
}

#[test]
fn the_value_is_read_like_the_right_side_of_a_check() {
    let value = |line: &str| match when(line) {
        WhenLine::Becomes { value, .. } | WhenLine::Gets { value, .. } => value,
        other => panic!("{other:?}"),
    };
    assert_eq!(value("x becomes 1.5"), WhenValue::Value(number("1.5")));
    assert_eq!(value("x becomes true"), WhenValue::Value(Value::True));
    assert_eq!(value("x becomes 'a'"), WhenValue::Value(text("a")));
    assert_eq!(value("x gets .\"Ann\""), WhenValue::Path(dotted("Ann")));
    assert_eq!(value("x becomes .empty"), WhenValue::Path(dotted("empty")));
    assert_eq!(
        value("x becomes $params.y"),
        WhenValue::Path(Path {
            position: None,
            start: Start::Params,
            steps: vec![dot("y")],
        })
    );
    assert_eq!(value("x becomes missing"), WhenValue::Path(key("missing")));
}

#[test]
fn a_lone_dot_is_not_a_value() {
    assert_eq!(when_failure("x gets ."), ["doesn't parse"]);
}

#[test]
fn the_value_and_a_name_read_a_value_of_tests_values() {
    assert_eq!(
        when("d.reviews gets the value author_approval"),
        WhenLine::Gets {
            path: d("reviews"),
            value: WhenValue::Named("author_approval".into()),
        }
    );
    assert_eq!(
        when("every d.approvers becomes  the   value v-2"),
        WhenLine::Becomes {
            choices: Some(Choices::Every),
            member: false,
            path: d("approvers"),
            value: WhenValue::Named("v-2".into()),
        }
    );
    assert!(when_problems(&when("x becomes the value author_approval")).is_empty());
}

#[test]
fn the_and_value_stay_names_of_fields_when_no_name_follows() {
    let value = |line: &str| match when(line) {
        WhenLine::Becomes { value, .. } | WhenLine::Gets { value, .. } => value,
        other => panic!("{other:?}"),
    };
    assert_eq!(value("x becomes the"), WhenValue::Path(key("the")));
    assert_eq!(value("x becomes value"), WhenValue::Path(key("value")));
    assert_eq!(when_failure("x becomes the value"), ["doesn't parse"]);
    assert_eq!(
        when_failure("x becomes the value \"a b\""),
        ["doesn't parse"]
    );
    assert_eq!(when_failure("x becomes the value a.b"), ["doesn't parse"]);
}

#[test]
fn a_value_is_named_like_an_alias() {
    for name in ["params", "input", "every", "empty"] {
        assert_eq!(
            when_problems(&when(&format!("x becomes the value {name}"))),
            [format!("{name} can't name a value")],
            "{name}"
        );
    }
}

#[test]
fn a_path_goes_missing_with_every_one_of_or_on_its_own() {
    for (line, choices) in [
        ("d.approved_at goes missing", None),
        ("every d.approvers goes missing", Some(Choices::Every)),
        ("one of d.approvers goes missing", Some(Choices::OneOf)),
    ] {
        let path = if choices.is_none() {
            d("approved_at")
        } else {
            d("approvers")
        };
        assert_eq!(
            when(line),
            WhenLine::GoesMissing {
                choices,
                member: false,
                path,
            },
            "{line}"
        );
    }
}

#[test]
fn a_list_gets_a_value() {
    assert_eq!(
        when("d.approvers gets d.author"),
        WhenLine::Gets {
            path: d("approvers"),
            value: WhenValue::Path(d("author")),
        }
    );
}

#[test]
fn a_list_goes_in_reverse_order() {
    assert_eq!(
        when("d.approvers goes in reverse order"),
        WhenLine::GoesInReverseOrder {
            path: d("approvers"),
        }
    );
    assert_eq!(
        when("d.approvers  goes in   reverse order"),
        when("d.approvers goes in reverse order")
    );
}

#[test]
fn a_field_appears_as_a_value_read_as_after_becomes() {
    assert_eq!(
        when("d.approved_at appears as \"2026-01-01\""),
        WhenLine::AppearsAs {
            path: d("approved_at"),
            value: WhenValue::Value(text("2026-01-01")),
        }
    );
    assert_eq!(
        when("d.approver appears as d.author"),
        WhenLine::AppearsAs {
            path: d("approver"),
            value: WhenValue::Path(d("author")),
        }
    );
    assert_eq!(
        when("d.review appears as the value approval"),
        WhenLine::AppearsAs {
            path: d("review"),
            value: WhenValue::Named("approval".into()),
        }
    );
    assert_eq!(
        when("d.approver appears as null"),
        WhenLine::AppearsAs {
            path: d("approver"),
            value: WhenValue::Value(Value::Null),
        }
    );
}

#[test]
fn the_new_forms_hold_nothing_else() {
    for line in [
        "d.approvers goes in reverse",
        "d.approvers goes in order",
        "d.approvers goes reverse order",
        "d.approvers goes in reverse order 2",
        "d.approver appears 1",
        "d.approver appears as",
        "d.approver appears as 1 plus 2",
    ] {
        assert_eq!(when_failure(line), ["doesn't parse"], "{line}");
    }
}

#[test]
fn every_or_one_of_before_the_new_forms_is_refused_with_a_message_that_says_where_lists_go() {
    let reverse = "goes in reverse order takes no every or one of: to reverse lists inside lists, put them on the for line";
    let appears = "appears as takes no every or one of: to add a field to objects inside lists, put them on the for line";
    for line in [
        "every d.approvers goes in reverse order",
        "one of d.approvers goes in reverse order",
        "one of member of d.labels goes in reverse order",
    ] {
        assert_eq!(when_failure(line), [reverse], "{line}");
    }
    for line in [
        "every d.approved_at appears as 1",
        "one of d.approved_at appears as 1",
    ] {
        assert_eq!(when_failure(line), [appears], "{line}");
    }
    assert_eq!(
        when_failure("some d.approvers goes in reverse order"),
        ["in a when line, write one of instead of some", reverse]
    );
}

#[test]
fn the_new_forms_change_the_input_never_params_and_never_the_whole_of_it() {
    for line in ["$params.xs goes in reverse order", "$params.x appears as 1"] {
        assert_eq!(
            when_problems(&when(line)),
            ["a when line changes the input, never $params"],
            "{line}"
        );
    }
    for line in ["$input goes in reverse order", "$input appears as 1"] {
        assert_eq!(
            when_problems(&when(line)),
            ["a when line changes a part of the input, not the whole of it"],
            "{line}"
        );
    }
    assert!(when_problems(&when("x appears as $params.y")).is_empty());
    assert!(when_problems(&when("first of xs goes in reverse order")).is_empty());
    assert_eq!(
        when_problems(&when("x appears as the value input")),
        ["input can't name a value"]
    );
}

#[test]
fn member_of_and_a_position_read_as_in_a_check() {
    assert_eq!(
        when("every member of d.labels becomes \"x\""),
        WhenLine::Becomes {
            choices: Some(Choices::Every),
            member: true,
            path: d("labels"),
            value: WhenValue::Value(text("x")),
        }
    );
    assert_eq!(
        when("item 2 of d.approvers goes missing"),
        WhenLine::GoesMissing {
            choices: None,
            member: false,
            path: Path {
                position: Some(Position::Item {
                    number: "2".into(),
                    from_last: false,
                }),
                start: Start::Field {
                    key: "d".into(),
                    dot: false,
                },
                steps: vec![dot("approvers")],
            },
        }
    );
}

#[test]
fn spaces_between_words_and_whitespace_at_the_ends_read_as_one() {
    assert_eq!(
        when("\tevery  d.approvers   becomes  d.author\n"),
        when("every d.approvers becomes d.author")
    );
    assert_eq!(when("x goes   missing"), when("x goes missing"));
}

#[test]
fn a_when_line_takes_one_change_and_nothing_a_check_adds() {
    assert_eq!(when_failure("x becomes 1 plus 2"), ["doesn't parse"]);
    assert_eq!(when_failure("x becomes count of y"), ["doesn't parse"]);
    assert_eq!(
        when_failure("x becomes 1 and y becomes 2"),
        ["doesn't parse"]
    );
    assert_eq!(when_failure("x is 1"), ["doesn't parse"]);
    assert_eq!(when_failure("x becomes"), ["doesn't parse"]);
}

#[test]
fn some_is_refused_with_a_message_that_suggests_one_of() {
    assert_eq!(
        when_failure("some d.approvers becomes d.author"),
        ["in a when line, write one of instead of some"]
    );
    assert_eq!(
        when_failure("some d.approvers goes missing"),
        ["in a when line, write one of instead of some"]
    );
}

#[test]
fn whose_is_refused_with_a_message_that_names_it() {
    let whose = "a when line takes no whose: to change only some items, write another input";
    assert_eq!(
        when_failure("every d.approvers whose state is \"x\" becomes null"),
        [whose]
    );
    assert_eq!(
        when_failure("d.approvers whose state is 1 goes missing"),
        [whose]
    );
    assert_eq!(
        when_failure("one of d.approvers that is \"bob\" becomes \"ann\""),
        ["a when line takes no that: to change only some items, write another input"]
    );
}

#[test]
fn distinct_and_if_any_are_refused_with_a_message_that_names_them() {
    assert_eq!(
        when_failure("every distinct d.approvers becomes 1"),
        ["a when line takes no distinct"]
    );
    assert_eq!(
        when_failure("every d.approvers, if any, becomes 1"),
        ["a when line takes no if any"]
    );
}

#[test]
fn gets_takes_no_every_or_one_of() {
    let message =
        "gets takes no every or one of: to add to lists inside lists, put them on the for line";
    assert_eq!(when_failure("every d.approvers gets \"ann\""), [message]);
    assert_eq!(when_failure("one of d.approvers gets \"ann\""), [message]);
}

#[test]
fn every_refused_word_is_named_in_the_order_written() {
    assert_eq!(
        when_failure("some distinct d.approvers whose x is 1 sorted by y, if any, becomes 2"),
        [
            "in a when line, write one of instead of some",
            "a when line takes no distinct",
            "a when line takes no whose: to change only some items, write another input",
            "a when line takes no sorted by",
            "a when line takes no if any",
        ]
    );
    assert_eq!(
        when_failure("some d.approvers gets $foo"),
        [
            "in a when line, write one of instead of some",
            "gets takes no every or one of: to add to lists inside lists, put them on the for line",
            "unknown name $foo",
        ]
    );
}

#[test]
fn gets_after_a_position_names_the_position_and_gets_in_the_order_written() {
    assert_eq!(
        when_failure("every first of d.approvers gets \"x\""),
        [
            "in a when line, a position takes the place of \"every\" and \"one of\"",
            "gets takes no every or one of: to add to lists inside lists, put them on the for line",
        ]
    );
}

#[test]
fn gets_is_named_where_every_is_written_before_distinct() {
    assert_eq!(
        when_failure("every distinct d.approvers gets 1"),
        [
            "gets takes no every or one of: to add to lists inside lists, put them on the for line",
            "a when line takes no distinct",
        ]
    );
}

#[test]
fn sorted_by_is_refused_with_a_message_that_names_it() {
    let message = "a when line takes no sorted by";
    assert_eq!(
        when_failure("every d.approvers sorted by x becomes 1"),
        [message]
    );
    assert_eq!(
        when_failure("d.approvers sorted by x goes missing"),
        [message]
    );
    assert_eq!(
        when_failure("every d.approvers whose x is 1 sorted by y becomes 1"),
        [
            "a when line takes no whose: to change only some items, write another input",
            message,
        ]
    );
}

#[test]
fn an_unclosed_quote_names_its_column_as_in_a_check() {
    assert_eq!(
        parse_when("x becomes \"a").unwrap_err(),
        [SyntaxError {
            column: Some(11),
            expected: Vec::new(),
            message: "unclosed quote at column 11".into(),
        }]
    );
}

#[test]
fn a_lone_path_says_a_change_is_expected() {
    assert_eq!(
        when_failure("d.approvers"),
        [
            r#"nothing after the path at column 12: expected a change, like "becomes", "gets" or "goes missing""#
        ]
    );
    assert_eq!(
        when_failure("every d.approvers"),
        [
            r#"nothing after the path at column 18: expected a change, like "becomes", "gets" or "goes missing""#
        ]
    );
}

#[test]
fn a_word_of_the_grammar_is_written_with_a_dot_on_either_side() {
    assert_eq!(
        when_failure("empty becomes 1"),
        ["\"empty\" is a word of the grammar: write \".empty\""]
    );
    assert_eq!(
        when_failure("x becomes every"),
        ["\"every\" is a word of the grammar: write \".every\""]
    );
    assert_eq!(
        when(".empty becomes 1"),
        WhenLine::Becomes {
            choices: None,
            member: false,
            path: dotted("empty"),
            value: WhenValue::Value(number("1")),
        }
    );
}

#[test]
fn the_new_words_need_no_dot() {
    assert_eq!(
        when("becomes.gets becomes goes"),
        WhenLine::Becomes {
            choices: None,
            member: false,
            path: with_steps(key("becomes"), vec![dot("gets")]),
            value: WhenValue::Path(key("goes")),
        }
    );
}

#[test]
fn a_line_that_reads_lists_what_a_check_would_say_about_its_names_and_numbers() {
    assert_eq!(
        when_problems(&when("$foo becomes 1")),
        ["unknown name $foo"]
    );
    assert_eq!(
        when_problems(&when("x becomes $bar.y")),
        ["unknown name $bar"]
    );
    assert_eq!(
        when_problems(&when("x becomes 1e400")),
        ["number out of range: 1e400"]
    );
    assert_eq!(
        when_problems(&when("x becomes 1.0000000000000001")),
        ["number with more than 15 significant digits: 1.0000000000000001"]
    );
    assert_eq!(
        when_problems(&when("item 9007199254740993 of xs goes missing")),
        ["9007199254740993 can't be a list position"]
    );
    assert_eq!(
        when_problems(&when("x named by params becomes 1")),
        ["params can't be an alias"]
    );
    assert!(when_problems(&when("every d.approvers becomes d.author")).is_empty());
}

#[test]
fn every_and_one_of_walk_ten_steps_at_most() {
    let message = "\"every\" and \"one of\" over more than ten steps aren't supported yet";
    assert!(when_problems(&when("every k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 goes missing")).is_empty());
    assert_eq!(
        when_problems(&when("one of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10.k11 becomes 1")),
        [message]
    );
    assert_eq!(
        when_problems(&when(
            "every first of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 goes missing"
        )),
        [
            message,
            "in a when line, a position takes the place of \"every\" and \"one of\""
        ]
    );
    assert!(
        when_problems(&when(
            "every $input.k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 goes missing"
        ))
        .is_empty()
    );
    assert!(when_problems(&when("k1.k2.k3.k4.k5.k6.k7.k8.k9.k10.k11.k12 gets 1")).is_empty());
}

#[test]
fn a_when_line_changes_the_input_never_params() {
    let message = "a when line changes the input, never $params";
    for line in [
        "$params.x becomes 1",
        "$params becomes 1",
        "$params.allowed gets \"x\"",
        "$params goes missing",
        "every $params.xs becomes 1",
        "one of member of $params.labels goes missing",
    ] {
        assert_eq!(when_problems(&when(line)), [message], "{line}");
    }
}

#[test]
fn a_params_value_can_replace_part_of_the_input() {
    assert!(when_problems(&when("d.author becomes $params.name")).is_empty());
    assert!(when_problems(&when("d.approvers gets $params.name")).is_empty());
    assert!(when_problems(&when("every d.approvers becomes $params")).is_empty());
    assert!(when_problems(&when("x named by $params.key becomes 1")).is_empty());
}

#[test]
fn a_when_line_changes_a_part_of_the_input_not_the_whole_of_it() {
    let message = "a when line changes a part of the input, not the whole of it";
    for line in [
        "$input goes missing",
        "$input becomes null",
        "$input gets 1",
        "every $input becomes 1",
        "one of member of $input goes missing",
    ] {
        assert_eq!(when_problems(&when(line)), [message], "{line}");
    }
}

#[test]
fn a_path_into_the_input_is_a_part_of_it() {
    assert!(when_problems(&when("$input.deployments becomes 1")).is_empty());
    assert!(when_problems(&when("deployments goes missing")).is_empty());
    assert!(when_problems(&when("x becomes $input")).is_empty());
}

#[test]
fn a_position_picks_one_item_and_takes_the_place_of_every_and_one_of() {
    let message = "in a when line, a position takes the place of \"every\" and \"one of\"";
    for line in [
        "first of d.approvers becomes \"x\"",
        "last of d.approvers goes missing",
        "item 2 from last of d.approvers gets \"x\"",
    ] {
        assert!(when_problems(&when(line)).is_empty(), "{line}");
    }
    for line in [
        "every first of d.approvers becomes \"x\"",
        "one of last of d.approvers goes missing",
        "every member of item 2 of d.labels becomes 1",
    ] {
        assert_eq!(when_problems(&when(line)), [message], "{line}");
    }
}
