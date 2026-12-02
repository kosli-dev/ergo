use ergo_policy_engine::SPEC;
use serde_json::{Map, Value, json};

const KEYS: [&str; 3] = ["key", "$params.k", "$input.k"];

fn key_values() -> Vec<Option<Value>> {
    vec![
        Some(json!("a")),
        None,
        Some(Value::Null),
        Some(json!(3)),
        Some(json!(["a"])),
    ]
}

fn unit(m: Option<Value>) -> Value {
    let mut test = Map::new();
    test.insert("kind".into(), json!("unit"));
    if let Some(m) = m {
        test.insert("m".into(), m);
    }
    Value::Object(test)
}

fn other() -> Value {
    json!({"kind": "e2e", "m": {"a": 9}})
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

fn builds(key: &Option<Value>) -> Vec<Value> {
    let mut sets: Vec<(Vec<Value>, Vec<Value>)> =
        vec![(Vec::new(), Vec::new()), (vec![other()], Vec::new())];
    for shape in shapes() {
        sets.push((
            vec![unit(shape.clone()), other()],
            vec![unit(shape.clone())],
        ));
        let ok = || unit(Some(json!({"a": 1})));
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

fn checks(quantifier: &str, if_any: &str, key: &str) -> Vec<(&'static str, &'static str, Value)> {
    let kept =
        format!(r#"{quantifier} m named by {key} of tests whose kind is "unit"{if_any} is 1"#);
    let dotted = format!("{quantifier} units.m named by {key}{if_any} is 1");
    let line = json!({
        "for": format!(r#"{quantifier} tests whose kind is "unit"{if_any} as t"#),
        "assert": format!("t.m named by {key} is 1"),
    });
    let that_kept = format!(
        r#"{quantifier} m named by {key} that is not 2 of tests whose kind is "unit"{if_any} is 1"#
    );
    let that_dotted = format!("{quantifier} units.m named by {key} that is not 2{if_any} is 1");
    let right_kept = format!(
        r#"{quantifier} m that is not n named by {key} of tests whose kind is "unit"{if_any} is 1"#
    );
    let right_dotted = format!("{quantifier} units.m that is not n named by {key}{if_any} is 1");
    vec![
        ("kept", "dotted", json!(kept)),
        ("kept", "line", json!(kept)),
        ("dotted", "", json!(dotted)),
        ("line", "", line),
        ("that_kept", "that_dotted", json!(that_kept)),
        ("that_dotted", "", json!(that_dotted)),
        ("right_kept", "right_dotted", json!(right_kept)),
        ("right_dotted", "", json!(right_dotted)),
    ]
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

#[test]
fn a_named_by_key_in_front_of_a_list_with_a_whose_has_the_verdict_and_cause_of_the_dot_path_and_the_for_line()
 {
    let mut differences = Vec::new();
    let mut reports = 0;
    let mut compared = 0;
    for key in KEYS {
        for value in key_values() {
            for (quantifier, if_any) in [("every", ""), ("every", ", if any,"), ("some", "")] {
                let named = checks(quantifier, if_any, key);
                let mut written = Map::new();
                for (name, _, check) in &named {
                    written.insert((*name).to_string(), check.clone());
                }
                let subject_key = if key == "key" { value.clone() } else { None };
                let mut input = json!({ "builds": builds(&subject_key) });
                let mut params = json!({});
                match (key, &value) {
                    ("$params.k", Some(v)) => params = json!({ "k": v }),
                    ("$input.k", Some(v)) => input["k"] = v.clone(),
                    _ => {}
                }
                let policy = json!({
                    "ergo_spec": SPEC,
                    "subjects": {"build": {"from": "builds", "identified_by": "id"}},
                    "requirements": {"r": {"subject": "build", "checks": Value::Object(written)}}
                });
                let rows = verdicts(&ergo_policy_engine::report(&input, &policy, &params));
                reports += 1;
                let find = |id: &str, check: &str| {
                    rows.iter()
                        .find(|row| row.0 == id && row.1 == check)
                        .map(|row| (row.2.clone(), row.3.clone()))
                };
                for row in rows.iter().filter(|row| row.1 == "$well_formed") {
                    if row.2 != json!(true) {
                        differences.push(format!(
                            "{key} {value:?} {quantifier}{if_any}: {} is written wrong",
                            row.0
                        ));
                    }
                }
                let unreadable = value != Some(json!("a"));
                for build in builds(&subject_key) {
                    let id = build["id"].as_str().unwrap();
                    let faulty = build["units"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|test| !test["m"].is_object());
                    for (name, twin, _) in named.iter().filter(|(_, twin, _)| !twin.is_empty()) {
                        let (Some(kept), Some(other)) = (find(id, name), find(id, twin)) else {
                            differences.push(format!("{key} {value:?} {quantifier}{if_any} {id}: no row for {name} or {twin}"));
                            continue;
                        };
                        compared += 1;
                        let two_faults = unreadable && faulty;
                        let list_as_an_object =
                            unreadable && key.starts_with('$') && twin.ends_with("dotted");
                        let cause_differs = kept.1 != other.1 && !two_faults && !list_as_an_object;
                        if kept.0 != other.0 || cause_differs {
                            differences.push(format!(
                                "{key} {value:?} {quantifier}{if_any} {id} {build}: {name} {:?}, {twin} {:?}",
                                find(id, name),
                                find(id, twin)
                            ));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        (reports, compared),
        (45, 3600),
        "reports built and twin rows compared"
    );
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences.join("\n")
    );
}
