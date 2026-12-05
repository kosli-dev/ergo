use super::*;
use crate::ops::{equals::Equals, present::Present};
use std::collections::BTreeMap;

fn key(text: &str) -> Step {
    Step::Key(text.to_string())
}

fn at(start: Start, steps: &[&str]) -> Path {
    Path {
        start,
        steps: steps.iter().map(|s| key(s)).collect(),
    }
}

fn ctx<'a>(subject: &'a Value, input: &'a Value, params: Option<&'a Value>) -> Ctx<'a> {
    Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: subject,
            location: Location::input_root().key("s"),
        },
        input,
        params,
        aliases: BTreeMap::new(),
    }
}

fn walked(subject: Value, steps: &[&str], options: Options) -> (Vec<Value>, Vec<Value>, String) {
    let input = json!({});
    let context = ctx(&subject, &input, None);
    let result = walk(&at(Start::Subject, steps), &context, options);
    (
        result.items.iter().map(WalkItem::shown).collect(),
        result.failures.iter().map(Failure::to_json).collect(),
        result.name,
    )
}

fn every(steps: &[&str], whose: Vec<Check>, check: Check, if_any: bool) -> Walk {
    Walk {
        quantifier: Quantifier::Every,
        path: at(Start::Subject, steps),
        distinct: false,
        whose,
        if_any,
        check: Box::new(check),
        for_aliases: Vec::new(),
        field: None,
    }
}

fn equals(value: Value) -> Check {
    Check::Equals(Equals {
        path: at(Start::Subject, &[]),
        value,
    })
}

fn present(missing: bool) -> Check {
    Check::Present(Present {
        path: at(Start::Subject, &[]),
        missing,
    })
}

fn row(walk: &Walk, subject: Value) -> Run {
    let input = json!({});
    let params = json!({});
    run(walk, &ctx(&subject, &input, Some(&params)))
}

fn member_list_state(subject: Value) -> Outcome {
    let input = json!({});
    let context = ctx(&subject, &input, None);
    let mut path = at(Start::Subject, &["xs", "ys"]);
    path.steps.push(Step::Members);
    list_state(&walk(&path, &context, Options::default()))
}

#[test]
fn a_member_walk_whose_every_end_stops_reads_the_list_as_its_worst_stop_in_any_order() {
    for (xs, wanted) in [
        (json!([{"ys": 3}]), Outcome::Unusable),
        (json!([{"ys": null}, {"ys": 3}]), Outcome::Unusable),
        (json!([{"ys": 3}, {"ys": null}]), Outcome::Unusable),
        (json!([{"ys": null}, {}]), Outcome::Absent),
        (json!([{}, {"ys": null}]), Outcome::Absent),
        (json!([{"ys": {}}, {"ys": null}]), Outcome::Found),
    ] {
        assert_eq!(member_list_state(json!({"xs": xs})), wanted, "{xs}");
    }
}

#[test]
fn a_walk_without_a_flawed_check_is_not_flawed_and_one_inside_an_any_of_is_asked_too() {
    let inner = every(&["ys"], vec![], equals(json!(1)), false);
    let wrapped = every(
        &["xs"],
        vec![Check::AnyOf(crate::ops::any_of::AnyOf {
            names: Vec::new(),
            texts: Vec::new(),
            options: vec![vec![Check::Walk(Box::new(inner))]],
        })],
        equals(json!(1)),
        false,
    );
    let subject = json!({"xs": [{"ys": [1]}]});
    let input = json!({});
    assert!(!wrapped.flawed(&ctx(&subject, &input, None)));
    assert!(!Check::Walk(Box::new(wrapped)).flawed(&ctx(&subject, &input, None)));
}

#[test]
fn the_last_list_is_walked_and_its_items_are_the_ends() {
    let (items, failures, name) = walked(
        json!({"xs": [{"a": 1}, {"a": 2}]}),
        &["xs", "a"],
        Options::default(),
    );
    assert_eq!(items, [json!(1), json!(2)]);
    assert!(failures.is_empty());
    assert_eq!(name, "xs[].a");
    let (items, _, name) = walked(json!({"xs": ["a", "b"]}), &["xs"], Options::default());
    assert_eq!(items, [json!("a"), json!("b")]);
    assert_eq!(name, "xs[]");
}

#[test]
fn every_list_along_the_path_is_walked_and_named_with_brackets() {
    let (items, _, name) = walked(
        json!({"ps": [{"cs": [{"s": 1}, {"s": 2}]}, {"cs": [{"s": 3}]}]}),
        &["ps", "cs", "s"],
        Options::default(),
    );
    assert_eq!(items, [json!(1), json!(2), json!(3)]);
    assert_eq!(name, "ps[].cs[].s");
}

#[test]
fn an_empty_list_fails_as_value_unless_if_any_or_a_tally_skips_it() {
    let subject = json!({"xs": []});
    let (_, failures, _) = walked(subject.clone(), &["xs", "a"], Options::default());
    assert_eq!(failures[0]["cause"], json!("value"));
    assert_eq!(failures[0]["path"], json!("xs"));
    assert_eq!(failures[0]["value"], json!([]));
    for options in [
        Options {
            if_any: true,
            empty_adds_nothing: false,
        },
        Options {
            if_any: false,
            empty_adds_nothing: true,
        },
    ] {
        let (items, failures, _) = walked(subject.clone(), &["xs", "a"], options);
        assert!(items.is_empty() && failures.is_empty());
    }
}

#[test]
fn a_list_that_is_missing_null_or_not_a_list_fails_where_another_is_walked() {
    let (items, failures, _) = walked(
        json!({"ps": [{"cs": [{"s": 1}]}, {}, {"cs": null}, {"cs": "none"}]}),
        &["ps", "cs", "s"],
        Options::default(),
    );
    assert_eq!(items, [json!(1)]);
    let causes: Vec<&Value> = failures.iter().map(|f| &f["cause"]).collect();
    assert_eq!(
        causes,
        [&json!("absent"), &json!("null"), &json!("unusable")]
    );
    assert_eq!(failures[0]["path"], json!("ps[1].cs"));
    assert_eq!(failures[0]["locations"], json!(["/s/ps/1"]));
    assert_eq!(failures[1]["locations"], json!(["/s/ps/2/cs"]));
    assert_eq!(failures[2]["value"], json!("none"));
}

#[test]
fn a_path_with_no_list_fails_once_where_it_stops_and_walks_nothing() {
    let (items, failures, name) = walked(json!({"x": {"y": 1}}), &["x", "y"], Options::default());
    assert!(items.is_empty());
    assert_eq!(name, "x.y");
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0]["path"], json!("x.y"));
    assert_eq!(failures[0]["cause"], json!("unusable"));
    assert_eq!(failures[0]["value"], json!(1));
    let (_, failures, _) = walked(json!({"x": null}), &["x", "y"], Options::default());
    assert_eq!(failures[0]["cause"], json!("null"));
    assert_eq!(failures[0]["path"], json!("x"));
    let (_, failures, _) = walked(json!({}), &["x", "y"], Options::default());
    assert_eq!(failures[0]["cause"], json!("absent"));
}

#[test]
fn a_position_is_read_and_never_walked() {
    let input = json!({});
    let subject = json!({"xs": [[1, 2], [3]]});
    let context = ctx(&subject, &input, None);
    let path = Path {
        start: Start::Subject,
        steps: vec![key("xs"), Step::Index(0)],
    };
    let result = walk(&path, &context, Options::default());
    let shown: Vec<Value> = result.items.iter().map(WalkItem::shown).collect();
    assert_eq!(shown, [json!(1), json!(2)]);
    assert_eq!(result.name, "xs[0][]");
    assert_eq!(
        result.items[0].item_segs,
        [Seg::Key("xs".into()), Seg::Index(0), Seg::Index(0)]
    );
}

#[test]
fn failures_are_in_path_order_with_positions_by_number() {
    let mut list = Vec::new();
    for at in 0..12 {
        list.push(if at == 2 || at == 10 {
            json!({"cs": null})
        } else {
            json!({"cs": [{"s": 1}]})
        });
    }
    let (_, failures, _) = walked(json!({"ps": list}), &["ps", "cs", "s"], Options::default());
    assert_eq!(failures[0]["path"], json!("ps[2].cs"));
    assert_eq!(failures[1]["path"], json!("ps[10].cs"));
}

#[test]
fn an_unreadable_ref_step_walks_nothing_and_says_why() {
    let input = json!({});
    let subject = json!({"xs": [1]});
    let context = ctx(&subject, &input, None);
    let path = Path {
        start: Start::Subject,
        steps: vec![key("xs"), Step::Ref(Box::new(at(Start::Params, &["k"])))],
    };
    let result = walk(&path, &context, Options::default());
    assert_eq!(result.unreadable, Some(Outcome::Absent));
    assert!(result.items.is_empty());
    assert_eq!(result.name, "xs named by $params.k");
}

#[test]
fn every_passes_when_each_item_passes_and_lists_nothing() {
    let walk = every(&["xs", "ok"], vec![], equals(json!(true)), false);
    let out = row(&walk, json!({"xs": [{"ok": true}, {"ok": true}]}));
    assert!(out.verdict.passed());
    assert!(out.failed_items.is_empty());
    assert_eq!(
        out.verdict.inputs[0].to_json(),
        json!({"name": "xs[].ok", "value": [true, true], "locations": ["/s/xs/0/ok", "/s/xs/1/ok"]})
    );
}

#[test]
fn every_fails_with_value_and_lists_each_item_that_failed_in_path_order() {
    let walk = every(&["xs", "ok"], vec![], equals(json!(true)), false);
    let out = row(
        &walk,
        json!({"xs": [{"ok": false}, {"ok": true}, {"ok": false}]}),
    );
    assert_eq!(out.verdict.cause, Cause::Value);
    assert_eq!(
        out.failed_items,
        [
            json!({"path": "xs[0].ok", "item": "item 1 of xs", "cause": "value", "value": false, "locations": ["/s/xs/0/ok"]}),
            json!({"path": "xs[2].ok", "item": "item 3 of xs", "cause": "value", "value": false, "locations": ["/s/xs/2/ok"]}),
        ]
    );
}

#[test]
fn a_value_missing_at_the_end_fails_the_item_as_absent_and_shows_null() {
    let walk = every(&["xs", "ok"], vec![], equals(json!(true)), false);
    let out = row(&walk, json!({"xs": [{"ok": true}, {}]}));
    assert_eq!(out.verdict.cause, Cause::Absent);
    assert_eq!(out.verdict.inputs[0].value, json!([true, null]));
    assert_eq!(out.failed_items[0]["value"], Value::Null);
    assert_eq!(out.failed_items[0]["locations"], json!(["/s/xs/1"]));
}

#[test]
fn every_over_no_items_fails_as_value_unless_if_any() {
    let strict = every(&["xs", "ok"], vec![], equals(json!(true)), false);
    let lenient = every(&["xs", "ok"], vec![], equals(json!(true)), true);
    let subject = json!({"xs": []});
    assert_eq!(row(&strict, subject.clone()).verdict.cause, Cause::Value);
    let out = row(&lenient, subject);
    assert!(out.verdict.passed());
    assert!(out.failed_items.is_empty());
}

#[test]
fn an_item_that_is_not_an_object_misses_as_not_an_object_when_the_path_goes_on_into_it() {
    let input = json!({});
    let subject = json!({"xs": ["str", null, {"y": 1}, {"y": "s"}]});
    let context = ctx(&subject, &input, None);
    let result = walk(
        &at(Start::Subject, &["xs", "y"]),
        &context,
        Options::default(),
    );
    let misses: Vec<Option<Cause>> = result
        .items
        .iter()
        .map(|item| item.end.is_none().then_some(item.miss))
        .collect();
    assert_eq!(
        misses,
        [
            Some(Cause::NotAnObject),
            Some(Cause::NotAnObject),
            None,
            None
        ]
    );
    let ends = walk(&at(Start::Subject, &["xs"]), &context, Options::default());
    assert!(ends.items.iter().all(|item| item.end.is_some()));
}

#[test]
fn every_and_some_fail_an_item_that_is_not_an_object_as_not_an_object() {
    let subject = json!({"xs": ["str", {"y": 1}]});
    let walk = every(&["xs", "y"], vec![], equals(json!(1)), false);
    let out = row(&walk, subject.clone());
    assert_eq!(out.verdict.cause, Cause::NotAnObject);
    assert_eq!(out.failed_items[0]["cause"], json!("not_an_object"));
    assert_eq!(out.failed_items[0]["item"], json!("item 1 of xs"));
    let mut some = walk.clone();
    some.quantifier = Quantifier::Some;
    assert!(row(&some, subject).verdict.passed());
}

#[test]
fn every_fails_with_the_worst_cause_of_what_failed() {
    let walk = every(&["xs", "ok"], vec![], equals(json!(true)), false);
    let out = row(&walk, json!({"xs": [{"ok": false}, {}, {"ok": null}]}));
    assert_eq!(out.verdict.cause, Cause::Absent);
    let out = row(&walk, json!({"xs": [{"ok": false}, "s"]}));
    assert_eq!(out.verdict.cause, Cause::NotAnObject);
}

