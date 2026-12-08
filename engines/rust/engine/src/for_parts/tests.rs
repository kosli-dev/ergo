use super::*;

#[test]
fn a_clause_ends_at_a_semicolon_outside_quotes_so_a_quoted_key_or_value_stays_whole() {
    assert_eq!(
        clauses("member \"a; b\" of statuses is 1; member b of statuses is 1"),
        [
            "member \"a; b\" of statuses is 1",
            "member b of statuses is 1"
        ]
    );
    assert_eq!(
        clauses("item 1 of records: member \"a; b: c\" of r.evidence: e.status is 1"),
        ["item 1 of records: member \"a; b: c\" of r.evidence: e.status is 1"]
    );
    assert_eq!(
        clauses("item 1 of xs is \"a; b\", which isn't a number; item 2 of xs is 1"),
        [
            "item 1 of xs is \"a; b\", which isn't a number",
            "item 2 of xs is 1"
        ]
    );
}

#[test]
fn a_member_whose_key_holds_a_semicolon_makes_its_whole_clause_and_leaves_no_root() {
    let made = ["member \"a; b\" of statuses is 1".to_string()];
    let record = json!({
        "ergo/clauses": clause::to_value(&[Clause::said(
            Cause::Value,
            "member \"a; b\" of statuses is 1".to_string(),
        )]),
    });
    assert_eq!(
        clause::lines(&own_said(&record, &[])),
        ["member \"a; b\" of statuses is 1"]
    );
    assert!(own_said(&record, &made).is_empty());
}

fn entries(for_line: &str, assertions: Value, subject: Value, params: Value) -> Vec<String> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": for_line, "assert": assertions}}}}
    });
    let mut subject = subject;
    subject["id"] = json!(1);
    let report = crate::report(&json!({"things": [subject]}), &policy, &params);
    let row = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap()
        .clone();
    let mut out = Vec::new();
    tree(&row["failures"], 0, &mut out);
    out
}

fn unsaid(for_line: &str, assertions: Value, subject: Value, params: Value) -> Vec<String> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": for_line, "assert": assertions}}}}
    });
    let mut subject = subject;
    subject["id"] = json!(1);
    let report = crate::report(&json!({"things": [subject]}), &policy, &params);
    let row = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap()
        .clone();
    let mut lines = Vec::new();
    lines_of(&row["failures"], "", &mut lines);
    let said = |clause: &str| {
        lines
            .iter()
            .any(|line| line == clause || line.ends_with(&format!(": {clause}")))
    };
    clauses(row["message"].as_str().unwrap())
        .into_iter()
        .filter(|clause| !clause.starts_with("and ") && !said(clause))
        .map(str::to_string)
        .collect()
}

fn lines_of(failures: &Value, lead: &str, out: &mut Vec<String>) {
    for entry in failures.as_array().into_iter().flatten() {
        let name = entry["name"].as_str().unwrap_or_default();
        let message = entry["message"].as_str().unwrap_or_default();
        let here = match entry["kind"].as_str() {
            Some("item") => format!("{lead}{name}: "),
            _ => lead.to_string(),
        };
        if !message.is_empty() {
            match entry["kind"].as_str() {
                Some("item") if message.starts_with(name) => out.push(format!("{lead}{message}")),
                _ => out.push(format!("{here}{message}")),
            }
        }
        lines_of(&entry["failures"], &here, out);
    }
}

fn tree(failures: &Value, depth: usize, out: &mut Vec<String>) {
    for entry in failures.as_array().into_iter().flatten() {
        let inputs: Vec<String> = entry["inputs"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|input| format!("{} {}", input["name"], input["outcome"]))
            .collect();
        out.push(format!(
            "{}{} {} [{}] {:?} ({})",
            "  ".repeat(depth),
            entry["kind"].as_str().unwrap_or_default(),
            entry["name"].as_str().unwrap_or_default(),
            entry["cause"].as_str().unwrap_or_default(),
            entry["message"].as_str().unwrap_or_default(),
            inputs.join(", ")
        ));
        tree(&entry["failures"], depth + 1, out);
    }
}

