use super::*;
use serde_json::json;

fn key(name: &str) -> PathStep {
    PathStep::Key(name.to_string())
}

#[test]
fn the_default_is_read() {
    assert_eq!(Vary::default(), Vary::Read);
}

fn made_at(value: Value, order: bool, add: bool) -> Vec<Value> {
    let input = json!({"xs": value});
    changes_at(&input["xs"], &[key("xs")], order, add)
        .iter()
        .map(|change| change.made(&input)["xs"].clone())
        .collect()
}

#[test]
fn a_list_is_turned_by_every_rotation_then_reversed() {
    assert_eq!(
        made_at(json!(["a", "b", "c"]), true, false),
        vec![
            json!(["b", "c", "a"]),
            json!(["c", "a", "b"]),
            json!(["c", "b", "a"])
        ]
    );
}

#[test]
fn an_order_equal_to_the_list_or_to_one_already_made_is_not_run() {
    assert_eq!(
        made_at(json!(["a", "b"]), true, false),
        vec![json!(["b", "a"])]
    );
    assert_eq!(
        made_at(json!(["a", "b", "a"]), true, false),
        vec![json!(["b", "a", "a"]), json!(["a", "a", "b"])]
    );
    assert_eq!(made_at(json!(["a", "a"]), true, false), Vec::<Value>::new());
}

#[test]
fn a_list_of_fewer_than_two_items_is_not_reordered() {
    assert!(made_at(json!(["a"]), true, false).is_empty());
    assert!(made_at(json!([]), true, false).is_empty());
}

#[test]
fn a_list_gets_a_copy_of_its_last_item_at_the_end_and_of_its_first_item_at_the_start() {
    assert_eq!(
        made_at(json!(["a", "b"]), false, true),
        vec![json!(["a", "b", "b"]), json!(["a", "a", "b"])]
    );
}

#[test]
fn a_list_of_one_item_gets_one_copy_and_an_empty_list_none() {
    assert_eq!(made_at(json!(["a"]), false, true), vec![json!(["a", "a"])]);
    assert!(made_at(json!([]), false, true).is_empty());
}

#[test]
fn an_object_gets_a_copy_of_its_first_field_in_key_order() {
    assert_eq!(
        made_at(json!({"mode": 1, "level": 2}), false, true),
        vec![json!({"mode": 1, "level": 2, "level copy": 2})]
    );
}

#[test]
fn the_copy_of_a_field_takes_the_next_free_key() {
    assert_eq!(
        made_at(json!({"a": 1, "a copy": 2, "a copy 2": 3}), false, true),
        vec![json!({"a": 1, "a copy": 2, "a copy 2": 3, "a copy 3": 1})]
    );
}

#[test]
fn an_empty_object_gets_no_field() {
    assert!(made_at(json!({}), false, true).is_empty());
}

#[test]
fn a_change_inside_a_list_changes_only_that_place() {
    let input = json!({"ps": [{"cs": [1, 2]}, {"cs": [3, 4]}]});
    let place = [key("ps"), PathStep::Index(1), key("cs")];
    let changes = changes_at(&input["ps"][1]["cs"], &place, true, false);
    assert_eq!(
        changes[0].made(&input),
        json!({"ps": [{"cs": [1, 2]}, {"cs": [4, 3]}]})
    );
}

fn read_at(locations: &[&str]) -> Value {
    json!({"results": [{"inputs": [{"name": "x", "locations": locations}]}]})
}

fn picked_kinds(input: &Value, report: &Value, vary: Vary) -> Vec<(String, Kind)> {
    picked(input, report, vary, None, &BTreeSet::new())
        .into_iter()
        .map(|change| (crate::variations::name(&change.place, false), change.kind))
        .collect()
}

fn xs(kinds: &[Kind]) -> Vec<(String, Kind)> {
    kinds
        .iter()
        .map(|kind| ("xs".to_string(), kind.clone()))
        .collect()
}

#[test]
fn read_reorders_and_copies_the_items_of_a_list_read_whole() {
    let input = json!({"xs": ["a", "b"], "other": 1});
    assert_eq!(
        picked_kinds(&input, &read_at(&["/xs"]), Vary::Read),
        xs(&[
            Kind::Rotated(1),
            Kind::LastCopiedAtEnd,
            Kind::FirstCopiedAtStart
        ])
    );
}

#[test]
fn read_reorders_a_list_when_some_but_not_all_of_its_items_are_read() {
    let input = json!({"xs": [{"v": 1}, {"v": 2}, {"v": 3}], "other": 1});
    let kinds = picked_kinds(&input, &read_at(&["/xs/1/v"]), Vary::Read);
    assert_eq!(
        kinds[..3],
        xs(&[Kind::Rotated(1), Kind::Rotated(2), Kind::Reversed])
    );
}

#[test]
fn read_copies_the_items_of_a_list_walked_and_does_not_reorder_it() {
    let input = json!({"xs": ["a", "b"], "other": 1});
    assert_eq!(
        picked_kinds(&input, &read_at(&["/xs/0", "/xs/1"]), Vary::Read),
        xs(&[Kind::LastCopiedAtEnd, Kind::FirstCopiedAtStart])
    );
}

#[test]
fn a_location_inside_an_item_counts_as_pointing_at_the_item() {
    let input = json!({"xs": [{"v": [1]}, {"v": [2]}], "other": 1});
    let kinds = picked_kinds(&input, &read_at(&["/xs/0/v/0", "/xs/1/v/0"]), Vary::Read);
    assert_eq!(
        kinds[..2],
        xs(&[Kind::LastCopiedAtEnd, Kind::FirstCopiedAtStart])
    );
}

#[test]
fn read_reorders_a_list_when_one_row_reads_some_of_its_items_though_another_reads_them_all() {
    let input = json!({"xs": [{"v": 1}, {"v": 2}], "other": 1});
    let report = json!({"results": [
        {"inputs": [{"name": "every", "locations": ["/xs/0/v", "/xs/1/v"]}]},
        {"inputs": [{"name": "first", "locations": ["/xs/0/v"]}]}
    ]});
    let kinds = picked_kinds(&input, &report, Vary::Read);
    assert_eq!(
        kinds[..3],
        xs(&[
            Kind::Rotated(1),
            Kind::LastCopiedAtEnd,
            Kind::FirstCopiedAtStart
        ])
    );
}

