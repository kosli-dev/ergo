use super::*;
use crate::Shape;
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
        "1. x",
        "1..2 x",
        ".1 x",
        "1.a\"b\" x",
        "1.\"b x",
        "1.\"b\"c x",
        "",
    ] {
        assert_eq!(read_position(text), None, "{text}");
    }
}

#[test]
fn a_number_id_with_a_dot_under_its_position_is_written_as_the_number_not_left_empty() {
    let positions = crate::ids_by_position(&by_position());
    assert_eq!(
        subject_words(
            "test",
            Some(&json!(2)),
            &[("build".to_string(), json!(1.2))],
            &positions
        ),
        "test 2 in build 1.2"
    );
}

fn by_position() -> Value {
    json!({
        "subjects": {
            "build": {"from": "every groups.builds", "identified_by": "its position"},
            "test": {"from": "every build.tests", "identified_by": "its position"},
            "run": {"from": "every builds.runs", "identified_by": "its position"},
            "evidence": {"from": "every member of records.evidence", "identified_by": "its position"},
            "tagged": {"from": "every builds.tagged", "identified_by": "tags"},
            "pull request": {"from": "pulls", "identified_by": "its position"},
            "commit": {"from": "every \"pull request\".commits", "identified_by": "its position"}
        },
        "requirements": {
            "r": {"subject": "run", "checks": {"ok": "ok is true"}},
            "e": {"subject": "evidence", "checks": {"signed": "signed is true"}},
            "t": {"subject": "test", "checks": {"ok": "ok is true"}},
            "g": {"subject": "tagged", "checks": {"ok": "ok is true"}},
            "c": {"subject": "commit", "checks": {"ok": "ok is true"}}
        }
    })
}

fn row_of(requirement: &str, check: &str, subject: Value, passed: bool) -> Value {
    json!({"requirement": requirement, "check": check, "passed": passed, "subject": subject})
}

#[test]
fn the_line_of_a_subject_identified_by_its_position_writes_the_position_with_dots() {
    let policy = by_position();
    for (row, line) in [
        (
            row_of("r", "ok", json!({"type": "run", "id": [1, 2]}), true),
            "run 1.2 passes ok",
        ),
        (
            row_of(
                "e",
                "signed",
                json!({"type": "evidence", "id": [1, "sign-off"]}),
                true,
            ),
            "evidence 1.sign-off passes signed",
        ),
        (
            row_of(
                "e",
                "signed",
                json!({"type": "evidence", "id": [1, "2"]}),
                true,
            ),
            "evidence 1.\"2\" passes signed",
        ),
        (
            row_of(
                "e",
                "signed",
                json!({"type": "evidence", "id": "a.b"}),
                true,
            ),
            "evidence \"a.b\" passes signed",
        ),
        (
            row_of(
                "c",
                "ok",
                json!({"type": "commit", "id": 2, "in": {"pull request": 1}}),
                true,
            ),
            "commit 2 in pull request 1 passes ok",
        ),
        (
            row_of(
                "t",
                "ok",
                json!({"type": "test", "id": 3, "in": {"build": [1, 2]}}),
                true,
            ),
            "test 3 in build 1.2 passes ok",
        ),
    ] {
        assert_eq!(row_line(&row, &policy), Ok(Some(line.to_string())), "{row}");
        assert_eq!(line_for(&row, &policy), Ok(Some(line.to_string())), "{row}");
    }
}

#[test]
fn a_list_id_from_a_field_or_a_position_that_cant_be_written_has_no_line() {
    let policy = by_position();
    for row in [
        row_of("g", "ok", json!({"type": "tagged", "id": [1, 2]}), true),
        row_of("r", "ok", json!({"type": "run", "id": [1]}), true),
        row_of("r", "ok", json!({"type": "run", "id": []}), true),
        row_of("r", "ok", json!({"type": "run", "id": [1, null]}), true),
        row_of("r", "ok", json!({"type": "run", "id": {"a": 1}}), true),
        row_of("r", "ok", json!({"type": "run", "id": 1.5}), true),
        row_of(
            "t",
            "ok",
            json!({"type": "test", "id": 3, "in": {"build": [1]}}),
            true,
        ),
    ] {
        assert!(row_line(&row, &policy).is_err(), "{row}");
    }
}

