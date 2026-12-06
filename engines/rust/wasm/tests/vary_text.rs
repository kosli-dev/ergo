use ergo_policy_engine::SPEC;
use ergo_policy_engine::vary::{Plan, Vary};
use ergo_policy_wasm::{
    example_change_findings_by_rust_text, example_change_findings_text, example_part_runs_text,
    example_results_text, example_runs_text, report_text,
};
use serde_json::{Value, json};

fn vary_policy() -> String {
    json!({
        "ergo_spec": SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {"approved": {"subject": "pr", "checks": {"two": "count of approvers is 2"}}},
        "tests": {
            "inputs": {"two_approvers": {"pull_requests": [{"number": 7, "approvers": ["ann", "bob"]}]}},
            "examples": [{
                "name": "two approvers are enough",
                "input": "two_approvers",
                "outcome": [{"approved": ["pr 7 passes two"]}]
            }]
        }
    })
    .to_string()
}

fn parsed(text: Result<String, String>) -> Value {
    serde_json::from_str(&text.unwrap()).unwrap()
}

fn build(policy: &str, runs: &Value) -> Vec<Value> {
    runs.as_array()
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
        .collect()
}

#[test]
fn a_vary_adds_each_input_as_written_to_the_first_runs() {
    let policy = vary_policy();
    let none = parsed(example_runs_text(&policy, "none"));
    assert_eq!(none.as_array().unwrap().len(), 1);
    let read = parsed(example_runs_text(&policy, "read"));
    assert_eq!(read.as_array().unwrap().len(), 2);
    assert_eq!(read[1]["when"], Value::Null);
    assert_eq!(read[1]["input"], read[0]["input"]);
}

#[test]
fn a_vary_that_is_not_none_read_or_all_is_named_in_the_message() {
    let policy = vary_policy();
    assert_eq!(
        example_runs_text(&policy, "some").unwrap_err(),
        "vary must be none, read or all"
    );
}

