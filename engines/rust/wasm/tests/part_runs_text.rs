use ergo_policy_engine::SPEC;
use ergo_policy_wasm::{
    example_part_runs_text, example_results_text, example_runs_text, report_text,
};
use serde_json::{Value, json};

fn pull_request(name: &str, id: u32, authors: bool, approvers: bool) -> Value {
    json!({
        "name": name,
        "input": {"pull_requests": [{"id": id, "authors_known": authors, "approvers_known": approvers}]},
        "outcome": [{"four_eyes": [format!("pull_request {id} {} reviewed", if authors || approvers { "passes" } else { "fails" })]}]
    })
}

fn reviewed_policy(examples: Value) -> String {
    json!({
        "ergo_spec": SPEC,
        "subjects": {"pull_request": {"from": "pull_requests", "identified_by": "id"}},
        "requirements": {"four_eyes": {"subject": "pull_request", "checks": {
            "reviewed": {"any_of": {
                "authors": "authors_known is true",
                "approvers": "approvers_known is true"
            }}
        }}},
        "tests": {"examples": examples}
    })
    .to_string()
}

fn parsed(text: Result<String, String>) -> Value {
    serde_json::from_str(&text.unwrap()).unwrap()
}

fn build(runs: &Value, policy: impl Fn(&Value) -> String) -> Vec<Value> {
    runs.as_array()
        .unwrap()
        .iter()
        .map(|run| {
            let text = report_text(
                &run["input"].to_string(),
                &policy(run),
                &run["params"].to_string(),
            )
            .unwrap();
            serde_json::from_str(&text).unwrap()
        })
        .collect()
}

fn every_report(policy: &str) -> (String, Vec<Value>) {
    let first = build(&parsed(example_runs_text(policy, "none")), |_| {
        policy.to_string()
    });
    let text = Value::Array(first).to_string();
    let parts = parsed(example_part_runs_text(policy, "none", &text));
    let parts = build(&parts, |run| run["policy"].to_string());
    (text, parts)
}

#[test]
fn the_part_runs_carry_each_run_with_the_policy_that_leaves_one_option_out() {
    let policy = reviewed_policy(json!([
        pull_request("both hold", 7, true, true),
        pull_request("neither holds", 9, false, false)
    ]));
    let first = build(&parsed(example_runs_text(&policy, "none")), |_| {
        policy.clone()
    });
    let parts = parsed(example_part_runs_text(
        &policy,
        "none",
        &Value::Array(first).to_string(),
    ));
    let options: Vec<(String, Vec<String>)> = parts
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            let left = &run["policy"]["requirements"]["four_eyes"]["checks"]["reviewed"]["any_of"];
            (
                run["name"].as_str().unwrap().to_string(),
                left.as_object().unwrap().keys().cloned().collect(),
            )
        })
        .collect();
    assert_eq!(
        options,
        [
            ("both hold".to_string(), vec!["authors".to_string()]),
            ("neither holds".to_string(), vec!["authors".to_string()]),
            ("both hold".to_string(), vec!["approvers".to_string()]),
            ("neither holds".to_string(), vec!["approvers".to_string()]),
        ]
    );
    assert_eq!(parts[0]["when"], Value::Null);
    assert_eq!(parts[0]["params"], json!({}));
}

#[test]
fn the_results_list_each_option_no_example_shows_passing_alone() {
    let policy = reviewed_policy(json!([
        pull_request("both hold", 7, true, true),
        pull_request("neither holds", 9, false, false)
    ]));
    let (first, parts) = every_report(&policy);
    let parts = Value::Array(parts).to_string();
    let found = parsed(example_results_text(&policy, "none", &first, "[]", &parts));
    assert_eq!(
        found["missing"],
        json!([
            "no example shows option approvers of reviewed of four_eyes passing alone",
            "no example shows option authors of reviewed of four_eyes passing alone"
        ])
    );
}

#[test]
fn the_results_list_no_option_when_an_example_shows_each_passing_alone() {
    let policy = reviewed_policy(json!([
        pull_request("both hold", 7, true, true),
        pull_request("neither holds", 9, false, false),
        pull_request("only the authors hold", 7, true, false),
        pull_request("only the approvers hold", 8, false, true)
    ]));
    let (first, parts) = every_report(&policy);
    let parts = Value::Array(parts).to_string();
    let found = parsed(example_results_text(&policy, "none", &first, "[]", &parts));
    assert_eq!(found["missing"], json!([]));
}

#[test]
fn a_part_report_that_is_left_out_lists_its_part_as_missing() {
    let policy = reviewed_policy(json!([
        pull_request("both hold", 7, true, true),
        pull_request("neither holds", 9, false, false),
        pull_request("only the authors hold", 7, true, false),
        pull_request("only the approvers hold", 8, false, true)
    ]));
    let (first, mut parts) = every_report(&policy);
    parts.truncate(parts.len() - 2);
    let parts = Value::Array(parts).to_string();
    let found = parsed(example_results_text(&policy, "none", &first, "[]", &parts));
    assert_eq!(found["summary"]["failed"], json!(0));
    assert_eq!(
        found["missing"],
        json!(["no example shows option authors of reviewed of four_eyes passing alone"])
    );
}

#[test]
fn a_part_run_of_a_variation_says_what_the_variation_changed() {
    let policy = reviewed_policy(json!([{
        "name": "approvers alone",
        "input": {"pull_requests": [{"id": 7, "authors_known": true, "approvers_known": true}]},
        "for": "one of pull_requests as p",
        "when": "p.authors_known becomes false",
        "outcome": [{"four_eyes": ["pull_request 7 passes reviewed"]}]
    }]));
    let first = build(&parsed(example_runs_text(&policy, "none")), |_| {
        policy.clone()
    });
    let parts = parsed(example_part_runs_text(
        &policy,
        "none",
        &Value::Array(first).to_string(),
    ));
    let whens: Vec<&Value> = parts
        .as_array()
        .unwrap()
        .iter()
        .map(|run| &run["when"])
        .collect();
    assert_eq!(
        whens,
        [
            &json!("pull_requests[0].authors_known is now false"),
            &json!("pull_requests[0].authors_known is now false")
        ]
    );
}