#[test]
fn some_passes_when_one_item_passes_and_fails_with_the_first_cause_otherwise() {
    let mut walk = every(&["xs", "ok"], vec![], equals(json!(true)), false);
    walk.quantifier = Quantifier::Some;
    let out = row(&walk, json!({"xs": [{"ok": false}, {"ok": true}]}));
    assert!(out.verdict.passed());
    assert!(out.failed_items.is_empty());
    let out = row(&walk, json!({"xs": [{"ok": false}, {}]}));
    assert_eq!(out.verdict.cause, Cause::Absent);
    assert_eq!(out.failed_items.len(), 2);
    let out = row(&walk, json!({"xs": []}));
    assert_eq!(out.verdict.cause, Cause::Value);
}

#[test]
fn whose_reads_the_value_the_path_ends_at_and_leaves_out_an_item_that_fails_it() {
    let whose = Check::Equals(Equals {
        path: at(Start::Subject, &["k"]),
        value: json!("a"),
    });
    let walk = every(&["xs", "ok"], vec![whose], present(false), false);
    let subject = json!({"xs": [{"ok": {"k": "a"}}, {"k": "a", "ok": {"k": "b"}}]});
    let out = row(&walk, subject);
    assert!(out.verdict.passed());
    assert_eq!(out.verdict.inputs[0].value, json!([{"k": "a"}, {"k": "b"}]));
    let none = row(&walk, json!({"xs": [{"k": "a", "ok": {"k": "b"}}]}));
    assert_eq!(none.verdict.cause, Cause::Value);
    assert!(none.failed_items.is_empty());
}

#[test]
fn an_item_whose_cannot_decide_fails_the_check_with_its_cause_and_is_listed_by_the_whose_field_under_the_focus()
 {
    let whose = Check::Equals(Equals {
        path: at(Start::Subject, &["k"]),
        value: json!("a"),
    });
    let walk = every(&["xs", "ok"], vec![whose.clone()], present(false), false);
    let subject = json!({"xs": [{"ok": {"k": "a"}}, {"k": "a", "ok": {}}]});
    let out = row(&walk, subject.clone());
    assert_eq!(out.verdict.cause, Cause::Absent);
    assert_eq!(
        out.failed_items,
        [
            json!({"path": "xs[1].ok.k", "item": "item 2 of xs", "cause": "absent", "value": null, "locations": ["/s/xs/1/ok"]})
        ]
    );
    let mut some = walk.clone();
    some.quantifier = Quantifier::Some;
    assert!(row(&some, subject).verdict.passed());
}

#[test]
fn a_present_whose_that_finds_its_field_missing_leaves_the_item_out_and_does_not_undecide_it() {
    let whose = Check::Present(Present {
        path: at(Start::Subject, &["note"]),
        missing: false,
    });
    let walk = every(&["xs", "ok"], vec![whose], present(false), false);
    let out = row(
        &walk,
        json!({"xs": [{"ok": {"note": 1}}, {"note": 1, "ok": {}}]}),
    );
    assert!(out.verdict.passed());
}

#[test]
fn a_subject_that_is_not_an_object_fails_a_walk_that_starts_at_it_with_nothing_read() {
    let walk = every(&["xs", "ok"], vec![], equals(json!(true)), false);
    let out = row(&walk, json!("s"));
    assert_eq!(out.verdict.cause, Cause::NotAnObject);
    assert!(out.verdict.inputs.is_empty());
    assert!(out.failed_items.is_empty());
    let on_it = every(&[], vec![], equals(json!(1)), false);
    let out = row(&on_it, json!([1, 2]));
    assert_eq!(out.verdict.cause, Cause::Value);
    assert_eq!(out.verdict.inputs[0].name, "the subject[]");
}

#[test]
fn a_ref_step_that_cannot_be_read_fails_with_its_cause_and_shows_an_empty_list() {
    let mut walk = every(&["xs"], vec![], equals(json!(1)), false);
    walk.path
        .steps
        .push(Step::Ref(Box::new(at(Start::Params, &["k"]))));
    let out = row(&walk, json!({"xs": [1]}));
    assert_eq!(out.verdict.cause, Cause::Absent);
    assert!(out.failed_items.is_empty());
    assert_eq!(
        out.verdict.inputs[0].to_json(),
        json!({"name": "xs named by $params.k", "value": [], "locations": []})
    );
}

#[test]
fn a_path_read_from_outside_the_item_is_listed_once_and_params_are_not() {
    let input = json!({"staff": ["ann"]});
    let subject = json!({"xs": [{"n": "ann"}]});
    let params = json!({});
    let context = ctx(&subject, &input, Some(&params));
    let outside = Check::Compare(crate::ops::compare::Compare {
        left: crate::ops::compare::Side::Path(at(Start::Subject, &[])),
        right: crate::ops::compare::Side::Path(at(Start::Input, &["staff"])),
        cmp: crate::ops::compare::Cmp::Eq,
        within: None,
        ignoring: None,
    });
    let walk = every(&["xs", "n"], vec![], outside, false);
    let out = run(&walk, &context);
    let names: Vec<&str> = out.verdict.inputs.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["$input.staff", "xs[].n"]);
}

#[test]
fn the_inputs_of_a_walk_are_sorted_by_name_so_a_parent_that_sorts_first_comes_first() {
    let input = json!({"a": 1});
    let subject = json!({"xs": [{"n": 1}]});
    let params = json!({});
    let context = ctx(&subject, &input, Some(&params));
    let outside = Check::Compare(crate::ops::compare::Compare {
        left: crate::ops::compare::Side::Path(at(Start::Subject, &[])),
        right: crate::ops::compare::Side::Path(at(Start::Input, &["a"])),
        cmp: crate::ops::compare::Cmp::Eq,
        within: None,
        ignoring: None,
    });
    let walk = every(&["xs", "n"], vec![], outside, false);
    let out = run(&walk, &context);
    let names: Vec<&str> = out.verdict.inputs.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["$input.a", "xs[].n"]);
}

#[test]
fn present_inside_a_walk_reads_the_rest_of_the_path_on_each_item() {
    let walk = every(&["xs", "ok"], vec![], present(false), false);
    let out = row(&walk, json!({"xs": [{"ok": 1}, {}]}));
    assert_eq!(out.verdict.cause, Cause::Value);
    assert_eq!(out.failed_items.len(), 1);
    assert_eq!(out.failed_items[0]["path"], json!("xs[1].ok"));
}

#[test]
fn a_walk_through_a_part_names_its_entry_with_the_part_and_tags_it() {
    let subject = json!({"d": {"items": [{"x": 1}]}});
    let input = json!({});
    let context = ctx(&subject, &input, None);
    let start = Start::Part(Box::new(path::PartStart {
        name: "lst".into(),
        base: Start::Subject,
        steps: vec![key("d"), key("items")],
        id: None,
    }));
    let path = Path {
        start,
        steps: vec![key("x")],
    };
    let walk = Walk {
        quantifier: Quantifier::Every,
        path,
        distinct: false,
        whose: vec![],
        if_any: false,
        check: Box::new(equals(json!(2))),
        for_aliases: Vec::new(),
        field: None,
    };
    let out = run(&walk, &context);
    assert_eq!(
        out.verdict.inputs[0].to_json(),
        json!({"name": "lst[].x", "value": [1], "locations": ["/s/d/items/0/x"], "part": {"name": "lst", "id": null}})
    );
    assert_eq!(out.failed_items[0]["path"], json!("lst[0].x"));
}

#[test]
fn a_walk_through_a_list_inside_a_part_is_named_with_the_full_path() {
    let subject = json!({"prs": [{"rs": [{"s": "ok"}]}]});
    let input = json!({});
    let context = ctx(&subject, &input, None);
    let start = Start::Part(Box::new(path::PartStart {
        name: "rs".into(),
        base: Start::Subject,
        steps: vec![key("prs"), key("rs")],
        id: None,
    }));
    let walk = Walk {
        quantifier: Quantifier::Every,
        path: Path {
            start,
            steps: vec![key("s")],
        },
        distinct: false,
        whose: vec![],
        if_any: false,
        check: Box::new(equals(json!("bad"))),
        for_aliases: Vec::new(),
        field: None,
    };
    let out = run(&walk, &context);
    assert_eq!(out.verdict.inputs[0].name, "prs[].rs[].s");
    assert_eq!(out.failed_items[0]["path"], json!("prs[0].rs[0].s"));
}

fn lowered(sentence: &str) -> Check {
    let tree = ergo_policy_sentences::parse_check(sentence).unwrap();
    crate::lower::lower_assertion(&tree.assertions[0], &crate::lower::Scope::new()).unwrap()
}

fn own_said(
    sentence: &str,
    items: Value,
    params: Value,
    input: Value,
) -> Vec<Option<(Cause, String)>> {
    let Check::Walk(walk_check) = lowered(sentence) else {
        panic!("{sentence} is not every or some");
    };
    let subject = json!({"items": items});
    let context = ctx(&subject, &input, Some(&params));
    let outer = outer(&context);
    let walked = walk(&walk_check.path, &outer, Options::default());
    walked
        .items
        .iter()
        .map(|item| {
            item_own(&walk_check.whose[0], item, &walked, &outer).map(|said| {
                (
                    said.cause,
                    crate::ops::clause::text(std::slice::from_ref(&said)),
                )
            })
        })
        .collect()
}

#[test]
fn an_item_says_the_value_before_a_key_it_cant_read_and_not_the_key() {
    assert_eq!(
        own_said(
            "every items.v that is m named by $params.k is 1",
            json!([{"v": {}}, {"v": {"m": null}}]),
            json!({}),
            json!({}),
        ),
        [
            Some((
                Cause::Absent,
                "item 1 of items: v: m is missing".to_string()
            )),
            Some((Cause::Null, "item 2 of items: v: m is null".to_string())),
        ]
    );
}

#[test]
fn an_item_whose_focus_isnt_an_object_says_so_whatever_the_key() {
    for params in [json!({}), json!({"k": null}), json!({"k": 3})] {
        assert_eq!(
            own_said(
                "every items.v that is m named by $params.k is 1",
                json!([{"v": "s"}, {"v": null}]),
                params.clone(),
                json!({}),
            ),
            [
                Some((
                    Cause::NotAnObject,
                    "item 1 of items: v is \"s\", which isn't an object".to_string()
                )),
                Some((
                    Cause::NotAnObject,
                    "item 2 of items: v is null, which isn't an object".to_string()
                )),
            ],
            "{params}"
        );
    }
}

#[test]
fn an_item_whose_value_before_the_key_is_an_object_says_nothing() {
    assert_eq!(
        own_said(
            "every items.v that is m named by $params.k is 1",
            json!([{"v": {"m": {}}}]),
            json!({}),
            json!({}),
        ),
        [None]
    );
}

#[test]
fn an_item_says_each_of_its_own_reads_beside_a_key_it_cant_read() {
    assert_eq!(
        own_said(
            "every items whose zz is m named by $params.k exists",
            json!([{"v": 1}]),
            json!({"k": 3}),
            json!({}),
        ),
        [Some((
            Cause::Absent,
            "item 1 of items: zz is missing, and m is missing".to_string()
        ))]
    );
}

#[test]
fn an_item_says_its_own_key_when_the_root_before_it_cant_be_read() {
    assert_eq!(
        own_said(
            "every items whose tags contains $input.m named by key exists",
            json!([{"tags": ["x"]}, {"key": 3, "tags": ["x"]}]),
            json!({}),
            json!({"m": null}),
        ),
        [
            Some((Cause::Absent, "item 1 of items: key is missing".to_string())),
            Some((
                Cause::Unusable,
                "item 2 of items: key is 3, which isn't text".to_string()
            )),
        ]
    );
}

#[test]
fn an_item_says_its_own_value_beside_a_compare_root_it_cant_use() {
    assert_eq!(
        own_said(
            "every items whose v is at least $params.min exists",
            json!([{}, {"v": 1}, {"v": "x"}]),
            json!({"min": "s"}),
            json!({}),
        ),
        [
            Some((Cause::Absent, "item 1 of items: v is missing".to_string())),
            None,
            Some((
                Cause::Unusable,
                "item 3 of items: v is \"x\", which isn't a number".to_string()
            )),
        ]
    );
}

#[test]
fn an_item_says_its_own_value_beside_a_count_of_a_root_it_cant_read() {
    assert_eq!(
        own_said(
            "every items whose n is count of $params.os.name exists",
            json!([{"n": 1}, {}, {"n": null}]),
            json!({"os": [{"name": "bob"}, {}]}),
            json!({}),
        ),
        [
            None,
            Some((Cause::Absent, "item 2 of items: n is missing".to_string())),
            Some((Cause::Null, "item 3 of items: n is null".to_string())),
        ]
    );
}

fn judged(sentence: &str, items: Value, params: Value) -> Vec<Option<(Cause, String)>> {
    let Check::Walk(walk_check) = lowered(sentence) else {
        panic!("{sentence} is not every or some");
    };
    let subject = json!({"items": items});
    let input = json!({});
    let context = ctx(&subject, &input, Some(&params));
    let outer = outer(&context);
    let walked = walk(&walk_check.path, &outer, Options::default());
    judge(&walk_check, &walked, &outer, false)
        .into_iter()
        .map(|said| {
            said.failure
                .map(|(failure, _)| (failure.cause, failure.msg))
        })
        .collect()
}

