use super::*;
use serde_json::json;

fn row(requirement: &str, check: &str, id: Value, passed: bool, message: Option<&str>) -> Value {
    let mut row = json!({
        "requirement": requirement,
        "check": check,
        "passed": passed,
        "subject": {"type": "deployment", "id": id},
    });
    if let Some(message) = message {
        row["message"] = json!(message);
    }
    row
}

fn out_of_scope_row(id: &str, message: &str) -> Value {
    let mut out = row("approved", "$applies", json!(id), false, Some(message));
    out["cause"] = json!("value");
    out
}

fn report() -> Value {
    json!({
        "compliant": false,
        "requirements": {
            "approved": {"status": "not_met"},
            "tested": {"status": "met"}
        },
        "results": [
            row("approved", "$applies", json!("d1"), true, None),
            row("approved", "allowed", json!("d1"), false, Some("approver is missing")),
            row("approved", "allowed", json!("d2"), true, None),
            out_of_scope_row("d3", "env is \"dev\""),
            row("tested", "has_env", json!("d1"), true, None)
        ]
    })
}

const PLAIN: Style = Style {
    color: false,
    glyphs: false,
    show: Show::Failed,
};
const GLYPHS: Style = Style {
    color: false,
    glyphs: true,
    show: Show::Failed,
};
const COLOURS: Style = Style {
    color: true,
    glyphs: true,
    show: Show::Failed,
};

#[test]
fn failed_rows_of_failing_requirements_come_first_and_the_rest_is_counted() {
    assert_eq!(
        render(&report(), &json!({}), &GLYPHS).unwrap(),
        "✗ approved is not met\n    ✗ deployment d1 fails allowed\n      because approver is missing\n✓ tested is met\n\n  5 rows: 3 passed, 1 failed, 1 out of scope\n\n∴ not compliant\n"
    );
}

#[test]
fn plain_words_stand_in_for_the_glyphs() {
    assert_eq!(
        render(&report(), &json!({}), &PLAIN).unwrap(),
        "FAIL approved is not met\n    FAIL deployment d1 fails allowed\n      because approver is missing\nok tested is met\n\n  5 rows: 3 passed, 1 failed, 1 out of scope\n\n-> not compliant\n"
    );
}

#[test]
fn show_all_lists_every_row_with_its_requirement() {
    let style = Style {
        show: Show::All,
        ..GLYPHS
    };
    assert_eq!(
        render(&report(), &json!({}), &style).unwrap(),
        "✗ approved is not met\n    ✓ deployment d1 is in scope\n    ✗ deployment d1 fails allowed\n      because approver is missing\n    ✓ deployment d2 passes allowed\n    – deployment d3 is out of scope (env is \"dev\")\n✓ tested is met\n    ✓ deployment d1 passes has_env\n\n  5 rows: 3 passed, 1 failed, 1 out of scope\n\n∴ not compliant\n"
    );
}

#[test]
fn failures_are_red_passes_have_a_green_mark_and_the_verdict_is_bold_in_its_colour() {
    let text = render(&report(), &json!({}), &COLOURS).unwrap();
    assert_eq!(
        text,
        "\x1b[31m✗ approved is not met\x1b[0m\n    \x1b[31m✗ deployment d1 fails allowed\x1b[0m\n      because approver is missing\n\x1b[32m✓\x1b[0m tested is met\n\n  5 rows: 3 passed, 1 failed, 1 out of scope\n\n\x1b[1;31m∴ not compliant\x1b[0m\n"
    );
}

#[test]
fn out_of_scope_rows_are_dim() {
    let style = Style {
        show: Show::All,
        ..COLOURS
    };
    let text = render(&report(), &json!({}), &style).unwrap();
    assert!(
        text.contains("    \x1b[2m– deployment d3 is out of scope (env is \"dev\")\x1b[0m\n"),
        "{text}"
    );
}

#[test]
fn a_compliant_report_says_so() {
    let report = json!({
        "compliant": true,
        "requirements": {"tested": {"status": "met"}, "skipped": {"status": "not_applicable"}},
        "results": [row("tested", "has_env", json!("d1"), true, None)]
    });
    assert_eq!(
        render(&report, &json!({}), &GLYPHS).unwrap(),
        "– skipped is not applicable\n✓ tested is met\n\n  1 row: 1 passed, 0 failed, 0 out of scope\n\n∴ compliant\n"
    );
}

