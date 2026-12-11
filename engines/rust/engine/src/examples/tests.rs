use super::*;
use crate::Shape;

fn tried(changed: &str, problems: &[&str]) -> VariationResult {
    VariationResult {
        changed: changed.to_string(),
        problems: problems.iter().map(|problem| problem.to_string()).collect(),
        passed: problems.is_empty(),
    }
}

fn five() -> Vec<VariationResult> {
    vec![
        tried("xs is now 1", &["the report says a"]),
        tried("xs is now 2", &[]),
        tried("xs is now 3", &["the report says b", "no line says c"]),
        tried("xs is now 4", &["the report says d"]),
        tried("xs is now 5", &["the report says e"]),
    ]
}

fn style(show: Show) -> Style {
    Style {
        color: false,
        glyphs: true,
        show,
    }
}

#[test]
fn the_variations_that_broke_an_example_are_listed_in_order_each_with_everything_that_did_not_agree()
 {
    assert_eq!(
        listed(&five(), None, Show::Failed, Some(3)),
        [
            "  xs is now 1",
            "    the report says a",
            "  xs is now 3",
            "    the report says b",
            "    no line says c",
            "  xs is now 4",
            "    the report says d",
            "  and 1 more",
        ]
    );
}

#[test]
fn and_n_more_counts_every_variation_that_broke_the_example_and_is_not_listed() {
    assert_eq!(
        listed(&five(), None, Show::Failed, Some(1)),
        ["  xs is now 1", "    the report says a", "  and 3 more"]
    );
    assert_eq!(listed(&five(), None, Show::Failed, None).len(), 9);
    assert_eq!(listed(&five(), None, Show::Failed, Some(4)).len(), 9);
}

#[test]
fn on_a_terminal_each_variation_is_marked_and_show_all_lists_the_ones_that_agree_too() {
    assert_eq!(
        listed(&five(), Some(&style(Show::Failed)), Show::Failed, Some(1)),
        ["  ✗ xs is now 1", "    the report says a", "  and 3 more"]
    );
    assert_eq!(
        listed(&five(), Some(&style(Show::All)), Show::Failed, Some(2)),
        [
            "  ✗ xs is now 1",
            "    the report says a",
            "  ✓ xs is now 2",
            "  and 3 more",
        ]
    );
}

#[test]
fn a_variation_and_what_did_not_agree_are_escaped_on_a_terminal() {
    let odd = vec![tried("xs is now \"\u{1b}\"", &["the report says \u{1b}"])];
    assert_eq!(
        listed(&odd, Some(&style(Show::Failed)), Show::Failed, Some(3)),
        ["  ✗ xs is now \"\\u{1b}\"", "    the report says \\u{1b}"]
    );
}

#[test]
fn an_example_whose_variations_all_agree_lists_none_unless_show_is_all() {
    let agreed = vec![tried("xs is now 1", &[]), tried("xs is now 2", &[])];
    assert!(listed(&agreed, None, Show::Failed, Some(3)).is_empty());
    assert!(listed(&agreed, Some(&style(Show::Failed)), Show::Failed, Some(3)).is_empty());
    assert_eq!(
        listed(&agreed, Some(&style(Show::All)), Show::Failed, Some(3)),
        ["  ✓ xs is now 1", "  ✓ xs is now 2"]
    );
}

fn two_deployments_policy() -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"four_eyes": {"subject": "deployment", "checks": {
            "c": "approver does not equal author",
            "has_ticket": "ticket exists"
        }}}
    })
}

fn tried_on(outcome: Value, inputs: &[Value]) -> Vec<Vec<String>> {
    let policy = two_deployments_policy();
    let variations: Vec<Variation> = inputs
        .iter()
        .map(|input| Variation {
            input: input.clone(),
            edits: Vec::new(),
        })
        .collect();
    let reports: Vec<Value> = variations
        .iter()
        .map(|variation| crate::report(&variation.input, &policy, &json!({})))
        .collect();
    let example = Example {
        name: "e".to_string(),
        input: json!({}),
        params: json!({}),
        input_name: None,
        outcome,
        variations: Some(Ok(variations.clone())),
    };
    varied(&example, &variations, &mut reports.iter(), &policy)
        .1
        .into_iter()
        .map(|one| one.problems)
        .collect()
}

#[test]
fn a_variation_that_breaks_two_rows_names_both_and_says_each_row_once() {
    let both = json!({"deployments": [
        {"id": "d1", "author": "ann", "approver": "ann", "ticket": "t1"},
        {"id": "d2", "author": "ann", "approver": "ann", "ticket": "t2"}
    ]});
    assert_eq!(
        tried_on(
            json!([{"four_eyes": ["deployment d1 passes c", "deployment d2 passes c"]}]),
            &[both]
        ),
        [[
            "the report says deployment d1 fails c with cause value because approver is \"ann\", and author is \"ann\"",
            "the report says deployment d2 fails c with cause value because approver is \"ann\", and author is \"ann\"",
        ]]
    );
}

#[test]
fn a_variation_that_breaks_a_status_line_also_names_the_row_with_its_message() {
    let no_ticket = json!({"deployments": [
        {"id": "d1", "author": "ann", "approver": "bob"},
        {"id": "d2", "author": "ann", "approver": "bob", "ticket": "t2"}
    ]});
    assert_eq!(
        tried_on(json!(["four_eyes is met"]), &[no_ticket]),
        [[
            "the report says four_eyes is not met",
            "no line says deployment d1 fails has_ticket because ticket is missing",
        ]]
    );
}

fn cli_policy(examples: Value) -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"approved": {"subject": "deployment", "checks": {
            "approver_set": "approver is a non-empty string",
            "not_self_approved": "approver does not equal author"
        }}},
        "tests": {"examples": examples}
    })
}

