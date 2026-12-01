use super::*;
use serde_json::json;

#[test]
fn a_position_is_written_as_its_parts_joined_by_dots() {
    assert_eq!(position_text(&json!([1, 2])), Some("1.2".to_string()));
    assert_eq!(
        position_text(&json!([1, "sign-off"])),
        Some("1.sign-off".to_string())
    );
}

#[test]
fn a_key_of_a_position_that_reads_as_a_number_or_holds_a_dot_or_a_space_is_quoted() {
    assert_eq!(position_text(&json!([1, "2"])), Some("1.\"2\"".to_string()));
    assert_eq!(
        position_text(&json!([1, "a.b"])),
        Some("1.\"a.b\"".to_string())
    );
    assert_eq!(
        position_text(&json!([1, "a b"])),
        Some("1.\"a b\"".to_string())
    );
    assert_eq!(position_text(&json!([1, ""])), Some("1.\"\"".to_string()));
}

#[test]
fn a_position_of_fewer_than_two_parts_or_with_a_part_that_is_no_number_or_key_is_not_written() {
    for parts in [
        json!([]),
        json!([1]),
        json!(null),
        json!(3),
        json!("1.2"),
        json!({"a": 1}),
        json!([1, null]),
        json!([1, true]),
        json!([1, [2]]),
        json!([1, {"a": 2}]),
        json!([1, 2.5]),
        json!([1, -2]),
    ] {
        assert_eq!(position_text(&parts), None, "{parts}");
    }
}