#[test]
fn a_row_with_no_id_names_only_its_subject_type() {
    let report = json!({
        "compliant": false,
        "requirements": {"tested": {"status": "not_met"}},
        "results": [row("tested", "$min_subjects", json!(null), false, Some("in-scope deployment count is 0"))]
    });
    assert_eq!(
        render(&report, &json!({}), &GLYPHS).unwrap(),
        "✗ tested is not met\n    ✗ deployment fails $min_subjects\n      because in-scope deployment count is 0\n\n  1 row: 0 passed, 1 failed, 0 out of scope\n\n∴ not compliant\n"
    );
}

#[test]
fn an_id_with_a_space_is_quoted() {
    let report = json!({
        "compliant": false,
        "requirements": {"tested": {"status": "not_met"}},
        "results": [row("tested", "c", json!("a b"), false, None)]
    });
    assert!(
        render(&report, &json!({}), &GLYPHS)
            .unwrap()
            .contains("    ✗ deployment \"a b\" fails c\n")
    );
}

#[test]
fn a_status_this_ergo_does_not_know_is_shown_as_the_report_gives_it_among_the_failures() {
    let report = json!({
        "compliant": false,
        "requirements": {"a": {"status": "met"}, "b": {"status": "weird"}},
        "results": []
    });
    assert_eq!(
        render(&report, &json!({}), &GLYPHS).unwrap(),
        "✗ b has status \"weird\"\n✓ a is met\n\n  0 rows: 0 passed, 0 failed, 0 out of scope\n\n∴ not compliant\n"
    );
}

#[test]
fn a_report_it_cannot_read_is_refused_naming_what_is_missing() {
    let cases = [
        (json!({"compliant": true, "requirements": {}}), "results"),
        (json!({"compliant": true, "results": []}), "requirements"),
        (json!({"requirements": {}, "results": []}), "compliant"),
        (
            json!({"compliant": "yes", "requirements": {}, "results": []}),
            "compliant",
        ),
        (
            json!({"compliant": true, "requirements": {"a": {}}, "results": []}),
            "status of requirement a",
        ),
        (
            json!({"compliant": true, "requirements": {"a": {"status": 1}}, "results": []}),
            "status of requirement a",
        ),
        (
            json!({"compliant": true, "requirements": {}, "results": [{"check": "c", "passed": true, "subject": {"type": "d", "id": 1}}]}),
            "requirement of row 1",
        ),
        (
            json!({"compliant": true, "requirements": {}, "results": [row("a", "c", json!(1), true, None)]}),
            "requirement a of row 1",
        ),
        (
            json!({"compliant": true, "requirements": {"a": {"status": "met"}}, "results": [row("a", "c", json!(1), true, None), {"requirement": "a", "check": "c", "subject": {"type": "d", "id": 1}}]}),
            "passed of row 2",
        ),
        (
            json!({"compliant": true, "requirements": {"a": {"status": "met"}}, "results": [{"requirement": "a", "check": "c", "passed": true}]}),
            "subject of row 1",
        ),
        (
            json!({"compliant": true, "requirements": {"a": {"status": "met"}}, "results": [{"requirement": "a", "passed": true, "subject": {"type": "d", "id": 1}}]}),
            "check of row 1",
        ),
        (
            json!({"compliant": true, "requirements": {"a": {"status": "met"}}, "results": [{"requirement": "a", "check": "c", "passed": false, "message": 3, "subject": {"type": "d", "id": 1}}]}),
            "message of row 1",
        ),
    ];
    for (report, named) in cases {
        let problem = render(&report, &json!({}), &GLYPHS).unwrap_err();
        assert!(problem.contains(named), "{report}: {problem}");
    }
}

#[test]
fn a_row_with_a_subject_id_that_is_not_a_scalar_is_printed_as_json() {
    let report = json!({
        "compliant": false,
        "requirements": {"a": {"status": "not_met"}},
        "results": [row("a", "c", json!({"k": 1}), false, None)]
    });
    assert!(
        render(&report, &json!({}), &GLYPHS)
            .unwrap()
            .contains("    ✗ deployment {\"k\":1} fails c\n")
    );
}