fn pass_examples() -> Value {
    json!([
        {
            "name": "a deployment needs an approver",
            "input": {"deployments": [{"id": "d1", "author": "ann"}, {"id": "d2", "author": "ann", "approver": "bob"}]},
            "outcome": [{"approved": [
                "deployment d1 fails approver_set because approver is missing",
                "deployment d2 passes approver_set"
            ]}]
        },
        {
            "name": "nobody approves their own deployment",
            "input": {"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}, {"id": "d2", "author": "cat", "approver": "cat"}]},
            "outcome": [{"approved": [
                "deployment d1 passes not_self_approved",
                "deployment d2 fails not_self_approved"
            ]}]
        }
    ])
}

fn fail_examples() -> Value {
    json!([
        {
            "name": "a deployment needs an approver",
            "input": {"deployments": [{"id": "d1", "author": "ann"}, {"id": "d2", "author": "ann", "approver": ""}]},
            "outcome": [{"approved": ["deployment d1 fails approver_set because approver is missing"]}]
        },
        pass_examples()[1].clone()
    ])
}

fn vary_examples() -> Value {
    json!([
        {
            "name": "approval by someone else holds",
            "input": {"deployments": [
                {"id": "d1", "author": "ann", "approver": "bob"},
                {"id": "d2", "author": "cat", "approver": "dan"},
                {"id": "d3", "author": "eve", "approver": "fay"},
                {"id": "d4", "author": "gus", "approver": "hal"}
            ]},
            "for": "one of deployments as d",
            "when": "d.approver becomes d.author",
            "outcome": [{"approved": ["deployment d1 passes not_self_approved"]}]
        },
        {
            "name": "an approver that stays holds",
            "input": {"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]},
            "for": "one of deployments as d",
            "when": "d.author becomes \"zed\"",
            "outcome": [{"approved": ["deployment d1 passes not_self_approved"]}]
        }
    ])
}

fn text_of(policy: &Value, style: Option<&Style>, most: Option<usize>) -> (String, u8) {
    let examples = read(policy, true).unwrap();
    let reports: Vec<Value> = runs(&examples)
        .iter()
        .map(|e| crate::report(&e.input, policy, &e.params))
        .collect();
    results_styled(policy, &examples, Vary::None, &reports, style, most)
}

#[test]
fn the_text_of_pass_examples_is_the_same_plain_most_some_3() {
    assert_eq!(
        text_of(&cli_policy(pass_examples()), None, Some(3)),
        (
            r#"passed: a deployment needs an approver
passed: nobody approves their own deployment
2 examples: 2 passed, 0 failed
"#
            .to_string(),
            0
        )
    );
}

#[test]
fn the_text_of_pass_examples_is_the_same_failed_most_some_3() {
    assert_eq!(
        text_of(
            &cli_policy(pass_examples()),
            Some(&style(Show::Failed)),
            Some(3)
        ),
        (
            r#"∴ 2 examples: 2 passed, 0 failed
"#
            .to_string(),
            0
        )
    );
}

#[test]
fn the_text_of_pass_examples_is_the_same_all_most_some_3() {
    assert_eq!(
        text_of(
            &cli_policy(pass_examples()),
            Some(&style(Show::All)),
            Some(3)
        ),
        (
            r#"✓ a deployment needs an approver
  deployment d1 fails approver_set because approver is missing
  deployment d2 passes approver_set
✓ nobody approves their own deployment
  deployment d1 passes not_self_approved
  deployment d2 fails not_self_approved

∴ 2 examples: 2 passed, 0 failed
"#
            .to_string(),
            0
        )
    );
}

#[test]
fn the_text_of_fail_examples_is_the_same_plain_most_some_3() {
    assert_eq!(
        text_of(&cli_policy(fail_examples()), None, Some(3)),
        (
            r#"failed: a deployment needs an approver
  no line says deployment d2 fails approver_set because approver is ""
  expected:
    - approved:
        - deployment d1 fails approver_set because approver is missing
  actual:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 fails approver_set because approver is ""
passed: nobody approves their own deployment
2 examples: 1 passed, 1 failed
"#
            .to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_fail_examples_is_the_same_failed_most_some_3() {
    assert_eq!(
        text_of(
            &cli_policy(fail_examples()),
            Some(&style(Show::Failed)),
            Some(3)
        ),
        (
            r#"✗ a deployment needs an approver
  no line says deployment d2 fails approver_set because approver is ""
  expected:
    - approved:
        - deployment d1 fails approver_set because approver is missing
  actual:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 fails approver_set because approver is ""

∴ 2 examples: 1 passed, 1 failed
"#
            .to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_fail_examples_is_the_same_all_most_some_3() {
    assert_eq!(
        text_of(
            &cli_policy(fail_examples()),
            Some(&style(Show::All)),
            Some(3)
        ),
        (
            r#"✗ a deployment needs an approver
  no line says deployment d2 fails approver_set because approver is ""
  expected:
    - approved:
        - deployment d1 fails approver_set because approver is missing
  actual:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 fails approver_set because approver is ""
✓ nobody approves their own deployment
  deployment d1 passes not_self_approved
  deployment d2 fails not_self_approved

∴ 2 examples: 1 passed, 1 failed
"#
            .to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_vary_examples_is_the_same_plain_most_some_3() {
    assert_eq!(
        text_of(&cli_policy(vary_examples()), None, Some(3)),
        (
            r#"failed: approval by someone else holds
  the outcome doesn't agree on 4 of 4 variations
  deployments[0].approver is now "ann"
    the report says deployment d1 fails not_self_approved with cause value because approver is "ann", and author is "ann"
  deployments[1].approver is now "cat"
    no line says deployment d2 fails not_self_approved because approver is "cat", and author is "cat"
  deployments[2].approver is now "eve"
    no line says deployment d3 fails not_self_approved because approver is "eve", and author is "eve"
  and 1 more
  expected:
    - approved:
        - deployment d1 passes not_self_approved
passed: an approver that stays holds
2 examples: 1 passed, 1 failed
"#.to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_vary_examples_is_the_same_failed_most_some_3() {
    assert_eq!(
        text_of(&cli_policy(vary_examples()), Some(&style(Show::Failed)), Some(3)),
        (
            r#"✗ approval by someone else holds
  the outcome doesn't agree on 4 of 4 variations
  ✗ deployments[0].approver is now "ann"
    the report says deployment d1 fails not_self_approved with cause value because approver is "ann", and author is "ann"
  ✗ deployments[1].approver is now "cat"
    no line says deployment d2 fails not_self_approved because approver is "cat", and author is "cat"
  ✗ deployments[2].approver is now "eve"
    no line says deployment d3 fails not_self_approved because approver is "eve", and author is "eve"
  and 1 more
  expected:
    - approved:
        - deployment d1 passes not_self_approved

∴ 2 examples: 1 passed, 1 failed
"#.to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_vary_examples_is_the_same_all_most_some_3() {
    assert_eq!(
        text_of(&cli_policy(vary_examples()), Some(&style(Show::All)), Some(3)),
        (
            r#"✗ approval by someone else holds
  the outcome doesn't agree on 4 of 4 variations
  ✗ deployments[0].approver is now "ann"
    the report says deployment d1 fails not_self_approved with cause value because approver is "ann", and author is "ann"
  ✗ deployments[1].approver is now "cat"
    no line says deployment d2 fails not_self_approved because approver is "cat", and author is "cat"
  ✗ deployments[2].approver is now "eve"
    no line says deployment d3 fails not_self_approved because approver is "eve", and author is "eve"
  and 1 more
  expected:
    - approved:
        - deployment d1 passes not_self_approved
✓ an approver that stays holds
  ✓ deployments[0].author is now "zed"

∴ 2 examples: 1 passed, 1 failed
"#.to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_vary_examples_is_the_same_all_most_some_1() {
    assert_eq!(
        text_of(&cli_policy(vary_examples()), Some(&style(Show::All)), Some(1)),
        (
            r#"✗ approval by someone else holds
  the outcome doesn't agree on 4 of 4 variations
  ✗ deployments[0].approver is now "ann"
    the report says deployment d1 fails not_self_approved with cause value because approver is "ann", and author is "ann"
  and 3 more
  expected:
    - approved:
        - deployment d1 passes not_self_approved
✓ an approver that stays holds
  ✓ deployments[0].author is now "zed"

∴ 2 examples: 1 passed, 1 failed
"#.to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_vary_examples_is_the_same_failed_most_some_1() {
    assert_eq!(
        text_of(&cli_policy(vary_examples()), Some(&style(Show::Failed)), Some(1)),
        (
            r#"✗ approval by someone else holds
  the outcome doesn't agree on 4 of 4 variations
  ✗ deployments[0].approver is now "ann"
    the report says deployment d1 fails not_self_approved with cause value because approver is "ann", and author is "ann"
  and 3 more
  expected:
    - approved:
        - deployment d1 passes not_self_approved

∴ 2 examples: 1 passed, 1 failed
"#.to_string(),
            1
        )
    );
}

#[test]
fn the_text_of_vary_examples_is_the_same_all_most_none() {
    assert_eq!(
        text_of(&cli_policy(vary_examples()), Some(&style(Show::All)), None),
        (
            r#"✗ approval by someone else holds
  the outcome doesn't agree on 4 of 4 variations
  ✗ deployments[0].approver is now "ann"
    the report says deployment d1 fails not_self_approved with cause value because approver is "ann", and author is "ann"
  ✗ deployments[1].approver is now "cat"
    no line says deployment d2 fails not_self_approved because approver is "cat", and author is "cat"
  ✗ deployments[2].approver is now "eve"
    no line says deployment d3 fails not_self_approved because approver is "eve", and author is "eve"
  ✗ deployments[3].approver is now "gus"
    no line says deployment d4 fails not_self_approved because approver is "gus", and author is "gus"
  expected:
    - approved:
        - deployment d1 passes not_self_approved
✓ an approver that stays holds
  ✓ deployments[0].author is now "zed"

∴ 2 examples: 1 passed, 1 failed
"#.to_string(),
            1
        )
    );
}

#[test]
fn every_example_passed_and_a_check_no_example_shows_is_listed_as_missing_and_fails_the_run() {
    assert_eq!(
        text_of(&ticket_policy(pass_examples()), None, Some(3)),
        (
            r#"passed: a deployment needs an approver
passed: nobody approves their own deployment
missing: no example shows has_ticket of approved failing
missing: no example shows has_ticket of approved passing
2 examples: 2 passed, 0 failed, 2 checks without an example
"#
            .to_string(),
            1
        )
    );
}

#[test]
fn on_a_terminal_a_missing_check_gets_the_fail_mark() {
    for show in [Show::Failed, Show::All] {
        let (text, code) = text_of(&ticket_policy(pass_examples()), Some(&style(show)), Some(3));
        assert_eq!(code, 1);
        assert!(
            text.ends_with(
                r#"✗ no example shows has_ticket of approved failing
✗ no example shows has_ticket of approved passing

∴ 2 examples: 2 passed, 0 failed, 2 checks without an example
"#
            ),
            "{text}"
        );
    }
}

#[test]
fn a_missing_check_fails_the_run_without_any_option() {
    let examples = read(&ticket_policy(pass_examples()), true).unwrap();
    let reports: Vec<Value> = runs(&examples)
        .iter()
        .map(|e| crate::report(&e.input, &ticket_policy(pass_examples()), &e.params))
        .collect();
    assert_eq!(
        results(&ticket_policy(pass_examples()), &examples, &reports).1,
        1
    );
}

fn data_of(policy: &Value) -> Results {
    let examples = read(policy, true).unwrap();
    let reports: Vec<Value> = runs(&examples)
        .iter()
        .map(|e| crate::report(&e.input, policy, &e.params))
        .collect();
    data(policy, &examples, Vary::None, &reports)
}

#[test]
fn the_data_of_a_failed_example_has_its_problems_and_the_lines_expected_and_found() {
    let found = data_of(&cli_policy(fail_examples()));
    assert_eq!(found.examples.len(), 2);
    let first = &found.examples[0];
    assert_eq!(first.name, "a deployment needs an approver");
    assert!(!first.passed);
    assert_eq!(
        first.problems,
        ["no line says deployment d2 fails approver_set because approver is \"\""]
    );
    assert_eq!(
        first.expected,
        [Item::Group(
            "approved".to_string(),
            vec!["deployment d1 fails approver_set because approver is missing".to_string()]
        )]
    );
    assert_eq!(
        first.actual,
        [Item::Group(
            "approved".to_string(),
            vec![
                "deployment d1 fails approver_set because approver is missing".to_string(),
                "deployment d2 fails approver_set because approver is \"\"".to_string()
            ]
        )]
    );
    assert!(first.variations.is_none());
    assert!(found.examples[1].passed);
    assert!(found.examples[1].problems.is_empty());
}

fn bad_when_policy(when: Value) -> Value {
    let pass = pass_examples();
    ticket_policy(json!([
        {
            "name": "bad when",
            "input": {"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]},
            "when": when,
            "outcome": ["compliant"]
        },
        pass[0],
        pass[1]
    ]))
}

const BAD_WHEN_HINT: &str = r#"stops reading at column 33 ("202612-21"), where it expected a number, a path, a string, false, first, item, last, null, the or true"#;

#[test]
fn a_when_line_that_does_not_parse_refuses_its_example_alone_with_a_hint_and_the_others_run() {
    let found = data_of(&bad_when_policy(json!(
        "deployments[0].approver becomes 202612-21"
    )));
    let names: Vec<(&str, bool)> = found
        .examples
        .iter()
        .map(|one| (one.name.as_str(), one.passed))
        .collect();
    assert_eq!(
        names,
        [
            ("bad when", false),
            ("a deployment needs an approver", true),
            ("nobody approves their own deployment", true)
        ]
    );
    assert_eq!(
        found.examples[0].problems,
        [
            "when: doesn't parse".to_string(),
            format!("hint: {BAD_WHEN_HINT}")
        ]
    );
    assert!(found.examples[0].expected.is_empty());
    assert_eq!(found.summary.failed, 0);
    assert!(found.missing.is_empty(), "{:?}", found.missing);
}

#[test]
fn the_hint_of_a_when_line_of_a_list_names_the_line() {
    let found = data_of(&bad_when_policy(json!([
        "deployments[0].author becomes \"cat\"",
        "deployments[0].approver becomes 202612-21"
    ])));
    assert_eq!(
        found.examples[0].problems,
        [
            "when line 2: doesn't parse".to_string(),
            format!("hint: when line 2 {BAD_WHEN_HINT}")
        ]
    );
}

#[test]
fn a_refused_example_is_listed_and_counted_and_the_run_exits_two() {
    let policy = bad_when_policy(json!("deployments[0].approver becomes 202612-21"));
    assert_eq!(
        text_of(&policy, None, Some(3)),
        (
            format!(
                "refused: bad when\n  when: doesn't parse\n  hint: {BAD_WHEN_HINT}\npassed: a deployment needs an approver\npassed: nobody approves their own deployment\n3 examples: 2 passed, 0 failed, 1 refused\n"
            ),
            2
        )
    );
    assert_eq!(
        text_of(&policy, Some(&style(Show::Failed)), Some(3)),
        (
            format!(
                "✗ bad when\n  when: doesn't parse\n  hint: {BAD_WHEN_HINT}\n\n∴ 3 examples: 2 passed, 0 failed, 1 refused\n"
            ),
            2
        )
    );
}

#[test]
fn a_refused_example_exits_two_even_beside_an_example_that_failed() {
    let mut policy = bad_when_policy(json!("deployments[0].approver becomes 202612-21"));
    policy["tests"]["examples"][1] = fail_examples()[0].clone();
    let (text, code) = text_of(&policy, None, Some(3));
    assert_eq!(code, 2);
    assert!(
        text.ends_with("\n3 examples: 1 passed, 1 failed, 1 refused\n"),
        "{text}"
    );
}

fn ticket_policy(examples: Value) -> Value {
    let mut policy = cli_policy(examples);
    policy["requirements"]["approved"]["checks"]["has_ticket"] =
        json!("ticket is a non-empty string");
    policy
}

#[test]
fn the_data_lists_each_check_no_example_shows_failing_or_passing_when_every_example_passed() {
    let found = data_of(&ticket_policy(pass_examples()));
    assert_eq!(
        found.missing,
        [
            "no example shows has_ticket of approved failing",
            "no example shows has_ticket of approved passing"
        ]
    );
    assert_eq!(
        found.summary,
        Summary {
            examples: 2,
            passed: 2,
            failed: 0,
            refused: 0,
            missing: 2,
            findings: 0,
            not_run: 0
        }
    );
}

#[test]
fn the_data_lists_no_missing_check_while_an_example_failed() {
    let found = data_of(&cli_policy(fail_examples()));
    assert!(found.missing.is_empty(), "{:?}", found.missing);
    assert_eq!(
        found.summary,
        Summary {
            examples: 2,
            passed: 1,
            failed: 1,
            refused: 0,
            missing: 0,
            findings: 0,
            not_run: 0
        }
    );
}

#[test]
fn the_data_lists_no_missing_check_while_a_when_example_does_not_agree_on_a_variation() {
    let found = data_of(&cli_policy(vary_examples()));
    assert!(!found.examples[0].passed);
    assert!(found.missing.is_empty(), "{:?}", found.missing);
    assert_eq!(found.summary.missing, 0);
}

#[test]
fn the_data_lists_no_missing_check_while_an_example_whose_change_does_not_fit_failed() {
    let mut examples = pass_examples();
    examples.as_array_mut().unwrap().push(json!({
        "name": "a change that doesn't fit",
        "input": {"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]},
        "for": "one of deployments as d",
        "when": "d.aprovers becomes \"cat\"",
        "outcome": [{"approved": ["deployment d1 passes approver_set"]}]
    }));
    let found = data_of(&ticket_policy(examples));
    assert_eq!(
        found.examples[2].problems,
        ["the change doesn't fit the input: deployments[0].aprovers is missing"]
    );
    assert!(found.missing.is_empty(), "{:?}", found.missing);
    assert_eq!(found.summary.missing, 0);
}

#[test]
fn a_check_shown_failing_with_one_cause_is_not_missing_for_another_cause() {
    let examples = json!([{
        "name": "a deployment with no approver",
        "input": {"deployments": [
            {"id": "d1", "author": "ann"},
            {"id": "d2", "author": "ann", "approver": "bob"}
        ]},
        "outcome": [{"approved": [
            "deployment d1 fails approver_set with cause absent",
            "deployment d2 passes approver_set"
        ]}]
    }]);
    let found = data_of(&cli_policy(examples));
    assert!(found.examples[0].passed, "{:?}", found.examples[0].problems);
    assert_eq!(
        found.missing,
        [
            "no example shows not_self_approved of approved failing",
            "no example shows not_self_approved of approved passing"
        ]
    );
}

#[test]
fn a_check_line_of_a_when_example_that_passed_shows_its_check() {
    let mut examples = pass_examples();
    examples.as_array_mut().unwrap()[1] = vary_examples()[1].clone();
    let found = data_of(&cli_policy(examples));
    assert!(found.examples.iter().all(|one| one.passed));
    assert_eq!(
        found.missing,
        ["no example shows not_self_approved of approved failing"]
    );
}

#[test]
fn the_data_of_an_example_with_a_when_line_keeps_every_variation_and_no_cap() {
    let found = data_of(&cli_policy(vary_examples()));
    let first = &found.examples[0];
    assert!(!first.passed);
    assert_eq!(
        first.problems,
        ["the outcome doesn't agree on 4 of 4 variations"]
    );
    let variations = first.variations.as_ref().unwrap();
    assert_eq!(variations.len(), 4);
    assert_eq!(
        variations[0].changed,
        "deployments[0].approver is now \"ann\""
    );
    assert!(!variations[0].passed);
    assert_eq!(
        variations[0].problems,
        [
            "the report says deployment d1 fails not_self_approved with cause value because approver is \"ann\", and author is \"ann\""
        ]
    );
    assert!(first.actual.is_empty());
    let second = &found.examples[1];
    assert!(second.passed);
    assert!(second.variations.as_ref().unwrap()[0].passed);
}

fn agrees_with(text: &str, row: Value) -> bool {
    let policy = two_deployments_policy();
    let line = read_line(text, "four_eyes", &Shape::of(&policy)).unwrap();
    agrees(&row, &line)
}

#[test]
fn a_line_with_a_cause_agrees_only_with_a_failed_row_of_that_cause() {
    let row = |cause: Value| json!({"passed": false, "cause": cause, "message": "m"});
    let line = "deployment d1 fails c with cause absent";
    assert!(agrees_with(line, row(json!("absent"))));
    assert!(!agrees_with(line, row(json!("value"))));
    assert!(!agrees_with(line, row(json!(null))));
    assert!(!agrees_with(line, row(json!(["absent"]))));
    assert!(!agrees_with(line, json!({"passed": false, "message": "m"})));
    assert!(!agrees_with(
        line,
        json!({"passed": true, "cause": "absent", "message": "m"})
    ));
}

#[test]
fn a_line_with_a_cause_and_a_message_agrees_only_when_both_are_the_rows() {
    let row = json!({"passed": false, "cause": "absent", "message": "m"});
    assert!(agrees_with(
        "deployment d1 fails c with cause absent because m",
        row.clone()
    ));
    assert!(!agrees_with(
        "deployment d1 fails c with cause absent because n",
        row.clone()
    ));
    assert!(!agrees_with(
        "deployment d1 fails c with cause value because m",
        row
    ));
}

#[test]
fn a_line_for_a_check_ergo_adds_agrees_only_with_its_rows_cause() {
    let row = |cause: &str| json!({"passed": false, "cause": cause, "message": "m"});
    assert!(agrees_with(
        "fails $min_subjects with cause value",
        row("value")
    ));
    assert!(!agrees_with(
        "fails $min_subjects with cause value",
        row("absent")
    ));
}

fn read_when(fields: Value) -> Result<Vec<Example>, String> {
    let mut example = json!({
        "name": "a",
        "input": {"deployments": [
            {"id": "d1", "author": "ann", "env": "prod", "approvers": ["bob", "cat"]}
        ]},
        "outcome": ["compliant"]
    });
    for (key, value) in fields.as_object().unwrap() {
        example[key] = value.clone();
    }
    read(&cli_policy(json!([example])), false)
}

fn refused(read: Result<Vec<Example>, String>) -> Vec<String> {
    match read.map(|examples| examples[0].variations.clone()) {
        Ok(Some(Err(NotRun::Refused(problems)))) => problems,
        other => panic!("not refused: {other:?}"),
    }
}

fn changes_of(fields: Value) -> Vec<String> {
    read_when(fields).unwrap()[0]
        .variations
        .clone()
        .unwrap()
        .unwrap()
        .iter()
        .map(Variation::changed)
        .collect()
}

#[test]
fn an_example_can_have_a_list_of_when_lines_that_change_its_input_together() {
    assert_eq!(
        changes_of(json!({
            "for": "every deployments as d",
            "when": ["one of d.approvers becomes d.author", "d.env becomes \"dev\""]
        })),
        [
            "deployments[0].approvers[0] is now \"ann\", and deployments[0].env is now \"dev\"",
            "deployments[0].approvers[1] is now \"ann\", and deployments[0].env is now \"dev\"",
        ]
    );
    assert_eq!(
        changes_of(json!({"when": ["deployments[0].env becomes \"dev\""]})),
        ["deployments[0].env is now \"dev\""]
    );
}

#[test]
fn a_when_that_is_not_a_line_or_a_list_of_lines_is_refused() {
    for when in [
        json!(5),
        json!(null),
        json!({"line": "x goes missing"}),
        json!(true),
    ] {
        assert_eq!(
            refused(read_when(json!({"when": when}))),
            ["when isn't a line or a list of lines"],
            "{when}"
        );
    }
    assert_eq!(
        refused(read_when(json!({"when": []}))),
        ["when lists no lines"]
    );
    assert_eq!(
        refused(read_when(
            json!({"when": ["deployments goes missing", null]})
        )),
        ["when line 2 isn't text"]
    );
    assert_eq!(
        refused(read_when(json!({"when": [["deployments goes missing"]]}))),
        ["when line 1 isn't text"]
    );
}

#[test]
fn every_when_line_of_a_list_written_wrong_is_named_by_its_number() {
    assert_eq!(
        refused(read_when(json!({"when": [
            "deployments goes missing",
            "some deployments.env becomes 1",
            "$params.x goes missing"
        ]}))),
        [
            "when line 2: in a when line, write one of instead of some",
            "when line 3: a when line changes the input, never $params"
        ]
    );
    assert_eq!(
        refused(read_when(json!({"when": "$params.x goes missing"}))),
        ["when: a when line changes the input, never $params"]
    );
}

#[test]
fn an_alias_of_the_for_line_that_no_when_line_reads_is_refused() {
    assert_eq!(
        refused(read_when(json!({
            "for": "every deployments as d",
            "when": ["deployments[0].env becomes 1", "deployments[0].id becomes 2"]
        }))),
        ["for: nothing reads the alias d"]
    );
    assert_eq!(
        changes_of(json!({
            "for": "every deployments as d",
            "when": ["deployments[0].id becomes 2", "d.env becomes 1"]
        })),
        ["deployments[0].id is now 2, and deployments[0].env is now 1"]
    );
}

fn read_with_values(values: Value, when: Value) -> Result<Vec<Example>, String> {
    let mut policy = cli_policy(json!([{
        "name": "a",
        "input": {"deployments": [{"id": "d1", "author": "ann", "approvers": ["bob"]}]},
        "for": "every deployments as d",
        "when": when,
        "outcome": ["compliant"]
    }]));
    policy["tests"]["values"] = values;
    read(&policy, false)
}

fn changed_with_values(values: Value, when: Value) -> Vec<String> {
    read_with_values(values, when).unwrap()[0]
        .variations
        .clone()
        .unwrap()
        .unwrap()
        .iter()
        .map(Variation::changed)
        .collect()
}

#[test]
fn tests_values_are_shared_by_every_example_and_each_line_can_name_its_own() {
    let values = json!({
        "own": {"login": "ann"},
        "other": "zed",
        "unused": [1, 2]
    });
    assert_eq!(
        changed_with_values(
            values.clone(),
            json!([
                "d.approvers gets the value own",
                "d.author becomes the value other"
            ])
        ),
        [
            "deployments[0].approvers is now [{\"login\": \"ann\"}, \"bob\"], and deployments[0].author is now \"zed\"",
            "deployments[0].approvers is now [\"bob\", {\"login\": \"ann\"}], and deployments[0].author is now \"zed\"",
        ]
    );
    assert_eq!(
        changed_with_values(values, json!("d.author becomes the value other")),
        ["deployments[0].author is now \"zed\""]
    );
}

#[test]
fn a_name_that_is_not_in_tests_values_is_refused() {
    assert_eq!(
        refused(read_with_values(
            json!({"author_approval": {"state": "APPROVED"}}),
            json!([
                "d.approvers gets the value author_aproval",
                "d.author becomes the value nobody"
            ])
        )),
        [
            "no value named author_aproval in tests.values",
            "no value named nobody in tests.values"
        ]
    );
    let mut policy = cli_policy(json!([{
        "name": "a",
        "input": {"xs": [1]},
        "when": "xs gets the value single",
        "outcome": ["compliant"]
    }]));
    assert_eq!(
        refused(read(&policy, false)),
        ["no value named single in tests.values"]
    );
    policy["tests"]["values"] = json!({"single": 1});
    assert!(matches!(
        read(&policy, false).unwrap()[0].variations,
        Some(Ok(_))
    ));
}

#[test]
fn a_name_that_cannot_name_a_value_is_not_also_said_to_be_missing() {
    for name in ["params", "input", "every"] {
        assert_eq!(
            refused(read_with_values(
                json!({"own": 1}),
                json!([format!("d.environment becomes the value {name}")]),
            )),
            [format!("when line 1: {name} can't name a value")]
        );
    }
}

#[test]
fn tests_values_that_are_not_an_object_are_refused() {
    for values in [json!([]), json!(null), json!("own"), json!(1)] {
        assert_eq!(
            read_with_values(values.clone(), json!("d.author becomes \"zed\"")).map(|_| ()),
            Err("tests.values isn't an object".to_string()),
            "{values}"
        );
    }
}

#[test]
fn a_name_in_tests_values_that_a_when_line_cannot_write_is_refused() {
    for (name, quoted) in [
        ("author approval", "\"author approval\""),
        ("params", "\"params\""),
        ("input", "\"input\""),
        ("every", "\"every\""),
        ("1st", "\"1st\""),
        ("", "\"\""),
        (" own", "\" own\""),
        ("a.b", "\"a.b\""),
    ] {
        assert_eq!(
            read_with_values(json!({name: 1}), json!("d.author becomes \"zed\"")).map(|_| ()),
            Err(format!(
                "tests.values: {quoted} can't name a value: a name is a bare word, not params, input or a word of the grammar"
            )),
            "{name}"
        );
    }
    assert!(
        read_with_values(
            json!({"_v-2": 1, "the": 2, "value": 3}),
            json!("d.author becomes \"zed\"")
        )
        .is_ok()
    );
}

fn empty_checks_policy() -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"approved": {"subject": "deployment", "checks": {}}}
    })
}

fn checked_on(policy: &Value, outcome: Value) -> Checked {
    let report = crate::report(&json!({"deployments": []}), policy, &json!({}));
    check(&outcome, &report, policy)
}

#[test]
fn a_policy_written_wrong_still_says_which_check_line_names_no_check() {
    let checked = checked_on(
        &empty_checks_policy(),
        json!([{"approved": [
            "deployment d1 passes not_self_approved",
            "deployment d2 fails not_self_approved"
        ]}]),
    );
    assert_eq!(
        checked.problems,
        [
            "the policy is written wrong: approved: checks: empty: write at least one check, a name and then a sentence",
            "can't read the line 'deployment d1 passes not_self_approved': it names no check of approved",
            "can't read the line 'deployment d2 fails not_self_approved': it names no check of approved",
        ]
    );
}

#[test]
fn a_policy_written_wrong_still_says_which_heading_names_no_requirement() {
    let checked = checked_on(
        &empty_checks_policy(),
        json!([{"released": ["deployment d1 passes c"]}]),
    );
    assert_eq!(
        checked.problems,
        [
            "the policy is written wrong: approved: checks: empty: write at least one check, a name and then a sentence",
            "no requirement is called released",
        ]
    );
}

#[test]
fn an_example_with_a_when_line_says_once_that_the_policy_is_written_wrong() {
    let policy = empty_checks_policy();
    let inputs = [json!({"deployments": []}), json!({"deployments": [1]})];
    let variations: Vec<Variation> = inputs
        .iter()
        .map(|input| Variation {
            input: input.clone(),
            edits: Vec::new(),
        })
        .collect();
    let reports: Vec<Value> = inputs
        .iter()
        .map(|input| crate::report(input, &policy, &json!({})))
        .collect();
    let example = Example {
        name: "e".to_string(),
        input: json!({}),
        params: json!({}),
        input_name: None,
        outcome: json!([{"approved": ["deployment d1 fails c"]}]),
        variations: Some(Ok(variations.clone())),
    };
    let (checked, tried) = varied(&example, &variations, &mut reports.iter(), &policy);
    assert_eq!(
        checked.problems,
        [
            "the policy is written wrong: approved: checks: empty: write at least one check, a name and then a sentence",
            "can't read the line 'deployment d1 fails c': it names no check of approved",
        ]
    );
    assert!(tried.is_empty());
}

#[test]
fn an_example_after_a_when_example_of_a_policy_written_wrong_gets_its_own_report() {
    let policy = empty_checks_policy();
    let inputs = [json!({"deployments": []}), json!({"deployments": [1]})];
    let variations: Vec<Variation> = inputs
        .iter()
        .map(|input| Variation {
            input: input.clone(),
            edits: Vec::new(),
        })
        .collect();
    let mut reports: Vec<Value> = inputs
        .iter()
        .map(|input| crate::report(input, &policy, &json!({})))
        .collect();
    let next = json!({"marker": "report of the next example"});
    reports.push(next.clone());
    let example = Example {
        name: "e".to_string(),
        input: json!({}),
        params: json!({}),
        input_name: None,
        outcome: json!([{"approved": ["deployment d1 fails c"]}]),
        variations: Some(Ok(variations.clone())),
    };
    let mut stream = reports.iter();
    varied(&example, &variations, &mut stream, &policy);
    assert_eq!(stream.next(), Some(&next));
}

fn actual_on(outcome: Value) -> Vec<Item> {
    let policy = cli_policy(json!([]));
    let input = json!({"deployments": [
        {"id": "d1", "author": "ann", "approver": "bob"},
        {"id": "d2", "author": "cat", "approver": "cat"}
    ]});
    let report = crate::report(&input, &policy, &json!({}));
    check(&outcome, &report, &policy).actual
}

fn approved(lines: &[&str]) -> Vec<Item> {
    vec![Item::Group(
        "approved".to_string(),
        lines.iter().map(|line| line.to_string()).collect(),
    )]
}

#[test]
fn an_actual_line_for_an_expected_cause_shows_the_cause_and_no_message() {
    assert_eq!(
        actual_on(json!([{"approved": [
            "deployment d1 passes not_self_approved",
            "deployment d2 fails not_self_approved with cause absent"
        ]}])),
        approved(&[
            "deployment d1 passes not_self_approved",
            "deployment d2 fails not_self_approved with cause value"
        ])
    );
}

#[test]
fn an_actual_line_for_an_expected_failure_with_neither_shows_neither() {
    assert_eq!(
        actual_on(json!([{"approved": ["deployment d2 fails not_self_approved"]}])),
        approved(&[
            "deployment d1 passes not_self_approved",
            "deployment d2 fails not_self_approved"
        ])
    );
}

#[test]
fn an_actual_line_for_an_expected_cause_and_message_shows_both() {
    assert_eq!(
        actual_on(json!([{"approved": [
            "deployment d2 fails not_self_approved with cause absent because nope"
        ]}])),
        approved(&[
            "deployment d1 passes not_self_approved",
            "deployment d2 fails not_self_approved with cause value because approver is \"cat\", and author is \"cat\""
        ])
    );
}

#[test]
fn an_actual_line_for_an_expected_pass_keeps_the_report_form_of_the_failed_row() {
    assert_eq!(
        actual_on(json!([{"approved": ["deployment d2 passes not_self_approved"]}])),
        approved(&[
            "deployment d1 passes not_self_approved",
            "deployment d2 fails not_self_approved because approver is \"cat\", and author is \"cat\""
        ])
    );
}

#[test]
fn a_heading_that_names_a_check_the_requirement_lacks_shows_every_row_of_it() {
    assert_eq!(
        actual_on(json!([{"approved": [
            "deployment d1 passes not_self_aproved",
            "deployment d2 fails not_self_aproved with cause value"
        ]}])),
        approved(&[
            "deployment d1 passes approver_set",
            "deployment d1 passes not_self_approved",
            "deployment d2 passes approver_set",
            "deployment d2 fails not_self_approved because approver is \"cat\", and author is \"cat\""
        ])
    );
}

fn lines_of(items: &[Item]) -> Vec<String> {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Line(text) => vec![text.clone()],
            Item::Group(_, lines) => lines.clone(),
        })
        .collect()
}

fn lists_every_check(outcome: Value) -> bool {
    lines_of(&actual_on(outcome))
        .iter()
        .any(|line| line.contains("approver_set"))
}

#[test]
fn a_passes_line_with_a_cause_does_not_list_the_whole_requirement() {
    assert!(!lists_every_check(json!([{"approved": [
        "deployment d1 passes not_self_approved with cause value"
    ]}])));
}

#[test]
fn an_unknown_cause_word_does_not_list_the_whole_requirement() {
    assert!(!lists_every_check(json!([{"approved": [
        "deployment d2 fails not_self_approved with cause nope"
    ]}])));
}

#[test]
fn a_mistyped_subject_does_not_list_the_whole_requirement() {
    assert!(!lists_every_check(json!([{"approved": [
        "deploymnt d2 fails not_self_approved"
    ]}])));
}

#[test]
fn a_line_that_names_a_check_ergo_adds_does_not_list_the_whole_requirement() {
    assert!(!lists_every_check(json!([{"approved": [
        "deployment fails $min_subjects"
    ]}])));
}

#[test]
fn a_typo_in_a_check_name_lists_the_whole_requirement() {
    assert!(lists_every_check(json!([{"approved": [
        "deployment d2 fails not_self_aproved"
    ]}])));
}

fn reading_policy() -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"four_eyes": {"subject": "deployment", "checks": {
            "c": "approver does not equal author",
            "has_ticket": "ticket exists",
            "not_by_author": {"for": "some approvers as approver", "assert": "approver does not equal author"}
        }}}
    })
}

fn plain_problems(outcome: Value, input: Value) -> Vec<String> {
    let policy = reading_policy();
    let report = crate::report(&input, &policy, &json!({}));
    check(&outcome, &report, &policy).problems
}

fn one_deployment(fields: Value) -> Value {
    let mut deployment = json!({"id": "d1", "author": "ann", "approver": "bob", "ticket": "t1"});
    for (key, value) in fields.as_object().into_iter().flatten() {
        deployment[key] = value.clone();
    }
    json!({"deployments": [deployment]})
}

#[test]
fn a_passed_row_under_a_fails_line_says_what_it_read_in_the_order_of_its_inputs() {
    assert_eq!(
        plain_problems(
            json!([{"four_eyes": ["deployment d1 fails c"]}]),
            one_deployment(json!({}))
        ),
        [
            "the report says deployment d1 passes c",
            "  approver is \"bob\", and author is \"ann\""
        ]
    );
}

#[test]
fn a_passed_row_with_one_input_says_it_without_and() {
    assert_eq!(
        plain_problems(
            json!([{"four_eyes": ["deployment d1 fails has_ticket"]}]),
            one_deployment(json!({}))
        ),
        [
            "the report says deployment d1 passes has_ticket",
            "  ticket is \"t1\""
        ]
    );
}

#[test]
fn a_passed_row_without_inputs_says_nothing_more() {
    let given = Some((&Value::Null, &Value::Null));
    assert_eq!(what_it_read(&json!({"passed": true}), given), None);
    assert_eq!(
        what_it_read(&json!({"passed": true, "inputs": []}), given),
        None
    );
}

#[test]
fn a_passed_row_with_a_for_line_input_names_it_as_the_report_does_and_counts_the_rest() {
    assert_eq!(
        plain_problems(
            json!([{"four_eyes": ["deployment d1 fails not_by_author"]}]),
            one_deployment(json!({"approvers": ["a", "b", "c", "d", "e", "f", "g"]}))
        ),
        [
            "the report says deployment d1 passes not_by_author",
            "  approvers[] is [\"a\", \"b\", \"c\", and 4 more], and author is \"ann\""
        ]
    );
}

#[test]
fn under_a_when_variation_what_a_passed_row_read_sits_one_level_below_the_report_says_line() {
    assert_eq!(
        tried_on(
            json!([{"four_eyes": ["deployment d1 fails c"]}]),
            &[one_deployment(json!({}))]
        ),
        [[
            "the report says deployment d1 passes c",
            "  approver is \"bob\", and author is \"ann\""
        ]]
    );
}

#[test]
fn a_failed_row_under_a_passes_line_says_no_more_than_its_message() {
    assert_eq!(
        plain_problems(
            json!([{"four_eyes": ["deployment d1 passes c"]}]),
            one_deployment(json!({"approver": "ann"}))
        ),
        [
            "the report says deployment d1 fails c with cause value because approver is \"ann\", and author is \"ann\""
        ]
    );
}

#[test]
fn a_failed_row_that_a_passes_line_names_is_not_named_again_by_no_line_says() {
    assert_eq!(
        plain_problems(
            json!([{"four_eyes": ["deployment d1 passes c"]}]),
            one_deployment(json!({"approver": "ann"}))
        )
        .len(),
        1
    );
}

#[test]
fn two_passed_rows_that_read_the_same_each_keep_their_own_reading() {
    let input = json!({"deployments": [
        {"id": "d1", "author": "ann", "approver": "bob"},
        {"id": "d2", "author": "ann", "approver": "bob"}
    ]});
    assert_eq!(
        plain_problems(
            json!([{"four_eyes": ["deployment d1 fails c", "deployment d2 fails c"]}]),
            input
        ),
        [
            "the report says deployment d1 passes c",
            "  approver is \"bob\", and author is \"ann\"",
            "the report says deployment d2 passes c",
            "  approver is \"bob\", and author is \"ann\""
        ]
    );
}

#[test]
fn the_actual_lines_of_a_passed_row_stay_outcome_lines_with_nothing_read() {
    let policy = reading_policy();
    let input = one_deployment(json!({}));
    let report = crate::report(&input, &policy, &json!({}));
    let checked = check(
        &json!([{"four_eyes": ["deployment d1 fails c"]}]),
        &report,
        &policy,
    );
    assert_eq!(
        checked.actual,
        approved_in_four_eyes(&["deployment d1 passes c"])
    );
}

fn approved_in_four_eyes(lines: &[&str]) -> Vec<Item> {
    vec![Item::Group(
        "four_eyes".to_string(),
        lines.iter().map(|line| line.to_string()).collect(),
    )]
}

fn absent_ticket_problems(deployment: Value) -> Vec<String> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"four_eyes": {"subject": "deployment", "checks": {
            "no_ticket": "ticket does not exist"
        }}}
    });
    let input = json!({"deployments": [deployment]});
    let report = crate::report(&input, &policy, &json!({}));
    checking(
        &json!([{"four_eyes": ["deployment d1 fails no_ticket"]}]),
        &report,
        &policy,
        Some((&input, &json!({}))),
    )
    .problems
}

#[test]
fn a_passed_row_that_read_a_missing_field_says_it_is_missing() {
    assert_eq!(
        absent_ticket_problems(json!({"id": "d1", "author": "ann"})),
        [
            "the report says deployment d1 passes no_ticket",
            "  ticket is missing"
        ]
    );
}

#[test]
fn a_passed_row_that_read_a_null_says_it_is_null() {
    assert_eq!(
        absent_ticket_problems(json!({"id": "d1", "ticket": null})),
        [
            "the report says deployment d1 passes no_ticket",
            "  ticket is null"
        ]
    );
}

#[test]
fn a_passed_row_that_read_a_missing_and_a_present_field_says_each_as_it_was() {
    let input = json!({"deployments": [{"author": "ann"}]});
    assert_eq!(
        what_it_read(
            &json!({"passed": true, "inputs": [
                {"name": "approver", "value": null, "locations": ["/deployments/0"]},
                {"name": "author", "value": "ann", "locations": ["/deployments/0/author"]}
            ]}),
            Some((&input, &json!({})))
        ),
        Some("approver is missing, and author is \"ann\"".to_string())
    );
}

fn read_with(check: &str, input: Value, params: Value, id: &str) -> Vec<String> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"r": {"subject": "deployment", "checks": {"c": check}}}
    });
    let report = crate::report(&input, &policy, &params);
    checking(
        &json!([{"r": [format!("deployment {id} fails c")]}]),
        &report,
        &policy,
        Some((&input, &params)),
    )
    .problems
}

fn read_on(check: &str, deployment: Value) -> Vec<String> {
    read_with(check, json!({"deployments": [deployment]}), json!({}), "d1")
}

fn passes_and_read(read: &str) -> Vec<String> {
    vec![
        "the report says deployment d1 passes c".to_string(),
        format!("  {read}"),
    ]
}

#[test]
fn a_null_read_through_named_by_says_it_is_null() {
    assert_eq!(
        read_on(
            "m named by k is null",
            json!({"id": "d1", "k": "a", "m": {"a": null}})
        ),
        passes_and_read("m named by k is null, and k is \"a\"")
    );
}

#[test]
fn a_null_read_through_a_params_key_says_it_is_null() {
    assert_eq!(
        read_with(
            "m[$params.k] is null",
            json!({"deployments": [{"id": "d1", "m": {"a": null}}]}),
            json!({"k": "a"}),
            "d1"
        ),
        passes_and_read("m named by $params.k is null")
    );
}

#[test]
fn a_null_read_through_a_key_with_an_escaped_quote_says_it_is_null() {
    assert_eq!(
        read_on(
            "m.\"a\\\"b\" does not exist",
            json!({"id": "d1", "m": {"a\"b": null}})
        ),
        passes_and_read("m.\"a\\\"b\" is null")
    );
}

#[test]
fn a_missing_field_whose_name_repeats_the_last_key_read_says_it_is_missing() {
    assert_eq!(
        read_on(
            "spec.template.spec does not exist",
            json!({"id": "d1", "spec": {}})
        ),
        passes_and_read("spec.template.spec is missing")
    );
}

#[test]
fn a_missing_field_with_the_name_of_its_parent_says_it_is_missing() {
    assert_eq!(
        read_on("p.p does not exist", json!({"id": "d1", "p": {}})),
        passes_and_read("p.p is missing")
    );
}

#[test]
fn a_missing_field_two_steps_below_a_key_of_its_name_says_it_is_missing() {
    assert_eq!(
        read_on("p.q.p does not exist", json!({"id": "d1", "p": {}})),
        passes_and_read("p.q.p is missing")
    );
}

#[test]
fn a_missing_item_whose_position_matches_the_subject_index_says_it_is_missing() {
    assert_eq!(
        read_with(
            "item 2 of xs does not exist",
            json!({"deployments": [{"id": "d0"}, {"id": "d1"}]}),
            json!({}),
            "d1"
        ),
        passes_and_read("item 2 of xs is missing")
    );
}

#[test]
fn a_missing_quoted_number_key_matching_the_subject_index_says_it_is_missing() {
    assert_eq!(
        read_on(".\"0\" does not exist", json!({"id": "d1"})),
        passes_and_read("\"0\" is missing")
    );
}

#[test]
fn a_missing_field_of_a_child_subject_with_the_name_of_its_parent_field_says_it_is_missing() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {
            "deployment": {"from": "deployments", "identified_by": "id"},
            "who": {"from": "deployment.approver", "identified_by": "its location"}
        },
        "requirements": {"r": {"subject": "who", "checks": {"c": "approver does not exist"}}}
    });
    let input = json!({"deployments": [{"id": "d1", "approver": {"name": "bob"}}]});
    let report = crate::report(&input, &policy, &json!({}));
    assert_eq!(
        checking(
            &json!([{"r": ["who /deployments/0/approver in deployment d1 fails c"]}]),
            &report,
            &policy,
            Some((&input, &json!({}))),
        )
        .problems,
        [
            "the report says who /deployments/0/approver in deployment d1 passes c",
            "  approver is missing"
        ]
    );
}