#[test]
fn read_reads_whole_every_list_inside_a_value_an_entry_holds_whole() {
    let input = json!({"xs": [{"v": 1, "ws": ["a", "b"]}, {"v": 2, "ws": ["c"]}]});
    let at = |entry: Value| -> Vec<Kind> {
        let report = json!({"results": [{"inputs": [entry]}]});
        picked_kinds(&input, &report, Vary::Read)
            .into_iter()
            .filter(|(place, _)| place == "xs[0].ws")
            .map(|(_, kind)| kind)
            .collect()
    };
    let items = json!({"name": "xs[]", "locations": ["/xs/0", "/xs/1"], "value": input["xs"]});
    assert_eq!(
        at(items),
        vec![
            Kind::Rotated(1),
            Kind::LastCopiedAtEnd,
            Kind::FirstCopiedAtStart
        ]
    );
    let item = json!({"name": "item 1 of xs", "locations": ["/xs/0"], "value": input["xs"][0]});
    assert_eq!(at(item).len(), 3);
    let count = json!({"name": "count", "locations": ["/xs/0"], "value": 2});
    assert!(at(count).is_empty());
}

#[test]
fn read_changes_nothing_that_no_location_points_at() {
    let input = json!({"xs": ["a", "b"], "o": {"k": 1}});
    assert!(picked_kinds(&input, &read_at(&[]), Vary::Read).is_empty());
    let elsewhere = read_at(&["$params:/xs", "$policy:/xs"]);
    assert!(picked_kinds(&input, &elsewhere, Vary::Read).is_empty());
}

#[test]
fn read_adds_a_field_to_an_object_read_whole_or_read_in_every_field() {
    let input = json!({"o": {"a": 1, "b": 2}, "other": 1});
    let copied = vec![(
        "o".to_string(),
        Kind::FieldCopied {
            key: "a".to_string(),
            copy: "a copy".to_string(),
        },
    )];
    let at = |locations: &[&str]| picked_kinds(&input, &read_at(locations), Vary::Read);
    assert_eq!(at(&["/o"]), copied);
    assert_eq!(at(&["/o/a", "/o/b/c"]), copied);
    assert!(at(&["/o/a"]).is_empty());
}

#[test]
fn all_changes_every_list_and_object_whatever_was_read() {
    let input = json!({"xs": ["a", "b"], "other": 1});
    let mut expected = vec![(
        "$input".to_string(),
        Kind::FieldCopied {
            key: "other".to_string(),
            copy: "other copy".to_string(),
        },
    )];
    expected.extend(xs(&[
        Kind::Rotated(1),
        Kind::LastCopiedAtEnd,
        Kind::FirstCopiedAtStart,
    ]));
    assert_eq!(picked_kinds(&input, &read_at(&[]), Vary::All), expected);
}

#[test]
fn none_changes_nothing() {
    let input = json!({"xs": ["a", "b"], "other": 1});
    assert!(picked_kinds(&input, &read_at(&["/xs"]), Vary::None).is_empty());
}

#[test]
fn a_list_subjects_are_read_from_gets_no_copied_item_but_is_reordered() {
    let input = json!({"xs": ["a", "b"], "other": 1});
    let skip = BTreeSet::from([vec![key("xs")]]);
    let kinds: Vec<Kind> = picked(&input, &read_at(&[]), Vary::All, None, &skip)
        .into_iter()
        .filter(|change| change.place == [key("xs")])
        .map(|change| change.kind)
        .collect();
    assert_eq!(kinds, vec![Kind::Rotated(1)]);
}

#[test]
fn an_object_subjects_are_read_from_as_members_gets_no_copied_field() {
    let input = json!({"evidence": {"approval": {"id": "e1"}}, "other": 1});
    let skip = BTreeSet::from([vec![key("evidence")]]);
    let places: Vec<Vec<PathStep>> = picked(&input, &read_at(&[]), Vary::All, None, &skip)
        .into_iter()
        .map(|change| change.place)
        .collect();
    assert_eq!(places, vec![vec![], vec![key("evidence"), key("approval")]]);
}

#[test]
fn within_keeps_only_the_lists_and_objects_on_the_path_to_a_place() {
    let input = json!({"ps": [{"cs": [1, 2], "ds": [3, 4]}]});
    let within = vec![vec![
        key("ps"),
        PathStep::Index(0),
        key("cs"),
        PathStep::Index(1),
    ]];
    let places: Vec<String> = picked(
        &input,
        &read_at(&[]),
        Vary::All,
        Some(&within),
        &BTreeSet::new(),
    )
    .into_iter()
    .map(|change| crate::variations::name(&change.place, false))
    .collect();
    assert_eq!(
        places,
        vec!["$input", "ps", "ps[0]", "ps[0].cs", "ps[0].cs", "ps[0].cs"]
    );
}

fn on_xs(size: usize, kind: Kind) -> Change {
    Change {
        place: vec![key("p"), key("xs")],
        size,
        kind,
    }
}

#[test]
fn a_location_in_the_changed_input_maps_back_to_where_it_came_from() {
    let back = |kind: Kind, pointer: &str| on_xs(3, kind).back(pointer);
    assert_eq!(back(Kind::Rotated(1), "/p/xs/0/v"), "/p/xs/1/v");
    assert_eq!(back(Kind::Rotated(1), "/p/xs/2"), "/p/xs/0");
    assert_eq!(back(Kind::Reversed, "/p/xs/0"), "/p/xs/2");
    assert_eq!(back(Kind::LastCopiedAtEnd, "/p/xs/3"), "/p/xs/2");
    assert_eq!(back(Kind::LastCopiedAtEnd, "/p/xs/1"), "/p/xs/1");
    assert_eq!(back(Kind::FirstCopiedAtStart, "/p/xs/0"), "/p/xs/0");
    assert_eq!(back(Kind::FirstCopiedAtStart, "/p/xs/1"), "/p/xs/0");
    assert_eq!(back(Kind::FirstCopiedAtStart, "/p/xs/3"), "/p/xs/2");
    assert_eq!(back(Kind::Reversed, "/p/xs"), "/p/xs");
    assert_eq!(back(Kind::Reversed, "/p/ys/0"), "/p/ys/0");
    assert_eq!(back(Kind::Reversed, "$params:/p/xs/0"), "$params:/p/xs/0");
}

#[test]
fn a_location_in_a_copied_field_maps_back_to_the_field() {
    let change = Change {
        place: vec![key("o")],
        size: 0,
        kind: Kind::FieldCopied {
            key: "a/b".to_string(),
            copy: "a/b copy".to_string(),
        },
    };
    assert_eq!(change.back("/o/a~1b copy/v"), "/o/a~1b/v");
    assert_eq!(change.back("/o/c"), "/o/c");
}

