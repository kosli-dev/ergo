use ergo_policy_engine::examples::{self, Edit, PathStep, Variation};
use serde_json::{Value, json};

fn policy(for_word: &str, approvers: Value, examples: Value) -> Value {
    json!({
        "ergo_spec": ergo_policy_engine::SPEC,
        "subjects": {"deployment": {
            "from": "deployments whose environment is \"prod\"",
            "identified_by": "id"
        }},
        "requirements": {"four_eyes": {"subject": "deployment", "checks": {"not_by_author": {
            "for": format!("{for_word} approvers as approver"),
            "assert": "approver does not equal author"
        }}}},
        "tests": {
            "inputs": {"written": {"deployments": [
                {"id": "d1", "environment": "prod", "author": "ann", "approvers": approvers}
            ]}},
            "examples": examples
        }
    })
}

fn example(name: &str, when: &str, line: &str) -> Value {
    json!({
        "name": name,
        "input": "written",
        "for": "every deployments as d",
        "when": when,
        "outcome": [{"four_eyes": [line]}]
    })
}

fn written(approvers: Value) -> Value {
    json!({"deployments": [
        {"id": "d1", "environment": "prod", "author": "ann", "approvers": approvers}
    ]})
}

#[test]
fn an_example_with_a_when_line_is_read_with_the_variations_it_makes() {
    let policy = policy(
        "some",
        json!(["bob", "cat"]),
        json!([example(
            "the author may approve too",
            "d.approvers gets d.author",
            "deployment d1 passes not_by_author"
        )]),
    );
    let read = examples::read(&policy, true).unwrap();
    assert_eq!(read[0].input, written(json!(["bob", "cat"])));
    let gets = |index: usize| {
        vec![Edit::Gets {
            path: vec![
                PathStep::Key("deployments".to_string()),
                PathStep::Index(0),
                PathStep::Key("approvers".to_string()),
            ],
            index,
            value: json!("ann"),
        }]
    };
    let made = vec![
        Variation {
            input: written(json!(["ann", "bob", "cat"])),
            edits: gets(0),
        },
        Variation {
            input: written(json!(["bob", "ann", "cat"])),
            edits: gets(1),
        },
        Variation {
            input: written(json!(["bob", "cat", "ann"])),
            edits: gets(2),
        },
    ];
    assert_eq!(read[0].variations, Some(Ok(made.clone())));
    assert_eq!(
        made.iter().map(Variation::changed).collect::<Vec<_>>(),
        [
            "deployments[0].approvers is now [\"ann\", \"bob\", \"cat\"]",
            "deployments[0].approvers is now [\"bob\", \"ann\", \"cat\"]",
            "deployments[0].approvers is now [\"bob\", \"cat\", \"ann\"]",
        ]
    );
}

#[test]
fn an_example_without_a_when_line_has_no_variations() {
    let policy = policy(
        "some",
        json!(["bob"]),
        json!([{"name": "plain", "input": "written", "outcome": ["compliant"]}]),
    );
    assert_eq!(examples::read(&policy, true).unwrap()[0].variations, None);
}

#[test]
fn an_example_runs_once_for_each_variation_and_never_on_the_input_as_written() {
    let policy = policy(
        "some",
        json!(["bob", "cat"]),
        json!([
            {"name": "plain", "input": "written", "outcome": ["compliant"]},
            example("adds", "d.approvers gets d.author", "deployment d1 passes not_by_author"),
            example("misfit", "d.reviewers gets d.author", "deployment d1 passes not_by_author"),
            example("all", "every d.approvers becomes d.author", "deployment d1 fails not_by_author"),
        ]),
    );
    let read = examples::read(&policy, true).unwrap();
    let runs = examples::runs(&read);
    let inputs: Vec<Value> = runs.iter().map(|run| run.input.clone()).collect();
    assert_eq!(
        inputs,
        [
            written(json!(["bob", "cat"])),
            written(json!(["ann", "bob", "cat"])),
            written(json!(["bob", "ann", "cat"])),
            written(json!(["bob", "cat", "ann"])),
            written(json!(["ann", "ann"])),
        ]
    );
    assert!(runs.iter().all(|run| run.variations.is_none()));
}