fn read_under_when(when: &str) -> Vec<String> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"r": {"subject": "deployment", "checks": {"c": "approver does not exist"}}},
        "tests": {"examples": [{
            "name": "e",
            "input": {"deployments": [{"id": "d1", "approver": "bob"}]},
            "for": "every deployments as d",
            "when": when,
            "outcome": [{"r": ["deployment d1 fails c"]}]
        }]}
    });
    let examples = read(&policy, false).unwrap();
    let reports: Vec<Value> = runs(&examples)
        .iter()
        .map(|run| crate::report(&run.input, &policy, &run.params))
        .collect();
    data(&policy, &examples, Vary::None, &reports).examples[0]
        .variations
        .clone()
        .unwrap()
        .into_iter()
        .flat_map(|variation| variation.problems)
        .collect()
}

#[test]
fn under_a_when_variation_a_field_that_goes_missing_reads_as_missing() {
    assert_eq!(
        read_under_when("d.approver goes missing"),
        passes_and_read("approver is missing")
    );
}

#[test]
fn under_a_when_variation_a_field_that_becomes_null_reads_as_null() {
    assert_eq!(
        read_under_when("d.approver becomes null"),
        passes_and_read("approver is null")
    );
}

#[test]
fn a_location_that_does_not_reach_into_the_input_says_the_value_as_the_report_gives_it() {
    let row = json!({"passed": true, "inputs": [
        {"name": "approver", "value": null, "locations": ["/deployments/3"]}
    ]});
    let input = json!({"deployments": [{"id": "d1"}]});
    assert_eq!(
        what_it_read(&row, Some((&input, &json!({})))),
        Some("approver is null".to_string())
    );
}