#[test]
fn a_row_of_a_subject_identified_by_its_position_prints_the_position_with_dots() {
    let policy = json!({"subjects": {
        "build": {"from": "every groups.builds", "identified_by": "its position"},
        "test": {"from": "every build.tests", "identified_by": "its position"},
        "deployment": {"from": "every groups.deployments", "identified_by": "its position"}
    }});
    let mut test = row("a", "c", json!(3), false, None);
    test["subject"] = json!({"type": "test", "id": 3, "in": {"build": [1, 2]}});
    let report = json!({
        "compliant": false,
        "requirements": {"a": {"status": "not_met"}},
        "results": [
            row("a", "c", json!([1, "sign off"]), false, None),
            test
        ]
    });
    let text = render(&report, &policy, &GLYPHS).unwrap();
    assert!(
        text.contains("    ✗ deployment 1.\"sign off\" fails c\n"),
        "{text}"
    );
    assert!(
        text.contains("    ✗ test 3 in build 1.2 fails c\n"),
        "{text}"
    );
}

#[test]
fn a_failed_row_of_a_met_requirement_is_still_listed_in_the_count_only() {
    let report = json!({
        "compliant": true,
        "requirements": {"a": {"status": "met"}},
        "results": [row("a", "c", json!(1), false, None)]
    });
    assert_eq!(
        render(&report, &json!({}), &GLYPHS).unwrap(),
        "✓ a is met\n\n  1 row: 0 passed, 1 failed, 0 out of scope\n\n∴ compliant\n"
    );
}

fn applies_report(cause: Option<&str>) -> Value {
    let mut failed = row(
        "approved",
        "$applies",
        json!("d2"),
        false,
        Some("environment is missing"),
    );
    if let Some(cause) = cause {
        failed["cause"] = json!(cause);
    }
    json!({
        "compliant": false,
        "requirements": {"approved": {"status": "not_met"}},
        "results": [failed]
    })
}

#[test]
fn a_subject_is_out_of_scope_only_when_its_applies_row_fails_with_value() {
    assert_eq!(
        render(&applies_report(Some("value")), &json!({}), &GLYPHS).unwrap(),
        "✗ approved is not met\n\n  1 row: 0 passed, 0 failed, 1 out of scope\n\n∴ not compliant\n"
    );
}

#[test]
fn an_applies_row_that_fails_with_any_other_cause_is_a_failed_row_not_an_out_of_scope_subject() {
    for cause in [
        Some("absent"),
        Some("null"),
        Some("unusable"),
        Some("not_an_object"),
        Some("ambiguous"),
        Some("something_new"),
        None,
    ] {
        assert_eq!(
            render(&applies_report(cause), &json!({}), &GLYPHS).unwrap(),
            "✗ approved is not met\n    ✗ deployment d2 fails $applies\n      because environment is missing\n\n  1 row: 0 passed, 1 failed, 0 out of scope\n\n∴ not compliant\n",
            "{cause:?}"
        );
    }
}

#[test]
fn an_applies_row_with_a_cause_other_than_value_is_listed_with_show_all_as_a_failure() {
    let style = Style {
        show: Show::All,
        ..GLYPHS
    };
    assert_eq!(
        render(&applies_report(Some("absent")), &json!({}), &style).unwrap(),
        "✗ approved is not met\n    ✗ deployment d2 fails $applies\n      because environment is missing\n\n  1 row: 0 passed, 1 failed, 0 out of scope\n\n∴ not compliant\n"
    );
}

fn artifacts_policy() -> Value {
    json!({
        "subjects": {
            "deployment": {"from": "deployments", "identified_by": "id"},
            "artifact": {"from": "every deployment.artifacts", "identified_by": "name"}
        }
    })
}

fn artifact_row(check: &str, deployment: &str, passed: bool) -> Value {
    json!({
        "requirement": "tested",
        "check": check,
        "passed": passed,
        "message": "tests is \"failed\"",
        "subject": {"type": "artifact", "id": "web", "in": {"deployment": deployment}}
    })
}