#[test]
fn item_own_is_what_the_item_says_with_a_readable_key_minus_the_key() {
    let sentence = "every items.v that is m named by $params.k is 1";
    let items = json!([{"v": "s"}, {"v": {}}, {"v": {"m": null}}]);
    let readable = judged(sentence, items.clone(), json!({"k": "a"}));
    assert_eq!(
        own_said(sentence, items.clone(), json!({"k": "a"}), json!({})),
        readable
    );
    let cut: Vec<Option<(Cause, String)>> = readable
        .into_iter()
        .map(|said| said.map(|(cause, text)| (cause, text.replace(" named by $params.k", ""))))
        .collect();
    for params in [json!({}), json!({"k": null}), json!({"k": 3})] {
        assert_eq!(
            own_said(sentence, items.clone(), params.clone(), json!({})),
            cut,
            "{params}"
        );
    }
}

#[test]
fn item_own_is_what_any_check_says_when_it_reads_no_root() {
    let sentence = "every items whose tags contains \"x\" exists";
    let items = json!([{}, {"tags": "x"}, {"tags": ["y"]}]);
    assert_eq!(
        own_said(sentence, items.clone(), json!({}), json!({})),
        judged(sentence, items, json!({}))
    );
}

#[test]
fn item_own_is_what_any_check_says_when_its_roots_can_be_read() {
    let sentence = "every items whose tags contains $params.m named by key exists";
    let items = json!([{"key": "a"}, {"tags": ["x"]}, {"key": "a", "tags": ["x"]}]);
    let params = json!({"m": {"a": "x"}});
    assert_eq!(
        own_said(sentence, items.clone(), params.clone(), json!({})),
        judged(sentence, items, params)
    );
}

#[test]
fn an_item_says_its_own_list_beside_a_root_before_its_key_it_cant_read() {
    let sentence = "every items whose tags contains $params.m named by key exists";
    let items = json!([{"key": "a"}, {"key": "a", "tags": "x"}]);
    let readable = judged(sentence, items.clone(), json!({"m": {"a": ["x"]}}));
    assert_eq!(
        readable,
        [
            Some((
                Cause::Absent,
                "item 1 of items: tags is missing".to_string()
            )),
            Some((
                Cause::Unusable,
                "item 2 of items: tags is \"x\", which isn't a list".to_string()
            )),
        ]
    );
    assert_eq!(
        own_said(sentence, items, json!({"m": null}), json!({})),
        readable
    );
}

#[test]
fn an_item_whose_list_mixes_kinds_beside_a_root_it_cant_read_names_no_kind_it_cant_know() {
    assert_eq!(
        own_said(
            "every items whose tags contains $params.m named by key exists",
            json!([{"key": "a", "tags": ["x", 1]}]),
            json!({"m": null}),
            json!({}),
        ),
        [None]
    );
}

#[test]
fn an_item_says_its_own_value_beside_a_list_root_before_its_key_it_cant_read() {
    let sentence = "every items whose v is in $params.m named by key exists";
    let items = json!([{"key": "a"}, {"key": "a", "v": null}]);
    let readable = judged(sentence, items.clone(), json!({"m": {"a": ["x"]}}));
    assert_eq!(
        readable,
        [
            Some((Cause::Absent, "item 1 of items: v is missing".to_string())),
            Some((Cause::Null, "item 2 of items: v is null".to_string())),
        ]
    );
    assert_eq!(
        own_said(sentence, items, json!({"m": null}), json!({})),
        readable
    );
}

#[test]
fn an_item_says_its_own_text_beside_a_pattern_root_before_its_key_it_cant_read() {
    let sentence = "every items whose v matches $params.m named by key exists";
    let items = json!([{"key": "a", "v": 4}, {"key": "a", "v": "y"}]);
    let readable = judged(sentence, items.clone(), json!({"m": {"a": ["x"]}}));
    assert_eq!(
        readable[0],
        Some((
            Cause::Unusable,
            "item 1 of items: v is 4, which isn't text".to_string()
        ))
    );
    assert_eq!(
        own_said(sentence, items, json!({"m": null}), json!({})),
        [readable[0].clone(), None]
    );
}

#[test]
fn an_item_leaves_out_a_key_from_an_input_that_is_a_list() {
    assert_eq!(
        own_said(
            "every items whose v equals m named by $input.k exists",
            json!([{"v": "a", "m": {"x": "a"}}, {"m": {"x": "a"}}]),
            json!({}),
            json!([{"k": "x"}]),
        ),
        [
            None,
            Some((Cause::Absent, "item 2 of items: v is missing".to_string()))
        ]
    );
}

#[test]
fn an_item_that_isnt_an_object_says_so_beside_a_root_from_the_subject_it_cant_read() {
    let tree = ergo_policy_sentences::parse_check(
        "every items whose tags contains pr.m named by key exists",
    )
    .unwrap();
    let scope = crate::lower::Scope::new().with_subject("pr");
    let Check::Walk(walk_check) =
        crate::lower::lower_assertion(&tree.assertions[0], &scope).unwrap()
    else {
        panic!("not a walk");
    };
    let subject = json!({"m": null, "items": [null]});
    let input = json!({});
    let params = json!({});
    let context = ctx(&subject, &input, Some(&params));
    let outer = outer(&context);
    let walked = walk(&walk_check.path, &outer, Options::default());
    let said: Vec<Option<String>> = walked
        .items
        .iter()
        .map(|item| {
            item_own(&walk_check.whose[0], item, &walked, &outer)
                .map(|said| crate::ops::clause::text(std::slice::from_ref(&said)))
        })
        .collect();
    assert_eq!(
        said,
        [Some(
            "item 1 of items is null, which isn't an object".to_string()
        )]
    );
}

#[test]
fn an_item_leaves_out_a_key_from_the_subject_it_cant_read() {
    let tree =
        ergo_policy_sentences::parse_check("every items whose v equals m named by pr.k exists")
            .unwrap();
    let scope = crate::lower::Scope::new().with_subject("pr");
    let Check::Walk(walk_check) =
        crate::lower::lower_assertion(&tree.assertions[0], &scope).unwrap()
    else {
        panic!("not a walk");
    };
    let subject = json!({"items": [{"v": 1, "m": {"z": 1}}, {"m": {"z": 1}}]});
    let input = json!({});
    let params = json!({});
    let context = ctx(&subject, &input, Some(&params));
    let outer = outer(&context);
    let walked = walk(&walk_check.path, &outer, Options::default());
    let said: Vec<Option<String>> = walked
        .items
        .iter()
        .map(|item| {
            item_own(&walk_check.whose[0], item, &walked, &outer)
                .map(|said| crate::ops::clause::text(std::slice::from_ref(&said)))
        })
        .collect();
    assert_eq!(
        said,
        [None, Some("item 2 of items: v is missing".to_string())]
    );
}

#[test]
fn an_item_whose_focus_cant_be_read_says_so_whatever_the_key() {
    let sentence = "every items.v that is m named by $params.k is 1";
    let items = json!([{}, {"w": 1}]);
    let readable = judged(sentence, items.clone(), json!({"k": "a"}));
    assert_eq!(
        readable,
        [
            Some((Cause::Absent, "item 1 of items: v is missing".to_string())),
            Some((Cause::Absent, "item 2 of items: v is missing".to_string())),
        ]
    );
    for params in [json!({}), json!({"k": "a"}), json!({"k": 3})] {
        assert_eq!(
            own_said(sentence, items.clone(), params.clone(), json!({})),
            readable,
            "{params}"
        );
    }
}

#[test]
fn an_item_says_its_own_list_beside_a_root_on_the_left_of_is_in_it_cant_read() {
    let sentence = "every items whose $params.k is in tags exists";
    let items = json!(["a", {"tags": 1}, {}, {"tags": ["x"]}, {"tags": null}]);
    let readable = judged(sentence, items.clone(), json!({"k": "x"}));
    assert_eq!(
        readable,
        [
            Some((
                Cause::NotAnObject,
                "item 1 of items is \"a\", which isn't an object".to_string()
            )),
            Some((
                Cause::Unusable,
                "item 2 of items: tags is 1, which isn't a list".to_string()
            )),
            Some((
                Cause::Absent,
                "item 3 of items: tags is missing".to_string()
            )),
            None,
            Some((Cause::Null, "item 5 of items: tags is null".to_string())),
        ]
    );
    for params in [json!({}), json!({"k": null})] {
        assert_eq!(
            own_said(sentence, items.clone(), params.clone(), json!({})),
            readable,
            "{params}"
        );
    }
}

#[test]
fn an_item_says_its_own_list_of_mixed_kinds_beside_a_root_on_the_left_of_is_in_it_cant_read() {
    let sentence = "every items whose $params.k is in tags exists";
    let items = json!([{"tags": [1, "x"]}]);
    let readable = judged(sentence, items.clone(), json!({"k": "x"}));
    assert_eq!(
        readable,
        [Some((
            Cause::Unusable,
            "item 1 of items: tags is [1, \"x\"], which isn't a list of one kind of value"
                .to_string()
        ))]
    );
    for params in [json!({}), json!({"k": null})] {
        assert_eq!(
            own_said(sentence, items.clone(), params.clone(), json!({})),
            readable,
            "{params}"
        );
    }
}

#[test]
fn an_item_that_isnt_an_object_says_so_beside_a_root_on_the_left_of_contains_or_matches_it_cant_read()
 {
    for (sentence, readable_params) in [
        (
            "every items whose $params.l contains v exists",
            json!({"l": ["a"]}),
        ),
        (
            "every items whose $params.l matches v exists",
            json!({"l": "a"}),
        ),
    ] {
        let items = json!(["s", null]);
        let readable = judged(sentence, items.clone(), readable_params);
        assert_eq!(
            readable,
            [
                Some((
                    Cause::NotAnObject,
                    "item 1 of items is \"s\", which isn't an object".to_string()
                )),
                Some((
                    Cause::NotAnObject,
                    "item 2 of items is null, which isn't an object".to_string()
                )),
            ],
            "{sentence}"
        );
        for params in [json!({}), json!({"l": null})] {
            assert_eq!(
                own_said(sentence, items.clone(), params.clone(), json!({})),
                readable,
                "{sentence} {params}"
            );
        }
    }
}

fn own_beside_broken_roots(
    sentence: &str,
    items: &Value,
    readable: Value,
    broken: &[Value],
) -> Vec<Option<(Cause, String)>> {
    let said = judged(sentence, items.clone(), readable);
    for params in broken {
        assert_eq!(
            own_said(sentence, items.clone(), params.clone(), json!({})),
            said,
            "{sentence} {params}"
        );
    }
    said
}

fn absent_null_and(rest: &[(Cause, &str)]) -> Vec<Option<(Cause, String)>> {
    let mut said = vec![
        Some((Cause::Absent, "item 1 of items: v is missing".to_string())),
        Some((Cause::Null, "item 2 of items: v is null".to_string())),
    ];
    said.extend(rest.iter().enumerate().map(|(at, (cause, text))| {
        (!text.is_empty()).then(|| (*cause, format!("item {} of items: {text}", at + 3)))
    }));
    said
}

#[test]
fn an_item_says_its_own_time_beside_a_time_root_on_either_side_it_cant_read() {
    for sentence in [
        "every items whose v is before $params.t exists",
        "every items whose $params.t is on or after v exists",
    ] {
        assert_eq!(
            own_beside_broken_roots(
                sentence,
                &json!([{}, {"v": null}, {"v": true}, {"v": "2026-01-01T00:00:00Z"}]),
                json!({"t": "2026-01-01T00:00:00Z"}),
                &[json!({}), json!({"t": null}), json!({"t": true})],
            ),
            absent_null_and(&[
                (Cause::Unusable, "v is true, which isn't a time"),
                (Cause::Satisfied, ""),
            ]),
            "{sentence}"
        );
    }
}

#[test]
fn an_item_says_its_own_value_beside_a_root_on_the_left_of_contains_it_cant_read() {
    for (sentence, items, rest) in [
        (
            "every items whose $params.l contains v exists",
            json!([{}, {"v": null}, {"v": "b"}]),
            vec![(Cause::Satisfied, "")],
        ),
        (
            "every items whose $params.l does not contain v exists",
            json!([{}, {"v": null}, {"v": "a"}]),
            vec![(Cause::Satisfied, "")],
        ),
        (
            "every items whose $params.l contains v.w exists",
            json!([{"v": {}}, {"v": null}, {"v": "s"}, {"v": {"w": "b"}}]),
            vec![
                (Cause::Unusable, "v is \"s\", which isn't an object"),
                (Cause::Satisfied, ""),
            ],
        ),
    ] {
        let mut want = absent_null_and(&rest);
        if sentence.contains("v.w") {
            want[0] = Some((Cause::Absent, "item 1 of items: v.w is missing".to_string()));
        }
        assert_eq!(
            own_beside_broken_roots(
                sentence,
                &items,
                json!({"l": ["a"]}),
                &[json!({}), json!({"l": null})],
            ),
            want,
            "{sentence}"
        );
    }
}