fn policy() -> Value {
    json!({
        "subjects": {
            "deployment": {"from": "ds", "identified_by": "id"},
            "slot": {"from": "ds", "identified_by": "its position"}
        },
        "requirements": {}
    })
}

fn row(id: Value, passed: bool, items: &[&str]) -> Value {
    let failures: Vec<Value> = items
        .iter()
        .map(|at| json!({"kind": "item", "locations": [at], "failures": []}))
        .collect();
    json!({
        "requirement": "r",
        "check": "c",
        "subject": {"type": "deployment", "id": id},
        "passed": passed,
        "cause": if passed { "satisfied" } else { "value" },
        "message": format!("{id} {passed}"),
        "inputs": [{"name": "x", "locations": items, "value": id}],
        "failures": [{"kind": "assertion", "failures": failures}]
    })
}

fn report(rows: Vec<Value>) -> Value {
    json!({"results": rows})
}

fn found_in<'a>(
    was: &Ran<'a>,
    now: &Ran<'a>,
    change: &Change,
    policy: &Value,
    params: &Value,
) -> Vec<Found<'a>> {
    let keying = Keying::of(policy);
    let was_keys = keys(was, &keying, params, &|at: &str| at.to_string());
    found(was, &was_keys, now, change, &keying, params)
}

fn kinds(base: &Value, changed: &Value, change: &Change) -> Vec<String> {
    let input = json!({});
    let was = Ran {
        input: &input,
        report: base,
    };
    let now = Ran {
        input: &input,
        report: changed,
    };
    found_in(&was, &now, change, &policy(), &json!({}))
        .into_iter()
        .map(|one| match one {
            Found::Verdict(row, _) => format!("verdict {}", row["subject"]["id"]),
            Found::Items(row) => format!("items {}", row["subject"]["id"]),
            Found::New(row) => format!("new {}", row["subject"]["id"]),
            Found::Gone(row) => format!("gone {}", row["subject"]["id"]),
        })
        .collect()
}

#[test]
fn a_row_whose_verdict_or_cause_differs_is_a_finding() {
    let base = report(vec![
        row(json!("d1"), true, &[]),
        row(json!("d2"), false, &[]),
    ]);
    let mut other = row(json!("d2"), false, &[]);
    other["cause"] = json!("absent");
    let changed = report(vec![row(json!("d1"), false, &[]), other]);
    assert_eq!(
        kinds(&base, &changed, &on_xs(2, Kind::Reversed)),
        vec!["verdict \"d1\"", "verdict \"d2\""]
    );
}

#[test]
fn the_message_and_the_inputs_are_never_compared() {
    let base = report(vec![row(json!("d1"), false, &["/p/xs/1"])]);
    let mut moved = row(json!("d1"), false, &["/p/xs/0"]);
    moved["message"] = json!("item 1 of xs fails");
    moved["inputs"] = json!([{"name": "y", "value": 2}]);
    let changed = report(vec![moved]);
    assert!(kinds(&base, &changed, &on_xs(2, Kind::Reversed)).is_empty());
}

#[test]
fn a_row_that_fails_on_other_items_is_a_finding() {
    let base = report(vec![row(json!("d1"), false, &["/p/xs/1"])]);
    let changed = report(vec![row(json!("d1"), false, &["/p/xs/1"])]);
    assert_eq!(
        kinds(&base, &changed, &on_xs(2, Kind::Reversed)),
        vec!["items \"d1\""]
    );
}

#[test]
fn copies_of_the_same_failing_item_are_not_a_finding() {
    let base = report(vec![row(json!("d1"), false, &["/p/xs/1"])]);
    let changed = report(vec![row(json!("d1"), false, &["/p/xs/1", "/p/xs/2"])]);
    assert!(kinds(&base, &changed, &on_xs(2, Kind::LastCopiedAtEnd)).is_empty());
}

#[test]
fn a_new_row_that_fails_is_a_finding_and_one_that_passes_is_not() {
    let base = report(vec![row(json!("d1"), true, &[])]);
    let changed = report(vec![
        row(json!("d1"), true, &[]),
        row(json!("d2"), true, &[]),
        row(json!("d3"), false, &[]),
    ]);
    assert_eq!(
        kinds(&base, &changed, &on_xs(2, Kind::Reversed)),
        vec!["new \"d3\""]
    );
}

#[test]
fn a_row_that_disappears_is_a_finding() {
    let base = report(vec![
        row(json!("d1"), true, &[]),
        row(json!("d2"), true, &[]),
    ]);
    let changed = report(vec![row(json!("d1"), true, &[])]);
    assert_eq!(
        kinds(&base, &changed, &on_xs(2, Kind::Reversed)),
        vec!["gone \"d2\""]
    );
}

fn found_on(policy: &Value, input: &Value, change: &Change) -> Vec<String> {
    let params = json!({});
    let base = crate::report(input, policy, &params);
    let made = change.made(input);
    let changed = crate::report(&made, policy, &params);
    let was = Ran {
        input,
        report: &base,
    };
    let now = Ran {
        input: &made,
        report: &changed,
    };
    found_in(&was, &now, change, policy, &params)
        .iter()
        .map(|one| said(one, &crate::Shape::of(policy)))
        .collect()
}

fn found_between(policy: &Value, input: &Value, changed: &Value, change: &Change) -> Vec<String> {
    let params = json!({});
    let base = crate::report(input, policy, &params);
    let report = crate::report(changed, policy, &params);
    let was = Ran {
        input,
        report: &base,
    };
    let now = Ran {
        input: changed,
        report: &report,
    };
    found_in(&was, &now, change, policy, &params)
        .iter()
        .map(|one| said(one, &crate::Shape::of(policy)))
        .collect()
}

#[test]
fn the_rows_of_a_subject_identified_by_position_are_matched_by_its_place() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"slot": {"from": "every xs", "identified_by": "its position"}},
        "requirements": {"r": {"subject": "slot", "checks": {"c": "ok is true"}}}
    });
    let input = json!({"xs": [{"ok": true}, {"ok": false}, {"ok": true}]});
    assert!(found_on(&policy, &input, &on(&["xs"], 3, Kind::Rotated(1))).is_empty());
    assert!(found_on(&policy, &input, &on(&["xs"], 3, Kind::LastCopiedAtEnd)).is_empty());
    let turned = on(&["xs"], 3, Kind::Rotated(1));
    let broken = turned.made(&json!({"xs": [{"ok": true}, {"ok": true}, {"ok": true}]}));
    assert_eq!(
        found_between(&policy, &input, &broken, &turned),
        vec!["slot 2 fails c of r, but passes it"]
    );
}