#[test]
fn a_missing_or_null_id_under_its_position_is_written_as_null_like_any_id() {
    let policy = by_position();
    for subject in [json!({"type": "run"}), json!({"type": "run", "id": null})] {
        let row = row_of("r", "ok", subject, true);
        assert_eq!(
            row_line(&row, &policy),
            Ok(Some("run null passes ok".to_string()))
        );
    }
}

#[test]
fn a_line_reads_a_word_with_a_dot_as_a_position_only_for_a_subject_identified_by_its_position() {
    let policy = by_position();
    let subjects = names(&policy["subjects"]);
    let positions = crate::ids_by_position(&policy);
    let read = |text: &str, requirement: &str, own: &str| {
        read_check_line(text, requirement, own, &subjects, &["ok"], &positions)
            .map(|line| (line.id, line.parents))
    };
    assert_eq!(
        read("run 1.2 passes ok", "r", "run"),
        Ok((Some(json!([1, 2])), vec![]))
    );
    assert_eq!(
        read("tagged 1.2 passes ok", "g", "tagged"),
        Ok((Some(json!(1.2)), vec![]))
    );
    assert_eq!(
        read("test 3 in build 1.2 passes ok", "t", "test"),
        Ok((Some(json!(3)), vec![("build".to_string(), json!([1, 2]))]))
    );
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

type Read = Result<(bool, String, Option<String>, Option<String>), String>;

fn read_with_checks(text: &str, checks: &[&str]) -> Read {
    read_check_line(text, "r", "t", &["t"], checks, &Positions::new())
        .map(|line| (line.passes, line.check, line.cause, line.because))
}

fn fails(check: &str, cause: Option<&str>, because: Option<&str>) -> Read {
    Ok((
        false,
        check.to_string(),
        cause.map(str::to_string),
        because.map(str::to_string),
    ))
}

#[test]
fn a_fails_line_reads_each_cause_after_with_cause_and_the_message_after_it() {
    for cause in [
        "not_an_object",
        "ambiguous",
        "unusable",
        "absent",
        "null",
        "value",
    ] {
        assert_eq!(
            read_with_checks(&format!("t 1 fails c with cause {cause}"), &["c"]),
            fails("c", Some(cause), None)
        );
    }
    assert_eq!(
        read_with_checks(
            "t 1 fails c with cause absent because approver is missing",
            &["c"]
        ),
        fails("c", Some("absent"), Some("approver is missing"))
    );
}

#[test]
fn a_line_for_a_check_ergo_adds_reads_its_cause_too() {
    assert_eq!(
        read_with_checks("fails $min_subjects with cause value", &["c"]),
        fails("$min_subjects", Some("value"), None)
    );
    assert_eq!(
        read_with_checks(
            "fails $min_subjects with cause value because in-scope t count is 0",
            &["c"]
        ),
        fails(
            "$min_subjects",
            Some("value"),
            Some("in-scope t count is 0")
        )
    );
}

#[test]
fn a_check_name_holding_with_cause_is_read_like_one_holding_because_so_the_longest_check_that_fits_wins()
 {
    let checks = ["c", "c with cause value"];
    assert_eq!(
        read_with_checks("t 1 fails c with cause value", &checks),
        fails("c with cause value", None, None)
    );
    assert_eq!(
        read_with_checks("t 1 fails c with cause value with cause absent", &checks),
        fails("c with cause value", Some("absent"), None)
    );
    assert_eq!(
        read_with_checks("t 1 fails c with cause value because m", &checks),
        fails("c with cause value", None, Some("m"))
    );
    assert_eq!(
        read_with_checks("t 1 fails c with cause absent", &checks),
        fails("c", Some("absent"), None)
    );
    assert_eq!(
        read_with_checks("t 1 passes c with cause value", &checks),
        Ok((true, "c with cause value".to_string(), None, None))
    );
    assert_eq!(
        read_with_checks("t 1 fails c with cause value", &["c", "c with"]),
        fails("c", Some("value"), None)
    );
}

#[test]
fn a_passes_line_with_a_cause_is_refused() {
    for text in [
        "t 1 passes c with cause value",
        "t 1 passes c with cause absent because m",
        "passes $min_subjects with cause value",
    ] {
        assert_eq!(
            read_with_checks(text, &["c"]),
            Err("a line that passes has no cause, so with cause goes only after fails".to_string()),
            "{text}"
        );
    }
}

#[test]
fn a_word_after_with_cause_that_is_not_a_failure_cause_is_refused() {
    for text in [
        "t 1 fails c with cause bogus",
        "t 1 fails c with cause satisfied",
        "t 1 fails c with cause Absent",
        "t 1 fails c with cause absent value",
        "t 1 fails c with cause \"absent\"",
        "t 1 fails c with cause ",
        "t 1 fails c with cause",
        "t 1 fails c with cause because m",
        "fails $min_subjects with cause bogus",
    ] {
        assert_eq!(
            read_with_checks(text, &["c"]),
            Err("it names no cause after with cause: write not_an_object, ambiguous, unusable, absent, null or value".to_string()),
            "{text}"
        );
    }
}

#[test]
fn a_line_that_names_a_check_and_then_a_word_it_cannot_read_says_what_it_expected_after_the_check()
{
    let expected = |check: &str, word: &str| {
        Err(format!(
            "after {check}, expected \"with cause\" or \"because\", found \"{word}\""
        ))
    };
    assert_eq!(
        read_with_checks("t 1 fails c becuase approver is missing", &["c"]),
        expected("c", "becuase")
    );
    assert_eq!(
        read_with_checks("t 1 fails c wiht cause absent", &["c"]),
        expected("c", "wiht")
    );
    assert_eq!(
        read_with_checks("fails $min_subjects becuase x", &["c"]),
        expected("$min_subjects", "becuase")
    );
}

#[test]
fn a_line_that_names_two_checks_that_fit_says_what_it_expected_after_the_longest() {
    assert_eq!(
        read_with_checks("t 1 fails c d becuase m", &["c", "c d"]),
        Err("after c d, expected \"with cause\" or \"because\", found \"becuase\"".to_string())
    );
    assert_eq!(
        read_with_checks("t 1 fails c e becuase m", &["c", "c d"]),
        Err("after c, expected \"with cause\" or \"because\", found \"e\"".to_string())
    );
}

#[test]
fn a_passes_line_ends_at_its_check_so_a_word_after_it_is_found_where_the_end_was_expected() {
    for (text, word) in [
        ("t 1 passes c becuase m", "becuase"),
        ("t 1 passes c because m", "because"),
        ("passes $min_subjects because x", "because"),
    ] {
        let check = text.split(' ').rev().nth(2).unwrap_or_default();
        assert_eq!(
            read_with_checks(text, &["c"]),
            Err(format!(
                "after {check}, expected the end of the line, found \"{word}\""
            )),
            "{text}"
        );
    }
}

#[test]
fn a_fails_line_with_nothing_after_because_says_so() {
    assert_eq!(
        read_with_checks("t 1 fails c because", &["c"]),
        Err("it has nothing after because".to_string())
    );
}

#[test]
fn a_line_whose_rest_starts_with_no_check_name_still_names_no_check() {
    for text in [
        "t 1 fails x becuase m",
        "t 1 fails cx becuase m",
        "t 1 passes nothing",
    ] {
        assert_eq!(
            read_with_checks(text, &["c"]),
            Err("it names no check of r".to_string()),
            "{text}"
        );
    }
}

fn policy_with_checks(checks: Value) -> Value {
    json!({
        "subjects": {"t": {"from": "ts", "identified_by": "id"}},
        "requirements": {"r": {"subject": "t", "checks": checks}}
    })
}

fn failed_row(check: &str, cause: Value, message: &str) -> Value {
    json!({
        "requirement": "r",
        "check": check,
        "passed": false,
        "cause": cause,
        "message": message,
        "subject": {"type": "t", "id": "d1"}
    })
}

#[test]
fn what_the_report_says_names_the_cause_of_a_failed_row_before_because() {
    let policy = policy_with_checks(json!({"c": "x exists"}));
    assert_eq!(
        said(
            &failed_row("c", json!("absent"), "x is missing"),
            &Shape::of(&policy)
        ),
        Ok("t d1 fails c with cause absent because x is missing".to_string())
    );
    assert_eq!(
        said(&failed_row("c", json!("value"), ""), &Shape::of(&policy)),
        Ok("t d1 fails c with cause value".to_string())
    );
    let min_subjects = json!({
        "requirement": "r",
        "check": "$min_subjects",
        "passed": false,
        "cause": "value",
        "message": "in-scope t count is 0",
        "subject": {"type": "t", "id": null}
    });
    assert_eq!(
        said(&min_subjects, &Shape::of(&policy)),
        Ok("fails $min_subjects with cause value because in-scope t count is 0".to_string())
    );
}

#[test]
fn the_outcome_of_a_report_names_no_cause() {
    let policy = policy_with_checks(json!({"c": "x exists"}));
    let row = failed_row("c", json!("absent"), "x is missing");
    assert_eq!(
        row_line(&row, &policy),
        Ok(Some("t d1 fails c because x is missing".to_string()))
    );
    assert_eq!(
        line_for(&row, &policy),
        Ok(Some("t d1 fails c because x is missing".to_string()))
    );
}

#[test]
fn what_the_report_says_names_no_cause_for_a_passed_row_or_a_subject_out_of_scope() {
    let policy = policy_with_checks(json!({"c": "x exists"}));
    let mut passed = failed_row("c", json!("satisfied"), "");
    passed["passed"] = json!(true);
    assert_eq!(
        said(&passed, &Shape::of(&policy)),
        Ok("t d1 passes c".to_string())
    );
    assert_eq!(
        said(
            &failed_row("$applies", json!("value"), "env is \"dev\""),
            &Shape::of(&policy)
        ),
        Ok("t d1 is out of scope because env is \"dev\"".to_string())
    );
}

#[test]
fn what_the_report_says_names_no_cause_for_a_row_whose_cause_is_missing_or_not_text() {
    let policy = policy_with_checks(json!({"c": "x exists"}));
    let mut missing = failed_row("c", json!(null), "m");
    missing.as_object_mut().unwrap().remove("cause");
    for row in [
        missing,
        failed_row("c", json!(null), "m"),
        failed_row("c", json!(1), "m"),
        failed_row("c", json!(["absent"]), "m"),
    ] {
        assert_eq!(
            said(&row, &Shape::of(&policy)),
            Ok("t d1 fails c because m".to_string()),
            "{row}"
        );
    }
}

#[test]
fn what_the_report_says_leaves_out_a_cause_no_line_can_name_so_the_line_reads_back() {
    let policy = policy_with_checks(json!({"c": "x exists"}));
    assert_eq!(
        said(&failed_row("c", json!("newer"), "m"), &Shape::of(&policy)),
        Ok("t d1 fails c because m".to_string())
    );
}

#[test]
fn what_the_report_says_leaves_out_the_cause_when_a_longer_check_name_would_take_it() {
    let policy = policy_with_checks(json!({"c": "x exists", "c with cause value": "y exists"}));
    assert_eq!(
        said(&failed_row("c", json!("value"), "m"), &Shape::of(&policy)),
        Ok("t d1 fails c because m".to_string())
    );
    assert_eq!(
        said(&failed_row("c", json!("absent"), "m"), &Shape::of(&policy)),
        Ok("t d1 fails c with cause absent because m".to_string())
    );
    assert_eq!(
        said(
            &failed_row("c with cause value", json!("absent"), "m"),
            &Shape::of(&policy)
        ),
        Ok("t d1 fails c with cause value with cause absent because m".to_string())
    );
}

#[test]
fn two_rows_of_one_check_and_subject_that_differ_only_in_their_cause_still_have_an_outcome() {
    let policy = policy_with_checks(json!({"c": "x exists"}));
    let report = json!({
        "compliant": false,
        "requirements": {"r": {"status": "not_met"}},
        "results": [
            failed_row("c", json!("absent"), "m"),
            failed_row("c", json!("value"), "m")
        ]
    });
    assert_eq!(
        of(&report, &policy).map(|items| yaml(&items)),
        Ok("- not compliant\n- r is not met:\n    - t d1 fails c because m\n    - t d1 fails c because m\n".to_string())
    );
}