#[test]
fn an_item_says_its_own_list_beside_a_root_on_the_left_of_contains_all_some_or_none_of_it_cant_read()
 {
    for sentence in [
        "every items whose $params.l contains all of v exists",
        "every items whose $params.l contains some of v exists",
        "every items whose $params.l contains none of v exists",
        "every items whose $params.l does not contain all of v exists",
    ] {
        assert_eq!(
            own_beside_broken_roots(
                sentence,
                &json!([{}, {"v": null}, {"v": "s"}, {"v": [1, "x"]}, {"v": []}, {"v": ["b"]}]),
                json!({"l": ["a"]}),
                &[json!({}), json!({"l": null})],
            ),
            absent_null_and(&[
                (Cause::Unusable, "v is \"s\", which isn't a list"),
                (
                    Cause::Unusable,
                    "v is [1, \"x\"], which isn't a list of one kind of value"
                ),
                (
                    Cause::Unusable,
                    "v is [], which isn't a list with at least one value"
                ),
                (Cause::Satisfied, ""),
            ]),
            "{sentence}"
        );
    }
}

#[test]
fn an_item_says_its_own_patterns_beside_a_root_on_the_left_of_matches_it_cant_read() {
    for sentence in [
        "every items whose $params.s matches v exists",
        "every items whose $params.s does not match v exists",
    ] {
        assert_eq!(
            own_beside_broken_roots(
                sentence,
                &json!([{}, {"v": null}, {"v": "s"}, {"v": [1]}, {"v": ["["]}, {"v": ["^b"]}]),
                json!({"s": "a"}),
                &[json!({}), json!({"s": null})],
            ),
            absent_null_and(&[
                (Cause::Unusable, "v is \"s\", which isn't a list"),
                (Cause::Unusable, "v is [1], which isn't a list of patterns"),
                (
                    Cause::Unusable,
                    "v is [\"[\"], which isn't a list of patterns"
                ),
                (Cause::Satisfied, ""),
            ]),
            "{sentence}"
        );
    }
}

#[test]
fn an_item_walks_its_own_list_reached_through_a_list_beside_a_root_on_the_left_it_cant_read() {
    for sentence in [
        "every items whose $params.r is in v.w exists",
        "every items whose $params.r is not in v.w exists",
        "every items whose $params.r contains all of v.w exists",
        "every items whose $params.r matches v.w exists",
    ] {
        for params in [json!({}), json!({"r": null})] {
            assert_eq!(
                own_said(
                    sentence,
                    json!([{"v": ["a", "b"]}, {"v": [{"w": "a"}]}]),
                    params.clone(),
                    json!({}),
                ),
                [
                    Some((
                        Cause::Unusable,
                        "item 1 of items: item 1 of v is \"a\", which isn't an object; item 2 of v is \"b\", which isn't an object".to_string()
                    )),
                    None,
                ],
                "{sentence} {params}"
            );
        }
    }
}

#[test]
fn an_item_says_the_value_before_its_own_list_beside_a_root_on_the_left_it_cant_read() {
    for sentence in [
        "every items whose $params.l contains all of v.w exists",
        "every items whose $params.l contains some of v.w exists",
        "every items whose $params.s matches v.w exists",
    ] {
        assert_eq!(
            own_beside_broken_roots(
                sentence,
                &json!([{"v": "s"}, {"v": {"w": ["a"]}}]),
                json!({"l": ["a"], "s": "a"}),
                &[json!({})],
            ),
            [
                Some((
                    Cause::Unusable,
                    "item 1 of items: v is \"s\", which isn't an object".to_string()
                )),
                None,
            ],
            "{sentence}"
        );
    }
}

#[test]
fn an_item_whose_focus_cant_take_its_key_says_so_beside_a_map_it_cant_read() {
    let isnt = |at: usize, text: &str| {
        Some((
            Cause::NotAnObject,
            format!("item {at} of items: {text}, which isn't an object"),
        ))
    };
    for (items, said) in [
        (
            json!([{"v": "a"}, {"v": 3}, {"v": null}]),
            vec![
                isnt(1, "v is \"a\""),
                isnt(2, "v is 3"),
                isnt(3, "v is null"),
            ],
        ),
        (json!([{"v": ["a"]}]), vec![isnt(1, "item 1 of v is \"a\"")]),
    ] {
        assert_eq!(
            own_beside_broken_roots(
                "every items.v that is $params.m named by k is 1",
                &items,
                json!({"m": {"a": 1}}),
                &[json!({}), json!({"m": null}), json!({"m": "s"})],
            ),
            said
        );
        for input in [
            json!({"m": {"a": 1}}),
            json!({}),
            json!({"m": null}),
            json!({"m": "s"}),
        ] {
            assert_eq!(
                own_said(
                    "every items.v that is $input.m named by k is 1",
                    items.clone(),
                    json!({}),
                    input.clone()
                ),
                said,
                "{input}"
            );
        }
    }
}

#[test]
fn an_item_says_once_a_value_its_own_read_and_the_key_of_a_map_it_cant_read_both_stop_at() {
    assert_eq!(
        own_beside_broken_roots(
            "every items whose v.w is $params.m named by v.k exists",
            &json!([{"v": null}]),
            json!({"m": {"a": {"k": 1}}}),
            &[json!({}), json!({"m": null}), json!({"m": "s"})],
        ),
        [Some((
            Cause::Null,
            "item 1 of items: v is null".to_string()
        ))]
    );
}

fn row_of(sentence: &str, subject: Value, params: Value) -> Run {
    let Check::Walk(walk_check) = lowered(sentence) else {
        panic!("{sentence} is not every or some");
    };
    let input = json!({});
    let context = ctx(&subject, &input, Some(&params));
    run(&walk_check, &context)
}

#[test]
fn a_walk_row_keeps_roots_and_items_apart() {
    use crate::ops::clause::Kind;
    let out = row_of(
        "every xs.v is at least $params.min",
        json!({"xs": [{"v": 1}, {"v": 2}, {}]}),
        json!({"min": "s"}),
    );
    let kinds: Vec<Kind> = out.parts.iter().map(|part| part.kind).collect();
    assert_eq!(kinds, [Kind::Root, Kind::Item]);
    assert_eq!(
        out.parts[0].text,
        "$params.min is \"s\", which isn't a number"
    );
    assert_eq!(out.parts[1].name, "item 3 of xs");
    assert_eq!(out.parts[1].said[0].text, "v is missing");
    assert_eq!(
        out.message.as_deref(),
        Some("$params.min is \"s\", which isn't a number; item 3 of xs: v is missing")
    );
}

#[test]
fn an_item_value_that_holds_a_semicolon_or_an_and_stays_whole_in_its_clause() {
    use crate::ops::clause::Kind;
    let out = row_of(
        "every xs.v is \"a\"",
        json!({"xs": [{"v": "p; q, and r"}]}),
        json!({}),
    );
    assert_eq!(out.parts.len(), 1);
    assert_eq!(out.parts[0].kind, Kind::Item);
    assert_eq!(out.parts[0].name, "item 1 of xs");
    assert_eq!(out.parts[0].said.len(), 1);
    assert_eq!(out.parts[0].said[0].text, "v is \"p; q, and r\"");
}

fn thing_row(sentence: &str, subject: Value, params: Value) -> Run {
    let Check::Walk(walk_check) = lowered(sentence) else {
        panic!("{sentence} is not every or some");
    };
    let input = json!({});
    let mut context = ctx(&subject, &input, Some(&params));
    context.label = Some("thing".to_string());
    run(&walk_check, &context)
}

fn said_row(sentence: &str, subject: Value, params: Value) -> (Cause, String) {
    let out = thing_row(sentence, subject, params);
    (out.verdict.cause, out.message.unwrap_or_default())
}

const KEYS_THAT_CANT_BE_READ: [(&str, &str); 3] = [
    ("{}", "$params.k is missing"),
    ("{\"k\": null}", "$params.k is null"),
    ("{\"k\": 3}", "$params.k is 3, which isn't text"),
];

fn said_beside_each_key(form: &str, es: Value) -> Vec<(Cause, String)> {
    KEYS_THAT_CANT_BE_READ
        .iter()
        .map(|(params, _)| {
            said_row(
                &format!("{form} es.v that is m named by $params.k is 1"),
                json!({"es": es.clone()}),
                serde_json::from_str(params).unwrap(),
            )
        })
        .collect()
}

fn each_key_then(cause: Cause, items: &str) -> Vec<(Cause, String)> {
    KEYS_THAT_CANT_BE_READ
        .iter()
        .map(|(_, key)| (cause, format!("{key}; {items}")))
        .collect()
}

#[test]
fn an_every_says_a_that_key_it_cant_read_once_and_each_item_its_own_value() {
    assert_eq!(
        said_beside_each_key("every", json!([{"v": "s"}, {"v": {}}, {"v": {"m": null}}])),
        each_key_then(
            Cause::NotAnObject,
            "item 1 of es: v is \"s\", which isn't an object; item 2 of es: v: m is missing; item 3 of es: v: m is null"
        )
    );
}

#[test]
fn a_some_says_the_same_as_every() {
    assert_eq!(
        said_beside_each_key("some", json!([{"v": "s"}, {"v": {}}, {"v": {"m": null}}])),
        each_key_then(
            Cause::NotAnObject,
            "item 1 of es: v is \"s\", which isn't an object; item 2 of es: v: m is missing; item 3 of es: v: m is null"
        )
    );
    assert_eq!(
        said_beside_each_key("some", json!([{"v": {}}, {"v": {}}, {"v": {}}, {"v": {}}])),
        said_beside_each_key("every", json!([{"v": {}}, {"v": {}}, {"v": {}}, {"v": {}}]))
    );
    assert_eq!(
        said_beside_each_key("some", json!([{"v": {}}, {"v": {"m": null}}]))[0],
        (
            Cause::Absent,
            "$params.k is missing; item 1 of es: v: m is missing; item 2 of es: v: m is null"
                .to_string()
        )
    );
}

#[test]
fn an_every_says_a_root_after_the_phrase_and_then_its_items() {
    assert_eq!(
        said_row(
            "every xs.v is at least $params.min",
            json!({"xs": [{}, {}, {}, {}, {}]}),
            json!({"min": "s"}),
        ),
        (
            Cause::Unusable,
            "$params.min is \"s\", which isn't a number; item 1 of xs: v is missing; item 2 of xs: v is missing; item 3 of xs: v is missing; and 2 more"
                .to_string()
        )
    );
}

#[test]
fn a_value_that_holds_a_semicolon_stays_whole_in_a_walk_row() {
    use crate::ops::clause::Kind;
    let out = thing_row(
        "every xs whose v is at least $params.min, if any, exists",
        json!({"xs": [{"v": 1}, {}]}),
        json!({"min": "a; b"}),
    );
    let parts: Vec<(Kind, String)> = out
        .parts
        .iter()
        .map(|part| {
            (
                part.kind,
                crate::ops::clause::text(std::slice::from_ref(part)),
            )
        })
        .collect();
    assert_eq!(
        parts,
        [
            (
                Kind::Root,
                "$params.min is \"a; b\", which isn't a number".to_string()
            ),
            (Kind::Item, "item 2 of xs: v is missing".to_string()),
        ]
    );
}

#[test]
fn an_every_says_a_key_that_isnt_text_once_beside_an_item_that_says_nothing_of_its_own() {
    assert_eq!(
        said_row(
            "every es.v that is m named by $params.k exists",
            json!({"es": [{"v": {"m": {"a": 1}}}, {"v": {}}]}),
            json!({"k": 3}),
        ),
        (
            Cause::Unusable,
            "$params.k is 3, which isn't text; item 2 of es: v: m is missing".to_string()
        )
    );
}

fn records(sentence: &str, es: Value, params: Value) -> Vec<(Value, Value, Value)> {
    thing_row(sentence, json!({"es": es}), params)
        .rich
        .iter()
        .map(|record| {
            (
                record["path"].clone(),
                record["value"].clone(),
                record.get("ergo/outcome").cloned().unwrap_or(Value::Null),
            )
        })
        .collect()
}

#[test]
fn a_walk_item_beside_a_key_it_cant_read_holds_the_value_before_the_key_with_the_reads_outcome() {
    let sentence = "every es.v that is m named by $params.k is 1";
    assert_eq!(
        records(sentence, json!([{"v": {}}, {"v": {"m": null}}]), json!({})),
        [
            (json!("es[0].v.m"), json!(null), json!("absent")),
            (json!("es[1].v.m"), json!(null), json!("absent")),
        ]
    );
    assert_eq!(
        records(
            sentence,
            json!([{"v": {}}, {"v": {"m": null}}]),
            json!({"k": null})
        ),
        [
            (json!("es[0].v.m"), json!(null), json!("absent")),
            (json!("es[1].v.m"), json!(null), json!("null")),
        ]
    );
    assert_eq!(
        records(sentence, json!([{"v": {"m": "s"}}]), json!({"k": 3})),
        [(json!("es[0].v.m"), json!("s"), json!("unusable"))]
    );
}