#[test]
fn a_location_that_stops_at_a_value_that_holds_no_field_says_the_value_as_the_report_gives_it() {
    let row = json!({"passed": true, "inputs": [
        {"name": "p.q", "value": null, "locations": ["/deployments/0/p"]}
    ]});
    let input = json!({"deployments": [{"id": "d1", "p": "s"}]});
    assert_eq!(
        what_it_read(&row, Some((&input, &json!({})))),
        Some("p.q is null".to_string())
    );
}

#[test]
fn without_the_input_a_passed_row_says_the_value_as_the_report_gives_it() {
    let row = json!({"passed": true, "inputs": [
        {"name": "approver", "value": null, "locations": ["/deployments/0"]}
    ]});
    assert_eq!(
        what_it_read(&row, None),
        Some("approver is null".to_string())
    );
}

#[test]
fn a_params_location_that_stops_before_its_key_says_it_is_missing() {
    let row = json!({"passed": true, "inputs": [
        {"name": "$params.k", "value": null, "locations": ["$params:"]}
    ]});
    assert_eq!(
        what_it_read(&row, Some((&json!({}), &json!({})))),
        Some("$params.k is missing".to_string())
    );
}

#[test]
fn a_params_location_that_reaches_a_null_says_it_is_null() {
    let row = json!({"passed": true, "inputs": [
        {"name": "$params.k", "value": null, "locations": ["$params:/k"]}
    ]});
    assert_eq!(
        what_it_read(&row, Some((&json!({}), &json!({"k": null})))),
        Some("$params.k is null".to_string())
    );
}

