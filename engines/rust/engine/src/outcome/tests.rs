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

#[test]
fn a_word_with_a_dot_outside_quotes_reads_as_a_position() {
    for (text, id, rest) in [
        ("1.2 passes ok", json!([1, 2]), " passes ok"),
        (
            "1.sign-off fails signed",
            json!([1, "sign-off"]),
            " fails signed",
        ),
        ("1.\"2\" x", json!([1, "2"]), " x"),
        ("1.\"a b\".3 x", json!([1, "a b", 3]), " x"),
        ("\"a\".b", json!(["a", "b"]), ""),
    ] {
        assert_eq!(read_position(text), Some((id, rest)), "{text}");
    }
}

#[test]
fn a_word_with_no_dot_outside_quotes_reads_as_any_id_under_its_position() {
    for (text, id, rest) in [
        ("3 passes", json!(3), " passes"),
        ("\"a.b\" x", json!("a.b"), " x"),
        ("d1 x", json!("d1"), " x"),
        ("\"2\"", json!("2"), ""),
    ] {
        assert_eq!(read_position(text), Some((id, rest)), "{text}");
    }
}

#[test]
fn a_word_with_an_empty_or_badly_quoted_part_does_not_read_as_a_position() {
    for text in [
        "1. x", "1..2 x", ".1 x", "1.a\"b\" x", "1.\"b x", "1.\"b\"c x", "",
    ] {
        assert_eq!(read_position(text), None, "{text}");
    }
}

#[test]
fn a_written_position_reads_back_as_the_same_parts() {
    for parts in [
        json!([1, 2]),
        json!([1, "sign-off"]),
        json!([1, "2"]),
        json!([1, "a.b", "c d", ""]),
        json!(["true", "null", 7]),
    ] {
        let text = position_text(&parts).unwrap();
        assert_eq!(read_position(&text), Some((parts, "")), "{text}");
    }
}