#[test]
fn a_walk_row_says_a_root_its_items_cant_read_before_them() {
    assert_eq!(
        said_row(
            "every es whose v contains $params.x is an object",
            json!({"es": [{}, {"v": []}, {"v": 3}]}),
            json!({}),
        ),
        (
            Cause::Unusable,
            "$params.x is missing; item 1 of es: v is missing; item 3 of es: v is 3, which isn't a list"
                .to_string()
        )
    );
}

#[test]
fn an_every_keeps_its_items_beside_a_missing_key() {
    assert_eq!(
        said_row(
            "every es.v that is m named by $params.k is 1",
            json!({"es": [{"v": {}}, {"v": {"m": null}}]}),
            json!({}),
        ),
        (
            Cause::Absent,
            "$params.k is missing; item 1 of es: v: m is missing; item 2 of es: v: m is null"
                .to_string()
        )
    );
}

#[test]
fn a_root_value_that_holds_an_and_stays_one_clause_in_a_walk_row() {
    let out = thing_row(
        "every xs.v is at least $params.min",
        json!({"xs": [{"v": 1}, {}]}),
        json!({"min": "a, and b"}),
    );
    let parts: Vec<(Kind, String)> = out
        .parts
        .iter()
        .map(|part| (part.kind, clause::text(std::slice::from_ref(part))))
        .collect();
    assert_eq!(
        parts,
        [
            (
                Kind::Root,
                "$params.min is \"a, and b\", which isn't a number".to_string()
            ),
            (Kind::Item, "item 2 of xs: v is missing".to_string()),
        ]
    );
}

#[test]
fn a_walk_row_says_the_roots_then_the_lists_own_problem_then_the_items_with_the_worst_cause() {
    let item = Clause::item(
        "item 1 of xs",
        Cause::Absent,
        String::new(),
        vec![Clause::said(Cause::Absent, "v is missing".to_string())],
    );
    let list = Clause::list("ys", Cause::Value, "ys is []".to_string());
    let roots = vec![
        Clause::root("$params.b", Cause::Null, "$params.b is null".to_string()),
        Clause::root(
            "$params.a",
            Cause::Unusable,
            "$params.a is 3, which isn't text".to_string(),
        ),
    ];
    let (cause, parts) = row_clauses(roots, vec![list], vec![item]);
    assert_eq!(cause, Cause::Unusable);
    assert_eq!(
        clause::text(&clause::shown(&parts)),
        "$params.a is 3, which isn't text; $params.b is null; ys is []; item 1 of xs: v is missing"
    );
}

#[test]
fn an_item_that_isnt_a_time_says_so_beside_a_time_root_that_cant_be_read() {
    let items = json!([{"v": 2}, {"v": "2024-01-01T00:00:00Z"}, {}]);
    let not_a_time = (
        Cause::Unusable,
        "item 1 of items: v is 2, which isn't a time written like \"1970-01-01T00:00:00Z\""
            .to_string(),
    );
    for sentence in [
        "every items whose v is before $params.x exists",
        "every items whose v is on or after $params.x exists",
        "some items whose v is before $params.x exists",
    ] {
        for params in [json!({}), json!({"x": null}), json!({"x": "s"})] {
            assert_eq!(
                own_said(sentence, items.clone(), params, json!({})),
                vec![
                    Some(not_a_time.clone()),
                    None,
                    Some((Cause::Absent, "item 3 of items: v is missing".to_string())),
                ],
                "{sentence}"
            );
        }
    }
}

#[test]
fn an_item_a_that_root_leaves_undecided_still_says_what_the_phrase_cant_use_in_its_own_value() {
    assert_eq!(
        judged(
            "every items.v that is on or after $params.x is 1",
            json!([{"v": "2024-01-01T00:00:00Z"}, {"v": 2}]),
            json!({"x": null}),
        ),
        vec![
            Some((
                Cause::Unusable,
                "item 1 of items: v is \"2024-01-01T00:00:00Z\", which isn't a number".to_string()
            )),
            Some((
                Cause::Unusable,
                "item 2 of items: v is 2, which isn't a time written like \"1970-01-01T00:00:00Z\""
                    .to_string()
            )),
        ]
    );
}

#[test]
fn an_item_a_whose_that_doesnt_read_it_leaves_undecided_says_nothing_of_its_own() {
    assert_eq!(
        judged(
            "every items.b whose $params.z is 1 exists",
            json!([{"b": 1}, null, {"b": "s"}]),
            json!({}),
        ),
        vec![None, None, None]
    );
}

#[test]
fn a_whose_root_that_isnt_a_list_is_said_first_and_keeps_the_lists_own_problem() {
    let root = "$params.z is \"s\", which isn't a list";
    for form in ["every", "some"] {
        let sentence = format!("{form} es whose v is in $params.z exists");
        for (subject, list) in [
            (json!({}), "es is missing"),
            (json!({"es": null}), "es is null"),
            (json!({"es": []}), "es is []"),
            (json!({"es": 3}), "es is 3, which isn't a list or an object"),
        ] {
            assert_eq!(
                said_row(&sentence, subject, json!({"z": "s"})),
                (Cause::Unusable, format!("{root}; {list}")),
                "{sentence}"
            );
        }
    }
}

#[test]
fn a_whose_root_that_isnt_a_list_keeps_what_each_item_says_on_another_condition() {
    assert_eq!(
        said_row(
            "every xs whose v is at least $params.x and whose w is in $params.y exists",
            json!({"xs": [{"v": "s", "w": 1}, {"w": 1}, null]}),
            json!({"x": 2, "y": 3}),
        ),
        (
            Cause::NotAnObject,
            "$params.y is 3, which isn't a list; item 1 of xs: v is \"s\", which isn't a number; item 2 of xs: v is missing; item 3 of xs is null, which isn't an object".to_string()
        )
    );
}

#[test]
fn an_item_says_nothing_of_its_own_for_a_condition_whose_list_root_isnt_a_list() {
    assert_eq!(
        said_row(
            "every xs.v whose kind is not in $params.l, if any, is 1",
            json!({"xs": [{"v": 2, "kind": "a"}]}),
            json!({"l": "text"}),
        ),
        (
            Cause::Unusable,
            "$params.l is \"text\", which isn't a list".to_string()
        )
    );
}

#[test]
fn a_walk_row_takes_the_worst_cause_of_a_list_root_said_beside_its_items() {
    assert_eq!(
        said_row(
            "every rows whose v is in $params.a.name and whose v is in $params.os.name exists",
            json!({"rows": [{"v": "bob"}]}),
            json!({"a": [{"name": "bob"}, {}], "os": [{"name": "bob"}, {"name": 3}]}),
        ),
        (
            Cause::Unusable,
            "$params.os[].name is [\"bob\", 3], which isn't a list of one kind of value; item 2 of $params.a: name is missing".to_string()
        )
    );
}

#[test]
fn a_list_root_after_the_phrase_that_isnt_a_list_is_said_alone_whatever_the_list_holds() {
    let root = "$params.z is \"s\", which isn't a list".to_string();
    for sentence in [
        "every es.v is in $params.z",
        "some es.v is not in $params.z",
        "every es.v, if any, matches $params.z",
    ] {
        for subject in [
            json!({}),
            json!({"es": null}),
            json!({"es": []}),
            json!({"es": [{"v": "a"}, {}, null]}),
        ] {
            assert_eq!(
                said_row(sentence, subject, json!({"z": "s"})),
                (Cause::Unusable, root.clone()),
                "{sentence}"
            );
        }
        assert_eq!(
            said_row(sentence, json!({"es": "t"}), json!({"z": "s"})),
            (
                Cause::Unusable,
                format!("{root}; es is \"t\", which isn't an object")
            ),
            "{sentence}"
        );
    }
}

#[test]
fn a_list_root_after_the_phrase_is_said_with_the_roots_of_a_whose_and_the_list() {
    for (subject, list) in [
        (json!({}), "es is missing"),
        (json!({"es": null}), "es is null"),
    ] {
        assert_eq!(
            said_row(
                "some es whose v is in $params.z is in $params.y",
                subject,
                json!({"y": "s"}),
            ),
            (
                Cause::Unusable,
                format!("$params.y is \"s\", which isn't a list; $params.z is missing; {list}")
            )
        );
    }
}

#[test]
fn a_walk_whose_key_step_cant_be_read_says_the_key_then_each_root_after_the_phrase() {
    for (subject, root) in [
        (json!({"xs": []}), "q is missing"),
        (json!({"xs": [], "q": null}), "q is null"),
    ] {
        assert_eq!(
            said_row(
                "every xs named by $params.k, if any, equals q",
                subject.clone(),
                json!({}),
            ),
            (Cause::Absent, format!("$params.k is missing; {root}"))
        );
        assert_eq!(
            said_row("some xs named by $params.k equals q", subject, json!({})),
            (
                Cause::Absent,
                format!("$params.k is missing; {root}; xs is []")
            )
        );
    }
}

#[test]
fn an_empty_list_root_after_the_phrase_is_said_once_and_not_inside_each_item() {
    assert_eq!(
        said_row(
            "every rows.v is in $params.d.name",
            json!({"rows": [{"v": "a"}, {"v": "b"}]}),
            json!({"d": []}),
        ),
        (Cause::Value, "$params.d is []".to_string())
    );
}

#[test]
fn an_item_whose_own_list_is_empty_is_said_after_a_root_that_cant_be_used() {
    use crate::ops::clause::Kind;
    let out = thing_row(
        "every pkgs.licenses is in $params.allowed",
        json!({"pkgs": [{"licenses": ["MIT"]}, {"licenses": []}]}),
        json!({}),
    );
    assert_eq!(out.verdict.cause, Cause::Absent);
    assert_eq!(
        out.message.as_deref(),
        Some("$params.allowed is missing; item 2 of pkgs: licenses is []")
    );
    let kinds: Vec<Kind> = out.parts.iter().map(|part| part.kind).collect();
    assert_eq!(kinds, [Kind::Root, Kind::Item]);
    assert_eq!(out.parts[1].name, "item 2 of pkgs");
    assert_eq!(out.failed_items.len(), 1);
}

#[test]
fn a_some_says_an_item_whose_own_list_is_empty_after_a_root_that_cant_be_used() {
    assert_eq!(
        said_row(
            "some pkgs.licenses is in $params.allowed",
            json!({"pkgs": [{"licenses": ["MIT"]}, {"licenses": []}]}),
            json!({}),
        ),
        (
            Cause::Absent,
            "$params.allowed is missing; item 2 of pkgs: licenses is []".to_string()
        )
    );
}

#[test]
fn an_item_that_fails_only_because_of_a_root_that_cant_be_used_says_nothing() {
    for quantifier in ["every", "some"] {
        for pkgs in [
            json!([{"licenses": ["MIT"]}, {"licenses": ["GPL"]}]),
            json!([{"licenses": []}, {"licenses": []}]),
        ] {
            assert_eq!(
                said_row(
                    &format!("{quantifier} pkgs.licenses is in $params.allowed"),
                    json!({"pkgs": pkgs}),
                    json!({}),
                ),
                (Cause::Absent, "$params.allowed is missing".to_string()),
                "{quantifier} {pkgs}"
            );
        }
    }
}

#[test]
fn a_root_compared_ignoring_case_needs_text_so_it_is_said_once_before_the_items() {
    let check = Check::Compare(crate::ops::compare::Compare {
        left: crate::ops::compare::Side::Path(at(Start::Subject, &["v"])),
        right: crate::ops::compare::Side::Path(at(Start::Input, &["r"])),
        cmp: crate::ops::compare::Cmp::Eq,
        within: None,
        ignoring: Some(crate::ops::compare::Ignoring {
            case: true,
            spaces: false,
        }),
    });
    assert_eq!(right_needs(&check, &json!(3)), Some("text"));
    assert_eq!(right_needs(&check, &json!({"a": 1})), Some("text"));
    assert_eq!(right_needs(&check, &json!("A")), None);
}

#[test]
fn the_item_entry_of_copies_lists_the_location_of_each_item_not_the_end_of_its_path() {
    let mut walk = every(&["commits", "author"], vec![], equals(json!("ann")), false);
    walk.distinct = true;
    let subject = json!({"commits": [
        {"author": "ann"}, {"author": "bob"}, {"author": "bob"}, {"author": "bob"}
    ]});
    let run = row(&walk, subject);
    assert_eq!(run.rich.len(), 1);
    assert_eq!(
        run.rich[0]["ergo/item"]["locations"],
        json!(["/s/commits/1", "/s/commits/2", "/s/commits/3"])
    );
    assert_eq!(
        run.failed_items[0]["locations"],
        json!([
            "/s/commits/1/author",
            "/s/commits/2/author",
            "/s/commits/3/author"
        ])
    );
}