#[test]
fn a_row_names_its_parent_subjects_like_the_outcome_lines_do() {
    let report = json!({
        "compliant": false,
        "requirements": {"tested": {"status": "not_met"}},
        "results": [
            artifact_row("tests_passed", "d1", false),
            artifact_row("tests_passed", "d2", false),
            artifact_row("$min_subjects", "d4", false)
        ]
    });
    let text = render(&report, &artifacts_policy(), &GLYPHS).unwrap();
    assert!(
        text.contains("    ✗ artifact web in deployment d1 fails tests_passed\n"),
        "{text}"
    );
    assert!(
        text.contains("    ✗ artifact web in deployment d2 fails tests_passed\n"),
        "{text}"
    );
    assert!(
        text.contains("    ✗ artifact web in deployment d4 fails $min_subjects\n"),
        "{text}"
    );
}

#[test]
fn a_row_whose_parents_the_policy_cannot_place_still_names_the_ones_the_report_gives() {
    let report = json!({
        "compliant": false,
        "requirements": {"tested": {"status": "not_met"}},
        "results": [artifact_row("tests_passed", "d1", false)]
    });
    let text = render(&report, &json!({}), &GLYPHS).unwrap();
    assert!(
        text.contains("    ✗ artifact web in deployment d1 fails tests_passed\n"),
        "{text}"
    );
}

#[test]
fn the_row_of_a_check_ergo_adds_for_the_policy_names_the_subject_once() {
    let report = json!({
        "compliant": false,
        "requirements": {"$policy": {"status": "not_met"}},
        "results": [{
            "requirement": "$policy",
            "check": "$well_formed",
            "passed": false,
            "message": "policy ergo_spec: missing",
            "subject": {"type": "$policy", "id": "$policy"}
        }]
    });
    let text = render(&report, &json!({}), &GLYPHS).unwrap();
    assert!(
        text.contains("    ✗ $policy fails $well_formed\n"),
        "{text}"
    );
}

#[test]
fn a_report_with_no_requirements_and_no_rows_starts_with_its_count_and_not_an_empty_line() {
    let report = json!({"compliant": true, "requirements": {}, "results": []});
    assert_eq!(
        render(&report, &json!({}), &GLYPHS).unwrap(),
        "  0 rows: 0 passed, 0 failed, 0 out of scope\n\n∴ compliant\n"
    );
}

#[test]
fn every_control_character_is_written_as_a_visible_escape() {
    assert_eq!(escape("plain ✓ text"), "plain ✓ text");
    assert_eq!(
        escape("a\u{1b}[2Jb\nc\rd\te\u{7f}f\u{85}g\u{9b}h\u{0}i\u{1f}"),
        "a\\u{1b}[2Jb\\u{a}c\\u{d}d\\u{9}e\\u{7f}f\\u{85}g\\u{9b}h\\u{0}i\\u{1f}"
    );
    assert_eq!(escape("\u{1b}]0;title\u{7}"), "\\u{1b}]0;title\\u{7}");
}

#[test]
fn control_characters_in_every_field_of_a_row_are_escaped_and_the_colour_codes_are_not() {
    let report = json!({
        "compliant": false,
        "requirements": {"done\u{1b}[2J": {"status": "not_met"}},
        "results": [{
            "requirement": "done\u{1b}[2J",
            "check": "c\u{1b}[2J",
            "passed": false,
            "message": "m\u{1b}[2J\nn\r\u{1b}]0;title\u{7}",
            "subject": {"type": "t\u{1b}[2J", "id": "i\u{1b}[2J", "in": {"p\u{1b}[2J": "q\u{1b}[2J"}}
        }]
    });
    let text = render(&report, &json!({}), &GLYPHS).unwrap();
    assert!(
        !text.contains('\u{1b}') && !text.contains('\r') && !text.contains('\u{7}'),
        "{text:?}"
    );
    assert!(text.contains("done\\u{1b}[2J is not met"), "{text:?}");
    assert!(text.contains("t\\u{1b}[2J "), "{text:?}");
    assert!(text.contains("c\\u{1b}[2J"), "{text:?}");
    assert!(text.contains(" in p\\u{1b}[2J \""), "{text:?}");
    assert!(
        text.contains("because m\\u{1b}[2J\\u{a}n\\u{d}\\u{1b}]0;title\\u{7}\n"),
        "{text:?}"
    );
    let coloured = render(&report, &json!({}), &COLOURS).unwrap();
    assert!(
        coloured.starts_with("\u{1b}[31m✗ done\\u{1b}[2J is not met\u{1b}[0m\n"),
        "{coloured:?}"
    );
    assert!(!coloured.contains("\u{1b}[2J"), "{coloured:?}");
}