#[test]
fn a_name_with_a_line_separator_is_written_escaped_in_what_a_passed_row_read() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"r": {"subject": "deployment", "checks": {
            "c": "k.\"a\u{2028}b\" is 1"
        }}}
    });
    let input = json!({"deployments": [{"id": "d1", "k": {"a\u{2028}b": 1}}]});
    let report = crate::report(&input, &policy, &json!({}));
    let problems = check(&json!([{"r": ["deployment d1 fails c"]}]), &report, &policy).problems;
    assert_eq!(problems.len(), 2);
    assert!(!problems.join("\n").contains('\u{2028}'), "{problems:?}");
}

fn approvals_policy() -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {
            "approved": {"subject": "pr", "checks": {"two": "count of approvers is 2"}}
        },
        "tests": {
            "inputs": {
                "two_approvers": {"pull_requests": [{"number": 7, "approvers": ["ann", "bob"]}]}
            },
            "examples": [
                {"name": "two", "input": "two_approvers", "outcome": [{"approved": ["pr 7 passes two"]}]},
                {"name": "one", "input": {"pull_requests": [{"number": 8, "approvers": ["ann"]}]}, "outcome": [{"approved": ["pr 8 fails two"]}]}
            ]
        }
    })
}

#[test]
fn a_finding_is_listed_after_the_examples_with_each_change_under_it_and_fails_the_run() {
    assert_eq!(
        run(&approvals_policy(), Vary::Read).unwrap(),
        (
            "passed: two\n\
             passed: one\n\
             finding: on input two_approvers, pr 7 passes two of approved, but fails it\n  \
             when pull_requests[0].approvers gets a copy of its last item at the end\n  \
             when pull_requests[0].approvers gets a copy of its first item at the start\n\
             finding: on the input of example one, pr 8 fails two of approved, but passes it\n  \
             when pull_requests[0].approvers gets a copy of its last item at the end\n\
             2 examples: 2 passed, 0 failed, 2 findings\n"
                .to_string(),
            1
        )
    );
}

