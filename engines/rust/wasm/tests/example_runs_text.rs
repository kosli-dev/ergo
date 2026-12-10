use ergo_policy_engine::SPEC;
use ergo_policy_wasm::{example_results_text, example_runs_text, outcome_text, report_text};
use serde_json::{Value, json};

fn policy_with(examples: Value) -> String {
    json!({
        "ergo_spec": SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"approved": {"subject": "deployment", "checks": {
            "approver_set": "approver is a non-empty string",
            "not_self_approved": "approver does not equal author"
        }}},
        "tests": {"params": {"team": "a"}, "examples": examples}
    })
    .to_string()
}

fn plain() -> Value {
    json!({
        "name": "a deployment needs an approver",
        "input": {"deployments": [{"id": "d1", "author": "ann"}]},
        "outcome": [{"approved": ["deployment d1 fails approver_set because approver is missing"]}]
    })
}

fn varied() -> Value {
    json!({
        "name": "an approver can't be the author",
        "input": {"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]},
        "params": {"team": "b"},
        "for": "one of deployments as d",
        "when": "d.approver becomes d.author",
        "outcome": [{"approved": ["deployment d1 passes not_self_approved"]}]
    })
}

fn reports_for(policy: &str, runs: &Value) -> String {
    let reports: Vec<Value> = runs
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            let text = report_text(
                &run["input"].to_string(),
                policy,
                &run["params"].to_string(),
            )
            .unwrap();
            serde_json::from_str(&text).unwrap()
        })
        .collect();
    Value::Array(reports).to_string()
}

fn parsed(text: Result<String, String>) -> Value {
    serde_json::from_str(&text.unwrap()).unwrap()
}

#[test]
fn the_runs_are_in_the_order_of_the_examples_with_one_run_for_each_variation() {
    let policy = policy_with(json!([plain(), varied()]));
    let runs = parsed(example_runs_text(&policy, "none"));
    assert_eq!(
        runs,
        json!([
            {
                "name": "a deployment needs an approver",
                "when": null,
                "input": {"deployments": [{"id": "d1", "author": "ann"}]},
                "params": {"team": "a"}
            },
            {
                "name": "an approver can't be the author",
                "when": "deployments[0].approver is now \"ann\"",
                "input": {"deployments": [{"id": "d1", "author": "ann", "approver": "ann"}]},
                "params": {"team": "b"}
            }
        ])
    );
}

#[test]
fn examples_written_wrong_give_the_message_of_examples_read_and_no_runs() {
    let policy = policy_with(json!([plain(), plain()]));
    assert_eq!(
        example_runs_text(&policy, "none").unwrap_err(),
        "two examples are called a deployment needs an approver"
    );
    assert_eq!(
        example_results_text(&policy, "none", "[]", "[]", "[]").unwrap_err(),
        "two examples are called a deployment needs an approver"
    );
    let none = policy_with(json!([]));
    assert_eq!(
        example_runs_text(&none, "none").unwrap_err(),
        "the policy has no examples"
    );
}

#[test]
fn an_example_whose_when_line_does_not_parse_has_no_run_and_is_reported_refused_with_a_hint() {
    let mut bad = varied();
    bad["name"] = json!("bad when");
    bad["when"] = json!("d.approver becomes 202612-21");
    let policy = policy_with(json!([bad, plain()]));
    let runs = parsed(example_runs_text(&policy, "none"));
    assert_eq!(
        runs.as_array()
            .unwrap()
            .iter()
            .map(|run| run["name"].clone())
            .collect::<Vec<_>>(),
        [json!("a deployment needs an approver")]
    );
    let reports = reports_for(&policy, &runs);
    let results = parsed(example_results_text(&policy, "none", &reports, "[]", "[]"));
    assert_eq!(
        results["summary"],
        json!({"examples": 2, "passed": 1, "failed": 0, "refused": 1, "missing": 0, "findings": 0, "not_run": 0})
    );
    assert_eq!(results["examples"][0]["name"], "bad when");
    assert_eq!(results["examples"][0]["passed"], false);
    assert_eq!(results["examples"][0]["refused"], true);
    assert_eq!(
        results["examples"][0]["problems"],
        json!([
            "when: doesn't parse",
            "hint: stops reading at column 20 (\"202612-21\"), where it expected a number, a path, a string, false, first, item, last, null, the or true"
        ])
    );
    assert_eq!(results["examples"][1]["passed"], true);
    assert_eq!(results["examples"][1]["refused"], false);
}