#[test]
fn an_out_of_scope_message_and_a_status_the_report_gives_are_escaped_too() {
    let report = json!({
        "compliant": false,
        "requirements": {"a": {"status": "x\u{1b}[2J"}},
        "results": []
    });
    let text = render(&report, &json!({}), &GLYPHS).unwrap();
    assert!(!text.contains('\u{1b}'), "{text:?}");
    let mut row = out_of_scope_row("d3", "env is \u{1b}[2J");
    row["subject"]["id"] = json!("d\u{1b}3");
    let all = json!({
        "compliant": false,
        "requirements": {"approved": {"status": "not_met"}},
        "results": [row]
    });
    let style = Style {
        show: Show::All,
        ..GLYPHS
    };
    let text = render(&all, &json!({}), &style).unwrap();
    assert!(
        text.contains("deployment \"d\\u{1b}3\" is out of scope (env is \\u{1b}[2J)"),
        "{text:?}"
    );
}

#[test]
fn line_separators_and_bidi_controls_are_written_as_visible_escapes() {
    assert_eq!(
        escape("a\u{2028}b\u{2029}c\u{200e}d\u{200f}e\u{202a}f\u{202e}g\u{2066}h\u{2069}i\u{61c}j"),
        "a\\u{2028}b\\u{2029}c\\u{200e}d\\u{200f}e\\u{202a}f\\u{202e}g\\u{2066}h\\u{2069}i\\u{61c}j"
    );
    assert_eq!(escape("é ✓ \u{200d}"), "é ✓ \u{200d}");
}

fn unread_policy() -> Value {
    json!({
        "subjects": {
            "deployment": {"from": "every deployments"},
            "build": {"from": "builds whose x is 1 j"}
        },
        "requirements": {
            "prod_deploy": {
                "subject": "deployment",
                "checks": {
                    "fresh": {"assert": "deployed_at is at most 7 days after built_at"},
                    "approved": "approved_by is a non empty string",
                    "ok": "approvals is at least 2",
                    "early": "approvals is at least",
                    "glued": "x is\"a\""
                }
            },
            "built": {"subject": "build", "checks": {"c": "x isnt 1"}}
        }
    })
}

#[test]
fn each_sentence_of_a_requirement_that_does_not_parse_gives_a_hint_with_where_it_stopped() {
    assert_eq!(
        hints(
            &unread_policy(),
            &well_formed_row(
                "prod_deploy",
                &[
                    "checks.approved",
                    "checks.early",
                    "checks.fresh",
                    "checks.glued"
                ]
            )
        ),
        [
            "hint: /requirements/prod_deploy/checks/approved stops reading at column 18 (\"non\"), where it expected boolean, list, non-empty, number, object or string",
            "hint: /requirements/prod_deploy/checks/early stops reading at its end, where it expected a number, a path, a string, count, days, false, first, hours, item, last, minutes, null, seconds, sum, true or weeks",
            "hint: /requirements/prod_deploy/checks/fresh/assert stops reading at column 26 (\"days\"), where it expected and, followed, ignoring or plus",
            "hint: /requirements/prod_deploy/checks/glued stops reading at column 5 (\"\"a\"\")",
        ]
    );
}

#[test]
fn a_requirement_gets_the_hints_of_its_subject_too() {
    assert_eq!(
        hints(
            &unread_policy(),
            &well_formed_row("built", &["checks.c", "subjects.build.from"])
        ),
        [
            "hint: /requirements/built/checks/c stops reading at column 3 (\"isnt\"), where it expected contains, does, ends, equals, exists, is, matches, named, plus or starts",
            "hint: /subjects/build/from stops reading at column 21 (\"j\"), where it expected and, followed, ignoring, plus or within",
        ]
    );
}

fn row_naming(requirement: &str, named: &[(&str, &[&str])]) -> Value {
    let message: Vec<String> = named
        .iter()
        .flat_map(|(name, texts)| texts.iter().map(move |text| format!("{name}: {text}")))
        .collect();
    let inputs: Vec<Value> = named
        .iter()
        .map(|(name, texts)| json!({"name": name, "value": texts, "locations": []}))
        .collect();
    json!({
        "requirement": requirement,
        "check": "$well_formed",
        "passed": false,
        "subject": {"type": "build"},
        "message": message.join("; "),
        "inputs": inputs
    })
}

