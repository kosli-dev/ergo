use ergo_policy_wasm::sentence_problems_text;
use serde_json::{Value, json};

#[test]
fn the_sentences_that_do_not_read_come_back_as_json_text_with_their_place() {
    let policy =
        r#"{"requirements": {"r": {"checks": {"c": "approved_by is a non empty string"}}}}"#;
    let problems: Value = serde_json::from_str(&sentence_problems_text(policy).unwrap()).unwrap();
    assert_eq!(
        problems,
        json!([{
            "place": "/requirements/r/checks/c",
            "message": "doesn't parse",
            "column": 18,
            "expected": ["boolean", "list", "non-empty", "number", "object", "string"]
        }])
    );
}

#[test]
fn a_policy_that_is_not_json_is_named_in_the_message() {
    let message = sentence_problems_text("nope").unwrap_err();
    assert!(
        message.starts_with("the policy isn't valid JSON: "),
        "{message}"
    );
}