fn on(place: &[&str], size: usize, kind: Kind) -> Change {
    Change {
        place: place.iter().map(|step| key(step)).collect(),
        size,
        kind,
    }
}

#[test]
fn the_applies_rows_of_subjects_out_of_scope_are_matched_by_place() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"kid": {"from": "every kids whose .kid is 1", "identified_by": "its position"}},
        "requirements": {"r": {"subject": "kid", "checks": {"c": ".x is 1"}}}
    });
    let input = json!({"kids": [{"kid": 1, "x": 1}, {"kid": 2, "x": 1}]});
    assert!(found_on(&policy, &input, &on(&["kids"], 2, Kind::Reversed)).is_empty());
    assert!(found_on(&policy, &input, &on(&["kids"], 2, Kind::FirstCopiedAtStart)).is_empty());
}

#[test]
fn rows_under_a_parent_identified_by_position_are_matched_by_the_parent_place() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {
            "pull request": {"from": "prs", "identified_by": "its position"},
            "commit": {"from": "every \"pull request\".commits", "identified_by": "sha"}
        },
        "requirements": {"r": {"subject": "commit", "checks": {"c": "ok is true"}}}
    });
    let input = json!({"prs": [
        {"commits": [{"sha": "a", "ok": true}, {"sha": "b", "ok": false}]},
        {"commits": [{"sha": "c", "ok": true}]}
    ]});
    assert!(found_on(&policy, &input, &on(&["prs"], 2, Kind::Reversed)).is_empty());
    let mut broken = input.clone();
    broken["prs"][1]["commits"][0]["ok"] = json!(false);
    let turned = on(&["prs"], 2, Kind::Reversed).made(&broken);
    let base = crate::report(&input, &policy, &json!({}));
    let changed = crate::report(&turned, &policy, &json!({}));
    let was = Ran {
        input: &input,
        report: &base,
    };
    let now = Ran {
        input: &turned,
        report: &changed,
    };
    let found: Vec<String> = found_in(
        &was,
        &now,
        &on(&["prs"], 2, Kind::Reversed),
        &policy,
        &json!({}),
    )
    .iter()
    .map(|one| said(one, &crate::Shape::of(&policy)))
    .collect();
    assert_eq!(
        found,
        vec!["commit c in pull request 2 passes c of r, but fails it"]
    );
}

fn approvals(examples: Value) -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {
            "approved": {"subject": "pr", "checks": {"two": "count of approvers is 2"}}
        },
        "tests": {
            "inputs": {
                "two_approvers": {"pull_requests": [{"number": 7, "approvers": ["ann", "bob"]}]}
            },
            "values": {"cat": "cat"},
            "examples": examples
        }
    })
}

fn two_approvers() -> Value {
    json!([{"name": "two", "input": "two_approvers", "outcome": [{"approved": ["pr 7 passes two"]}]}])
}

fn first(policy: &Value, examples: &[Example], vary: Vary) -> Vec<Value> {
    crate::examples::runs(examples)
        .into_iter()
        .chain(inputs(examples, vary))
        .map(|run| crate::report(&run.input, policy, &run.params))
        .collect()
}

fn every_report(policy: &Value, vary: Vary) -> (Vec<Example>, Vec<Value>) {
    let examples = crate::examples::read(policy, true).unwrap();
    let mut reports = first(policy, &examples, vary);
    let second: Vec<Value> = runs(policy, &examples, vary, &reports)
        .into_iter()
        .map(|run| crate::report(&run.input, policy, &run.params))
        .collect();
    reports.extend(second);
    (examples, reports)
}

#[test]
fn each_input_the_examples_use_is_run_once_as_written_with_when_examples_too() {
    let policy = approvals(json!([
        {"name": "a", "input": "two_approvers", "outcome": [{"approved": ["pr 7 passes two"]}]},
        {"name": "b", "input": "two_approvers", "outcome": [{"approved": ["pr 7 passes two"]}]},
        {"name": "c", "input": {"pull_requests": []}, "outcome": ["compliant"]},
        {"name": "d", "input": "two_approvers", "when": "pull_requests[0].approvers gets the value cat", "outcome": [{"approved": ["pr 7 fails two"]}]}
    ]));
    let examples = crate::examples::read(&policy, true).unwrap();
    let written: Vec<Value> = inputs(&examples, Vary::Read)
        .into_iter()
        .map(|run| run.input)
        .collect();
    assert_eq!(
        written,
        vec![
            json!({"pull_requests": [{"number": 7, "approvers": ["ann", "bob"]}]}),
            json!({"pull_requests": []}),
        ]
    );
    assert!(inputs(&examples, Vary::None).is_empty());
}

#[test]
fn an_input_is_run_again_for_each_change_of_what_its_report_read() {
    let policy = approvals(two_approvers());
    let examples = crate::examples::read(&policy, true).unwrap();
    let reports = first(&policy, &examples, Vary::Read);
    let changed: Vec<Value> = runs(&policy, &examples, Vary::Read, &reports)
        .into_iter()
        .map(|run| run.input["pull_requests"][0]["approvers"].clone())
        .filter(|approvers| *approvers != json!(["ann", "bob"]))
        .collect();
    assert_eq!(
        changed,
        vec![json!(["ann", "bob", "bob"]), json!(["ann", "ann", "bob"])]
    );
}

#[test]
fn nothing_is_run_again_while_an_example_fails() {
    let policy = approvals(json!([
        {"name": "two", "input": "two_approvers", "outcome": [{"approved": ["pr 7 fails two"]}]}
    ]));
    let examples = crate::examples::read(&policy, true).unwrap();
    let reports = first(&policy, &examples, Vary::Read);
    assert!(runs(&policy, &examples, Vary::Read, &reports).is_empty());
}

#[test]
fn a_finding_names_the_input_the_row_and_every_change_that_moved_it() {
    let policy = approvals(two_approvers());
    let (examples, reports) = every_report(&policy, Vary::Read);
    assert_eq!(
        findings(&policy, &examples, Vary::Read, &reports),
        vec![Finding {
            text: "on input two_approvers, pr 7 passes two of approved, but fails it".to_string(),
            changes: vec![
                "when pull_requests[0].approvers gets a copy of its last item at the end"
                    .to_string(),
                "when pull_requests[0].approvers gets a copy of its first item at the start"
                    .to_string(),
            ],
        }]
    );
}