#[test]
fn a_list_after_is_in_ignoring_case_with_an_item_that_isnt_text_is_said_once_before_the_items_on_an_empty_list_too()
 {
    for (sentence, subject, params, cause, message) in [
        (
            "every xs.v is in ys ignoring case",
            json!({"xs": [{"v": "a"}, {"v": "b"}], "ys": ["A", 3]}),
            json!({}),
            Cause::Unusable,
            "item 2 of ys is 3, which isn't text",
        ),
        (
            "some xs.v is not in ys ignoring case",
            json!({"xs": [{"v": "a"}, {"v": "b"}], "ys": [3]}),
            json!({}),
            Cause::Unusable,
            "item 1 of ys is 3, which isn't text",
        ),
        (
            "every xs.v, if any, is in ys ignoring case",
            json!({"xs": [], "ys": [1, "a"]}),
            json!({}),
            Cause::Unusable,
            "item 1 of ys is 1, which isn't text",
        ),
        (
            "every xs.v, if any, is one of ys ignoring case",
            json!({"xs": [], "ys": ["a", null]}),
            json!({}),
            Cause::Null,
            "item 2 of ys is null",
        ),
        (
            "every xs.v, if any, is in $params.l ignoring case",
            json!({"xs": []}),
            json!({"l": ["a", null]}),
            Cause::Null,
            "item 2 of $params.l is null",
        ),
        (
            "every xs.v is in $params.l ignoring case",
            json!({"xs": [{"v": "a"}, {"v": "b"}]}),
            json!({"l": [null]}),
            Cause::Null,
            "item 1 of $params.l is null",
        ),
        (
            "every xs.v, if any, is in $params.l ignoring case",
            json!({"xs": []}),
            json!({"l": ["a", 3]}),
            Cause::Unusable,
            "item 2 of $params.l is 3, which isn't text",
        ),
    ] {
        let out = row_of(sentence, subject, params);
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{sentence}"
        );
    }
}

#[test]
fn a_list_after_is_in_ignoring_case_that_cant_be_used_doesnt_hide_the_items_whose_own_value_isnt_text()
 {
    for (sentence, subject, params, cause, message) in [
        (
            "every xs.v is in $params.l ignoring case",
            json!({"xs": [{"v": "a"}, {"v": 2}]}),
            json!({"l": [null]}),
            Cause::Unusable,
            "item 1 of $params.l is null; item 2 of xs: v is 2, which isn't text",
        ),
        (
            "every xs whose v is in $params.l ignoring case, if any, exists",
            json!({"xs": [{"v": "a"}, {"v": 2}]}),
            json!({"l": [null]}),
            Cause::Unusable,
            "item 1 of $params.l is null; item 2 of xs: v is 2, which isn't text",
        ),
        (
            "some xs.v is not in $params.l ignoring case",
            json!({"xs": [{"v": null}, {"v": "b"}]}),
            json!({"l": ["a", 3]}),
            Cause::Unusable,
            "item 2 of $params.l is 3, which isn't text; item 1 of xs: v is null",
        ),
        (
            "every xs.v is in ys ignoring case",
            json!({"xs": [{"v": "a"}, {"v": 1}, {}], "ys": ["A", 3]}),
            json!({}),
            Cause::Unusable,
            "item 2 of ys is 3, which isn't text; item 2 of xs: v is 1, which isn't text; item 3 of xs: v is missing",
        ),
        (
            "every xs whose v is in $params.l ignoring case, if any, exists",
            json!({"xs": [{"v": 1}, {"v": "b"}]}),
            json!({"l": ["A", 3]}),
            Cause::Unusable,
            "item 2 of $params.l is 3, which isn't text; item 1 of xs: v is 1, which isn't text",
        ),
    ] {
        let out = row_of(sentence, subject, params);
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{sentence}"
        );
    }
}

#[test]
fn a_root_compared_with_a_list_after_is_in_ignoring_case_is_said_once_and_names_no_item() {
    use crate::ops::clause::Kind;
    for (params, cause, message) in [
        (
            json!({"l": ["a", null]}),
            Cause::Absent,
            "$params.k is missing; item 2 of $params.l is null",
        ),
        (
            json!({"k": null, "l": ["a", null]}),
            Cause::Null,
            "$params.k is null; item 2 of $params.l is null",
        ),
        (
            json!({"l": ["a", 3]}),
            Cause::Unusable,
            "item 2 of $params.l is 3, which isn't text; $params.k is missing",
        ),
        (
            json!({"k": 3, "l": ["a"]}),
            Cause::Unusable,
            "$params.k is 3, which isn't text",
        ),
        (
            json!({"k": 3, "l": ["a", null]}),
            Cause::Unusable,
            "$params.k is 3, which isn't text; item 2 of $params.l is null",
        ),
    ] {
        let out = row_of(
            "every xs whose $params.k is in $params.l ignoring case, if any, exists",
            json!({"xs": [{"v": "a"}, {}]}),
            params.clone(),
        );
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{params}"
        );
        let kinds: Vec<Kind> = out.parts.iter().map(|part| part.kind).collect();
        assert!(!kinds.contains(&Kind::Item), "{params} {kinds:?}");
    }
}

#[test]
fn a_one_line_walk_count_or_sum_says_a_counted_root_once_and_then_each_item_its_own_value() {
    let policy = serde_json::json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"t": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "t", "checks": {
            "every": "every rows whose n is count of $params.os.name exists",
            "count": "count of rows whose n is count of $params.os.name is 0",
            "sum": "sum of rows.n that is count of $params.os.name is 0"
        }}}
    });
    let input =
        serde_json::json!({"things": [{"id": "a", "rows": [{"n": 1}, {}, {"n": null}, "s"]}]});
    let params = serde_json::json!({"os": [{"name": "bob"}, {}]});
    let report = crate::report(&input, &policy, &params);
    for check in ["every", "count", "sum"] {
        let row = report["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["check"] == check)
            .unwrap();
        assert_eq!(
            (row["cause"].as_str(), row["message"].as_str()),
            (
                Some("not_an_object"),
                Some(
                    "item 2 of $params.os: name is missing; item 2 of rows: n is missing; item 3 of rows: n is null; and 1 more"
                )
            ),
            "{check}"
        );
    }
}

fn row_on(sentence: &str, subject: Value, input: Value, params: Value) -> Run {
    let Check::Walk(walk_check) = lowered(sentence) else {
        panic!("{sentence} is not every or some");
    };
    let context = ctx(&subject, &input, Some(&params));
    run(&walk_check, &context)
}

#[test]
fn a_root_beside_a_walked_list_after_is_in_ignoring_case_in_a_whose_is_said_before_the_list_unless_the_list_fails_worse()
 {
    for (params, cs, cause, message) in [
        (
            json!({"k": 3}),
            json!([{"name": 3}]),
            Cause::Unusable,
            "$params.k is 3, which isn't text; item 1 of $input.cs: name is 3, which isn't text",
        ),
        (
            json!({}),
            json!([{"name": "a"}, {}]),
            Cause::Absent,
            "$params.k is missing; item 2 of $input.cs: name is missing",
        ),
        (
            json!({"k": null}),
            json!([{"name": "a"}, {"name": null}]),
            Cause::Null,
            "$params.k is null; item 2 of $input.cs: name is null",
        ),
    ] {
        for xs in [json!([]), json!([{"v": "a"}, {}]), json!([{"v": 3}])] {
            let out = row_on(
                "every xs whose $params.k is in $input.cs.name ignoring case, if any, exists",
                json!({ "xs": xs }),
                json!({ "cs": cs }),
                params.clone(),
            );
            assert_eq!(
                (out.verdict.cause, out.message.as_deref()),
                (cause, Some(message)),
                "{params} {cs} {xs}"
            );
        }
    }
}

#[test]
fn an_empty_walked_list_after_is_in_ignoring_case_fails_every_item_as_value_as_without_the_words() {
    for sentence in [
        "every xs.v is in $input.cs.name ignoring case",
        "every xs.v is in $input.cs.name",
    ] {
        let out = row_on(
            sentence,
            json!({"xs": [{"v": "a"}, {"v": 3}, {}]}),
            json!({"cs": []}),
            json!({}),
        );
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (Cause::Value, Some("$input.cs is []")),
            "{sentence}"
        );
    }
}

#[test]
fn a_walked_list_after_is_in_ignoring_case_it_cant_use_is_said_even_when_an_item_fails_on_its_own()
{
    for (sentence, xs, cs, cause, message) in [
        (
            "every xs.v is in $input.cs.name ignoring case",
            json!([{"v": "a"}, {}]),
            json!([{"name": "a"}, {"name": 3}]),
            Cause::Unusable,
            "item 2 of $input.cs: name is 3, which isn't text",
        ),
        (
            "some xs.v is in $input.cs.name ignoring case",
            json!([{"v": "a"}, {}]),
            json!([{"name": "a"}, {"name": 3}]),
            Cause::Unusable,
            "item 2 of $input.cs: name is 3, which isn't text",
        ),
        (
            "some xs.v is in $input.cs.name ignoring case",
            json!([{"v": "a"}]),
            json!([{"name": 3}]),
            Cause::Unusable,
            "item 1 of $input.cs: name is 3, which isn't text",
        ),
        (
            "some xs.v is in $input.cs.name ignoring case",
            json!([{"v": "a"}]),
            json!([{"name": "a"}, {"name": null}]),
            Cause::Null,
            "item 2 of $input.cs: name is null",
        ),
    ] {
        let out = row_on(
            sentence,
            json!({ "xs": xs }),
            json!({ "cs": cs }),
            json!({}),
        );
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{sentence} {xs} {cs}"
        );
    }
}

#[test]
fn an_every_whose_item_is_undecided_and_says_nothing_of_its_own_does_not_pass_even_with_if_any() {
    let subject = json!({"xs": [{"v": 1}]});
    let input = json!({});
    let context = ctx(&subject, &input, None);
    let walked = walk(&at(Start::Subject, &["xs"]), &context, Options::default());
    let undecided = Judged {
        kept: true,
        passed: false,
        decided: false,
        reached: false,
        alone: None,
        failure: None,
    };
    for if_any in [false, true] {
        let check = every(&["xs"], vec![], present(false), if_any);
        assert_eq!(
            cause_of(&check, &walked, std::slice::from_ref(&undecided), &[]),
            Cause::Value,
            "if any: {if_any}"
        );
    }
}

fn keyed_root_row(sentence: &str, input: Value, params: Value) -> (Cause, String) {
    let Check::Walk(walk_check) = lowered(sentence) else {
        panic!("{sentence} is not every or some");
    };
    let subject = json!({"xs": [{"key": "a", "v": "x", "tags": ["x"]}]});
    let mut context = ctx(&subject, &input, Some(&params));
    context.label = Some("thing".to_string());
    let out = run(&walk_check, &context);
    (out.verdict.cause, out.message.unwrap_or_default())
}

#[test]
fn an_every_or_some_fails_on_a_root_before_a_key_from_the_item_it_cant_read_even_when_each_item_reads_fine()
 {
    let roots = [
        (
            "$params.m",
            json!({}),
            json!({}),
            Cause::Absent,
            "$params.m is missing",
        ),
        (
            "$params.m",
            json!({}),
            json!({"m": null}),
            Cause::Null,
            "$params.m is null",
        ),
        (
            "$params.m",
            json!({}),
            json!({"m": 3}),
            Cause::Unusable,
            "$params.m is 3, which isn't an object",
        ),
        (
            "$params.m",
            json!({}),
            json!({"m": []}),
            Cause::Unusable,
            "$params.m is [], which isn't an object",
        ),
        (
            "$input.m",
            json!({}),
            json!({}),
            Cause::Absent,
            "$input.m is missing",
        ),
        (
            "$input.m",
            json!({"m": null}),
            json!({}),
            Cause::Null,
            "$input.m is null",
        ),
        (
            "$input.m",
            json!({"m": 3}),
            json!({}),
            Cause::Unusable,
            "$input.m is 3, which isn't an object",
        ),
        (
            "$input.d.m",
            json!({"d": null}),
            json!({}),
            Cause::Null,
            "$input.d is null",
        ),
        (
            "$input.d.m",
            json!({"d": 3}),
            json!({}),
            Cause::Unusable,
            "$input.d is 3, which isn't an object",
        ),
    ];
    let forms = [
        "every xs whose {} named by key exists",
        "every xs whose {} named by key, if any, exists",
        "some xs whose {} named by key exists",
    ];
    let phrases = ["v is", "v is not", "tags contains", "v matches", "v is in"];
    for (root, input, params, cause, said) in roots {
        for form in forms {
            for phrase in phrases {
                let sentence = form.replace("{}", &format!("{phrase} {root}"));
                assert_eq!(
                    keyed_root_row(&sentence, input.clone(), params.clone()),
                    (cause, said.to_string()),
                    "{sentence} with input {input} and params {params}"
                );
            }
        }
    }
}