#[test]
fn a_finding_has_the_fail_mark_on_a_terminal_and_the_summary_counts_it() {
    let policy = approvals_policy();
    let examples = read(&policy, true).unwrap();
    let build = |runs: Vec<Example>| -> Vec<Value> {
        runs.iter()
            .map(|e| crate::report(&e.input, &policy, &e.params))
            .collect()
    };
    let mut first = runs(&examples);
    first.extend(crate::vary::inputs(&examples, Vary::Read));
    let mut reports = build(first);
    reports.extend(build(crate::vary::runs(
        &policy,
        &examples,
        Vary::Read,
        &reports,
    )));
    let (text, code) = results_styled(
        &policy,
        &examples,
        Vary::Read,
        &reports,
        Some(&style(Show::Failed)),
        Some(3),
    );
    assert_eq!(code, 1);
    assert_eq!(
        text,
        "✗ on input two_approvers, pr 7 passes two of approved, but fails it\n  \
         when pull_requests[0].approvers gets a copy of its last item at the end\n  \
         when pull_requests[0].approvers gets a copy of its first item at the start\n\
         ✗ on the input of example one, pr 8 fails two of approved, but passes it\n  \
         when pull_requests[0].approvers gets a copy of its last item at the end\n\
         \n\
         ∴ 2 examples: 2 passed, 0 failed, 2 findings\n"
    );
}

#[test]
fn the_data_has_the_findings_and_counts_them() {
    let found = run_data(&approvals_policy(), Vary::Read);
    assert_eq!(found.findings.len(), 2);
    assert_eq!(found.summary.findings, 2);
    assert!(
        run_data(&approvals_policy(), Vary::None)
            .findings
            .is_empty()
    );
}

fn run_data(policy: &Value, vary: Vary) -> Results {
    let examples = read(policy, true).unwrap();
    let build = |runs: Vec<Example>| -> Vec<Value> {
        runs.iter()
            .map(|e| crate::report(&e.input, policy, &e.params))
            .collect()
    };
    let mut first = runs(&examples);
    first.extend(crate::vary::inputs(&examples, vary));
    let mut reports = build(first);
    reports.extend(build(crate::vary::runs(policy, &examples, vary, &reports)));
    data(policy, &examples, vary, &reports)
}

fn reviewed_policy(examples: Value) -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pull_request": {"from": "pull_requests", "identified_by": "id"}},
        "requirements": {"four_eyes": {"subject": "pull_request", "checks": {
            "reviewed": {"any_of": {
                "authors": "authors_known is true",
                "approvers": "approvers_known is true"
            }}
        }}},
        "tests": {"examples": examples}
    })
}

fn pull_request(name: &str, id: u32, authors: bool, approvers: bool, passes: bool) -> Value {
    json!({
        "name": name,
        "input": {"pull_requests": [{"id": id, "authors_known": authors, "approvers_known": approvers}]},
        "outcome": [{"four_eyes": [format!("pull_request {id} {} reviewed", if passes { "passes" } else { "fails" })]}]
    })
}

fn every_report(policy: &Value, examples: &[Example], vary: Vary) -> Vec<Value> {
    let build = |runs: Vec<Example>| -> Vec<Value> {
        runs.iter()
            .map(|e| crate::report(&e.input, policy, &e.params))
            .collect()
    };
    let mut first = runs(examples);
    first.extend(crate::vary::inputs(examples, vary));
    let mut reports = build(first);
    let second = crate::vary::runs(policy, examples, vary, &reports);
    reports.extend(build(second));
    let third = part_runs(policy, examples, &reports);
    reports.extend(
        third
            .iter()
            .map(|one| crate::report(&one.run.input, &one.policy, &one.run.params)),
    );
    reports
}

fn alone(policy: &Value) -> Vec<String> {
    let examples = read(policy, true).unwrap();
    let reports = every_report(policy, &examples, Vary::None);
    let found = data(policy, &examples, Vary::None, &reports);
    assert_eq!(found.summary.failed, 0, "{:?}", found.examples);
    found
        .missing
        .into_iter()
        .filter(|line| line.ends_with(" alone"))
        .collect()
}

#[test]
fn an_option_that_no_example_shows_holding_alone_is_listed_as_missing() {
    let policy = reviewed_policy(json!([
        pull_request("both hold", 7, true, true, true),
        pull_request("neither holds", 9, false, false, false)
    ]));
    assert_eq!(
        alone(&policy),
        vec![
            "no example shows option approvers of reviewed of four_eyes passing alone",
            "no example shows option authors of reviewed of four_eyes passing alone"
        ]
    );
}

#[test]
fn an_example_where_only_one_option_holds_shows_that_option_deciding_the_row() {
    let policy = reviewed_policy(json!([
        pull_request("both hold", 7, true, true, true),
        pull_request("neither holds", 9, false, false, false),
        pull_request("only the authors hold", 7, true, false, true),
        pull_request("only the approvers hold", 8, false, true, true)
    ]));
    assert_eq!(alone(&policy), Vec::<String>::new());
}

fn signed_policy(check: Value, examples: Value) -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"commit": {"from": "commits", "identified_by": "id"}},
        "requirements": {"trusted": {"subject": "commit", "checks": {"signed": check}}},
        "tests": {"examples": examples}
    })
}

fn commit(name: &str, signed: bool, verified: bool) -> Value {
    let passes = if signed && verified {
        "passes"
    } else {
        "fails"
    };
    json!({
        "name": name,
        "input": {"commits": [{"id": "c1", "signed": signed, "verified": verified}]},
        "outcome": [{"trusted": [format!("commit c1 {passes} signed")]}]
    })
}

#[test]
fn a_sentence_of_an_assert_list_that_never_fails_alone_is_listed_as_missing() {
    let policy = signed_policy(
        json!({"assert": ["signed is true", "verified is true"]}),
        json!([
            commit("both hold", true, true),
            commit("neither holds", false, false),
            commit("only the signature is missing", false, true)
        ]),
    );
    assert_eq!(
        alone(&policy),
        vec!["no example shows sentence 2 of signed of trusted failing alone"]
    );
}

#[test]
fn sentences_joined_with_and_are_counted_like_an_assert_list() {
    let policy = signed_policy(
        json!("signed is true and verified is true"),
        json!([
            commit("both hold", true, true),
            commit("only the verification is missing", true, false)
        ]),
    );
    assert_eq!(
        alone(&policy),
        vec!["no example shows sentence 1 of signed of trusted failing alone"]
    );
}

#[test]
fn a_part_whose_report_with_it_left_out_cannot_be_read_is_listed_as_missing() {
    let policy = reviewed_policy(json!([
        pull_request("only the authors hold", 7, true, false, true),
        pull_request("only the approvers hold", 8, false, true, true)
    ]));
    let examples = read(&policy, true).unwrap();
    let mut reports = every_report(&policy, &examples, Vary::None);
    let ran = runs(&examples).len();
    let written_wrong = crate::report(&json!({}), &json!({"requirements": 1}), &json!({}));
    assert_eq!(reports.len(), ran + 4);
    reports[ran] = Value::Null;
    reports[ran + 1] = written_wrong;
    reports[ran + 2].as_object_mut().unwrap().remove("results");
    let found = data(&policy, &examples, Vary::None, &reports);
    assert_eq!(
        found.missing,
        vec![
            "no example shows reviewed of four_eyes failing",
            "no example shows option approvers of reviewed of four_eyes passing alone",
            "no example shows option authors of reviewed of four_eyes passing alone"
        ]
    );
}

#[test]
fn no_report_is_built_with_a_part_left_out_while_an_example_fails() {
    let mut wrong = commit("neither holds", false, false);
    wrong["outcome"] = json!([{"trusted": ["commit c1 passes signed"]}]);
    let policy = signed_policy(
        json!({"assert": ["signed is true", "verified is true"]}),
        json!([commit("both hold", true, true), wrong]),
    );
    let examples = read(&policy, true).unwrap();
    let first: Vec<Value> = runs(&examples)
        .iter()
        .map(|e| crate::report(&e.input, &policy, &e.params))
        .collect();
    assert_eq!(part_runs(&policy, &examples, &first), Vec::new());
}

#[test]
fn a_part_that_decides_the_row_in_only_one_variation_is_shown() {
    let policy = signed_policy(
        json!({"assert": ["signed is true", "verified is true"]}),
        json!([
            commit("both hold", true, true),
            {
                "name": "a commit without a signature fails",
                "input": {"commits": [
                    {"id": "c1", "signed": false, "verified": true},
                    {"id": "c2", "signed": false, "verified": "no"}
                ]},
                "for": "one of commits as c",
                "when": "c.verified becomes false",
                "outcome": [{"trusted": ["commit c1 fails signed", "commit c2 fails signed"]}]
            },
            {
                "name": "an unverified commit fails",
                "input": {"commits": [{"id": "c1", "signed": false, "verified": false}]},
                "for": "one of commits as c",
                "when": ["c.signed becomes true"],
                "outcome": [{"trusted": ["commit c1 fails signed"]}]
            }
        ]),
    );
    assert_eq!(alone(&policy), Vec::<String>::new());
}

#[test]
fn a_part_that_cannot_be_left_out_is_listed_while_the_parts_that_are_shown_are_not() {
    let policy = reviewed_policy(json!([
        pull_request("only the authors hold", 7, true, false, true),
        pull_request("only the approvers hold", 8, false, true, true)
    ]));
    let examples = read(&policy, true).unwrap();
    let reports = every_report(&policy, &examples, Vary::None);
    let ran = runs(&examples).len();
    let mut found = parts(&policy);
    let cannot = Part {
        name: "sentence 1".to_string(),
        alone: "failing",
        policy: None,
        ..found[0].clone()
    };
    found.push(cannot.clone());
    let left = unshown(
        &found,
        &part_runs(&policy, &examples, &reports[..ran]),
        &reports[ran..],
    );
    assert_eq!(left, vec![cannot]);
}

fn two_flags(check: Value, examples: Value) -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"d": {"from": "ds", "identified_by": "id"}},
        "requirements": {"r": {"subject": "d", "checks": {"c": check}}},
        "tests": {"examples": examples}
    })
}

#[test]
fn an_option_is_not_shown_by_a_because_that_changes_while_the_row_still_fails() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pull_request": {"from": "pull_requests", "identified_by": "id"}},
        "requirements": {"four_eyes": {"subject": "pull_request", "checks": {
            "reviewed": {"any_of": {
                "authors": "every authors is a non-empty string",
                "approvers": "count of approvers is at least 1"
            }}
        }}},
        "tests": {"examples": [
            {
                "name": "both hold",
                "input": {"pull_requests": [{"id": 7, "authors": ["ann"], "approvers": ["bob"]}]},
                "outcome": [{"four_eyes": ["pull_request 7 passes reviewed"]}]
            },
            {
                "name": "neither holds",
                "input": {"pull_requests": [{"id": 8, "authors": [""], "approvers": []}]},
                "outcome": [{"four_eyes": ["pull_request 8 fails reviewed because approvers: count of approvers is 0; authors: item 1 of authors is \"\""]}]
            }
        ]}
    });
    assert_eq!(
        alone(&policy),
        vec![
            "no example shows option approvers of reviewed of four_eyes passing alone",
            "no example shows option authors of reviewed of four_eyes passing alone"
        ]
    );
}