fn reduced_one_by_one(plan: &Plan, report: impl Fn(&Example) -> Value) -> Vec<ChangeFindings> {
    (0..plan.len())
        .filter_map(|at| plan.findings_by(at, &report))
        .collect()
}

#[test]
fn a_change_findings_given_back_is_kept_only_at_the_place_of_its_change_in_the_plan() {
    let policy = approvals(two_approvers());
    let (examples, _) = every_report(&policy, Vary::Read);
    let first = first(&policy, &examples, Vary::Read);
    let plan = Plan::of(&policy, &examples, Vary::Read, &first);
    let reduced = reduced_one_by_one(&plan, |run| crate::report(&run.input, &policy, &run.params));
    for (at, one) in reduced.iter().enumerate() {
        let back = plan.finding(at, one.base(), one.change(), one.texts().to_vec());
        assert_eq!(back.as_ref(), Ok(one));
    }
    let other = &reduced[1];
    assert_eq!(
        plan.finding(0, other.base(), other.change(), Vec::new()),
        Err("the findings of change 0 don't match the plan".to_string())
    );
    assert_eq!(
        plan.finding(0, 1, reduced[0].change(), Vec::new()),
        Err("the findings of change 0 don't match the plan".to_string())
    );
    assert_eq!(
        plan.finding(plan.len(), 0, reduced[0].change(), Vec::new()),
        Err(format!(
            "the findings of change {} don't match the plan",
            plan.len()
        ))
    );
}

#[test]
fn each_change_reduced_alone_gives_its_share_of_the_findings_of_every_report() {
    let policy = approvals(two_approvers());
    let (examples, reports) = every_report(&policy, Vary::Read);
    let first = first(&policy, &examples, Vary::Read);
    let plan = Plan::of(&policy, &examples, Vary::Read, &first);
    let reduced = reduced_one_by_one(&plan, |run| crate::report(&run.input, &policy, &run.params));
    let text = "on input two_approvers, pr 7 passes two of approved, but fails it".to_string();
    let moved: Vec<(String, Vec<String>)> = reduced
        .iter()
        .filter(|one| !one.texts.is_empty())
        .map(|one| (one.change.clone(), one.texts.clone()))
        .collect();
    assert_eq!(
        moved,
        vec![
            (
                "when pull_requests[0].approvers gets a copy of its last item at the end"
                    .to_string(),
                vec![text.clone()]
            ),
            (
                "when pull_requests[0].approvers gets a copy of its first item at the start"
                    .to_string(),
                vec![text]
            ),
        ]
    );
    assert!(reduced.iter().any(|one| one.texts.is_empty()));
    assert_eq!(
        reduced.len(),
        runs(&policy, &examples, Vary::Read, &first).len()
    );
    assert_eq!(
        findings_from(&reduced),
        findings(&policy, &examples, Vary::Read, &reports)
    );
}

fn seven_prs() -> Value {
    let numbers = 1..=7;
    let lines: Vec<String> = numbers
        .clone()
        .map(|n| format!("pr {n} passes two"))
        .collect();
    let prs: Vec<Value> = numbers
        .map(|n| json!({"number": n, "approvers": [format!("a{n}"), format!("b{n}")]}))
        .collect();
    let mut policy = approvals(json!([
        {"name": "seven", "input": "seven_prs", "outcome": [{"approved": lines}]}
    ]));
    policy["tests"]["inputs"]["seven_prs"] = json!({"pull_requests": prs});
    policy
}

#[test]
fn the_changed_input_of_any_change_is_built_on_demand_in_any_order_as_runs_gives_it() {
    let policy = seven_prs();
    let examples = crate::examples::read(&policy, true).unwrap();
    let first = first(&policy, &examples, Vary::All);
    let plan = Plan::of(&policy, &examples, Vary::All, &first);
    let every = plan.runs();
    assert!(every.len() >= 30, "{} changes", every.len());
    let order = (0..every.len())
        .rev()
        .step_by(2)
        .chain((0..every.len()).step_by(2));
    for at in order {
        let run = plan.run(at);
        assert_eq!(run.as_ref(), Some(&every[at]), "change {at}");
        let report = crate::report(&every[at].input, &policy, &every[at].params);
        assert_eq!(
            plan.findings_on(at, &every[at].input, &report),
            plan.findings_of(at, &report),
            "change {at}"
        );
    }
    assert_eq!(plan.run(every.len()), None);
}

#[test]
fn a_plan_has_as_many_changes_as_runs() {
    let policy = seven_prs();
    let examples = crate::examples::read(&policy, true).unwrap();
    for vary in [Vary::All, Vary::Read, Vary::None] {
        let first = first(&policy, &examples, vary);
        let plan = Plan::of(&policy, &examples, vary, &first);
        assert_eq!(plan.len(), plan.runs().len(), "{vary:?}");
    }
    let first = first(&policy, &examples, Vary::All);
    assert!(Plan::of(&policy, &examples, Vary::All, &first).len() >= 30);
}

#[test]
fn a_change_to_a_base_with_no_rows_is_reduced_to_the_rows_it_adds_that_fail() {
    let policy = policy();
    let input = json!({"p": {"xs": [1, 2]}, "ds": []});
    let empty = report(vec![]);
    let base = Base {
        on: "input none".to_string(),
        then: ",",
        input: &input,
        params: &Value::Null,
        report: &empty,
        within: None,
        from: None,
    };
    let change = on_xs(2, Kind::Reversed);
    let said = change.said();
    let plan = Plan::with(&policy, &[], vec![(base, vec![change])]);
    let failing = report(vec![row(json!("a"), false, &[])]);
    assert_eq!(
        plan.findings_of(0, &empty),
        Some(ChangeFindings {
            base: 0,
            change: said.clone(),
            texts: vec![],
        })
    );
    assert_eq!(
        plan.findings_of(0, &failing),
        Some(ChangeFindings {
            base: 0,
            change: said,
            texts: vec![
                "on input none, deployment a has no row for c of r, but fails it".to_string()
            ],
        })
    );
}

#[test]
fn a_missing_report_of_a_change_is_reduced_as_null_like_before() {
    let policy = approvals(two_approvers());
    let examples = crate::examples::read(&policy, true).unwrap();
    let first = first(&policy, &examples, Vary::Read);
    let plan = Plan::of(&policy, &examples, Vary::Read, &first);
    let reduced = reduced_one_by_one(&plan, |_| Value::Null);
    let old = findings(&policy, &examples, Vary::Read, &first);
    assert!(!old.is_empty());
    assert_eq!(findings_from(&reduced), old);
    assert_eq!(plan.findings_of(reduced.len(), &Value::Null), None);
}