#[test]
fn an_items_own_read_keeps_its_own_cause_beside_a_root() {
    let said = entries(
        "every ws as w",
        json!("every w.xs.v is at least $params.min"),
        json!({"ws": [{"xs": [{}, {}]}]}),
        json!({"min": "s"}),
    );
    assert_eq!(said[1], "  item item 1 of ws [absent] \"\" ()");
    assert_eq!(
        said[2],
        "    item item 1 of w.xs [absent] \"v is missing\" (\"w.xs[0].v\" \"absent\")"
    );
}

#[test]
fn an_item_entry_is_its_clause() {
    assert_eq!(
        entries(
            "every xs as x",
            json!("every x.ys.n is 1"),
            json!({"xs": [{"ys": [{"n": 1}, {}]}, {}]}),
            json!({}),
        ),
        [
            "assertion every x.ys.n is 1 [absent] \"\" ()",
            "  item item 1 of xs [absent] \"\" ()",
            "    item item 2 of x.ys [absent] \"n is missing\" (\"x.ys[1].n\" \"absent\")",
            "  item item 2 of xs [absent] \"\" ()",
            "    list x.ys [absent] \"x.ys is missing\" (\"x.ys\" \"absent\")",
        ]
    );
}

#[test]
fn a_value_that_holds_a_semicolon_stays_whole_in_its_entry() {
    let said = entries(
        "every xs as x",
        json!("x.v is 1"),
        json!({"xs": [{"v": "p; q"}, {"v": "r; s"}, {"v": 3}, {"v": 4}, {"v": 5}]}),
        json!({}),
    );
    assert_eq!(said.len(), 6, "{said:#?}");
    assert_eq!(said[0], "assertion x.v is 1 [unusable] \"\" ()");
    assert_eq!(
        said[1],
        "  item item 1 of xs [unusable] \"x.v is \\\"p; q\\\", which isn't a number\" (\"x.v\" \"unusable\")"
    );
    assert_eq!(
        said[2],
        "  item item 2 of xs [unusable] \"x.v is \\\"r; s\\\", which isn't a number\" (\"x.v\" \"unusable\")"
    );
}

fn two_roots(subject: Value) -> Vec<String> {
    entries(
        "every xs as x",
        json!(["x.v is at least $params.min", "x.w is at least $params.min"]),
        subject,
        json!({"min": "s"}),
    )
}

const MIN_S: &str = "(\"$params.min\" \"unusable\")";

