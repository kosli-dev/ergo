use super::*;
use serde_json::json;

#[test]
fn a_check_under_assert_that_does_not_parse_gives_its_place_column_and_expected_words() {
    let policy = json!({
        "requirements": {
            "prod_deploy": {
                "subject": "deployment",
                "checks": {
                    "fresh": {"assert": "deployed_at is at most 7 days after built_at"},
                    "ok": "approvals is at least 2"
                }
            }
        }
    });
    assert_eq!(
        of(&policy),
        json!([{
            "place": "/requirements/prod_deploy/checks/fresh/assert",
            "message": "doesn't parse",
            "column": 26,
            "expected": ["and", "followed", "ignoring", "plus"]
        }])
    );
}

fn places(problems: &Value) -> Vec<(String, String)> {
    problems
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| {
            (
                problem["place"].as_str().unwrap().to_string(),
                problem["message"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn every_place() -> Value {
    json!({
        "subjects": {
            "s": {
                "from": "x whose y is 1 j",
                "identified_by": "ab.b c",
                "has": {"p": "ab.b c", "q": {"from": "ab.b c", "identified_by": "ab.b c"}}
            }
        },
        "requirements": {
            "r": {
                "subject": "s",
                "checks": {
                    "a": {"any_of": {"one": "x isnt 1", "two": ["x is 1", "x isnt 1"]}},
                    "b": {
                        "assert": ["x is 1", "x isnt 1"],
                        "for": "every items whose k is 1 j as i"
                    }
                }
            }
        },
        "tests": {
            "examples": [
                {"name": "e", "input": {}, "outcome": ["compliant"],
                 "for": "every xs y as d", "when": "x becomes 1 plus 2"}
            ]
        }
    })
}

#[test]
fn every_place_a_sentence_goes_is_read_with_the_reader_for_its_kind() {
    let expected: Vec<(String, String)> = [
        "/requirements/r/checks/a/any_of/one",
        "/requirements/r/checks/a/any_of/two/1",
        "/requirements/r/checks/b/assert/1",
        "/requirements/r/checks/b/for",
        "/subjects/s/from",
        "/subjects/s/has/p",
        "/subjects/s/has/q/from",
        "/subjects/s/has/q/identified_by",
        "/subjects/s/identified_by",
        "/tests/examples/0/for",
        "/tests/examples/0/when",
    ]
    .iter()
    .map(|place| (place.to_string(), "doesn't parse".to_string()))
    .collect();
    assert_eq!(places(&of(&every_place())), expected);
}

fn reversed(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, value) in map.iter().rev() {
                out.insert(key.clone(), reversed(value));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(reversed).collect()),
        other => other.clone(),
    }
}

#[test]
fn the_list_is_the_same_whatever_order_the_policy_was_written_in() {
    let policy = every_place();
    assert_eq!(
        of(&reversed(&policy)).to_string(),
        of(&policy).to_string()
    );
}

#[test]
fn a_policy_whose_sentences_all_read_lists_nothing() {
    let policy = json!({
        "subjects": {"s": {"from": "every xs", "identified_by": "id"}},
        "requirements": {"r": {"subject": "s", "checks": {"c": "x is 1"}}}
    });
    assert_eq!(of(&policy), json!([]));
}

#[test]
fn a_value_that_is_not_text_is_not_a_sentence_problem() {
    let policy = json!({
        "subjects": {"s": {"from": 1, "has": {"p": null}}},
        "requirements": {"r": {"checks": {"c": 2, "d": {"assert": [3], "for": true}}}},
        "tests": {"examples": [{"when": 4}]}
    });
    assert_eq!(of(&policy), json!([]));
}

#[test]
fn a_problem_that_names_its_column_keeps_it_and_expects_nothing() {
    let policy = json!({"requirements": {"r": {"checks": {"c": "x is \"a"}}}});
    assert_eq!(
        of(&policy),
        json!([{
            "place": "/requirements/r/checks/c",
            "message": "unclosed quote at column 6",
            "column": 6,
            "expected": []
        }])
    );
}

#[test]
fn a_name_with_a_slash_or_a_tilde_is_escaped_in_the_place() {
    let policy = json!({"requirements": {"a/b": {"checks": {"c~d": "x isnt 1"}}}});
    assert_eq!(
        of(&policy)[0]["place"],
        json!("/requirements/a~1b/checks/c~0d")
    );
}
