use ergo_policy_engine::SPEC;
use serde_json::{Map, Value, json};

const KEYS: [&str; 3] = ["key", "$params.k", "$input.k"];

const FIELDS: [(&str, &str); 2] = [("m", "m"), ("\"$m\"", "$m")];

fn key_values() -> Vec<Option<Value>> {
    vec![
        Some(json!("a")),
        None,
        Some(Value::Null),
        Some(json!(3)),
        Some(json!(["a"])),
    ]
}

fn with_field(kind: &str, key: &str, value: Option<Value>) -> Value {
    let mut test = Map::new();
    test.insert("kind".into(), json!(kind));
    if let Some(value) = value {
        test.insert(key.into(), value);
    }
    Value::Object(test)
}

fn shapes() -> Vec<Option<Value>> {
    vec![
        Some(json!({"a": 1})),
        Some(json!({"a": 2})),
        Some(json!({"a": "x"})),
        Some(json!({})),
        None,
        Some(Value::Null),
        Some(json!(3)),
        Some(json!({"a": 1, "n": {"a": 2}})),
        Some(json!({"a": 1, "n": {"a": 1}})),
    ]
}

fn builds(field: &str, key: &Option<Value>) -> Vec<Value> {
    let unit = |value: Option<Value>| with_field("unit", field, value);
    let other = || with_field("e2e", field, Some(json!({"a": 9})));
    let ok = || unit(Some(json!({"a": 1})));
    let mut sets: Vec<(Vec<Value>, Vec<Value>)> =
        vec![(Vec::new(), Vec::new()), (vec![other()], Vec::new())];
    for shape in shapes() {
        sets.push((
            vec![unit(shape.clone()), other()],
            vec![unit(shape.clone())],
        ));
        sets.push((
            vec![other(), ok(), unit(shape.clone()), other(), ok()],
            vec![ok(), unit(shape), ok()],
        ));
    }
    sets.into_iter()
        .enumerate()
        .map(|(at, (tests, units))| {
            let mut build = Map::new();
            build.insert("id".into(), json!(format!("b{at}")));
            build.insert("tests".into(), Value::Array(tests));
            build.insert("units".into(), Value::Array(units));
            if let Some(key) = key {
                build.insert("key".into(), key.clone());
            }
            Value::Object(build)
        })
        .collect()
}

fn named_checks(field: &str, key: &str) -> Vec<(String, String, Value)> {
    let kept = |front: &str, that: &str| {
        json!(format!(
            r#"{front}{field} named by {key}{that} of tests whose kind is "unit" is 1"#
        ))
    };
    let dotted =
        |front: &str, that: &str| json!(format!("{front}units.{field} named by {key}{that} is 1"));
    let mut checks = Vec::new();
    for (name, front) in [
        ("count", "count of "),
        ("sum", "sum of "),
        ("count_distinct", "count of distinct "),
        ("sum_distinct", "sum of distinct "),
        ("every_distinct", "every distinct "),
    ] {
        for (suffix, that) in [("", ""), ("_that", " that is not 2")] {
            let kept_name = format!("{name}{suffix}_kept");
            let dotted_name = format!("{name}{suffix}_dotted");
            checks.push((kept_name.clone(), dotted_name.clone(), kept(front, that)));
            checks.push((dotted_name, String::new(), dotted(front, that)));
        }
    }
    checks.push((
        "count_right_kept".into(),
        "count_right_dotted".into(),
        json!(format!(
            r#"count of {field} that is not n named by {key} of tests whose kind is "unit" is 1"#
        )),
    ));
    checks.push((
        "count_right_dotted".into(),
        String::new(),
        json!(format!(
            "count of units.{field} that is not n named by {key} is 1"
        )),
    ));
    checks.push((
        "every_distinct_kept".into(),
        "line".into(),
        kept("every distinct ", ""),
    ));
    checks.push((
        "line".into(),
        String::new(),
        json!({
            "for": r#"every tests whose kind is "unit" as t"#,
            "assert": format!("t.{field} named by {key} is 1"),
        }),
    ));
    checks
}

fn verdicts(report: &Value) -> Vec<(String, String, Value, Value)> {
    report["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["subject"]["id"].as_str().unwrap_or("").to_string(),
                row["check"].as_str().unwrap_or("").to_string(),
                row["passed"].clone(),
                row["cause"].clone(),
            )
        })
        .collect()
}

struct Tally {
    reports: usize,
    compared: usize,
    differences: Vec<String>,
}

fn compare(
    tally: &mut Tally,
    label: &str,
    checks: &[(String, String, Value)],
    input: &Value,
    params: &Value,
    cause_free: &dyn Fn(&Value, &str, &str) -> bool,
) {
    let mut written = Map::new();
    for (name, _, check) in checks {
        written.insert(name.clone(), check.clone());
    }
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"build": {"from": "builds", "identified_by": "id"}},
        "requirements": {"r": {"subject": "build", "checks": Value::Object(written)}}
    });
    let rows = verdicts(&ergo_policy_engine::report(input, &policy, params));
    tally.reports += 1;
    for row in rows.iter().filter(|row| row.1 == "$well_formed") {
        if row.2 != json!(true) {
            tally
                .differences
                .push(format!("{label}: {} is written wrong", row.0));
        }
    }
    let find = |id: &str, check: &str| {
        rows.iter()
            .find(|row| row.0 == id && row.1 == check)
            .map(|row| (row.2.clone(), row.3.clone()))
    };
    for build in input["builds"].as_array().unwrap() {
        let id = build["id"].as_str().unwrap();
        for (name, twin, _) in checks.iter().filter(|(_, twin, _)| !twin.is_empty()) {
            let (Some(kept), Some(other)) = (find(id, name), find(id, twin)) else {
                tally
                    .differences
                    .push(format!("{label} {id}: no row for {name} or {twin}"));
                continue;
            };
            tally.compared += 1;
            if kept.0 != other.0 || (kept.1 != other.1 && !cause_free(build, name, twin)) {
                tally.differences.push(format!(
                    "{label} {id} {build}: {name} {kept:?}, {twin} {other:?}"
                ));
            }
        }
    }
}