#[test]
fn every_assertion_entry_holds_the_root_it_reads() {
    assert_eq!(
        two_roots(json!({"xs": [{"v": 1}, {}]})),
        [
            format!(
                "assertion x.v is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
            "  item item 2 of xs [absent] \"x.v is missing\" (\"x.v\" \"absent\")".to_string(),
            format!(
                "assertion x.w is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
            "  item item 1 of xs [absent] \"x.w is missing\" (\"x.w\" \"absent\")".to_string(),
            "  item item 2 of xs [absent] \"x.w is missing\" (\"x.w\" \"absent\")".to_string(),
        ]
    );
}

#[test]
fn an_item_whose_only_problem_is_a_root_has_no_entry() {
    assert_eq!(
        two_roots(json!({"xs": [{"v": 1, "w": 2}]})),
        [
            format!(
                "assertion x.v is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
            format!(
                "assertion x.w is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
        ]
    );
}

#[test]
fn an_assertion_entry_says_only_its_roots() {
    assert_eq!(
        entries(
            "every xs as x",
            json!("x.v is at least $params.min"),
            json!({"xs": [{"v": "a"}, {}]}),
            json!({"min": "s"}),
        ),
        [
            format!(
                "assertion x.v is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
            "  item item 1 of xs [unusable] \"x.v is \\\"a\\\", which isn't a number\" (\"x.v\" \"unusable\")".to_string(),
            "  item item 2 of xs [absent] \"x.v is missing\" (\"x.v\" \"absent\")".to_string(),
        ]
    );
}

#[test]
fn an_assertion_doesnt_say_its_items_again_beside_a_missing_root() {
    assert_eq!(
        entries(
            "every ws as w",
            json!("w.z is at least $params.min"),
            json!({"ws": [{}]}),
            json!({}),
        ),
        [
            "assertion w.z is at least $params.min [absent] \"$params.min is missing\" (\"$params.min\" \"absent\")",
            "  item item 1 of ws [absent] \"w.z is missing\" (\"w.z\" \"absent\")",
        ]
    );
}

#[test]
fn an_assertion_over_an_empty_list_lists_the_root_it_cant_read() {
    for (params, outcome) in [
        (json!({"min": "s"}), "unusable"),
        (json!({"min": null}), "null"),
        (json!({}), "absent"),
    ] {
        let said = entries(
            "every ws as w",
            json!("w.z is at least $params.min"),
            json!({"ws": []}),
            params,
        );
        assert!(
            said[0].ends_with(&format!("(\"$params.min\" \"{outcome}\")")),
            "{said:#?}"
        );
    }
}

#[test]
fn a_walk_through_the_alias_holds_the_root_beside_items_that_keep_their_own_cause() {
    assert_eq!(
        entries(
            "every ws as w",
            json!("every w.xs.v is at least $params.min"),
            json!({"ws": [{"xs": [{}]}]}),
            json!({"min": "s"}),
        ),
        [
            format!(
                "assertion every w.xs.v is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
            "  item item 1 of ws [absent] \"\" ()".to_string(),
            "    item item 1 of w.xs [absent] \"v is missing\" (\"w.xs[0].v\" \"absent\")"
                .to_string(),
        ]
    );
}

#[test]
fn an_assertion_says_a_root_that_walks_a_list_once_with_its_items_capped() {
    let said = entries(
        "every rows as r",
        json!("r.v is in $params.pos.name"),
        json!({"rows": [{"v": "bob"}, {}]}),
        json!({"pos": [{"name": "bob"}, {"v": 0}, {"v": 1}, {"v": 2}, {"v": 3}]}),
    );
    assert!(
        said[0].starts_with("assertion r.v is in $params.pos.name [absent] \"item 2 of $params.pos: name is missing; item 3 of $params.pos: name is missing; item 4 of $params.pos: name is missing; and 1 more\" "),
        "{said:#?}"
    );
}

#[test]
fn no_list_entry_holds_the_items_message() {
    assert_eq!(
        entries(
            "every xs as x",
            json!([
                "x.v is at least $params.min",
                "z is 1",
                "x.w is at least $params.min"
            ]),
            json!({"xs": [{"v": 1}, {}], "z": 2}),
            json!({"min": "s"}),
        ),
        [
            format!(
                "assertion x.v is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
            "  item item 2 of xs [absent] \"x.v is missing\" (\"x.v\" \"absent\")".to_string(),
            "assertion z is 1 [value] \"z is 2\" (\"z\" \"usable\")".to_string(),
            format!(
                "assertion x.w is at least $params.min [unusable] \"$params.min is \\\"s\\\", which isn't a number\" {MIN_S}"
            ),
            "  item item 1 of xs [absent] \"x.w is missing\" (\"x.w\" \"absent\")".to_string(),
            "  item item 2 of xs [absent] \"x.w is missing\" (\"x.w\" \"absent\")".to_string(),
        ]
    );
}

#[test]
fn a_root_of_the_lines_own_whose_sits_on_the_lists_entry_capped_and_on_no_assertion() {
    assert_eq!(
        entries(
            "every rows whose v is in $params.pos.name as r",
            json!("r.v is \"bob\""),
            json!({"rows": [{"v": "bob"}, {}, {}]}),
            json!({"pos": [{"name": "bob"}, {"v": 0}, {"v": 1}, {"v": 2}, {"v": 3}, {"v": 4}]}),
        ),
        [
            "list rows [absent] \"item 2 of $params.pos: name is missing; item 3 of $params.pos: name is missing; item 4 of $params.pos: name is missing; and 2 more\" (\"rows[]\" \"usable\")",
            "item item 2 of rows [absent] \"v is missing\" (\"rows[1].v\" \"absent\")",
            "item item 3 of rows [absent] \"v is missing\" (\"rows[2].v\" \"absent\")",
        ]
    );
}

#[test]
fn a_root_a_count_of_member_of_reads_in_the_lines_own_whose_is_no_item_entry() {
    assert_eq!(
        entries(
            "every rows whose n is at least count of member of $params.ms as r",
            json!("r.n exists"),
            json!({"rows": [{"n": 5}, {"n": 1}]}),
            json!({"ms": [1]}),
        ),
        [
            "list rows [unusable] \"$params.ms is [1], which isn't an object\" (\"rows[]\" \"usable\")",
        ]
    );
}

#[test]
fn a_key_of_a_second_list_that_cant_be_read_is_no_entry_of_the_first_list() {
    let said = entries(
        "every ws as w, every w.o named by $params.k as x",
        json!(["x is 1", "z is 1"]),
        json!({"ws": [{"o": {"a": 1}}], "z": 2}),
        json!({}),
    );
    assert!(
        !said.iter().any(|entry| entry.starts_with("list ws ")),
        "{said:#?}"
    );
}

#[test]
fn what_a_sentence_says_of_an_item_whose_second_list_fails_stays_in_an_entry_until_the_item_has_its_own()
 {
    let said = entries(
        "every xs as x, every x.ys as y",
        json!(["x.w is 1", "y.n is 1"]),
        json!({"xs": [{"ys": [{"n": 1}], "w": 1}, {"w": 2}]}),
        json!({}),
    );
    assert!(
        said.iter().any(|entry| entry.contains("x.w is 2")),
        "{said:#?}"
    );
}

#[test]
fn a_test_the_whose_of_a_count_cannot_decide_is_the_only_item_said_before_any_item_when_the_that_reads_the_alias()
 {
    for (assertion, envs) in [
        (
            "count of e that is at least d of tests whose kind is \"unit\" is 2",
            json!([]),
        ),
        (
            "count of e that is at least d of tests whose kind is \"unit\" is 2",
            json!([5]),
        ),
        (
            "sum of e that is at least d of tests whose kind is \"unit\" is 2",
            json!([]),
        ),
    ] {
        let said = entries(
            "every envs, if any, as d",
            json!(assertion),
            json!({"envs": envs, "tests": [{"kind": "unit", "e": 1}, {"kind": null, "e": 2}]}),
            json!({}),
        );
        let side = assertion.trim_end_matches(" is 2");
        assert_eq!(
            said,
            vec![
                format!(
                    "assertion {assertion} [null] \"\" ({} null)",
                    json!(side)
                ),
                "  item item 2 of tests [null] \"kind is null\" (\"tests[1].kind\" \"null\")"
                    .to_string(),
            ],
            "{assertion} with {envs}"
        );
    }
}

#[test]
fn what_a_sentence_says_of_an_item_whose_second_list_fails_stays_in_an_entry_beside_a_root_it_cant_read()
 {
    let said = entries(
        "every ws as w, every ys whose n is in $params.z as x",
        json!("w.v is at least $params.min"),
        json!({"ws": [{"v": 1}, {"v": "a"}, {}], "ys": [{"n": 1}]}),
        json!({"min": null}),
    );
    assert!(
        said.iter()
            .any(|entry| entry.contains("which isn't a number")),
        "{said:#?}"
    );
    assert!(
        said.iter().any(|entry| entry.contains("w.v is missing")),
        "{said:#?}"
    );
}

#[test]
fn what_a_sentence_says_of_an_item_whose_shared_second_list_fails_stays_in_an_entry_beside_other_sentences()
 {
    let said = entries(
        "every ws as w, every ys whose n is in $params.z as x",
        json!(["z is 1", "w.v is at least $params.min"]),
        json!({"z": 2, "ws": [{"v": 1}, {"v": "a"}, {}], "ys": [{"n": 1}]}),
        json!({"min": 1}),
    );
    assert!(
        said.iter()
            .any(|entry| entry.contains("which isn't a number")),
        "{said:#?}"
    );
    assert!(
        said.iter().any(|entry| entry.contains("w.v is missing")),
        "{said:#?}"
    );
}

#[test]
fn what_a_walk_says_of_an_item_whose_sorted_second_list_fails_stays_in_an_entry_beside_a_root_it_cant_read()
 {
    let said = entries(
        "every ws as w, first of ys whose n is in $params.z sorted by n as x",
        json!("every w.ys.v is at least $params.min"),
        json!({"ws": [{"ys": [{"v": 1}]}, {"ys": null}], "ys": [{"n": 1}]}),
        json!({"min": null}),
    );
    assert!(
        said.iter().any(|entry| entry.contains("w.ys is null")),
        "{said:#?}"
    );
}

#[test]
fn an_item_that_isnt_an_object_stays_in_the_list_entry_beside_a_sort_key_that_isnt_text() {
    let said = entries(
        "first of xs sorted by m named by $params.km as x",
        json!(["x.v is 1", "z is 1"]),
        json!({"z": 2, "xs": [{"v": 2, "m": 2}, [1], {"v": 2, "m": [1]}]}),
        json!({"km": 3}),
    );
    assert!(
        said.iter()
            .any(|entry| entry.contains("item 2 of xs is [1], which isn't an object")),
        "{said:#?}"
    );
}

#[test]
fn an_items_problem_that_only_the_row_says_beside_a_null_root_stays_in_an_entry() {
    let said = entries(
        "every ws as w, every ys whose n is in $params.z as x",
        json!("w.v is at least $params.min"),
        json!({"ws": [{"v": 1}, {"v": "a"}, {}], "ys": [{"n": 1}]}),
        json!({"min": null, "z": [1]}),
    );
    assert!(
        said.iter()
            .any(|entry| entry.contains("which isn't a number")),
        "{said:#?}"
    );
}

#[test]
fn the_assertion_under_two_for_lines_holds_a_part_it_cant_read() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id", "has": {"pl": "ls"}}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": "every gs as g, every g.xs as e", "assert": "e.v is in pl"}}}}
    });
    let input = json!({"things": [{"id": 1, "gs": [{"xs": [{"v": "A"}]}]}]});
    let report = crate::report(&input, &policy, &json!({}));
    let row = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap()
        .clone();
    let mut said = Vec::new();
    tree(&row["failures"], 0, &mut said);
    assert_eq!(
        said,
        ["assertion e.v is in pl [absent] \"pl is missing\" (\"pl\" \"absent\")"]
    );
}