#[test]
fn a_when_variation_is_changed_only_on_the_path_to_its_places_and_compared_with_its_own_report() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {
            "signed": {"subject": "pr", "checks": {"last": {"for": "last of commits as c", "assert": "c.verified is true"}}}
        },
        "tests": {
            "examples": [{
                "name": "unsigned",
                "input": {"pull_requests": [{"number": 7, "commits": [{"sha": "a", "verified": true}, {"sha": "b", "verified": true}]}], "other": [1, 2]},
                "for": "every pull_requests as pr, last of pr.commits as c",
                "when": "c.verified becomes false",
                "outcome": [{"signed": ["pr 7 fails last"]}]
            }]
        }
    });
    let (examples, reports) = every_report(&policy, Vary::Read);
    let found = findings(&policy, &examples, Vary::Read, &reports);
    assert_eq!(
        found,
        vec![Finding {
            text: "on the variation of example unsigned where pull_requests[0].commits[1].verified is now false; pr 7 fails last of signed, but passes it".to_string(),
            changes: vec!["when the first item of pull_requests[0].commits moves to the end".to_string()],
        }]
    );
}

#[test]
fn findings_are_none_with_vary_none() {
    let policy = approvals(two_approvers());
    let (examples, reports) = every_report(&policy, Vary::None);
    assert!(findings(&policy, &examples, Vary::None, &reports).is_empty());
}

#[test]
fn a_list_subjects_identified_by_a_field_are_read_from_is_found_from_the_policy_not_the_report() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {
            "commit": {"from": "commits", "identified_by": "sha"},
            "pull request": {"from": "every commit.pull_requests", "identified_by": "number"},
            "slot": {"from": "every commits", "identified_by": "its position"}
        },
        "requirements": {}
    });
    let input = json!({"commits": [
        {"sha": "a1", "pull_requests": [{"number": 1}]},
        {"sha": "a2", "pull_requests": []}
    ]});
    let base = Base {
        on: String::new(),
        then: ",",
        input: &input,
        params: &json!({}),
        report: &json!({"results": []}),
        within: None,
        from: None,
    };
    let lists: Vec<String> = subject_lists(&policy, &base)
        .iter()
        .map(|place| crate::variations::name(place, false))
        .collect();
    assert_eq!(lists, vec!["commits", "commits[0].pull_requests"]);
}

#[test]
fn a_change_that_copies_an_item_says_where_the_copy_sits() {
    assert_eq!(
        on_xs(2, Kind::LastCopiedAtEnd).copy().as_deref(),
        Some("/p/xs/2")
    );
    assert_eq!(
        on_xs(2, Kind::FirstCopiedAtStart).copy().as_deref(),
        Some("/p/xs/0")
    );
    assert_eq!(on_xs(2, Kind::Reversed).copy(), None);
}

#[test]
fn every_list_a_from_line_walks_to_subjects_identified_by_a_field_gets_no_copied_item() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"release": {"from": "every artifacts.releases", "identified_by": "id"}},
        "requirements": {}
    });
    let input = json!({"artifacts": [
        {"releases": [{"id": "r1"}]},
        {"releases": [{"id": "r2"}, {"id": "r3"}]}
    ]});
    let base = Base {
        on: String::new(),
        then: ",",
        input: &input,
        params: &json!({}),
        report: &json!({"results": []}),
        within: None,
        from: None,
    };
    let lists: Vec<String> = subject_lists(&policy, &base)
        .iter()
        .map(|place| crate::variations::name(place, false))
        .collect();
    assert_eq!(
        lists,
        vec![
            "artifacts",
            "artifacts[0].releases",
            "artifacts[1].releases"
        ]
    );
}

#[test]
fn the_rows_of_a_subject_named_by_its_key_are_matched_by_its_place() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"approval": {"from": "every member of evidence whose kind is \"approval\""}},
        "requirements": {"r": {"subject": "approval", "checks": {"c": "status is \"COMPLETE\""}}}
    });
    let input = json!({"evidence": {
        "build-7": {"kind": "scan", "status": "DONE"},
        "sign-off": {"kind": "approval", "status": "COMPLETE"}
    }});
    let copied = Change {
        place: vec![key("evidence")],
        size: 0,
        kind: Kind::FieldCopied {
            key: "build-7".to_string(),
            copy: "build-7 copy".to_string(),
        },
    };
    assert!(found_on(&policy, &input, &copied).is_empty());
}

#[test]
fn rows_that_share_an_id_are_compared_as_a_set_not_by_their_order() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "every pull_requests", "identified_by": "number"}},
        "requirements": {"r": {"subject": "pr", "checks": {"ok": "ok is true"}}}
    });
    let input = json!({"pull_requests": [
        {"number": 7},
        {"number": 7, "ok": false},
        {"number": 8, "ok": true}
    ]});
    assert!(
        found_on(
            &policy,
            &input,
            &on(&["pull_requests"], 3, Kind::Rotated(1))
        )
        .is_empty()
    );
    assert!(found_on(&policy, &input, &on(&["pull_requests"], 3, Kind::Reversed)).is_empty());
}

#[test]
fn a_row_that_shares_an_id_and_moves_is_still_a_finding() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "every pull_requests", "identified_by": "number"}},
        "requirements": {"r": {"subject": "pr", "checks": {"ok": "ok is true"}}}
    });
    let input = json!({"pull_requests": [
        {"number": 7},
        {"number": 7, "ok": false},
        {"number": 8, "ok": true}
    ]});
    let changed = json!({"pull_requests": [
        {"number": 7, "ok": true},
        {"number": 7, "ok": false},
        {"number": 8, "ok": true}
    ]});
    assert_eq!(
        found_between(
            &policy,
            &input,
            &changed,
            &on(&["pull_requests"], 3, Kind::Rotated(1))
        ),
        vec!["pr 7 fails ok of r, but passes it"]
    );
}

#[test]
fn an_object_whose_members_are_subjects_identified_by_a_field_gets_no_copied_member() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {
            "ev": {"from": "every member of record.evidence", "identified_by": "id"},
            "key": {"from": "every member of record.keys"}
        },
        "requirements": {}
    });
    let input = json!({"record": {
        "evidence": {"approval": {"id": "e1"}, "review": {"id": "e2"}},
        "keys": {"a": {"bits": 4096}}
    }});
    let base = Base {
        on: String::new(),
        then: ",",
        input: &input,
        params: &json!({}),
        report: &json!({"results": []}),
        within: None,
        from: None,
    };
    let lists: Vec<String> = subject_lists(&policy, &base)
        .iter()
        .map(|place| crate::variations::name(place, false))
        .collect();
    assert_eq!(lists, vec!["record.evidence"]);
}

