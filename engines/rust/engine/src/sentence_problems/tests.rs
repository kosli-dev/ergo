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