#[test]
fn an_item_named_whole_under_a_sentence_is_said_by_its_item_and_not_by_the_assertion() {
    assert_eq!(
        entries(
            "every distinct commits.author as who",
            json!("who is \"ann\""),
            json!({"commits": [{"author": "ann"}, {"author": "bob"}, {"author": "bob"}]}),
            json!({}),
        ),
        [
            "assertion who is \"ann\" [value] \"\" ()",
            "  item item 2 of commits [value] \"item 2 of commits is \\\"bob\\\"\" (\"who\" \"usable\")",
        ]
    );
}

#[test]
fn a_tie_on_the_sort_key_is_said_by_the_tied_item_and_not_by_the_assertion() {
    assert_eq!(
        entries(
            "first of owners sorted by name alphabetically as owner",
            json!("owner.name is \"Zoe\""),
            json!({"owners": [{"name": "Zoe"}, {"name": "Zoe"}]}),
            json!({}),
        ),
        [
            "item item 1 of owners [ambiguous] \"item 1 and item 2 of owners tie on name\" (\"owners[0].name\" \"usable\")",
            "item item 2 of owners [ambiguous] \"item 1 and item 2 of owners tie on name\" (\"owners[1].name\" \"usable\")",
        ]
    );
}

#[test]
fn an_item_with_its_own_entry_on_the_row_is_said_by_that_entry_and_not_by_the_assertion() {
    let said = entries(
        "every ws as w, every w.ys, if any, as y",
        json!("w.n is 2"),
        json!({"ws": [{"n": 1}, [1], {"n": "a"}]}),
        json!({}),
    );
    assert_eq!(
        said,
        [
            "assertion w.n is 2 [unusable] \"\" ()",
            "  item item 1 of ws [value] \"w.n is 1\" (\"w.n\" \"usable\")",
            "  item item 3 of ws [unusable] \"w.n is \\\"a\\\", which isn't a number\" (\"w.n\" \"unusable\")",
            "item item 1 of ws [absent] \"\" ()",
            "  list w.ys [absent] \"w.ys is missing\" (\"w.ys\" \"absent\")",
            "item item 2 of ws [not_an_object] \"\" ()",
            "  item item 1 of w [not_an_object] \"item 1 of w is 1, which isn't an object\" ()",
            "item item 3 of ws [absent] \"\" ()",
            "  list w.ys [absent] \"w.ys is missing\" (\"w.ys\" \"absent\")",
        ]
    );
}

