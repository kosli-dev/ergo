mod support;

use ergo_policy_sentences::*;
use support::*;

fn example_for(line: &str) -> ExampleForLine {
    match parse_example_for(line) {
        Ok(read) => read,
        Err(errors) => panic!("{line:?} did not parse: {errors:?}"),
    }
}

fn example_for_failure(line: &str) -> Vec<String> {
    match parse_example_for(line) {
        Ok(read) => panic!("{line:?} parsed as {read:?}"),
        Err(errors) => errors.into_iter().map(|e| e.message).collect(),
    }
}

fn unread(for_line: &str, when: &str) -> Vec<String> {
    unread_in_lines(for_line, &[when])
}

fn unread_in_lines(for_line: &str, lines: &[&str]) -> Vec<String> {
    let line = example_for(for_line);
    let lines: Vec<WhenLine> = lines
        .iter()
        .map(|when| match parse_when(when) {
            Ok(read) => read,
            Err(errors) => panic!("{when:?} did not parse: {errors:?}"),
        })
        .collect();
    unread_aliases(&line, &lines)
}

#[test]
fn an_item_walks_a_path_with_every_or_one_of_and_gives_an_alias() {
    assert_eq!(
        example_for("every deployments as d").items,
        [ExampleForItem::Walk {
            choices: Choices::Every,
            member: false,
            path: key("deployments"),
            alias: "d".into(),
        }]
    );
    assert_eq!(
        example_for("one of member of deployments.labels as l").items,
        [ExampleForItem::Walk {
            choices: Choices::OneOf,
            member: true,
            path: with_steps(key("deployments"), vec![dot("labels")]),
            alias: "l".into(),
        }]
    );
}

#[test]
fn an_item_picks_one_item_by_its_position() {
    assert_eq!(
        example_for("item 2 from last of deployments as d").items,
        [ExampleForItem::Pick {
            position: Position::Item {
                number: "2".into(),
                from_last: true,
            },
            path: key("deployments"),
            alias: "d".into(),
        }]
    );
    assert_eq!(
        example_for("first of deployments as d").items,
        [ExampleForItem::Pick {
            position: Position::First,
            path: key("deployments"),
            alias: "d".into(),
        }]
    );
}

#[test]
fn a_second_item_can_start_at_the_first_alias() {
    assert_eq!(
        example_for("every deployments as d, one of d.reviews as r").items,
        [
            ExampleForItem::Walk {
                choices: Choices::Every,
                member: false,
                path: key("deployments"),
                alias: "d".into(),
            },
            ExampleForItem::Walk {
                choices: Choices::OneOf,
                member: false,
                path: with_steps(key("d"), vec![dot("reviews")]),
                alias: "r".into(),
            },
        ]
    );
}

#[test]
fn a_for_line_holds_two_items_at_most() {
    assert_eq!(
        example_for_failure("every xs as x, every ys as y, every zs as z"),
        ["a for line holds two items at most"]
    );
}

#[test]
fn some_is_refused_with_a_message_that_suggests_one_of() {
    assert_eq!(
        example_for_failure("some deployments as d"),
        ["in an example's for line, write one of instead of some"]
    );
}

#[test]
fn whose_that_distinct_sorted_by_and_if_any_are_refused_with_a_message_that_names_them() {
    for (line, message) in [
        (
            "every deployments whose env is \"prod\" as d",
            "an example's for line takes no whose: to change only some items, write another input",
        ),
        (
            "every names that starts with \"a\" as n",
            "an example's for line takes no that: to change only some items, write another input",
        ),
        (
            "every distinct deployments as d",
            "an example's for line takes no distinct",
        ),
        (
            "last of deployments sorted by created as d",
            "an example's for line takes no sorted by",
        ),
        (
            "every deployments, if any, as d",
            "an example's for line takes no if any",
        ),
    ] {
        assert_eq!(example_for_failure(line), [message], "{line}");
    }
}

#[test]
fn every_refused_word_is_named_in_the_order_written() {
    assert_eq!(
        example_for_failure("some distinct deployments whose x is 1 sorted by y, if any, as d"),
        [
            "in an example's for line, write one of instead of some",
            "an example's for line takes no distinct",
            "an example's for line takes no whose: to change only some items, write another input",
            "an example's for line takes no sorted by",
            "an example's for line takes no if any",
        ]
    );
}