#[test]
fn the_change_findings_are_those_of_the_inputs_changed_once_and_none_without_a_vary() {
    let policy = vary_policy();
    let first = build(&policy, &parsed(example_runs_text(&policy, "read")));
    let first = Value::Array(first).to_string();
    let none = parsed(example_change_findings_by_rust_text(
        &policy, "none", &first, 0, 0,
    ));
    assert_eq!(none, json!({"total": 0, "findings": []}));
    let all = parsed(example_change_findings_by_rust_text(
        &policy, "read", &first, 0, 4,
    ));
    assert_eq!(all["total"], 4);
    let middle = parsed(example_change_findings_by_rust_text(
        &policy, "read", &first, 1, 2,
    ));
    assert_eq!(middle["total"], 4);
    assert_eq!(middle["findings"][0], all["findings"][1]);
    assert_eq!(middle["findings"][1], all["findings"][2]);
    assert_eq!(middle["findings"].as_array().unwrap().len(), 2);
    let changes: Vec<&str> = all["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["change"].as_str().unwrap())
        .collect();
    assert_eq!(
        changes,
        [
            "when \"pull_requests copy\" appears as a copy of pull_requests",
            "when pull_requests[0].\"approvers copy\" appears as a copy of pull_requests[0].approvers",
            "when pull_requests[0].approvers gets a copy of its last item at the end",
            "when pull_requests[0].approvers gets a copy of its first item at the start"
        ]
    );
}

#[test]
fn a_count_of_zero_gives_only_the_total_and_builds_no_report() {
    let policy = vary_policy();
    let first = build(&policy, &parsed(example_runs_text(&policy, "read")));
    let first = Value::Array(first).to_string();
    let found = parsed(example_change_findings_text(
        &policy,
        "read",
        &first,
        0,
        0,
        |_: &str, _: &str| -> Result<String, String> { panic!("no report is built") },
    ));
    assert_eq!(found, json!({"total": 4, "findings": []}));
}

#[test]
fn change_findings_fail_when_a_run_asked_for_is_past_the_last() {
    let policy = vary_policy();
    let first = build(&policy, &parsed(example_runs_text(&policy, "read")));
    let first = Value::Array(first).to_string();
    let past = example_change_findings_by_rust_text(&policy, "read", &first, 3, 2);
    assert_eq!(past.unwrap_err(), "there is no change 4");
    let after = example_change_findings_by_rust_text(&policy, "read", &first, 9, 1);
    assert_eq!(after.unwrap_err(), "there is no change 9");
}

#[test]
fn change_findings_fail_when_the_first_reports_are_fewer_than_the_first_round() {
    let policy = vary_policy();
    let mut first = build(&policy, &parsed(example_runs_text(&policy, "read")));
    first.pop();
    let first = Value::Array(first).to_string();
    let message = example_change_findings_by_rust_text(&policy, "read", &first, 0, 0).unwrap_err();
    assert_eq!(message, "reports hold 1 runs, but vary read needs 2");
}

#[test]
fn change_findings_fail_when_the_build_fails_or_gives_what_is_not_json() {
    let policy = vary_policy();
    let first = build(&policy, &parsed(example_runs_text(&policy, "read")));
    let first = Value::Array(first).to_string();
    let failed = example_change_findings_text(&policy, "read", &first, 1, 1, |_, _| {
        Err("out of memory".to_string())
    });
    assert_eq!(
        failed.unwrap_err(),
        "the report of change 1 wasn't built: out of memory"
    );
    let broken =
        example_change_findings_text(&policy, "read", &first, 0, 1, |_, _| Ok("{".to_string()));
    assert!(
        broken
            .unwrap_err()
            .starts_with("the report of change 0 isn't valid JSON: ")
    );
}

#[test]
fn change_findings_built_by_rust_match_those_built_by_a_function() {
    let policy = vary_policy();
    let first = build(&policy, &parsed(example_runs_text(&policy, "read")));
    let first = Value::Array(first).to_string();
    let by_rust = example_change_findings_by_rust_text(&policy, "read", &first, 0, 4).unwrap();
    let by_function =
        example_change_findings_text(&policy, "read", &first, 0, 4, |input, params| {
            report_text(input, &policy, params)
        })
        .unwrap();
    assert_eq!(by_rust, by_function);
}

#[test]
fn without_a_vary_the_results_have_no_findings() {
    let policy = vary_policy();
    let reports = Value::Array(build(&policy, &parsed(example_runs_text(&policy, "none"))));
    let results = parsed(example_results_text(
        &policy,
        "none",
        &reports.to_string(),
        "[]",
        "[]",
    ));
    assert_eq!(results["findings"], json!([]));
    assert_eq!(results["summary"]["findings"], 0);
}

#[test]
fn results_of_a_vary_fail_when_the_reports_are_fewer_than_both_rounds_run() {
    let policy = vary_policy();
    let reports = Value::Array(build(&policy, &parsed(example_runs_text(&policy, "none"))));
    let message =
        example_results_text(&policy, "read", &reports.to_string(), "[]", "[]").unwrap_err();
    assert_eq!(message, "reports hold 1 runs, but vary read needs 2");
}

#[test]
fn results_of_a_vary_fail_when_the_findings_of_a_change_are_missing() {
    let policy = vary_policy();
    let (first, _, parts) = all_reports_in_one_go(&policy, "read");
    let mut changes = findings_by_function(&policy, "read", &first, usize::MAX);
    changes.pop();
    let message = example_results_text(
        &policy,
        "read",
        &Value::Array(first).to_string(),
        &Value::Array(changes).to_string(),
        &Value::Array(parts).to_string(),
    )
    .unwrap_err();
    assert_eq!(message, "the findings hold 3 changes, but the plan has 4");
}

#[test]
fn results_of_a_vary_fail_when_the_report_of_an_input_as_written_is_null() {
    let policy = vary_policy();
    let mut first = build(&policy, &parsed(example_runs_text(&policy, "read")));
    first[1] = Value::Null;
    let message = example_results_text(
        &policy,
        "read",
        &Value::Array(first).to_string(),
        "[]",
        "[]",
    )
    .unwrap_err();
    assert_eq!(
        message,
        "the report of the input as written of example two approvers are enough is missing"
    );
}

fn part_reports(runs: &Value) -> Vec<Value> {
    runs.as_array()
        .unwrap()
        .iter()
        .map(|run| {
            let text = report_text(
                &run["input"].to_string(),
                &run["policy"].to_string(),
                &run["params"].to_string(),
            )
            .unwrap();
            serde_json::from_str(&text).unwrap()
        })
        .collect()
}

fn all_reports_in_one_go(policy: &str, vary: &str) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    let first = build(policy, &parsed(example_runs_text(policy, vary)));
    let first_text = Value::Array(first.clone()).to_string();
    let read: Value = serde_json::from_str(policy).unwrap();
    let examples = ergo_policy_engine::examples::read(&read, true).unwrap();
    let plan = Plan::of(&read, &examples, Vary::named(vary).unwrap(), &first);
    let second = (0..plan.len())
        .map(|at| {
            let run = plan.run(at).unwrap();
            ergo_policy_engine::report(&run.input, &read, &run.params)
        })
        .collect();
    let parts = part_reports(&parsed(example_part_runs_text(policy, vary, &first_text)));
    (first, second, parts)
}