#[test]
fn a_tie_in_the_second_list_is_said_by_the_first_items_entry_and_not_by_the_assertion() {
    let said = entries(
        "every items as x, last of x.subs sorted by t as y",
        json!("y.w is 1"),
        json!({"items": [{"subs": [{"t": 5, "w": 1}, {"t": 5, "w": 2}]}]}),
        json!({}),
    );
    assert_eq!(
        said,
        [
            "item item 1 of items [ambiguous] \"\" ()",
            "  item item 1 of x.subs [ambiguous] \"item 1 of x.subs is 5\" ()",
            "  item item 2 of x.subs [ambiguous] \"item 2 of x.subs is 5\" ()",
        ]
    );
}

#[test]
fn every_clause_of_a_row_whose_sort_key_is_named_by_params_that_arent_text_is_said_by_an_entry() {
    for assertion in ["x.n is 1", "y.w is 1"] {
        assert_eq!(
            unsaid(
                "every items as x, last of x.subs sorted by t named by $params.km as y",
                json!(assertion),
                json!({"items": [{"subs": [{"t": {"a": 1}}, {"t": 2}]}, 3, {"n": 1}]}),
                json!({"km": 3}),
            ),
            Vec::<String>::new(),
            "{assertion}"
        );
    }
}

#[test]
fn a_some_line_over_a_second_list_says_each_items_missing_field_on_the_assertion_and_on_the_item() {
    assert_eq!(
        entries(
            "some approvers as approver, every commits as commit",
            json!("approver.state is \"APPROVED\""),
            json!({"approvers": [{}, {}], "commits": [{}]}),
            json!({}),
        ),
        [
            "assertion approver.state is \"APPROVED\" [absent] \"item 1 of approvers: approver.state is missing; item 2 of approvers: approver.state is missing\" ()",
            "  item item 1 of approvers [absent] \"approver.state is missing\" (\"approver.state\" \"absent\")",
            "  item item 2 of approvers [absent] \"approver.state is missing\" (\"approver.state\" \"absent\")",
        ]
    );
}

