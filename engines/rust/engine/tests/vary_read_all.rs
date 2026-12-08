use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ergo_policy_engine::examples::{self, Example, Finding, Vary};
use ergo_policy_engine::report;
use ergo_policy_engine::vary::{self, Change};
use serde_json::{Value, json};

mod common;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

struct Varied {
    written: Value,
    findings: Vec<Finding>,
    runs: Vec<(Change, Value)>,
}

fn varied(policy: &Value, input: &Value, params: &Value, vary: Vary) -> Varied {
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
        input_name: None,
        variations: None,
    }];
    let build = |runs: Vec<Example>| -> Vec<Value> {
        runs.iter()
            .map(|run| report(&run.input, policy, &run.params))
            .collect()
    };
    let mut first = examples::runs(&examples);
    first.extend(vary::inputs(&examples, vary));
    let mut reports = build(first);
    let changes = vary::changes(policy, &examples, vary, &reports);
    let second = build(vary::runs(policy, &examples, vary, &reports));
    reports.extend(second.iter().cloned());
    Varied {
        written,
        findings: vary::findings(policy, &examples, vary, &reports),
        runs: changes.into_iter().zip(second).collect(),
    }
}

fn texts(findings: &[Finding]) -> BTreeSet<&str> {
    findings
        .iter()
        .map(|finding| finding.text.as_str())
        .collect()
}

fn ambiguous_rows<'a>(report: &'a Value, text: &str) -> Vec<&'a Value> {
    report["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["cause"] == "ambiguous")
        .filter(|row| {
            let check = row["check"].as_str().unwrap_or_default();
            let requirement = row["requirement"].as_str().unwrap_or_default();
            text.contains(&format!(" {check} of {requirement},"))
        })
        .collect()
}

fn a_sort_pick_tie(finding: &Finding, all: &Varied) -> bool {
    ambiguous_rows(&all.written, &finding.text).is_empty()
        && finding.changes.iter().all(|said| {
            all.runs
                .iter()
                .filter(|(change, _)| change.said() == *said)
                .any(|(change, report)| {
                    change.copy().is_some() && !ambiguous_rows(report, &finding.text).is_empty()
                })
        })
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
fn read_and_all_give_the_same_findings_on_every_spec_case_and_every_worked_example_but_a_tie_on_a_copied_pick()
 {
    let mut cases = spec_cases();
    let worked = worked_examples();
    assert!(!worked.is_empty(), "no policy found in examples/");
    cases.extend(worked);
    let mut differ = Vec::new();
    for (name, policy, input, params) in &cases {
        let read = varied(policy, input, params, Vary::Read);
        let all = varied(policy, input, params, Vary::All);
        let (read_texts, all_texts) = (texts(&read.findings), texts(&all.findings));
        let missing: Vec<&&str> = read_texts.difference(&all_texts).collect();
        let others: Vec<&str> = all
            .findings
            .iter()
            .filter(|finding| !read_texts.contains(finding.text.as_str()))
            .filter(|finding| !a_sort_pick_tie(finding, &all))
            .map(|finding| finding.text.as_str())
            .collect();
        if !missing.is_empty() || !others.is_empty() {
            differ.push(format!(
                "{name}\n  only read: {missing:?}\n  only all, not a tie on a copied pick: {others:?}"
            ));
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
