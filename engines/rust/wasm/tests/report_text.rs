use ergo_policy_engine::SPEC;
use ergo_policy_wasm::report_text;
use serde_json::Value;

const POLICY_TEMPLATE: &str = r#"{
  "ergo_spec": "{{spec}}",
  "subjects": {"item": {"from": "items", "identified_by": "id"}},
  "requirements": {"r": {"subject": "item", "checks": {"exact": "n is 9007199254740993"}}}
}"#;

fn policy() -> String {
    POLICY_TEMPLATE.replace("{{spec}}", SPEC)
}

#[test]
fn a_report_comes_back_as_json_text_from_the_engine() {
    let text = report_text(r#"{"items": [{"id": "a", "n": 1}]}"#, &policy(), "{}").unwrap();
    let report: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(report["engine"]["name"], "ergo-rust");
    assert_eq!(report["compliant"], false);
}

#[test]
fn a_number_a_javascript_number_cannot_hold_is_not_rounded() {
    let text = report_text(
        r#"{"items": [{"id": "a", "n": 9007199254740992}]}"#,
        &policy(),
        "{}",
    )
    .unwrap();
    let report: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(report["compliant"], false);
}

#[test]
fn input_that_is_not_json_is_named_in_the_message() {
    let message = report_text("{", &policy(), "{}").unwrap_err();
    assert!(
        message.starts_with("the input isn't valid JSON: "),
        "{message}"
    );
}

#[test]
fn a_policy_that_is_not_json_is_named_in_the_message() {
    let message = report_text("{}", "nope", "{}").unwrap_err();
    assert!(
        message.starts_with("the policy isn't valid JSON: "),
        "{message}"
    );
}

#[test]
fn params_that_are_not_json_are_named_in_the_message() {
    let message = report_text("{}", &policy(), "").unwrap_err();
    assert!(
        message.starts_with("the params aren't valid JSON: "),
        "{message}"
    );
}

#[test]
fn a_number_that_cannot_be_read_comes_back_with_its_digits() {
    let big = format!("1e1{}", "0".repeat(36));
    let policy = r#"{"ergo_spec": "{{spec}}", "subjects": {"item": {"from": "items", "identified_by": "id"}}, "requirements": {"r": {"subject": "item", "checks": {"c": "size is at least 5"}}}}"#.replace("{{spec}}", SPEC);
    let text = report_text(
        &format!(r#"{{"items": [{{"id": {{"size": {big}}}, "size": {big}}}]}}"#),
        &policy,
        "{}",
    )
    .unwrap();
    assert!(!text.contains(r#""size":null"#), "{text}");
    assert!(
        text.contains(&format!(r#""size":1e+1{}"#, "0".repeat(36))),
        "{text}"
    );
}