#[test]
fn an_item_of_a_nested_list_under_a_broken_second_list_is_said_by_its_item_and_not_by_the_assertion()
 {
    let said = entries(
        "every approvers as approver, every commits.files as file",
        json!("approver.t is more than file.t"),
        json!({"approvers": [{"t": 5}, {"t": 0}], "commits": [{"files": [{"t": 1}]}, {}]}),
        json!({}),
    );
    assert_eq!(
        said[..4],
        [
            "assertion approver.t is more than file.t [value] \"\" ()",
            "  item item 2 of approvers [value] \"\" ()",
            "    item item 1 of commits [value] \"\" ()",
            "      item item 1 of files [value] \"approver.t is 0, and file.t is 1\" (\"approver.t\" \"usable\", \"file.t\" \"usable\")",
        ]
    );
}

#[test]
fn one_piece_of_what_a_sentence_says_of_an_item_is_said_by_the_items_entry_and_not_by_the_assertion()
 {
    assert_eq!(
        entries(
            "every ws as w",
            json!("count of ys whose n is w.n is 1"),
            json!({"ws": [{"n": null}], "ys": [{"n": null}]}),
            json!({}),
        ),
        [
            "assertion count of ys whose n equals w.n is 1 [null] \"\" ()",
            "  item item 1 of ws [null] \"w.n is null; item 1 of ys: n is null\" (\"count of ys whose n equals w.n\" null, \"w.n\" \"null\")",
        ]
    );
}