#[test]
fn an_item_starts_with_every_one_of_or_a_position() {
    assert_eq!(
        example_for_failure("deployments as d"),
        [r#"an item starts with "every", "one of" or a position, like "last of""#]
    );
    assert_eq!(
        example_for_failure("t[0] as i"),
        [r#"an item starts with "every", "one of" or a position, like "last of""#]
    );
}

#[test]
fn an_item_ends_with_as_and_a_name() {
    assert_eq!(
        example_for_failure("every deployments"),
        [r#"an item ends with "as" and a name, like "every deployments as d""#]
    );
}

#[test]
fn an_unclosed_quote_names_its_column() {
    assert_eq!(
        example_for_failure("every xs.\"a as x"),
        ["unclosed quote at column 10"]
    );
}

#[test]
fn an_alias_is_not_a_word_of_the_grammar_and_is_given_once() {
    assert_eq!(
        example_for_problems(&example_for("every xs as params")),
        ["params can't be an alias"]
    );
    assert_eq!(
        example_for_problems(&example_for("every xs as x, one of x.ys as x")),
        ["x is given twice"]
    );
    assert_eq!(
        example_for_problems(&example_for("every $foo as x")),
        ["unknown name $foo"]
    );
    assert!(example_for_problems(&example_for("every deployments as d")).is_empty());
}

#[test]
fn an_alias_that_is_a_word_of_the_grammar_is_written_wrong() {
    assert_eq!(
        example_for_problems(&example_for("every xs as every")),
        ["every can't be an alias"]
    );
}

#[test]
fn every_one_of_and_a_position_take_ten_steps_at_most() {
    let message = "\"every\" and \"one of\" over more than ten steps aren't supported yet";
    assert!(
        example_for_problems(&example_for("every k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 as x")).is_empty()
    );
    assert_eq!(
        example_for_problems(&example_for(
            "one of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10.k11 as x"
        )),
        [message]
    );
    assert!(
        example_for_problems(&example_for("first of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 as x"))
            .is_empty()
    );
    assert_eq!(
        example_for_problems(&example_for(
            "last of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10.k11 as x"
        )),
        [message]
    );
    assert!(
        example_for_problems(&example_for(
            "every xs as x, every x.k2.k3.k4.k5.k6.k7.k8.k9.k10 as y"
        ))
        .is_empty()
    );
}

#[test]
fn an_alias_the_when_line_reads_is_read() {
    assert!(
        unread(
            "every deployments as d",
            "every d.approvers becomes d.author"
        )
        .is_empty()
    );
    assert!(unread("every deployments as d", "x becomes d.author").is_empty());
    assert!(unread("every deployments as d", "x named by d becomes 1").is_empty());
    assert!(unread("every deployments as d", "x[d] goes missing").is_empty());
    assert!(
        unread(
            "every deployments as d",
            "item 2 of d.approvers goes missing"
        )
        .is_empty()
    );
}

#[test]
fn an_alias_nothing_reads_is_named() {
    assert_eq!(
        unread(
            "every deployments as d",
            "every deployments.approvers becomes \"x\""
        ),
        ["nothing reads the alias d"]
    );
    assert_eq!(
        unread("every deployments as d", "every .d.approvers becomes 1"),
        ["nothing reads the alias d"]
    );
}

#[test]
fn an_alias_any_when_line_reads_is_read_and_one_no_line_reads_is_named() {
    assert!(
        unread_in_lines(
            "every deployments as d, one of d.reviews as r",
            &["x becomes 1", "r.state becomes \"ok\""]
        )
        .is_empty()
    );
    assert!(
        unread_in_lines(
            "every deployments as d",
            &["x becomes 1", "y becomes d.author"]
        )
        .is_empty()
    );
    assert_eq!(
        unread_in_lines("every deployments as d", &["x becomes 1", "y goes missing"]),
        ["nothing reads the alias d"]
    );
}

#[test]
fn a_later_item_can_read_an_alias() {
    assert!(
        unread(
            "every deployments as d, one of d.reviews as r",
            "r.approvers gets \"ann\""
        )
        .is_empty()
    );
    assert_eq!(
        unread(
            "every deployments as d, one of reviews as r",
            "r.approvers gets \"ann\""
        ),
        ["nothing reads the alias d"]
    );
    assert_eq!(
        unread("every xs as x, every ys as y", "z goes missing"),
        ["nothing reads the alias x", "nothing reads the alias y"]
    );
}

#[test]
fn an_example_for_line_reads_the_input_never_params() {
    let message = "an example's for line reads the input, never $params";
    for line in [
        "every $params.xs as x",
        "one of member of $params as x",
        "last of $params.xs as x",
        "every xs as x, every $params.ys as y",
    ] {
        assert_eq!(
            example_for_problems(&example_for(line)),
            [message],
            "{line}"
        );
    }
    assert!(example_for_problems(&example_for("every xs named by $params.key as x")).is_empty());
}

#[test]
fn an_example_for_line_takes_a_list_inside_the_input_not_the_whole_of_it() {
    let message = "an example's for line takes a list inside the input, not the whole of it";
    for line in [
        "every $input as x",
        "one of member of $input as x",
        "every xs as x, one of $input as y",
    ] {
        assert_eq!(
            example_for_problems(&example_for(line)),
            [message],
            "{line}"
        );
    }
    assert!(example_for_problems(&example_for("every $input.deployments as d")).is_empty());
}

#[test]
fn a_position_on_the_whole_input_reads_as_a_from_line_reads_it() {
    for line in [
        "first of $input as x",
        "last of $input as x",
        "item 2 of $input as x",
        "item 2 from last of $input as x",
        "every xs as x, first of $input as y",
    ] {
        assert!(
            example_for_problems(&example_for(line)).is_empty(),
            "{line}"
        );
    }
    assert_eq!(
        example_for_problems(&example_for("first of $params as x")),
        ["an example's for line reads the input, never $params"]
    );
}

#[test]
fn a_position_takes_the_place_of_every_and_one_of() {
    let message = "in an example's for line, a position takes the place of \"every\" and \"one of\"";
    for line in [
        "every first of deployments as d",
        "one of last of deployments as d",
        "every deployments as d, one of item 2 of d.reviews as r",
    ] {
        assert_eq!(
            example_for_problems(&example_for(line)),
            [message],
            "{line}"
        );
    }
}