#[test]
fn results_refuse_findings_out_of_plan_order() {
    let policy = vary_policy();
    let (first, _, parts) = all_reports_in_one_go(&policy, "read");
    let mut changes = findings_by_function(&policy, "read", &first, usize::MAX);
    changes.swap(1, 2);
    let message = example_results_text(
        &policy,
        "read",
        &Value::Array(first).to_string(),
        &Value::Array(changes).to_string(),
        &Value::Array(parts).to_string(),
    )
    .unwrap_err();
    assert_eq!(message, "the findings of change 1 don't match the plan");
}

fn findings_by_function(policy: &str, vary: &str, first: &[Value], size: usize) -> Vec<Value> {
    let first = Value::Array(first.to_vec()).to_string();
    let build = |input: &str, params: &str| report_text(input, policy, params);
    let total = parsed(example_change_findings_text(
        policy, vary, &first, 0, 0, build,
    ))["total"]
        .as_u64()
        .unwrap() as usize;
    let mut found = Vec::new();
    let mut from = 0;
    while from < total {
        let count = size.min(total - from);
        let chunk = parsed(example_change_findings_text(
            policy, vary, &first, from, count, build,
        ));
        assert_eq!(chunk["total"], total);
        found.extend(chunk["findings"].as_array().unwrap().iter().cloned());
        from += count;
    }
    found
}

#[test]
fn change_findings_built_by_a_function_match_the_examples_data_of_all_reports() {
    let policy = vary_policy();
    let (first, second, parts) = all_reports_in_one_go(&policy, "read");
    let mut all = first.clone();
    all.extend(second);
    all.extend(parts.clone());
    let read: Value = serde_json::from_str(&policy).unwrap();
    let examples = ergo_policy_engine::examples::read(&read, true).unwrap();
    let data = ergo_policy_engine::examples::data(&read, &examples, Vary::Read, &all);
    let expected: Vec<Value> = data
        .findings
        .iter()
        .map(|one| json!({"text": one.text, "changes": one.changes}))
        .collect();
    assert!(!expected.is_empty());
    for size in [1, 3, usize::MAX] {
        let changes = findings_by_function(&policy, "read", &first, size);
        let results = parsed(example_results_text(
            &policy,
            "read",
            &Value::Array(first.clone()).to_string(),
            &Value::Array(changes).to_string(),
            &Value::Array(parts.clone()).to_string(),
        ));
        assert_eq!(
            results["findings"],
            Value::Array(expected.clone()),
            "size {size}"
        );
        assert_eq!(results["missing"], json!(data.missing), "size {size}");
        assert_eq!(results["summary"]["findings"], json!(data.summary.findings));
    }
}