#[test]
fn a_list_after_is_in_ignoring_case_that_cant_be_used_is_said_before_a_walked_list_that_is_missing_or_null()
 {
    for (sentence, subject, params, cause, message) in [
        (
            "every xs.v is in ys ignoring case",
            json!({"ys": ["a", 3]}),
            json!({}),
            Cause::Unusable,
            "item 2 of ys is 3, which isn't text; xs is missing",
        ),
        (
            "every xs.v is in $params.l ignoring case",
            json!({}),
            json!({"l": ["a", 3]}),
            Cause::Unusable,
            "item 2 of $params.l is 3, which isn't text; xs is missing",
        ),
        (
            "some xs.v is in ys ignoring case",
            json!({"xs": null, "ys": ["a", 3]}),
            json!({}),
            Cause::Unusable,
            "item 2 of ys is 3, which isn't text; xs is null",
        ),
        (
            "every xs.v is in ys ignoring case",
            json!({"ys": ["a", null]}),
            json!({}),
            Cause::Absent,
            "item 2 of ys is null; xs is missing",
        ),
    ] {
        let out = row_of(sentence, subject, params);
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{sentence}"
        );
        assert!(
            out.parts
                .iter()
                .all(|part| part.kind == crate::ops::clause::Kind::Root),
            "{sentence}: {:?}",
            out.parts
        );
    }
}

#[test]
fn a_walked_list_after_is_in_ignoring_case_in_a_whose_fails_an_empty_list_with_the_worst_cause_of_its_items()
 {
    for (sentence, input, cause, message) in [
        (
            "every xs whose v is in $input.cs.name ignoring case exists",
            json!({"cs": [{"name": 3}]}),
            Cause::Unusable,
            "item 1 of $input.cs: name is 3, which isn't text; xs is []",
        ),
        (
            "every xs whose v is in $input.cs.name ignoring case exists",
            json!({"cs": [{"name": "a"}]}),
            Cause::Value,
            "xs is []",
        ),
    ] {
        let Check::Walk(walk_check) = lowered(sentence) else {
            panic!("{sentence} is not every or some");
        };
        let subject = json!({"xs": []});
        let params = json!({});
        let context = ctx(&subject, &input, Some(&params));
        let out = run(&walk_check, &context);
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{sentence}"
        );
    }
}

#[test]
fn a_walked_list_after_is_in_ignoring_case_that_cant_be_used_fails_a_one_line_every_on_an_empty_list()
 {
    for (sentence, input, cause, message) in [
        (
            "every xs.v is in $input.cs.name ignoring case",
            json!({"cs": [{"name": 3}]}),
            Cause::Unusable,
            "item 1 of $input.cs: name is 3, which isn't text",
        ),
        (
            "every xs.v is in $input.cs.name ignoring case",
            json!({"cs": [{"name": "a"}]}),
            Cause::Value,
            "xs is []",
        ),
    ] {
        let Check::Walk(walk_check) = lowered(sentence) else {
            panic!("{sentence} is not every or some");
        };
        let subject = json!({"xs": []});
        let params = json!({});
        let context = ctx(&subject, &input, Some(&params));
        let out = run(&walk_check, &context);
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{sentence}"
        );
    }
}

#[test]
fn a_null_item_of_a_list_after_is_in_ignoring_case_is_said_beside_an_item_that_fails_worse() {
    for (sentence, subject, params, cause, message) in [
        (
            "some xs.v is in ys ignoring case",
            json!({"xs": [{}], "ys": ["a", null]}),
            json!({}),
            Cause::Absent,
            "item 2 of ys is null; item 1 of xs: v is missing",
        ),
        (
            "every xs.v is in $params.l ignoring case",
            json!({"xs": [{"v": "a"}, {}]}),
            json!({"l": [null]}),
            Cause::Absent,
            "item 1 of $params.l is null; item 2 of xs: v is missing",
        ),
    ] {
        let out = row_of(sentence, subject, params);
        assert_eq!(
            (out.verdict.cause, out.message.as_deref()),
            (cause, Some(message)),
            "{sentence}"
        );
    }
}

#[test]
fn an_exists_condition_that_finds_its_field_missing_leaves_the_item_out_whatever_the_other_conditions_give()
 {
    for sentence in [
        "every xs whose v exists and whose v is 1 exists",
        "every xs whose v is 1 and whose v exists exists",
    ] {
        let out = row_of(
            sentence,
            json!({"xs": [{"v": 1}, {"v": null}, {"w": 2}]}),
            json!({}),
        );
        assert_eq!(
            (out.verdict.cause, out.message),
            (Cause::Satisfied, None),
            "{sentence}"
        );
    }
    for sentence in [
        "some xs whose v exists and whose v is 2 exists",
        "some xs whose v is 2 and whose v exists exists",
    ] {
        let out = row_of(
            sentence,
            json!({"xs": [{"v": 1}, {"v": null}, {"w": 2}]}),
            json!({}),
        );
        assert_eq!(out.verdict.cause, Cause::Value, "{sentence}");
    }
}

#[test]
fn an_exists_condition_does_not_leave_out_an_item_it_cannot_read() {
    for sentence in [
        "every xs whose v exists and whose v is 1 exists",
        "every xs whose v is 1 and whose v exists exists",
    ] {
        let out = row_of(sentence, json!({"xs": [{"v": 1}, "s", null]}), json!({}));
        assert_eq!(out.verdict.cause, Cause::NotAnObject, "{sentence}");
    }
}

#[test]
fn an_exists_condition_on_one_field_does_not_leave_out_an_item_another_condition_cannot_read() {
    let out = row_of(
        "every xs whose w exists and whose v is 1 exists",
        json!({"xs": [{"v": 1, "w": 1}, {"v": null, "w": 1}]}),
        json!({}),
    );
    assert_eq!(out.verdict.cause, Cause::Null);
}

#[test]
fn an_exists_condition_on_the_value_walked_leaves_out_an_item_where_the_value_is_missing() {
    for sentence in [
        "every xs.v that exists is 1",
        "every xs.v that is 1 and that exists is 1",
    ] {
        let out = row_of(
            sentence,
            json!({"xs": [{"v": 1}, {}, {"v": null}]}),
            json!({}),
        );
        assert_eq!(
            (out.verdict.cause, out.message),
            (Cause::Satisfied, None),
            "{sentence}"
        );
    }
}

fn kept_status(subject: Value) -> Run {
    let mut walk = every(
        &["tests"],
        vec![Check::Equals(Equals {
            path: at(Start::Subject, &["kind"]),
            value: json!("unit"),
        })],
        equals(json!("passed")),
        false,
    );
    walk.field = Some(Field {
        name: "status of tests whose kind is \"unit\"".to_string(),
        path: at(Start::Subject, &["status"]),
        that: 0,
    });
    row(&walk, subject)
}

#[test]
fn an_item_that_fails_on_its_field_is_said_and_listed_as_the_dot_path_says_and_lists_it() {
    let subject = json!({"tests": [
        {"kind": "unit", "status": "passed"},
        {"kind": "unit", "status": "failed"},
        {"kind": "unit"}
    ]});
    let kept = kept_status(subject.clone());
    let dotted = row(
        &every(
            &["tests", "status"],
            Vec::new(),
            equals(json!("passed")),
            false,
        ),
        subject,
    );
    assert_eq!(kept.rich, dotted.rich);
    assert_eq!(kept.failed_items, dotted.failed_items);
    assert_eq!(kept.message, dotted.message);
    assert_eq!(kept.verdict.cause, dotted.verdict.cause);
}

#[test]
fn the_row_shows_the_field_of_each_item_the_whose_keeps_under_the_words_of_the_sentence() {
    let run = kept_status(json!({"tests": [
        {"kind": "unit", "status": "passed"},
        {"kind": "e2e", "status": "failed"},
        {"kind": "unit"},
        {"kind": "unit", "status": "failed"}
    ]}));
    let kept = run
        .verdict
        .inputs
        .iter()
        .find(|input| input.name == "status of tests whose kind is \"unit\"")
        .expect("no entry for the kept values");
    assert_eq!(kept.value, json!(["passed", null, "failed"]));
    assert_eq!(
        kept.locations,
        vec!["/s/tests/0/status", "/s/tests/2", "/s/tests/3/status"]
    );
    let names: Vec<&str> = run.verdict.inputs.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["status of tests whose kind is \"unit\"", "tests[]"]
    );
}

#[test]
fn the_entry_of_the_kept_fields_belongs_to_the_walk_and_not_to_its_assertion() {
    let mut walk = every(&["tests"], Vec::new(), equals(json!("passed")), false);
    walk.field = Some(Field {
        name: "status of tests whose kind is \"unit\"".to_string(),
        path: at(Start::Subject, &["status"]),
        that: 0,
    });
    let subject = json!({"tests": []});
    let input = json!({});
    assert!(
        walked_names(&walk, &ctx(&subject, &input, None))
            .contains(&"status of tests whose kind is \"unit\"".to_string())
    );
}

fn lowered_row(sentence: &str, subject: Value) -> (Cause, Option<String>) {
    let Check::Walk(walk) = lowered(sentence) else {
        panic!("{sentence:?} doesn't lower to a walk");
    };
    let out = row(&walk, subject);
    (out.verdict.cause, out.message)
}

#[test]
fn a_that_in_front_of_the_list_reads_both_sides_of_its_condition_on_the_field_as_the_dot_path_does()
{
    for (kept, dotted, tests) in [
        (
            r#"every status that is not k of tests whose kind is "unit" is "passed""#,
            r#"every tests.status that is not k is "passed""#,
            json!([{"kind": "unit", "status": "passed", "k": "skipped"}]),
        ),
        (
            r#"every v.n that is at least m of tests whose kind is "unit" exists"#,
            "every tests.v.n that is at least m exists",
            json!([{"kind": "unit", "v": {"n": 1, "m": 1}, "m": 5}]),
        ),
        (
            r#"every v that is at least m of tests whose kind is "unit" exists"#,
            "every tests.v that is at least m exists",
            json!([{"kind": "unit", "v": {"m": 1}, "m": 5}]),
        ),
    ] {
        let subject = json!({ "tests": tests });
        assert_eq!(
            lowered_row(kept, subject.clone()),
            lowered_row(dotted, subject),
            "{kept}"
        );
    }
}

#[test]
fn the_entry_of_the_kept_fields_of_a_list_read_through_a_part_is_tagged_with_the_part() {
    let subject = json!({"deep": {"tests": [{"kind": "unit", "status": "passed"}]}});
    let input = json!({});
    let context = ctx(&subject, &input, None);
    let start = Start::Part(Box::new(path::PartStart {
        name: "ts".into(),
        base: Start::Subject,
        steps: vec![key("deep"), key("tests")],
        id: None,
    }));
    let mut walk = every(&[], Vec::new(), equals(json!("passed")), false);
    walk.path = Path {
        start,
        steps: Vec::new(),
    };
    walk.field = Some(Field {
        name: "status of ts whose kind is \"unit\"".to_string(),
        path: at(Start::Subject, &["status"]),
        that: 0,
    });
    let out = run(&walk, &context);
    let kept = out
        .verdict
        .inputs
        .iter()
        .find(|input| input.name == "status of ts whose kind is \"unit\"")
        .expect("no entry for the kept values");
    assert_eq!(kept.to_json()["part"], json!({"name": "ts", "id": null}));
}

#[test]
fn a_field_in_front_of_the_list_named_like_a_name_on_the_right_is_said_as_the_walked_path() {
    let subject = json!({"status": "passed", "tests": [
        {"kind": "unit", "status": "passed"},
        {"kind": "unit", "status": "failed"}
    ]});
    let kept = r#"every status of tests whose kind is "unit" is status"#;
    assert_eq!(
        lowered_row(kept, subject.clone()),
        (
            Cause::Value,
            Some(
                r#"item 2 of tests: tests.status is "failed", and status is "passed""#.to_string()
            )
        ),
    );
    assert_eq!(
        lowered_row("every tests.status is status", subject.clone()),
        lowered_row(kept, subject),
    );
}

fn kept_and_dotted(kept: &str, dotted: &str, prs: Value, left_out: Value) -> (Run, Run) {
    let mut all = prs.as_array().unwrap().clone();
    all.extend(left_out.as_array().unwrap().iter().cloned());
    let Check::Walk(kept_walk) = lowered(kept) else {
        panic!("{kept:?} doesn't lower to a walk");
    };
    let Check::Walk(dotted_walk) = lowered(dotted) else {
        panic!("{dotted:?} doesn't lower to a walk");
    };
    (
        row(&kept_walk, json!({ "prs": all })),
        row(&dotted_walk, json!({ "prs": prs })),
    )
}

