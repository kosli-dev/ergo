use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ergo_policy_engine::examples::{self, Example, Finding, Vary};
use ergo_policy_engine::report;
use serde_json::{Value, json};

mod common;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn rows_moved(policy: &Value, input: &Value, params: &Value, vary: Vary) -> BTreeSet<String> {
    findings_on(policy, input, params, vary)
        .into_iter()
        .map(|finding| finding.text)
        .collect()
}

fn findings_on(policy: &Value, input: &Value, params: &Value, vary: Vary) -> Vec<Finding> {
    let written = report(input, policy, params);
    let outcome = match written["compliant"] == true {
        true => "compliant",
        false => "not compliant",
    };
    let examples = vec![Example {
        name: "as written".to_string(),
        input: input.clone(),
        params: params.clone(),
        outcome: json!([outcome]),
        variations: None,
    }];
    let build = |runs: Vec<Example>| -> Vec<Value> {
        runs.iter()
            .map(|run| report(&run.input, policy, &run.params))
            .collect()
    };
    let mut first = examples::runs(&examples);
    first.extend(ergo_policy_engine::vary::inputs(&examples, vary));
    let mut reports = build(first);
    let second = ergo_policy_engine::vary::runs(policy, &examples, vary, &reports);
    reports.extend(build(second));
    ergo_policy_engine::vary::findings(policy, &examples, vary, &reports)
}

fn spec_cases() -> Vec<(String, Value, Value, Value)> {
    let dir = repo().join("spec/cases");
    let mut topics: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    topics.sort();
    let mut out = Vec::new();
    for topic in topics {
        let text = fs::read_to_string(topic.join("cases.json")).unwrap();
        let groups: Value = serde_json::from_str(&common::fill_spec(&text)).unwrap();
        for group in groups.as_array().unwrap() {
            let params = group.get("params").cloned().unwrap_or_else(|| json!({}));
            for case in group["cases"].as_array().unwrap() {
                let Some(input) = case.get("input") else {
                    continue;
                };
                let name = format!(
                    "{} / {} / {}",
                    topic.file_name().unwrap().to_string_lossy(),
                    group["description"].as_str().unwrap_or_default(),
                    case["description"].as_str().unwrap_or_default()
                );
                let params = case.get("params").cloned().unwrap_or(params.clone());
                out.push((name, group["policy"].clone(), input.clone(), params));
            }
        }
    }
    out
}

fn worked_examples() -> Vec<(String, Value, Value, Value)> {
    let dir = repo().join("examples");
    let mut out = Vec::new();
    let mut names: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    names.sort();
    for example in names {
        let ergo = example.join("ergo");
        let mut policies: Vec<PathBuf> = fs::read_dir(&ergo)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
            .collect();
        policies.sort();
        let mut inputs: Vec<PathBuf> = fs::read_dir(&example)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        inputs.sort();
        for policy in policies {
            let text = fs::read_to_string(&policy).unwrap();
            let read = ergo_policy_engine::yaml::parse(&text).unwrap();
            let wrapped = read
                .as_object()
                .filter(|top| top.len() == 1 && !top.contains_key("subjects"));
            let policy_value = match wrapped {
                Some(top) => top.values().next().unwrap().clone(),
                None => read.clone(),
            };
            for input in &inputs {
                let value: Value =
                    serde_json::from_str(&fs::read_to_string(input).unwrap()).unwrap();
                out.push((
                    format!("{} on {}", policy.display(), input.display()),
                    policy_value.clone(),
                    value,
                    json!({}),
                ));
            }
        }
    }
    out
}

#[test]
fn read_and_all_give_the_same_findings_on_every_spec_case_and_every_worked_example() {
    let mut cases = spec_cases();
    let worked = worked_examples();
    assert!(!worked.is_empty(), "no policy found in examples/");
    cases.extend(worked);
    let mut differ = Vec::new();
    for (name, policy, input, params) in &cases {
        let read = rows_moved(policy, input, params, Vary::Read);
        let all = rows_moved(policy, input, params, Vary::All);
        if read != all {
            differ.push(format!("{name}\n  read: {read:?}\n  all: {all:?}"));
        }
    }
    assert!(
        differ.is_empty(),
        "{} of {} inputs differ:\n{}",
        differ.len(),
        cases.len(),
        differ.join("\n")
    );
}