#[test]
fn a_line_with_no_row_says_why_with_the_failed_min_subjects_row_and_hints_at_from() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"loan": {"identified_by": "id"}},
        "requirements": {"due": {"subject": "loan", "checks": {"due_date_set": "due exists"}}},
        "tests": {"examples": [{
            "name": "a loan needs a due date",
            "input": {"loans": [{"id": "L1"}]},
            "outcome": [{"due": ["loan L1 fails due_date_set"]}]
        }]}
    })
    .to_string();
    let runs = parsed(example_runs_text(&policy, "none"));
    let reports = reports_for(&policy, &runs);
    let results = parsed(example_results_text(&policy, "none", &reports, "[]", "[]"));
    assert_eq!(
        results["examples"][0]["problems"],
        json!([
            "the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing",
            "hint: loan has no \"from\", so it reads the input's field \"loan\": write \"from\" to name the list its subjects are in"
        ])
    );
}

#[test]
fn a_policy_or_reports_that_are_not_json_are_named_in_the_message() {
    assert!(
        example_runs_text("{", "none")
            .unwrap_err()
            .starts_with("the policy isn't valid JSON: ")
    );
    let policy = policy_with(json!([plain()]));
    assert!(
        example_results_text("{", "none", "[]", "[]", "[]")
            .unwrap_err()
            .starts_with("the policy isn't valid JSON: ")
    );
    assert!(
        example_results_text(&policy, "none", "nope", "[]", "[]")
            .unwrap_err()
            .starts_with("the reports aren't valid JSON: ")
    );
    assert_eq!(
        example_results_text(&policy, "none", "{}", "[]", "[]").unwrap_err(),
        "the reports aren't a list"
    );
}

#[test]
fn the_results_of_reports_built_for_the_runs_say_which_examples_passed() {
    let policy = policy_with(json!([plain(), varied()]));
    let runs = parsed(example_runs_text(&policy, "none"));
    let reports = reports_for(&policy, &runs);
    let results = parsed(example_results_text(&policy, "none", &reports, "[]", "[]"));
    assert_eq!(
        results["summary"],
        json!({"examples": 2, "passed": 1, "failed": 1, "refused": 0, "missing": 0, "findings": 0, "not_run": 0})
    );
    assert_eq!(
        results["examples"][0]["name"],
        "a deployment needs an approver"
    );
    assert_eq!(results["examples"][0]["passed"], true);
    assert_eq!(results["examples"][0]["problems"], json!([]));
    assert_eq!(results["examples"][0]["variations"], Value::Null);
    let second = &results["examples"][1];
    assert_eq!(second["passed"], false);
    assert_eq!(
        second["problems"],
        json!(["the outcome doesn't agree on the variation"])
    );
    assert_eq!(
        second["expected"],
        json!([{"approved": ["deployment d1 passes not_self_approved"]}])
    );
    assert_eq!(second["actual"], json!([]));
    assert_eq!(second["variations"][0]["passed"], false);
    assert_eq!(
        second["variations"][0]["changed"],
        "deployments[0].approver is now \"ann\""
    );
    assert_eq!(results["missing"], json!([]));
    assert!(results.get("warnings").is_none(), "{results}");
}

#[test]
fn the_results_name_the_input_of_an_example_that_used_one_from_tests_inputs() {
    let mut policy: Value = serde_json::from_str(&policy_with(json!([plain()]))).unwrap();
    policy["tests"]["inputs"] =
        json!({"no approver": {"deployments": [{"id": "d1", "author": "ann"}]}});
    policy["tests"]["examples"] = json!([
        {
            "name": "named",
            "input": "no approver",
            "outcome": [{"approved": ["deployment d1 fails approver_set because approver is missing"]}]
        },
        plain()
    ]);
    let policy = policy.to_string();
    let runs = parsed(example_runs_text(&policy, "none"));
    let reports = reports_for(&policy, &runs);
    let results = parsed(example_results_text(&policy, "none", &reports, "[]", "[]"));
    assert_eq!(results["examples"][0]["input_name"], "no approver");
    assert_eq!(results["examples"][1]["input_name"], Value::Null);
}