fn whose_roots_entries(
    for_line: &str,
    assertion: &str,
    input: Value,
    params: Value,
) -> Vec<String> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": for_line, "assert": assertion}}}}
    });
    let report = crate::report(&input, &policy, &params);
    let row = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap()
        .clone();
    let mut said = vec![format!(
        "row [{}] {:?}",
        row["cause"].as_str().unwrap_or_default(),
        row["message"].as_str().unwrap_or_default()
    )];
    tree(&row["failures"], 0, &mut said);
    said
}

#[test]
fn a_list_entry_of_two_whose_roots_has_the_rows_cause_as_on_main_when_the_params_are_an_object() {
    assert_eq!(
        whose_roots_entries(
            "every xs whose v is at least $params.min and whose w is in $params.l as x",
            "x.w is at least $params.a",
            json!({"things": [{"id": "t", "xs": [{"v": 1, "w": 1}]}]}),
            json!({"l": null, "a": "s"}),
        ),
        [
            "row [unusable] \"$params.min is missing; $params.l is null; $params.a is \\\"s\\\", which isn't a number\"",
            "assertion x.w is at least $params.a [unusable] \"$params.a is \\\"s\\\", which isn't a number\" ()",
            "list xs [unusable] \"$params.min is missing; $params.l is null\" (\"xs[]\" \"usable\")",
        ]
    );
}

#[test]
fn a_list_entry_of_two_whose_roots_has_their_worst_cause_as_on_main_when_the_params_arent_an_object()
 {
    assert_eq!(
        whose_roots_entries(
            "every xs whose v is at least $input.min and whose w is in $input.l as x",
            "x.w is at least 1",
            json!({"things": [{"id": "t", "xs": [{"v": 1, "w": 1}]}], "l": null}),
            json!(3),
        ),
        [
            "row [unusable] \"$input.min is missing; $input.l is null\"",
            "list xs [absent] \"$input.min is missing; $input.l is null\" (\"xs[]\" \"usable\")",
        ]
    );
}

#[test]
fn a_clause_the_row_counts_in_and_n_more_is_said_by_the_list_entry() {
    assert_eq!(
        entries(
            "every ws as w, every w.ys, if any, as y",
            json!(["w is 1", "y is 1"]),
            json!({"ws": [2, 3, 4, null]}),
            json!({}),
        ),
        [
            "list ws [null] \"item 4 of ws: w is null\" (\"ws[]\" \"usable\")",
            "item item 1 of ws [not_an_object] \"item 1 of ws is 2, which isn't an object\" ()",
            "item item 2 of ws [not_an_object] \"item 2 of ws is 3, which isn't an object\" ()",
            "item item 3 of ws [not_an_object] \"item 3 of ws is 4, which isn't an object\" ()",
            "item item 4 of ws [not_an_object] \"item 4 of ws is null, which isn't an object\" ()",
        ]
    );
}