#[test]
fn the_outcome_is_checked_on_each_variation_and_not_on_the_input_as_written() {
    let policy = policy(
        "some",
        json!(["bob", "cat"]),
        json!([
            example(
                "the author may approve too, if someone else does",
                "d.approvers gets d.author",
                "deployment d1 passes not_by_author"
            ),
            example(
                "approval by the author alone isn't enough",
                "every d.approvers becomes d.author",
                "deployment d1 fails not_by_author"
            ),
        ]),
    );
    assert_eq!(
        examples::run(&policy, examples::Vary::None),
        Ok((
            "passed: the author may approve too, if someone else does\npassed: approval by the author alone isn't enough\n2 examples: 2 passed, 0 failed\n".to_string(),
            0
        ))
    );
}

#[test]
fn a_named_value_and_several_when_lines_change_the_input_of_every_variation() {
    let policy = json!({
        "ergo_spec": ergo_policy_engine::SPEC,
        "subjects": {"pull request": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {"peer_reviewed": {"subject": "pull request", "checks": {"peer": {
            "for": "some reviews as review",
            "assert": ["review.state is \"APPROVED\"", "review.author.login does not equal author.login"]
        }}}},
        "tests": {
            "inputs": {"approved_by_bob": {"pull_requests": [{
                "number": 101,
                "author": {"login": "ann"},
                "reviews": [{"author": {"login": "bob"}, "state": "APPROVED"}]
            }]}},
            "values": {
                "author_approval": {"author": {"login": "ann"}, "state": "APPROVED"},
                "author_comment": {"author": {"login": "ann"}, "state": "COMMENTED"},
                "bob_comment": {"author": {"login": "bob"}, "state": "COMMENTED"}
            },
            "examples": [
                {
                    "name": "an approval by the author beside one by someone else still passes",
                    "input": "approved_by_bob",
                    "for": "every pull_requests as pr",
                    "when": "pr.reviews gets the value author_approval",
                    "outcome": [{"peer_reviewed": ["pull request 101 passes peer"]}]
                },
                {
                    "name": "a comment by the author in place of bob's approval fails",
                    "input": "approved_by_bob",
                    "for": "every pull_requests as pr",
                    "when": ["first of pr.reviews becomes the value author_comment", "pr.number becomes 102"],
                    "outcome": [{"peer_reviewed": ["pull request 102 fails peer"]}]
                },
                {
                    "name": "the author's approval alone fails",
                    "input": "approved_by_bob",
                    "for": "every pull_requests as pr",
                    "when": "first of pr.reviews becomes the value author_approval",
                    "outcome": [{"peer_reviewed": ["pull request 101 fails peer"]}]
                },
                {
                    "name": "a comment by bob alone fails",
                    "input": "approved_by_bob",
                    "for": "every pull_requests as pr",
                    "when": "first of pr.reviews becomes the value bob_comment",
                    "outcome": [{"peer_reviewed": ["pull request 101 fails peer"]}]
                }
            ]
        }
    });
    let (text, code) = examples::run(&policy, examples::Vary::None).unwrap();
    assert_eq!(
        (text.as_str(), code),
        (
            "passed: an approval by the author beside one by someone else still passes\npassed: a comment by the author in place of bob's approval fails\npassed: the author's approval alone fails\npassed: a comment by bob alone fails\n4 examples: 4 passed, 0 failed\n",
            0
        )
    );
}

#[test]
fn an_outcome_that_holds_only_on_the_input_as_written_fails_the_example() {
    let policy = policy(
        "some",
        json!(["bob", "cat"]),
        json!([example(
            "wrong",
            "every d.approvers becomes d.author",
            "deployment d1 passes not_by_author"
        )]),
    );
    assert_eq!(
        examples::run(&policy, examples::Vary::None),
        Ok((
            "failed: wrong\n  the outcome doesn't agree on 1 of 1 variation\n  deployments[0].approvers[0] is now \"ann\", and deployments[0].approvers[1] is now \"ann\"\n    the report says deployment d1 fails not_by_author with cause value because item 1 of approvers: approver is \"ann\", and author is \"ann\"; item 2 of approvers: approver is \"ann\", and author is \"ann\"\n  expected:\n    - four_eyes:\n        - deployment d1 passes not_by_author\n1 example: 0 passed, 1 failed\n".to_string(),
            1
        ))
    );
}

#[test]
fn an_example_fails_when_any_variation_disagrees_and_counts_them_all() {
    let policy = policy(
        "every",
        json!(["ann", "bob", "cat"]),
        json!([example(
            "one more approver is fine",
            "d.approvers gets \"ann\"",
            "deployment d1 fails not_by_author because item 1 of approvers: approver is \"ann\", and author is \"ann\""
        )]),
    );
    let (text, code) = examples::run(&policy, examples::Vary::None).unwrap();
    assert_eq!(code, 1);
    assert_eq!(
        text.lines().take(4).collect::<Vec<_>>(),
        [
            "failed: one more approver is fine",
            "  the outcome doesn't agree on 4 of 4 variations",
            "  deployments[0].approvers is now [\"ann\", \"ann\", \"bob\", \"cat\"]",
            "    the report says deployment d1 fails not_by_author with cause value because item 1 of approvers: approver is \"ann\", and author is \"ann\"; item 2 of approvers: approver is \"ann\", and author is \"ann\"",
        ]
    );
    assert_eq!(text.lines().nth(8), Some("  and 1 more"));
    assert_eq!(text.lines().nth(9), Some("  expected:"));
}

#[test]
fn only_the_variations_that_disagree_are_named() {
    let policy = policy(
        "every",
        json!(["bob", "cat"]),
        json!([example(
            "one approver may be anyone",
            "one of d.approvers becomes \"bob\"",
            "deployment d1 passes not_by_author"
        )]),
    );
    let mut policy = policy;
    policy["tests"]["inputs"]["written"]["deployments"][0]["author"] = json!("cat");
    let (text, _) = examples::run(&policy, examples::Vary::None).unwrap();
    assert_eq!(
        text.lines().take(5).collect::<Vec<_>>(),
        [
            "failed: one approver may be anyone",
            "  the outcome doesn't agree on 1 of 2 variations",
            "  deployments[0].approvers[0] is now \"bob\"",
            "    the report says deployment d1 fails not_by_author with cause value because item 2 of approvers: approver is \"cat\", and author is \"cat\"",
            "  expected:",
        ]
    );
}

#[test]
fn a_change_that_does_not_fit_fails_the_example_and_the_others_still_run() {
    let policy = policy(
        "some",
        json!(["bob", "cat"]),
        json!([
            example(
                "typo",
                "d.aprovers gets d.author",
                "deployment d1 passes not_by_author"
            ),
            example(
                "nothing",
                "d.author becomes \"ann\"",
                "deployment d1 passes not_by_author"
            ),
            example(
                "fine",
                "d.approvers gets d.author",
                "deployment d1 passes not_by_author"
            ),
        ]),
    );
    assert_eq!(
        examples::run(&policy, examples::Vary::None),
        Ok((
            "failed: typo\n  the change doesn't fit the input: deployments[0].aprovers is missing\nfailed: nothing\n  the change changes nothing: every variation is the input as written\npassed: fine\n3 examples: 1 passed, 2 failed\n".to_string(),
            1
        ))
    );
}

#[test]
fn more_than_a_hundred_variations_fail_the_example_with_the_count() {
    let many: Vec<Value> = (0..100).map(|n| json!(format!("a{n}"))).collect();
    let policy = policy(
        "some",
        json!(many),
        json!([example(
            "too many",
            "d.approvers gets d.author",
            "deployment d1 passes not_by_author"
        )]),
    );
    let (text, code) = examples::run(&policy, examples::Vary::None).unwrap();
    assert_eq!(code, 1);
    assert_eq!(
        text.lines().take(2).collect::<Vec<_>>(),
        [
            "failed: too many",
            "  this when makes 101 variations; at most 100"
        ]
    );
}

#[test]
fn a_passing_example_with_when_shows_its_checks_for_the_missing_checks() {
    let policy = policy(
        "some",
        json!(["bob", "cat"]),
        json!([example(
            "alone",
            "every d.approvers becomes d.author",
            "deployment d1 fails not_by_author"
        )]),
    );
    assert_eq!(
        examples::run(&policy, examples::Vary::None),
        Ok((
            "passed: alone\nmissing: no example shows not_by_author of four_eyes passing\n1 example: 1 passed, 0 failed, 1 check without an example\n".to_string(),
            1
        ))
    );
}