fn well_formed_row(requirement: &str, unread: &[&str]) -> Value {
    let named: Vec<(&str, &[&str])> = unread
        .iter()
        .map(|name| (*name, &["doesn't parse"][..]))
        .collect();
    row_naming(requirement, &named)
}

fn places(hints: &[String]) -> Vec<&str> {
    hints
        .iter()
        .filter_map(|hint| hint.strip_prefix("hint: "))
        .filter_map(|hint| hint.split(" stops reading").next())
        .collect()
}

#[test]
fn a_hint_shows_only_for_a_sentence_the_row_names_as_doesn_t_parse() {
    let policy = json!({
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"prod_deploy": {"subject": "deployment", "checks": {
            "approved": "approved_by is a non empty string",
            "polished": "approved_by is very shiny"
        }}}
    });
    let row = well_formed_row("prod_deploy", &["checks.approved"]);
    assert_eq!(
        places(&hints(&policy, &row)),
        ["/requirements/prod_deploy/checks/approved"]
    );
}

fn every_place_policy() -> Value {
    json!({
        "subjects": {
            "parent": {
                "from": "things",
                "identified_by": "id",
                "has": {
                    "bad_part": {"from": "items whose"},
                    "plain": "x y z",
                    "worse": {"from": "items", "identified_by": "a b c"}
                }
            },
            "kid": {"from": "parent.items whose zz zz", "identified_by": "n m o"}
        },
        "requirements": {"r": {"subject": "kid", "checks": {
            "c; d: e": "every pull_requests has at least 2 approvers",
            "lines": {"assert": ["x exists", "y is a non empty string"]},
            "one": {"assert": ["y is a non empty string"]},
            "looped": {"for": "every xs whose k is 1 j as x", "assert": "x exists"},
            "options": {"any_of": {
                "o1": "x is a non empty string",
                "o2": ["x exists", "y is at most 7 days after z"]
            }}
        }}}
    })
}

#[test]
fn each_place_gets_its_hint_under_the_name_and_words_the_report_gives_it() {
    let row = row_naming(
        "r",
        &[
            ("checks.\"c; d: e\"", &["doesn't parse"]),
            ("checks.lines", &["line 2: doesn't parse"]),
            ("checks.looped", &["for: doesn't parse"]),
            ("checks.one", &["doesn't parse"]),
            (
                "checks.options",
                &[
                    "option o1: doesn't parse",
                    "option o2: line 2: doesn't parse",
                ],
            ),
            ("subjects.kid.from", &["doesn't parse"]),
            (
                "subjects.kid.identified_by",
                &["identified_by is a path, like \"id\" or \"build.number\""],
            ),
            ("subjects.parent.has.bad_part", &["from: doesn't parse"]),
            ("subjects.parent.has.plain", &["from: doesn't parse"]),
            (
                "subjects.parent.has.worse",
                &["identified_by: doesn't parse"],
            ),
        ],
    );
    assert_eq!(
        places(&hints(&every_place_policy(), &row)),
        [
            "/requirements/r/checks/c; d: e",
            "/requirements/r/checks/lines/assert/1",
            "/requirements/r/checks/looped/for",
            "/requirements/r/checks/one/assert/0",
            "/requirements/r/checks/options/any_of/o1",
            "/requirements/r/checks/options/any_of/o2/1",
            "/subjects/kid/from",
            "/subjects/parent/has/bad_part/from",
            "/subjects/parent/has/plain",
            "/subjects/parent/has/worse/identified_by",
        ]
    );
}

#[test]
fn a_place_the_row_names_with_other_words_gets_no_hint() {
    let row = row_naming(
        "r",
        &[
            ("checks.c; d: e", &["doesn't parse"]),
            ("checks.lines", &["doesn't parse"]),
            ("checks.looped", &["doesn't parse"]),
            ("checks.one", &["line 1: doesn't parse"]),
            (
                "checks.options",
                &["o1: doesn't parse", "option o2: doesn't parse"],
            ),
            ("subjects.kid.from", &["from: doesn't parse"]),
            ("subjects.parent.has.bad_part", &["doesn't parse"]),
            ("subjects.parent.has.plain.from", &["doesn't parse"]),
            ("subjects.parent.has.worse", &["from: doesn't parse"]),
        ],
    );
    assert_eq!(hints(&every_place_policy(), &row), Vec::<String>::new());
}

