use ergo_policy_engine::examples;
use serde_json::{Value, json};

fn agrees(expected: &Value, made: &Result<Vec<Value>, String>) -> bool {
    match made {
        Ok(inputs) => {
            if let Some(all) = expected.get("inputs") {
                all == &json!(inputs)
            } else {
                expected["count"] == json!(inputs.len())
                    && inputs.first() == expected.get("first")
                    && inputs.last() == expected.get("last")
            }
        }
        Err(problem) => {
            if expected.get("fit").is_some() {
                problem.starts_with("the change doesn't fit the input: ")
            } else if expected.get("nothing").is_some() {
                problem == "the change changes nothing: every variation is the input as written"
            } else {
                expected["limit"] == problem.as_str()
            }
        }
    }
}

#[test]
fn every_case_of_the_matrix_gives_the_variations_the_rules_give() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("variations_matrix/cases.json")).unwrap();
    assert!(cases.len() > 400);
    let mut wrong = Vec::new();
    for case in &cases {
        let mut example = json!({
            "name": "e",
            "input": case["input"],
            "when": case["when"],
            "outcome": ["compliant"]
        });
        if let Some(line) = case.get("for") {
            example["for"] = line.clone();
        }
        let policy = json!({"tests": {"examples": [example]}});
        let made = match examples::read(&policy, false) {
            Err(problem) => Err(format!("not read: {problem}")),
            Ok(read) => match read[0].variations.clone() {
                None => Err("no variations".to_string()),
                Some(Err(examples::NotRun::Refused(problems))) => {
                    Err(format!("not read: {}", problems.join("\n")))
                }
                Some(Err(examples::NotRun::Failed(problem))) => Err(problem),
                Some(Ok(all)) => Ok(all.into_iter().map(|one| one.input).collect()),
            },
        };
        if !agrees(&case["expected"], &made) {
            wrong.push(format!(
                "for: {}, when: {}, input: {}\n  expected {}\n  made {}",
                case["for"],
                case["when"],
                case["input"],
                case["expected"],
                match &made {
                    Ok(inputs) => json!(inputs).to_string(),
                    Err(problem) => problem.clone(),
                }
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} cases differ:\n{}",
        wrong.len(),
        cases.len(),
        wrong.join("\n")
    );
}