#[test]
fn a_list_along_the_field_is_walked_in_each_item_the_whose_keeps_as_the_dot_path_walks_it() {
    let left_out = json!([{"state": "open", "commits": [{"sha": "bad"}, 3, []]}]);
    for (kept, dotted, prs) in [
        (
            r#"every commits.sha of prs whose state is "merged" is "ok""#,
            r#"every prs.commits.sha is "ok""#,
            json!([
                {"state": "merged", "commits": [{"sha": "ok"}, {"sha": "bad"}]},
                {"state": "merged", "commits": [{}, {"sha": null}, {"sha": 3}, null]}
            ]),
        ),
        (
            r#"every commits.sha of prs whose state is "merged" is "ok""#,
            r#"every prs.commits.sha is "ok""#,
            json!([
                {"state": "merged", "commits": [{"sha": "ok"}]},
                {"state": "merged", "commits": []},
                {"state": "merged", "commits": null},
                {"state": "merged"},
                {"state": "merged", "commits": "x"}
            ]),
        ),
        (
            r#"some commits.sha of prs whose state is "merged" is "ok""#,
            r#"some prs.commits.sha is "ok""#,
            json!([
                {"state": "merged", "commits": [{"sha": "bad"}]},
                {"state": "merged", "commits": [{}]}
            ]),
        ),
        (
            r#"every commits.sha of prs whose state is "merged" exists"#,
            "every prs.commits.sha exists",
            json!([
                {"state": "merged", "commits": [{"sha": "a"}, {}, {"sha": null}]}
            ]),
        ),
    ] {
        let (kept_row, dotted_row) = kept_and_dotted(kept, dotted, prs.clone(), left_out.clone());
        assert_eq!(
            kept_row.verdict.cause, dotted_row.verdict.cause,
            "{kept} on {prs}"
        );
        assert_eq!(kept_row.message, dotted_row.message, "{kept} on {prs}");
        assert_eq!(
            kept_row.failed_items, dotted_row.failed_items,
            "{kept} on {prs}"
        );
        assert_eq!(kept_row.rich, dotted_row.rich, "{kept} on {prs}");
    }
}

#[test]
fn a_named_by_key_in_the_field_is_read_from_the_subject_as_the_dot_path_reads_it() {
    let tests = json!([
        {"kind": "unit", "k": "b", "m": {"a": 1, "b": 2}, "n": {"a": 2, "b": 1}},
        {"kind": "unit", "k": "b", "m": {"a": 2, "b": 1}, "n": {"a": 1, "b": 2}},
        {"kind": "unit", "m": {}}
    ]);
    let left_out = json!([{"kind": "e2e", "m": {"a": 9}}]);
    let params = json!({"k": "a"});
    let input = json!({"k": "a"});
    for (kept, dotted) in [
        (
            r#"every m named by key of tests whose kind is "unit" is 1"#,
            "every units.m named by key is 1",
        ),
        (
            r#"some m named by $params.k of tests whose kind is "unit" is 1"#,
            "some units.m named by $params.k is 1",
        ),
        (
            r#"every m[$input.k] of tests whose kind is "unit" is 1"#,
            "every units.m[$input.k] is 1",
        ),
        (
            r#"every m named by key that is not 2 of tests whose kind is "unit" is 1"#,
            "every units.m named by key that is not 2 is 1",
        ),
        (
            r#"every m that is not n named by key of tests whose kind is "unit", if any, exists"#,
            "every units.m that is not n named by key, if any, exists",
        ),
    ] {
        let mut all = tests.as_array().unwrap().clone();
        all.extend(left_out.as_array().unwrap().iter().cloned());
        let subject = json!({"key": "a", "tests": all, "units": tests});
        let context = ctx(&subject, &input, Some(&params));
        let Check::Walk(kept_walk) = lowered(kept) else {
            panic!("{kept:?} doesn't lower to a walk");
        };
        let Check::Walk(dotted_walk) = lowered(dotted) else {
            panic!("{dotted:?} doesn't lower to a walk");
        };
        let kept_row = run(&kept_walk, &context);
        let dotted_row = run(&dotted_walk, &context);
        assert_eq!(kept_row.verdict.cause, dotted_row.verdict.cause, "{kept}");
        assert_eq!(
            kept_row.message.map(|m| m.replace("units", "tests")),
            dotted_row.message.map(|m| m.replace("units", "tests")),
            "{kept}"
        );
    }
}

#[test]
fn a_dotted_field_named_like_a_for_alias_walks_the_list_along_it_in_each_kept_item() {
    let tree = ergo_policy_sentences::parse_check(
        r#"every .commits.sha of prs whose state is "merged" is "ok""#,
    )
    .unwrap();
    let scope = crate::lower::Scope::new().with_for_alias("commits");
    let Check::Walk(walk) = crate::lower::lower_assertion(&tree.assertions[0], &scope).unwrap()
    else {
        panic!("not a walk");
    };
    let out = row(
        &walk,
        json!({"prs": [
            {"state": "merged", "commits": [{"sha": "ok"}, {"sha": "bad"}]},
            {"state": "open", "commits": [{"sha": "bad"}]}
        ]}),
    );
    assert_eq!(out.verdict.cause, Cause::Value);
    assert_eq!(
        out.message.as_deref(),
        Some(r#"item 1 of prs: item 2 of commits: sha is "bad""#)
    );
}

#[test]
fn a_list_at_the_end_of_the_field_is_walked_as_the_dot_path_walks_it() {
    let left_out = json!([{"state": "open", "costs": "x"}]);
    let prs = json!([
        {"state": "merged", "costs": [7, 1]},
        {"state": "merged", "costs": [8]}
    ]);
    let (kept_row, dotted_row) = kept_and_dotted(
        r#"every costs of prs whose state is "merged" is at least 5"#,
        "every prs.costs is at least 5",
        prs,
        left_out,
    );
    assert_eq!(kept_row.verdict.cause, Cause::Value);
    assert_eq!(kept_row.message, dotted_row.message);
    assert_eq!(kept_row.rich, dotted_row.rich);
}

#[test]
fn an_item_the_whose_cant_decide_fails_with_its_cause_when_the_field_walks_a_list() {
    let Check::Walk(walk) = lowered(r#"every commits.sha of prs whose state is "merged" is "ok""#)
    else {
        panic!("not a walk");
    };
    for (prs, cause) in [
        (
            json!([{"state": "merged", "commits": [{"sha": "ok"}]}, {"commits": [{"sha": "ok"}]}]),
            Cause::Absent,
        ),
        (
            json!([{"state": "merged", "commits": [{"sha": "ok"}]}, {"state": null, "commits": []}]),
            Cause::Null,
        ),
        (
            json!([{"state": "merged", "commits": [{"sha": "ok"}]}, 3]),
            Cause::NotAnObject,
        ),
    ] {
        let out = row(&walk, json!({ "prs": prs }));
        assert_eq!(out.verdict.cause, cause, "{prs}");
        assert!(
            out.message
                .as_deref()
                .is_some_and(|m| m.starts_with("item 2 of prs")),
            "{prs}: {:?}",
            out.message
        );
    }
}

#[test]
fn the_entry_of_the_kept_fields_holds_each_end_of_a_list_along_the_field_in_list_order() {
    let Check::Walk(walk) = lowered(r#"every commits.sha of prs whose state is "merged" is "ok""#)
    else {
        panic!("not a walk");
    };
    let out = row(
        &walk,
        json!({"prs": [
            {"state": "merged", "commits": [{"sha": "ok"}, {}]},
            {"state": "open", "commits": [{"sha": "no"}]},
            {"state": "merged", "commits": []},
            {"state": "merged", "commits": [{"sha": "ok"}]}
        ]}),
    );
    let kept = out
        .verdict
        .inputs
        .iter()
        .find(|input| input.name == "commits.sha of prs whose state is \"merged\"")
        .expect("no entry for the kept values");
    assert_eq!(kept.value, json!(["ok", null, "ok"]));
    assert_eq!(
        kept.locations,
        vec![
            "/s/prs/0/commits/0/sha",
            "/s/prs/0/commits/1",
            "/s/prs/3/commits/0/sha"
        ]
    );
    let listed = out
        .verdict
        .inputs
        .iter()
        .find(|input| input.name == "prs[]")
        .expect("no entry for the list");
    assert_eq!(listed.value.as_array().map(Vec::len), Some(4));
}

#[test]
fn every_distinct_over_a_field_of_the_kept_items_checks_each_value_of_the_field_once_as_the_dot_path_does()
 {
    let left_out = json!([{"state": "open", "sha": "bad"}]);
    for (kept, dotted, prs) in [
        (
            r#"every sha of prs whose state is "merged" is "ok""#,
            r#"every prs.sha is "ok""#,
            json!([
                {"state": "merged", "sha": "ok"},
                {"state": "merged", "sha": "bad"},
                {"state": "merged", "sha": "bad"},
                {"state": "merged", "sha": "ok"},
                {"state": "merged", "sha": "worse"}
            ]),
        ),
        (
            r#"every commits.sha of prs whose state is "merged" is "ok""#,
            r#"every prs.commits.sha is "ok""#,
            json!([
                {"state": "merged", "commits": [{"sha": "bad"}, {"sha": "ok"}]},
                {"state": "merged", "commits": [{"sha": "bad"}, {}]}
            ]),
        ),
    ] {
        let mut all = prs.as_array().unwrap().clone();
        all.extend(left_out.as_array().unwrap().iter().cloned());
        let Check::Walk(mut kept_walk) = lowered(kept) else {
            panic!("{kept:?} doesn't lower to a walk");
        };
        let Check::Walk(mut dotted_walk) = lowered(dotted) else {
            panic!("{dotted:?} doesn't lower to a walk");
        };
        kept_walk.distinct = true;
        dotted_walk.distinct = true;
        let kept_row = row(&kept_walk, json!({ "prs": all }));
        let dotted_row = row(&dotted_walk, json!({ "prs": prs }));
        assert_eq!(kept_row.verdict.cause, dotted_row.verdict.cause, "{kept}");
        assert_eq!(kept_row.message, dotted_row.message, "{kept}");
        assert_eq!(kept_row.failed_items, dotted_row.failed_items, "{kept}");
        assert_eq!(kept_row.rich, dotted_row.rich, "{kept}");
    }
}

#[test]
fn a_root_read_through_the_items_key_is_read_before_any_item_when_the_list_is_empty() {
    let Check::Walk(walk) =
        lowered("every items whose $params.m named by key is 1, if any, exists")
    else {
        panic!("not a walk");
    };
    let subject = json!({"items": []});
    let input = json!({});
    for (params, said) in [
        (json!({}), vec![(Cause::Absent, "$params.m is missing")]),
        (json!({"m": null}), vec![(Cause::Null, "$params.m is null")]),
        (
            json!({"m": 3}),
            vec![(Cause::Unusable, "$params.m is 3, which isn't an object")],
        ),
        (json!({"m": {}}), vec![]),
    ] {
        let context = ctx(&subject, &input, Some(&params));
        let roots = whose_roots(&walk, &outer(&context), false);
        let got: Vec<(Cause, &str)> = roots.iter().map(|r| (r.cause, r.text.as_str())).collect();
        assert_eq!(got, said, "{params}");
    }
}

#[test]
fn a_root_on_the_value_side_of_a_whose_is_left_to_each_item_when_the_list_is_empty() {
    for sentence in [
        "every items whose v is $params.m named by key, if any, exists",
        "every items whose v is at least $params.m named by key, if any, exists",
        "every items whose v is one of $params.m named by key, if any, exists",
        "every items whose tags contains $params.m named by key, if any, exists",
    ] {
        let Check::Walk(walk) = lowered(sentence) else {
            panic!("not a walk");
        };
        let subject = json!({"items": []});
        let input = json!({});
        for params in [json!({}), json!({"m": null}), json!({"m": 3})] {
            let context = ctx(&subject, &input, Some(&params));
            let roots = whose_roots(&walk, &outer(&context), false);
            let got: Vec<&str> = roots.iter().map(|r| r.text.as_str()).collect();
            assert!(got.is_empty(), "{sentence} {params} {got:?}");
        }
    }
}

#[test]
fn a_field_that_starts_at_a_for_alias_reads_the_alias_and_lists_no_entry_for_the_field() {
    let mut walk = every(&["tests"], Vec::new(), equals(json!("ok")), false);
    walk.field = Some(Field {
        name: "e.sha of tests".to_string(),
        path: at(Start::Alias("e".to_string()), &["sha"]),
        that: 0,
    });
    let subject = json!({"tests": [{"sha": "bad"}, {"sha": "bad"}]});
    let input = json!({});
    let params = json!({});
    let env = json!({"sha": "ok"});
    let mut context = ctx(&subject, &input, Some(&params));
    context.aliases.insert(
        "e".to_string(),
        Located {
            value: &env,
            location: Location::input_root().key("envs").index(0),
        },
    );
    let out = run(&walk, &context);
    let names: Vec<&str> = out.verdict.inputs.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        (out.verdict.cause, names),
        (Cause::Satisfied, vec!["tests[]"])
    );
}

#[test]
fn a_field_that_starts_at_a_for_alias_reads_a_named_by_key_from_each_kept_item() {
    let mut walk = every(&["tests"], Vec::new(), equals(json!(1)), false);
    walk.field = Some(Field {
        name: "e named by k of tests".to_string(),
        path: Path {
            start: Start::Alias("e".to_string()),
            steps: vec![Step::Field(Box::new(at(Start::Subject, &["k"])))],
        },
        that: 0,
    });
    let subject = json!({"tests": [{"k": "a"}]});
    let input = json!({});
    let params = json!({});
    let env = json!({"a": 1, "b": 2});
    let mut context = ctx(&subject, &input, Some(&params));
    context.aliases.insert(
        "e".to_string(),
        Located {
            value: &env,
            location: Location::input_root().key("envs").index(0),
        },
    );
    assert_eq!(run(&walk, &context).verdict.cause, Cause::Satisfied);
}