#[test]
fn when_every_example_passed_the_results_list_each_check_no_example_shows_as_missing() {
    let policy = policy_with(json!([plain()]));
    let runs = parsed(example_runs_text(&policy, "none"));
    let results = parsed(example_results_text(
        &policy,
        "none",
        &reports_for(&policy, &runs),
        "[]",
        "[]",
    ));
    assert_eq!(
        results["missing"],
        json!([
            "no example shows approver_set of approved passing",
            "no example shows not_self_approved of approved failing",
            "no example shows not_self_approved of approved passing"
        ])
    );
    assert_eq!(
        results["summary"],
        json!({"examples": 1, "passed": 1, "failed": 0, "refused": 0, "missing": 3, "findings": 0, "not_run": 0})
    );
}

#[test]
fn a_line_on_its_own_in_an_outcome_comes_back_as_text() {
    let example = json!({
        "name": "not compliant",
        "input": {"deployments": [{"id": "d1", "author": "ann"}]},
        "outcome": ["not compliant"]
    });
    let policy = policy_with(json!([example]));
    let runs = parsed(example_runs_text(&policy, "none"));
    let results = parsed(example_results_text(
        &policy,
        "none",
        &reports_for(&policy, &runs),
        "[]",
        "[]",
    ));
    assert_eq!(results["examples"][0]["expected"], json!(["not compliant"]));
}

#[test]
fn a_report_that_is_missing_counts_as_null_and_its_example_fails() {
    let policy = policy_with(json!([plain()]));
    let results = parsed(example_results_text(&policy, "none", "[]", "[]", "[]"));
    assert_eq!(results["examples"][0]["passed"], false);
    assert_eq!(results["summary"]["failed"], 1);
}

#[test]
fn a_report_that_is_not_an_object_never_passes_an_example() {
    let policy = policy_with(json!([plain()]));
    let results = parsed(example_results_text(&policy, "none", "[1]", "[]", "[]"));
    assert_eq!(results["examples"][0]["passed"], false);
}

#[test]
fn the_outcome_of_a_report_is_the_yaml_lines_ergo_report_prints() {
    let policy = policy_with(json!([plain()]));
    let report = report_text(
        r#"{"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]}"#,
        &policy,
        "{}",
    )
    .unwrap();
    assert_eq!(
        outcome_text(&report, &policy).unwrap(),
        "- compliant\n- approved is met:\n    - deployment d1 passes approver_set\n    - deployment d1 passes not_self_approved\n"
    );
}

#[test]
fn an_outcome_that_cannot_be_shown_yet_says_why_and_bad_json_is_named() {
    let policy = policy_with(json!([plain()]));
    assert!(
        outcome_text("{", &policy)
            .unwrap_err()
            .starts_with("the report isn't valid JSON: ")
    );
    assert!(
        outcome_text("{}", "nope")
            .unwrap_err()
            .starts_with("the policy isn't valid JSON: ")
    );
    let wrong = policy.replace("a non-empty string", "a non empty string");
    let report = report_text("{}", &wrong, "{}").unwrap();
    assert!(
        outcome_text(&report, &wrong)
            .unwrap_err()
            .contains("written wrong")
    );
}

#[test]
fn a_policy_written_wrong_gives_one_problem_and_runs_no_example() {
    let policy = policy_with(json!([plain(), plain_other(), varied()])).replace(SPEC, "v0.0");
    let runs = parsed(example_runs_text(&policy, "none"));
    let results = parsed(example_results_text(
        &policy,
        "none",
        &reports_for(&policy, &runs),
        "[]",
        "[]",
    ));
    assert_eq!(results["examples"], json!([]));
    assert_eq!(
        results["policy_problems"].as_array().unwrap().len(),
        1,
        "{results}"
    );
    assert!(
        results["policy_problems"][0]
            .as_str()
            .unwrap()
            .starts_with("the policy is written wrong: "),
        "{results}"
    );
    assert_eq!(
        results["summary"],
        json!({"examples": 3, "passed": 0, "failed": 0, "refused": 0, "missing": 0, "findings": 0, "not_run": 3})
    );
}

fn plain_other() -> Value {
    let mut other = plain();
    other["name"] = json!("another one");
    other
}