#[test]
fn a_row_with_no_inputs_gets_no_hint() {
    let mut row = well_formed_row("prod_deploy", &["checks.approved"]);
    row.as_object_mut().unwrap().remove("inputs");
    assert_eq!(hints(&unread_policy(), &row), Vec::<String>::new());
}

#[test]
fn a_row_that_is_not_well_formed_gets_no_hint_whatever_its_inputs_say() {
    let mut row = well_formed_row("prod_deploy", &["checks.approved"]);
    row["check"] = json!("approved");
    assert_eq!(hints(&unread_policy(), &row), Vec::<String>::new());
}

fn written_wrong(row: Value) -> Value {
    json!({
        "compliant": false,
        "requirements": {"built": {"status": "not_met"}},
        "results": [row]
    })
}

#[test]
fn the_hints_go_under_a_well_formed_row_that_says_doesn_t_parse() {
    assert_eq!(
        render(
            &written_wrong(well_formed_row(
                "built",
                &["checks.c", "subjects.build.from"]
            )),
            &unread_policy(),
            &PLAIN
        )
        .unwrap(),
        "FAIL built is not met\n    FAIL build fails $well_formed\n      because checks.c: doesn't parse; subjects.build.from: doesn't parse\n      hint: /requirements/built/checks/c stops reading at column 3 (\"isnt\"), where it expected contains, does, ends, equals, exists, is, matches, named, plus or starts\n      hint: /subjects/build/from stops reading at column 21 (\"j\"), where it expected and, followed, ignoring, plus or within\n\n  1 row: 0 passed, 1 failed, 0 out of scope\n\n-> not compliant\n"
    );
}

#[test]
fn a_well_formed_row_that_does_not_say_doesn_t_parse_gets_no_hint() {
    let row = row_naming("built", &[("checks.c", &["unknown name $z"])]);
    let text = render(&written_wrong(row), &unread_policy(), &PLAIN).unwrap();
    assert!(!text.contains("hint:"), "{text}");
}

#[test]
fn a_status_this_ergo_does_not_know_is_escaped_inside_plain_quotes() {
    let report = json!({
        "compliant": false,
        "requirements": {"b": {"status": "we\u{1b}ird\u{202e}"}},
        "results": []
    });
    let text = render(&report, &json!({}), &GLYPHS).unwrap();
    assert!(
        text.starts_with("✗ b has status \"we\\u{1b}ird\\u{202e}\"\n"),
        "{text:?}"
    );
}

#[test]
fn two_places_the_report_would_name_alike_get_no_hint() {
    let policy = json!({
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"r": {"subject": "deployment", "checks": {"c": {"any_of": {
            "x": ["a exists", "a exists"],
            "x: line 2": "a is very shiny"
        }}}}}
    });
    let row = row_naming("r", &[("checks.c", &["option x: line 2: doesn't parse"])]);
    assert_eq!(hints(&policy, &row), Vec::<String>::new());
}

#[test]
fn two_places_that_both_fail_and_read_alike_get_no_hint() {
    let policy = json!({
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"r": {"subject": "deployment", "checks": {"c": {"any_of": {
            "x": ["a exists", "a is very shiny"],
            "x: line 2": "a is very shiny"
        }}}}}
    });
    let row = row_naming("r", &[("checks.c", &["option x: line 2: doesn't parse"])]);
    assert_eq!(hints(&policy, &row), Vec::<String>::new());
}

#[test]
fn the_same_check_name_under_two_requirements_still_gives_each_its_hint() {
    let policy = json!({
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {
            "r": {"subject": "deployment", "checks": {"c": "a is very shiny"}},
            "s": {"subject": "deployment", "checks": {"c": "a is very shiny"}}
        }
    });
    assert_eq!(
        places(&hints(&policy, &well_formed_row("r", &["checks.c"]))),
        ["/requirements/r/checks/c"]
    );
    assert_eq!(
        places(&hints(&policy, &well_formed_row("s", &["checks.c"]))),
        ["/requirements/s/checks/c"]
    );
}