fn one_each(check: Value, ok: Value, a: Value, b: Value) -> Value {
    let row = |id: u32, fields: Value| {
        let mut row = fields;
        row["id"] = json!(id);
        json!({"ds": [row]})
    };
    two_flags(
        check,
        json!([
            {"name": "ok", "input": row(1, ok), "outcome": [{"r": ["d 1 passes c"]}]},
            {"name": "a", "input": row(2, a), "outcome": [{"r": ["d 2 fails c"]}]},
            {"name": "b", "input": row(3, b), "outcome": [{"r": ["d 3 fails c"]}]}
        ]),
    )
}

#[test]
fn a_sentence_with_a_name_that_prints_back_differently_is_left_out_of_its_line() {
    let shapes = [
        (
            r#"x is true and ."a.b" is true"#,
            json!({"x": true, "a.b": true}),
            json!({"x": false, "a.b": true}),
            json!({"x": true, "a.b": false}),
        ),
        (
            r#".it is "q" and y is true"#,
            json!({"it": "q", "y": true}),
            json!({"it": "p", "y": true}),
            json!({"it": "q", "y": false}),
        ),
        (
            ".is is 1 and y is true",
            json!({"is": 1, "y": true}),
            json!({"is": 2, "y": true}),
            json!({"is": 1, "y": false}),
        ),
        (
            r#"."pull request" is 1 and y is true"#,
            json!({"pull request": 1, "y": true}),
            json!({"pull request": 2, "y": true}),
            json!({"pull request": 1, "y": false}),
        ),
        (
            "x is .it and y is true",
            json!({"x": 1, "it": 1, "y": true}),
            json!({"x": 1, "it": 2, "y": true}),
            json!({"x": 1, "it": 1, "y": false}),
        ),
        (
            r#"."it" is "a; b" and y is true"#,
            json!({"it": "a; b", "y": true}),
            json!({"it": "p", "y": true}),
            json!({"it": "a; b", "y": false}),
        ),
    ];
    for (check, ok, a, b) in shapes {
        let policy = one_each(json!(check), ok, a, b);
        assert_eq!(alone(&policy), Vec::<String>::new(), "{check}");
    }
}

#[test]
fn a_sentence_inside_an_option_with_a_name_that_prints_back_differently_is_left_out_of_its_line() {
    let policy = one_each(
        json!({"any_of": {"o1": ".it is 1 and y is true", "o2": "z is true"}}),
        json!({"it": 1, "y": true, "z": false}),
        json!({"it": 2, "y": true, "z": false}),
        json!({"it": 1, "y": false, "z": false}),
    );
    assert_eq!(
        alone(&policy),
        vec!["no example shows option o2 of c of r passing alone"]
    );
}

#[test]
fn each_sentence_of_an_option_that_no_example_shows_failing_alone_is_listed_by_its_option() {
    let policy = one_each(
        json!({"any_of": {"o1": "x is true and y is true", "o2": "z is true"}}),
        json!({"x": true, "y": true, "z": false}),
        json!({"x": false, "y": false, "z": false}),
        json!({"x": false, "y": false, "z": false}),
    );
    assert_eq!(
        alone(&policy),
        vec![
            "no example shows option o2 of c of r passing alone",
            "no example shows sentence 1 of option o1 of c of r failing alone",
            "no example shows sentence 2 of option o1 of c of r failing alone"
        ]
    );
}

#[test]
fn an_any_of_with_one_option_and_a_check_with_one_sentence_list_no_part() {
    for check in [
        json!({"any_of": {"o1": "x is true"}}),
        json!("x is true"),
        json!({"assert": ["x is true"]}),
    ] {
        let policy = one_each(
            check.clone(),
            json!({"x": true}),
            json!({"x": false}),
            json!({"x": false}),
        );
        assert_eq!(alone(&policy), Vec::<String>::new(), "{check}");
    }
}

#[test]
fn a_part_is_shown_by_a_covered_row_that_fails_with_no_line_naming_it() {
    let policy = reviewed_policy(json!([
        {
            "name": "one line, and two pull requests each on one option",
            "input": {"pull_requests": [
                {"id": 7, "authors_known": false, "approvers_known": false},
                {"id": 9, "authors_known": true, "approvers_known": false},
                {"id": 10, "authors_known": false, "approvers_known": true}
            ]},
            "outcome": [{"four_eyes": ["pull_request 7 fails reviewed"]}]
        },
        pull_request("both hold", 1, true, true, true)
    ]));
    assert_eq!(alone(&policy), Vec::<String>::new());
}

#[test]
fn a_sentence_is_not_shown_by_a_because_that_changes_while_the_row_still_fails() {
    let policy = two_flags(
        json!({"assert": ["x is true", "y is true"]}),
        json!([
            {"name": "both hold", "input": {"ds": [{"id": 1, "x": true, "y": true}]}, "outcome": [{"r": ["d 1 passes c"]}]},
            {"name": "both fail", "input": {"ds": [{"id": 2, "x": false, "y": false}]}, "outcome": [{"r": ["d 2 fails c because x is false; y is false"]}]}
        ]),
    );
    assert_eq!(
        alone(&policy),
        vec![
            "no example shows sentence 1 of c of r failing alone",
            "no example shows sentence 2 of c of r failing alone"
        ]
    );
}

#[test]
fn a_sentence_is_not_shown_by_a_cause_that_changes_while_the_row_still_fails() {
    let policy = two_flags(
        json!({"assert": ["x is true", "y is true"]}),
        json!([
            {"name": "both hold", "input": {"ds": [{"id": 1, "x": true, "y": true}]}, "outcome": [{"r": ["d 1 passes c"]}]},
            {"name": "both fail", "input": {"ds": [{"id": 2, "x": false, "y": null}]}, "outcome": [{"r": ["d 2 fails c with cause null"]}]}
        ]),
    );
    assert_eq!(
        alone(&policy),
        vec![
            "no example shows sentence 1 of c of r failing alone",
            "no example shows sentence 2 of c of r failing alone"
        ]
    );
}

#[test]
fn the_data_from_each_change_reduced_alone_is_the_data_from_every_report() {
    let approvals = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {"approved": {"subject": "pr", "checks": {"two": "count of approvers is 2"}}},
        "tests": {"examples": [{
            "name": "two",
            "input": {"pull_requests": [{"number": 7, "approvers": ["ann", "bob"]}]},
            "outcome": [{"approved": ["pr 7 passes two"]}]
        }]}
    });
    let cases = [
        (approvals, Vary::Read, true),
        (cli_policy(vary_examples()), Vary::All, false),
        (
            reviewed_policy(json!([pull_request(
                "only the authors hold",
                7,
                true,
                false,
                true
            )])),
            Vary::Read,
            false,
        ),
    ];
    for (policy, vary, finds) in cases {
        let examples = read(&policy, true).unwrap();
        let every = data(
            &policy,
            &examples,
            vary,
            &every_report(&policy, &examples, vary),
        );
        assert_eq!(every.findings.is_empty(), !finds);
        assert_eq!(
            run(&policy, vary).unwrap(),
            results_text(&every, None, Some(VARIATIONS_SHOWN))
        );
    }
}

fn written_wrong_policy() -> Value {
    let mut policy = cli_policy(pass_examples());
    policy["ergo_spec"] = json!("v0.0");
    policy
}

#[test]
fn a_policy_written_wrong_is_said_once_and_its_examples_are_not_run() {
    let found = data_of(&written_wrong_policy());
    assert_eq!(
        found.policy_problems.len(),
        1,
        "{:?}",
        found.policy_problems
    );
    assert!(
        found.policy_problems[0].starts_with("the policy is written wrong: "),
        "{:?}",
        found.policy_problems
    );
    assert!(found.examples.is_empty());
    assert_eq!(
        found.summary,
        Summary {
            examples: 2,
            passed: 0,
            failed: 0,
            refused: 0,
            missing: 0,
            findings: 0,
            not_run: 2
        }
    );
}

#[test]
fn a_policy_written_wrong_prints_one_problem_and_not_run_and_exits_with_2() {
    let found = data_of(&written_wrong_policy());
    let (text, code) = results_text(&found, None, None);
    assert_eq!(code, 2);
    assert_eq!(
        text.matches("the policy is written wrong").count(),
        1,
        "{text}"
    );
    assert!(text.ends_with("2 examples: not run\n"), "{text}");
    assert!(!text.contains("failed"), "{text}");
}

fn bad_sentence_policy() -> Value {
    let mut policy = cli_policy(pass_examples());
    policy["requirements"]["approved"]["checks"]["approver_set"] =
        json!("approver is a non empty string");
    policy
}

#[test]
fn a_policy_written_wrong_on_a_terminal_marks_the_problem_and_the_summary_and_leaves_the_hint_plain()
 {
    let found = data_of(&bad_sentence_policy());
    assert!(
        found.policy_problems.len() > 1,
        "{:?}",
        found.policy_problems
    );
    let (text, code) = results_text(&found, Some(&style(Show::Failed)), None);
    assert_eq!(code, 2);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], format!("✗ {}", found.policy_problems[0]));
    assert_eq!(lines[1], found.policy_problems[1]);
    assert!(lines[1].starts_with("  hint: "), "{text}");
    assert_eq!(lines[lines.len() - 2], "");
    assert_eq!(lines[lines.len() - 1], "∴ 2 examples: not run");
    let coloured = Style {
        color: true,
        glyphs: true,
        show: Show::Failed,
    };
    let (text, _) = results_text(&found, Some(&coloured), None);
    assert!(
        text.starts_with(&format!("\x1b[31m✗ {}\x1b[0m\n", found.policy_problems[0])),
        "{text}"
    );
}

#[test]
fn every_requirement_written_wrong_is_named_once_in_the_order_of_the_report() {
    let mut policy = cli_policy(pass_examples());
    policy["requirements"] = json!({
        "zeta": {"subject": "nowhere", "checks": {"c": "x is 1"}},
        "alpha": {"subject": "nowhere", "checks": {"c": "x is 1"}},
        "mid": {"subject": "deployment", "checks": {"c": "x is 1"}}
    });
    let found = data_of(&policy);
    assert_eq!(
        found.policy_problems,
        [
            "the policy is written wrong: alpha: subject: not in subjects: write \"deployment\", or define \"nowhere\" under subjects",
            "the policy is written wrong: zeta: subject: not in subjects: write \"deployment\", or define \"nowhere\" under subjects",
        ]
    );
    assert!(found.examples.is_empty());
    assert_eq!(found.summary.not_run, 2);
}

#[test]
fn a_policy_written_wrong_runs_no_when_example_and_says_so_once() {
    let mut policy = cli_policy(vary_examples());
    policy["ergo_spec"] = json!("v0.0");
    let found = data_of(&policy);
    assert_eq!(
        found.policy_problems.len(),
        1,
        "{:?}",
        found.policy_problems
    );
    assert!(found.examples.is_empty());
    assert_eq!(found.summary.not_run, 2);
    let (text, code) = results_text(&found, None, None);
    assert_eq!(code, 2);
    assert!(text.ends_with("2 examples: not run\n"), "{text}");
}

fn colour(show: Show) -> Style {
    Style {
        color: true,
        glyphs: true,
        show,
    }
}

#[test]
fn the_summary_is_green_when_every_example_passed_and_nothing_is_missing() {
    let (text, code) = text_of(
        &cli_policy(pass_examples()),
        Some(&colour(Show::Failed)),
        Some(3),
    );
    assert_eq!(code, 0);
    assert!(
        text.ends_with("\x1b[1;32m∴ 2 examples: 2 passed, 0 failed\x1b[0m\n"),
        "{text}"
    );
}

#[test]
fn the_summary_is_yellow_when_every_example_passed_and_a_check_has_no_example() {
    let (text, code) = text_of(
        &ticket_policy(pass_examples()),
        Some(&colour(Show::Failed)),
        Some(3),
    );
    assert_eq!(code, 1);
    assert!(
        text.ends_with(
            "\x1b[1;33m∴ 2 examples: 2 passed, 0 failed, 2 checks without an example\x1b[0m\n"
        ),
        "{text}"
    );
}