#[test]
fn an_assertion_says_each_piece_of_an_items_clause_that_holds_a_root_with_more_than_three_problems()
{
    assert_eq!(
        entries(
            "every ws as w, every ys as y",
            json!("w.v is in pos.name"),
            json!({"ws": [{"n": 2}], "ys": [{"n": 1}], "pos": [{"name": 1}, {"x": 1}, {"x": 2}, {"x": 3}, {"x": 4}]}),
            json!({}),
        )[0],
        "assertion w.v is in pos.name [absent] \"item 1 of ws: w.v is missing, and item 2 of pos: name is missing; item 3 of pos: name is missing; item 4 of pos: name is missing\" (\"pos[].name\" \"usable\")"
    );
}

fn sentence(text: &str) -> Check {
    let tree = ergo_policy_sentences::parse_check(text).unwrap();
    crate::lower::lower_assertion(&tree.assertions[0], &crate::lower::Scope::new()).unwrap()
}

fn kept(text: &str, aliases: &[&str]) -> Vec<String> {
    let read = json!({"inputs": [
        {"name": "runs[]", "outcome": "usable", "value": [{"name": "unit"}]},
        {"name": "runs", "outcome": "absent", "value": []},
        {"name": "count of runs whose name equals suite", "value": 0},
        {"name": "suite", "outcome": "usable", "value": "e2e"},
        {"name": "pl.z[]", "outcome": "usable", "value": [1]},
        {"name": "$params.min", "outcome": "usable", "value": 1},
    ]});
    assertion_reads(&sentence(text), &read, aliases)
        .iter()
        .map(|x| super::text(x, "name"))
        .collect()
}

#[test]
fn an_assertion_doesnt_hold_the_list_its_count_walks_when_the_list_reads_fine() {
    assert_eq!(
        kept(
            "count of runs whose name is suite is at least $params.min",
            &["suite"]
        ),
        ["runs", "pl.z[]", "$params.min"]
    );
}

#[test]
fn an_assertion_that_doesnt_read_the_alias_doesnt_hold_the_list_its_count_walks() {
    assert_eq!(
        entries(
            "every xs as x",
            json!(["x.v is 1", "count of ys is 2"]),
            json!({"xs": [], "ys": [{"n": 2}]}),
            json!({}),
        ),
        [
            "assertion count of ys is 2 [value] \"count of ys is 1\" (\"count of ys\" null)",
            "list xs [value] \"xs is []\" (\"xs\" \"usable\")",
        ]
    );
}

#[test]
fn an_assertion_doesnt_hold_the_list_its_every_walks_when_the_list_reads_fine() {
    assert_eq!(
        kept("every runs whose name is suite, if any, exists", &["suite"]),
        ["runs", "pl.z[]", "$params.min"]
    );
}

#[test]
fn an_assertion_that_reads_the_alias_and_fails_on_a_root_a_plus_adds_holds_the_sum_and_the_root() {
    assert_eq!(
        entries(
            "every xs, if any, as x",
            json!(["x.n is at least zs plus 1"]),
            json!({"xs": [], "zs": "s"}),
            json!({}),
        ),
        [
            "assertion x.n is at least zs plus 1 [unusable] \"zs is \\\"s\\\", which isn't a number\" (\"zs plus 1\" null, \"zs\" \"unusable\")"
        ]
    );
}

#[test]
fn an_assertion_that_reads_the_alias_and_fails_only_on_an_item_its_count_whose_cant_decide_has_the_entries_it_has_alone()
 {
    assert_eq!(
        entries(
            "every xs, if any, as x",
            json!(["count of zw whose k is 1 is at most x.n"]),
            json!({"xs": [], "zw": [{"k": 1}, {"k": "z"}]}),
            json!({}),
        ),
        [
            "assertion count of zw whose k is 1 is at most x.n [unusable] \"\" (\"count of zw whose k is 1\" null)",
            "  item item 2 of zw [unusable] \"k is \\\"z\\\", which isn't a number\" (\"zw[1].k\" \"unusable\")"
        ]
    );
}