fn found_with(examples: Value) -> Vec<Finding> {
    let policy = approvals(examples);
    let (examples, reports) = every_report(&policy, Vary::Read);
    findings(&policy, &examples, Vary::Read, &reports)
}

fn with_two(more: Value) -> Value {
    let mut examples = two_approvers();
    examples.as_array_mut().unwrap().push(more);
    examples
}

#[test]
fn an_example_whose_when_gets_a_value_on_the_same_list_acknowledges_a_copied_item() {
    let found = found_with(with_two(json!(
        {"name": "three", "input": "two_approvers", "when": "pull_requests[0].approvers gets the value cat", "outcome": [{"approved": ["pr 7 fails two"]}]}
    )));
    assert_eq!(found, Vec::<Finding>::new());
}

#[test]
fn an_example_whose_lines_do_not_cover_the_row_does_not_acknowledge() {
    let mut policy = approvals(with_two(json!(
        {"name": "three", "input": "two_approvers", "when": "pull_requests[0].approvers gets the value cat", "outcome": [{"numbered": ["pr 7 passes seven"]}]}
    )));
    policy["requirements"]["numbered"] =
        json!({"subject": "pr", "checks": {"seven": "number is 7"}});
    let (examples, reports) = every_report(&policy, Vary::Read);
    assert_eq!(findings(&policy, &examples, Vary::Read, &reports).len(), 1);
}

#[test]
fn an_example_whose_when_makes_another_kind_of_change_does_not_acknowledge() {
    let found = found_with(with_two(json!(
        {"name": "turned", "input": "two_approvers", "when": "pull_requests[0].approvers goes in reverse order", "outcome": [{"approved": ["pr 7 passes two"]}]}
    )));
    assert!(
        found
            .iter()
            .any(|one| one.text.starts_with("on input two_approvers,"))
    );
}

fn signed(examples: Value) -> Vec<Finding> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {
            "signed": {"subject": "pr", "checks": {"last": {"for": "last of commits as c", "assert": "c.verified is true"}}}
        },
        "tests": {
            "inputs": {"two_commits": {"pull_requests": [{"number": 7, "commits": [{"sha": "a", "verified": true}, {"sha": "b", "verified": true}]}]}},
            "examples": examples
        }
    });
    let (examples, reports) = every_report(&policy, Vary::Read);
    findings(&policy, &examples, Vary::Read, &reports)
}

#[test]
fn an_example_whose_when_reverses_the_list_acknowledges_a_finding_on_its_order() {
    let found = signed(json!([
        {"name": "a", "input": {"pull_requests": [{"number": 7, "commits": [{"sha": "a", "verified": false}, {"sha": "b", "verified": true}]}]}, "outcome": [{"signed": ["pr 7 passes last"]}]},
        {"name": "b", "input": {"pull_requests": [{"number": 7, "commits": [{"sha": "a", "verified": false}, {"sha": "b", "verified": true}]}]}, "when": "pull_requests[0].commits goes in reverse order", "outcome": [{"signed": ["pr 7 fails last"]}]}
    ]));
    let texts: Vec<&str> = found.iter().map(|one| one.text.as_str()).collect();
    assert!(
        !texts
            .iter()
            .any(|text| text.starts_with("on the input of example a,")),
        "{texts:?}"
    );
}

#[test]
fn an_example_with_the_same_lines_and_one_more_of_the_right_kind_acknowledges_a_finding_on_a_variation()
 {
    let found = signed(json!([
        {"name": "unsigned", "input": "two_commits", "for": "every pull_requests as pr, last of pr.commits as c", "when": "c.verified becomes false", "outcome": [{"signed": ["pr 7 fails last"]}]},
        {"name": "turned", "input": "two_commits", "for": "every pull_requests as pr, last of pr.commits as c", "when": ["c.verified becomes false", "pr.commits goes in reverse order"], "outcome": [{"signed": ["pr 7 passes last"]}]}
    ]));
    let texts: Vec<&str> = found.iter().map(|one| one.text.as_str()).collect();
    assert!(
        !texts
            .iter()
            .any(|text| text.starts_with("on the variation of example unsigned ")),
        "{texts:?}"
    );
}

#[test]
fn an_example_with_other_lines_does_not_acknowledge_a_finding_on_a_variation() {
    let found = signed(json!([
        {"name": "unsigned", "input": "two_commits", "for": "every pull_requests as pr, last of pr.commits as c", "when": "c.verified becomes false", "outcome": [{"signed": ["pr 7 fails last"]}]},
        {"name": "turned", "input": "two_commits", "for": "every pull_requests as pr, last of pr.commits as c", "when": ["c.sha becomes \"z\"", "pr.commits goes in reverse order"], "outcome": [{"signed": ["pr 7 passes last"]}]}
    ]));
    assert!(found.iter().any(|one| {
        one.text
            .starts_with("on the variation of example unsigned ")
    }));
}

#[test]
fn an_example_whose_when_adds_a_field_to_the_object_acknowledges_a_copied_field() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {
            "set": {"subject": "pr", "checks": {"same": "settings equals $params.settings"}}
        },
        "tests": {
            "params": {"settings": {"mode": 1}},
            "inputs": {"one": {"pull_requests": [{"number": 7, "settings": {"mode": 1}}]}},
            "examples": [
                {"name": "same", "input": "one", "outcome": [{"set": ["pr 7 passes same"]}]},
                {"name": "more", "input": "one", "when": "pull_requests[0].settings.level appears as 2", "outcome": [{"set": ["pr 7 fails same"]}]}
            ]
        }
    });
    let (examples, reports) = every_report(&policy, Vary::Read);
    let found = findings(&policy, &examples, Vary::Read, &reports);
    assert!(
        !found
            .iter()
            .any(|one| one.text.starts_with("on input one,")),
        "{found:?}"
    );
}

#[test]
fn an_example_on_another_input_does_not_acknowledge() {
    let found = found_with(with_two(json!(
        {"name": "three", "input": {"pull_requests": [{"number": 7, "approvers": ["ann", "eve"]}]}, "when": "pull_requests[0].approvers gets the value cat", "outcome": [{"approved": ["pr 7 fails two"]}]}
    )));
    assert!(
        found
            .iter()
            .any(|one| one.text.starts_with("on input two_approvers,"))
    );
}