#[test]
fn the_summary_is_red_when_an_example_failed() {
    let (text, code) = text_of(
        &cli_policy(fail_examples()),
        Some(&colour(Show::Failed)),
        Some(3),
    );
    assert_eq!(code, 1);
    assert!(
        text.ends_with("\x1b[1;31m∴ 2 examples: 1 passed, 1 failed\x1b[0m\n"),
        "{text}"
    );
}

#[test]
fn the_summary_is_red_when_the_examples_were_not_run() {
    let mut policy = cli_policy(vary_examples());
    policy["ergo_spec"] = json!("v0.0");
    let found = data_of(&policy);
    let (text, code) = results_text(&found, Some(&colour(Show::Failed)), Some(3));
    assert_eq!(code, 2);
    assert!(
        text.ends_with("\x1b[1;31m∴ 2 examples: not run\x1b[0m\n"),
        "{text}"
    );
}

#[test]
fn the_summary_is_yellow_when_every_example_passed_and_only_a_finding_is_left() {
    let found = Results {
        summary: Summary {
            examples: 1,
            passed: 1,
            failed: 0,
            refused: 0,
            missing: 0,
            findings: 1,
            not_run: 0,
        },
        examples: Vec::new(),
        missing: Vec::new(),
        findings: Vec::new(),
        policy_problems: Vec::new(),
    };
    let (text, code) = results_text(&found, Some(&colour(Show::Failed)), Some(3));
    assert_eq!(code, 1);
    assert!(
        text.ends_with("\x1b[1;33m∴ 1 example: 1 passed, 0 failed, 1 finding\x1b[0m\n"),
        "{text}"
    );
}

#[test]
fn the_summary_says_a_check_without_an_example_in_the_singular_for_one() {
    let found = Results {
        summary: Summary {
            examples: 1,
            passed: 1,
            failed: 0,
            refused: 0,
            missing: 1,
            findings: 0,
            not_run: 0,
        },
        examples: Vec::new(),
        missing: vec!["no example shows c of r failing".to_string()],
        findings: Vec::new(),
        policy_problems: Vec::new(),
    };
    let (text, _) = results_text(&found, None, None);
    assert!(
        text.ends_with("1 example: 1 passed, 0 failed, 1 check without an example\n"),
        "{text}"
    );
}

#[test]
fn an_example_with_one_variation_that_breaks_it_says_the_variation_not_one_of_one() {
    let found = data_of(&cli_policy(json!([{
        "name": "approval by someone else holds",
        "input": {"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]},
        "for": "one of deployments as d",
        "when": "d.approver becomes d.author",
        "outcome": [{"approved": ["deployment d1 passes not_self_approved"]}]
    }])));
    assert_eq!(
        found.examples[0].problems,
        ["the outcome doesn't agree on the variation"]
    );
}

#[test]
fn show_all_names_the_input_of_an_example_and_the_report_lines_it_passed_on() {
    let mut policy = cli_policy(pass_examples());
    policy["tests"]["inputs"] = json!({"two deployments": pass_examples()[0]["input"].clone()});
    policy["tests"]["examples"][0]["input"] = json!("two deployments");
    let (text, code) = text_of(&policy, Some(&style(Show::All)), Some(3));
    assert_eq!(code, 0);
    assert!(
        text.starts_with(
            "✓ a deployment needs an approver (two deployments)\n  deployment d1 fails approver_set because approver is missing\n  deployment d2 passes approver_set\n✓ nobody approves their own deployment\n"
        ),
        "{text}"
    );
}

#[test]
fn show_failed_does_not_name_the_input_of_an_example_that_passed() {
    let mut policy = cli_policy(pass_examples());
    policy["tests"]["inputs"] = json!({"two deployments": pass_examples()[0]["input"].clone()});
    policy["tests"]["examples"][0]["input"] = json!("two deployments");
    let (text, _) = text_of(&policy, Some(&style(Show::Failed)), Some(3));
    assert_eq!(text, "∴ 2 examples: 2 passed, 0 failed\n");
}

fn staying_approver_policy() -> Value {
    cli_policy(json!([vary_examples()[1].clone()]))
}

fn shown_text(show: Show, most: Option<usize>) -> (String, u8) {
    let policy = staying_approver_policy();
    let examples = read(&policy, true).unwrap();
    let reports: Vec<Value> = runs(&examples)
        .iter()
        .map(|e| crate::report(&e.input, &policy, &e.params))
        .collect();
    let found = data(&policy, &examples, Vary::None, &reports);
    results_text_shown(&found, None, show, most)
}

#[test]
fn plain_output_with_show_all_lists_the_variations_of_a_passing_example_in_the_order_they_are_made()
{
    let (text, _) = shown_text(Show::All, Some(3));
    assert!(
        text.starts_with(
            "passed: an approver that stays holds\n  deployments[0].author is now \"zed\"\nmissing:"
        ),
        "{text}"
    );
}

#[test]
fn plain_output_with_show_failed_lists_no_variation_of_a_passing_example() {
    let (text, _) = shown_text(Show::Failed, Some(3));
    assert!(
        text.starts_with("passed: an approver that stays holds\nmissing:"),
        "{text}"
    );
}

fn loan_policy(loan: Value) -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"loan": loan},
        "requirements": {"due": {"subject": "loan", "checks": {"due_date_set": "due exists"}}}
    })
}

fn min_subjects_row(requirement: &str, subject: Value, passed: bool, message: &str) -> Value {
    json!({
        "requirement": requirement,
        "check": "$min_subjects",
        "subject": subject,
        "passed": passed,
        "cause": "absent",
        "message": message
    })
}

fn problems_on_rows(policy: &Value, rows: Vec<Value>, lines: &[&str]) -> Vec<String> {
    let report = json!({
        "compliant": false,
        "requirements": {"due": {"status": "not_met"}},
        "results": rows
    });
    check(&json!([{ "due": lines }]), &report, policy).problems
}

fn loan_missing(passed: bool, message: &str) -> Vec<Value> {
    vec![min_subjects_row(
        "due",
        json!({"type": "loan", "id": null}),
        passed,
        message,
    )]
}

const NO_FROM_HINT: &str = r#"hint: loan has no "from", so it reads the input's field "loan": write "from" to name the list its subjects are in"#;

#[test]
fn a_line_with_no_row_says_why_with_the_failed_min_subjects_row_of_its_subject() {
    let policy = loan_policy(json!({"from": "loans", "identified_by": "id"}));
    assert_eq!(
        problems_on_rows(
            &policy,
            loan_missing(false, "loans is missing"),
            &["loan L1 fails due_date_set"]
        ),
        [
            "the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loans is missing"
        ]
    );
}

#[test]
fn a_line_with_no_row_of_a_subject_without_from_gets_a_hint_to_write_from() {
    let policy = loan_policy(json!({"identified_by": "id"}));
    assert_eq!(
        problems_on_rows(
            &policy,
            loan_missing(false, "loan is missing"),
            &["loan L1 fails due_date_set"]
        ),
        [
            "the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing",
            NO_FROM_HINT,
        ]
    );
}

#[test]
fn a_line_with_no_row_says_only_that_when_the_min_subjects_row_of_its_subject_passed() {
    let policy = loan_policy(json!({"identified_by": "id"}));
    assert_eq!(
        problems_on_rows(
            &policy,
            loan_missing(true, ""),
            &["loan L1 fails due_date_set"]
        ),
        ["the report has no row for loan L1 and due_date_set in due"]
    );
}

#[test]
fn a_line_with_no_row_is_not_explained_by_the_min_subjects_row_of_another_requirement() {
    let policy = loan_policy(json!({"identified_by": "id"}));
    let rows = vec![min_subjects_row(
        "other",
        json!({"type": "loan", "id": null}),
        false,
        "loan is missing",
    )];
    assert_eq!(
        problems_on_rows(&policy, rows, &["loan L1 fails due_date_set"]),
        ["the report has no row for loan L1 and due_date_set in due"]
    );
}

#[test]
fn a_line_with_no_row_names_a_failed_min_subjects_row_without_a_message_with_no_colon() {
    let policy = loan_policy(json!({"from": "loans", "identified_by": "id"}));
    assert_eq!(
        problems_on_rows(
            &policy,
            loan_missing(false, ""),
            &["loan L1 fails due_date_set"]
        ),
        ["the report has no row for loan L1 and due_date_set in due, because $min_subjects fails"]
    );
}

#[test]
fn two_lines_with_no_row_of_a_subject_without_from_say_the_hint_once() {
    let policy = loan_policy(json!({"identified_by": "id"}));
    assert_eq!(
        problems_on_rows(
            &policy,
            loan_missing(false, "loan is missing"),
            &["loan L1 fails due_date_set", "loan L2 fails due_date_set"]
        ),
        [
            "the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing",
            NO_FROM_HINT,
            "the report has no row for loan L2 and due_date_set in due, because $min_subjects fails: loan is missing",
        ]
    );
}

fn artifact_policy() -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {
            "deployment": {"from": "deployments", "identified_by": "id"},
            "artifact": {"from": "deployment.artifacts", "identified_by": "name"}
        },
        "requirements": {"due": {"subject": "artifact", "checks": {"signed": "signed is true"}}}
    })
}

#[test]
fn a_child_line_with_no_row_is_explained_by_the_min_subjects_row_of_its_parent_or_one_with_no_in() {
    let policy = artifact_policy();
    let line = ["artifact web in deployment d1 fails signed"];
    let rows = |subject: Value| vec![min_subjects_row("due", subject, false, "m")];
    let said = "the report has no row for artifact web in deployment d1 and signed in due";
    let because = format!("{said}, because $min_subjects fails: m");
    let in_d1 = json!({"type": "artifact", "id": null, "in": {"deployment": "d1"}});
    let in_d2 = json!({"type": "artifact", "id": null, "in": {"deployment": "d2"}});
    let no_in = json!({"type": "artifact", "id": null});
    let parent = json!({"type": "deployment", "id": null});
    assert_eq!(
        problems_on_rows(&policy, rows(in_d1), &line),
        std::slice::from_ref(&because)
    );
    assert_eq!(
        problems_on_rows(&policy, rows(no_in), &line),
        std::slice::from_ref(&because)
    );
    assert_eq!(problems_on_rows(&policy, rows(in_d2), &line), [said]);
    assert_eq!(problems_on_rows(&policy, rows(parent), &line), [said]);
}

#[test]
fn a_child_line_with_no_row_is_not_explained_by_a_min_subjects_row_whose_in_is_not_an_object() {
    let policy = artifact_policy();
    let rows = vec![min_subjects_row(
        "due",
        json!({"type": "artifact", "id": null, "in": "d1"}),
        false,
        "m",
    )];
    assert_eq!(
        problems_on_rows(
            &policy,
            rows,
            &["artifact web in deployment d1 fails signed"]
        ),
        ["the report has no row for artifact web in deployment d1 and signed in due"]
    );
}

#[test]
fn a_min_subjects_line_with_no_row_is_not_explained_by_another_min_subjects_row() {
    let policy = artifact_policy();
    let rows = vec![min_subjects_row(
        "due",
        json!({"type": "artifact", "id": null}),
        false,
        "m",
    )];
    let problems = problems_on_rows(
        &policy,
        rows,
        &["artifact in deployment d1 fails $min_subjects"],
    );
    assert_eq!(
        problems[0],
        "the report has no row for artifact in deployment d1 and $min_subjects in due"
    );
}