#[test]
fn a_tally_of_a_field_named_by_a_key_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path_and_the_for_line()
 {
    let mut tally = Tally {
        reports: 0,
        compared: 0,
        differences: Vec::new(),
    };
    for (field, stored) in FIELDS {
        for key in KEYS {
            for value in key_values() {
                let checks = named_checks(field, key);
                let subject_key = if key == "key" { value.clone() } else { None };
                let mut input = json!({ "builds": builds(stored, &subject_key) });
                let mut params = json!({});
                match (key, &value) {
                    ("$params.k", Some(v)) => params = json!({ "k": v }),
                    ("$input.k", Some(v)) => input["k"] = v.clone(),
                    _ => {}
                }
                let label = format!("{field} {key} {value:?}");
                let unreadable = value != Some(json!("a"));
                let every_cause_listed_in_open = |build: &Value, name: &str, twin: &str| {
                    let faulty = build["units"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|test| !test[stored].is_object());
                    name.starts_with("every_distinct")
                        && unreadable
                        && (faulty || key.starts_with('$') && twin.ends_with("dotted"))
                };
                compare(
                    &mut tally,
                    &label,
                    &checks,
                    &input,
                    &params,
                    &every_cause_listed_in_open,
                );
            }
        }
    }
    assert_eq!(
        (tally.reports, tally.compared),
        (30, 30 * 20 * 12),
        "reports built and twin rows compared"
    );
    assert!(
        tally.differences.is_empty(),
        "{} differences:\n{}",
        tally.differences.len(),
        tally.differences.join("\n")
    );
}

fn commits() -> Vec<Option<Value>> {
    vec![
        Some(json!([{"sha": 1}])),
        Some(json!([{"sha": 1}, {"sha": 2}])),
        Some(json!([{"sha": 1}, {"sha": 1}])),
        Some(json!([])),
        None,
        Some(Value::Null),
        Some(json!({"sha": 1})),
        Some(json!(3)),
        Some(json!([{"sha": 1}, {}])),
        Some(json!([{"sha": null}])),
        Some(json!([{"sha": "x"}])),
    ]
}

fn pull_requests(field: &str) -> Vec<Value> {
    let merged = |value: Option<Value>| {
        let mut pr = Map::new();
        pr.insert("state".into(), json!("merged"));
        if let Some(value) = value {
            pr.insert(field.into(), value);
        }
        Value::Object(pr)
    };
    let open = || json!({"state": "open", field: [{"sha": 9}]});
    let ok = || merged(Some(json!([{"sha": 1}])));
    let mut sets: Vec<(Vec<Value>, Vec<Value>)> =
        vec![(Vec::new(), Vec::new()), (vec![open()], Vec::new())];
    for shape in commits() {
        sets.push((
            vec![merged(shape.clone()), open()],
            vec![merged(shape.clone())],
        ));
        sets.push((
            vec![open(), ok(), merged(shape.clone()), open(), ok()],
            vec![ok(), merged(shape), ok()],
        ));
    }
    sets.into_iter()
        .enumerate()
        .map(|(at, (prs, kept))| json!({"id": format!("b{at}"), "prs": prs, "merged": kept}))
        .collect()
}

fn along_checks(field: &str) -> Vec<(String, String, Value)> {
    let mut checks = Vec::new();
    for (name, front, phrase) in [
        ("count", "count of ", "is 1"),
        ("sum", "sum of ", "is 1"),
        ("count_distinct", "count of distinct ", "is 1"),
        ("sum_distinct", "sum of distinct ", "is 1"),
        ("every_distinct", "every distinct ", "is 1"),
    ] {
        for (suffix, that) in [("", ""), ("_that", " that is not 2")] {
            let kept_name = format!("{name}{suffix}_kept");
            let dotted_name = format!("{name}{suffix}_dotted");
            checks.push((
                kept_name,
                dotted_name.clone(),
                json!(format!(
                    r#"{front}{field}.sha{that} of prs whose state is "merged" {phrase}"#
                )),
            ));
            checks.push((
                dotted_name,
                String::new(),
                json!(format!("{front}merged.{field}.sha{that} {phrase}")),
            ));
        }
    }
    checks
}

#[test]
fn a_tally_of_a_list_along_a_field_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path()
 {
    let mut tally = Tally {
        reports: 0,
        compared: 0,
        differences: Vec::new(),
    };
    for (field, stored) in [("c", "c"), ("\"$c\"", "$c")] {
        let input = json!({ "builds": pull_requests(stored) });
        compare(
            &mut tally,
            field,
            &along_checks(field),
            &input,
            &json!({}),
            &|_, _, _| false,
        );
    }
    assert_eq!(
        (tally.reports, tally.compared),
        (2, 2 * 24 * 10),
        "reports built and twin rows compared"
    );
    assert!(
        tally.differences.is_empty(),
        "{} differences:\n{}",
        tally.differences.len(),
        tally.differences.join("\n")
    );
}