#[test]
fn an_example_whose_own_reversal_is_at_the_place_acknowledges_an_order_finding_on_its_own_variation()
 {
    let found = signed(json!([
        {"name": "e1", "input": "two_commits", "for": "every pull_requests as pr, last of pr.commits as c", "when": "c.verified becomes false", "outcome": [{"signed": ["pr 7 fails last"]}]},
        {"name": "e2", "input": "two_commits", "for": "every pull_requests as pr, last of pr.commits as c", "when": ["c.verified becomes false", "pr.commits goes in reverse order"], "outcome": [{"signed": ["pr 7 passes last"]}]}
    ]));
    assert_eq!(found, Vec::<Finding>::new());
}

#[test]
fn an_example_whose_own_gets_is_on_the_list_acknowledges_a_copied_item_on_its_own_variation() {
    let mut policy = approvals(json!([
        {"name": "dan", "input": "two_approvers", "for": "every pull_requests as pr", "when": "pr.approvers gets \"dan\"", "outcome": [{"approved": ["pr 7 passes two"]}]}
    ]));
    policy["requirements"]["approved"]["checks"]["two"] = json!("count of approvers is 3");
    let (examples, reports) = every_report(&policy, Vary::Read);
    assert_eq!(
        findings(&policy, &examples, Vary::Read, &reports),
        Vec::<Finding>::new()
    );
}

#[test]
fn an_example_whose_own_appears_as_is_on_the_object_acknowledges_a_copied_field_on_its_own_variation()
 {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {
            "set": {"subject": "pr", "checks": {"same": "settings equals $params.settings"}}
        },
        "tests": {
            "params": {"settings": {"mode": 1, "level": 2}},
            "inputs": {"one": {"pull_requests": [{"number": 7, "settings": {"mode": 1}}]}},
            "examples": [
                {"name": "more", "input": "one", "for": "every pull_requests as pr", "when": "pr.settings.level appears as 2", "outcome": [{"set": ["pr 7 passes same"]}]}
            ]
        }
    });
    let (examples, reports) = every_report(&policy, Vary::Read);
    assert_eq!(
        findings(&policy, &examples, Vary::Read, &reports),
        Vec::<Finding>::new()
    );
}

#[test]
fn an_example_whose_own_reversal_is_on_another_list_does_not_acknowledge_an_order_finding_on_its_own_variation()
 {
    let found = signed(json!([
        {"name": "e2", "input": {"pull_requests": [{"number": 7, "commits": [{"sha": "a", "verified": true}, {"sha": "b", "verified": true}]}, {"number": 8, "commits": [{"sha": "c", "verified": true}, {"sha": "d", "verified": true}]}]}, "for": "every pull_requests as pr, last of pr.commits as c", "when": ["c.verified becomes false", "pull_requests goes in reverse order"], "outcome": [{"signed": ["pr 7 fails last", "pr 8 fails last"]}]}
    ]));
    assert!(
        found
            .iter()
            .any(|one| one.text.starts_with("on the variation of example e2 ")),
        "{found:?}"
    );
}

fn signed_with_other(examples: Value) -> Vec<String> {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"pr": {"from": "pull_requests", "identified_by": "number"}},
        "requirements": {
            "signed": {"subject": "pr", "checks": {"last": {"for": "last of commits as c", "assert": "c.verified is true"}}},
            "other": {"subject": "pr", "checks": {"has": "number is 7"}}
        },
        "tests": {
            "inputs": {"two_commits": {"pull_requests": [{"number": 7, "commits": [{"sha": "a", "verified": true}, {"sha": "b", "verified": true}]}]}},
            "examples": examples
        }
    });
    let (examples, reports) = every_report(&policy, Vary::Read);
    findings(&policy, &examples, Vary::Read, &reports)
        .into_iter()
        .map(|one| one.text)
        .collect()
}

const FOR_LAST: &str = "every pull_requests as pr, last of pr.commits as c";

fn unsigned_example() -> Value {
    json!({"name": "e1", "input": "two_commits", "for": FOR_LAST, "when": "c.verified becomes false", "outcome": [{"signed": ["pr 7 fails last"]}]})
}

fn turned_example(name: &str, outcome: Value, for_line: &str) -> Value {
    json!({"name": name, "input": "two_commits", "for": for_line, "when": ["c.verified becomes false", "pr.commits goes in reverse order"], "outcome": outcome})
}

#[test]
fn an_example_with_equal_lines_and_another_outcome_acknowledges_a_finding_on_the_others_variation()
{
    let without = signed_with_other(json!([
        unsigned_example(),
        turned_example("e2", json!([{"other": ["pr 7 passes has"]}]), FOR_LAST)
    ]));
    assert!(
        without
            .iter()
            .any(|text| text.starts_with("on the variation of example e2 ")),
        "{without:?}"
    );
    let with = signed_with_other(json!([
        unsigned_example(),
        turned_example("e2", json!([{"other": ["pr 7 passes has"]}]), FOR_LAST),
        turned_example("e3", json!([{"signed": ["pr 7 passes last"]}]), FOR_LAST)
    ]));
    assert!(
        !with
            .iter()
            .any(|text| text.starts_with("on the variation of example e2 ")),
        "{with:?}"
    );
}

#[test]
fn an_example_with_equal_lines_whose_outcome_does_not_cover_the_row_does_not_acknowledge() {
    let found = signed_with_other(json!([
        unsigned_example(),
        turned_example("e2", json!([{"other": ["pr 7 passes has"]}]), FOR_LAST),
        turned_example("e3", json!([{"other": ["pr 7 passes has"]}]), FOR_LAST)
    ]));
    assert!(
        found
            .iter()
            .any(|text| text.starts_with("on the variation of example e2 ")),
        "{found:?}"
    );
}

#[test]
fn an_example_with_equal_lines_and_another_for_line_does_not_acknowledge() {
    let found = signed_with_other(json!([
        unsigned_example(),
        turned_example("e2", json!([{"other": ["pr 7 passes has"]}]), FOR_LAST),
        turned_example(
            "e3",
            json!([{"signed": ["pr 7 fails last"]}]),
            "every pull_requests as pr, first of pr.commits as c"
        )
    ]));
    assert!(
        found
            .iter()
            .any(|text| text.starts_with("on the variation of example e2 ")),
        "{found:?}"
    );
}
