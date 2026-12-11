use super::*;
use serde_json::json;

fn path(text: &str) -> s::Path {
    s::parse_path(text).unwrap()
}

fn key(text: &str) -> Step {
    Step::Key(text.to_string())
}

fn it(position: Option<s::Position>) -> s::Path {
    s::Path {
        position,
        start: s::Start::That,
        steps: Vec::new(),
    }
}

fn lowered(scope: &Scope, text: &str) -> path::Path {
    scope.path(&path(text)).unwrap()
}

fn part(steps: &[&str], id: Option<&[&str]>) -> PartDef {
    PartDef {
        steps: steps.iter().map(|k| key(k)).collect(),
        id: id.map(|ids| ids.iter().map(|k| key(k)).collect()),
    }
}

fn scope() -> Scope {
    Scope::new()
        .with_part("cov", part(&["d", "b"], Some(&["id"])))
        .with_parent(
            "artifact",
            BTreeMap::from([("att".to_string(), part(&["a", "t"], None))]),
        )
        .with_for_alias("pr")
}

#[test]
fn a_bare_first_key_is_a_field_of_the_subject() {
    let p = lowered(&Scope::new(), "a1.b");
    assert_eq!(p.start, Start::Subject);
    assert_eq!(p.steps, [key("a1"), key("b")]);
}

#[test]
fn it_is_the_subject_and_params_and_input_start_there() {
    let p = Scope::new().path(&it(None)).unwrap();
    assert_eq!((p.start, p.steps), (Start::Subject, vec![]));
    let p = lowered(&Scope::new(), "$params.k.j");
    assert_eq!(
        (p.start, p.steps),
        (Start::Params, vec![key("k"), key("j")])
    );
    let p = lowered(&Scope::new(), "$input.k");
    assert_eq!((p.start, p.steps), (Start::Input, vec![key("k")]));
}

#[test]
fn a_dot_always_reads_a_field_even_when_an_alias_has_the_name() {
    let p = lowered(&scope(), ".cov.x");
    assert_eq!(p.start, Start::Own);
    assert_eq!(p.steps, [key("cov"), key("x")]);
    let p = lowered(&scope(), ".artifact.x");
    assert_eq!(p.start, Start::Own);
    assert_eq!(p.steps, [key("artifact"), key("x")]);
    let p = lowered(&scope(), ".pr.x");
    assert_eq!(p.start, Start::Own);
    let p = lowered(&scope(), ".free.x");
    assert_eq!(p.start, Start::Subject);
    let p = lowered(&Scope::new(), ".empty");
    assert_eq!(p.steps, [key("empty")]);
}

#[test]
fn a_part_alias_starts_at_the_part_with_its_id() {
    let p = lowered(&scope(), "cov.x");
    let Start::Part(found) = p.start else {
        panic!("not a part");
    };
    assert_eq!(found.name, "cov");
    assert_eq!(found.base, Start::Subject);
    assert_eq!(found.steps, [key("d"), key("b")]);
    assert_eq!(found.id, Some(vec![key("id")]));
    assert_eq!(p.steps, [key("x")]);
}

#[test]
fn a_parent_name_starts_at_the_parent_and_a_part_of_it_at_the_part() {
    let p = lowered(&scope(), "artifact.owner");
    assert_eq!(p.start, Start::Alias("artifact".into()));
    assert_eq!(p.steps, [key("owner")]);
    let p = lowered(&scope(), "artifact.att.n");
    let Start::Part(found) = p.start else {
        panic!("not a part");
    };
    assert_eq!(found.name, "artifact.att");
    assert_eq!(found.base, Start::Alias("artifact".into()));
    assert_eq!(p.steps, [key("n")]);
    let p = lowered(&scope(), "artifact");
    assert_eq!(
        (p.start, p.steps),
        (Start::Alias("artifact".into()), vec![])
    );
}

#[test]
fn a_bare_field_in_front_of_a_list_named_like_a_for_alias_reads_the_alias_and_a_dotted_one_the_item()
 {
    let scope = Scope::new().with_for_alias("e");
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    let field_of = |text: &str| match lower(text) {
        Ok(Check::Walk(walk)) => walk.field.map(|field| field.path),
        _ => panic!("{text:?} doesn't lower to a walk"),
    };
    let bare = field_of(r#"every e.sha of tests whose kind is "unit" is "ok""#).unwrap();
    assert_eq!(bare.start, Start::Alias("e".to_string()));
    assert_eq!(bare.steps, [key("sha")]);
    assert_eq!(
        field_of(r#"every .e.sha of tests whose kind is "unit" is "ok""#),
        Some(scope.in_item().left_path(&path("e.sha")).unwrap())
    );
}

#[test]
fn a_named_by_key_after_a_for_alias_in_front_of_a_list_reads_the_item() {
    let scope = Scope::new().with_for_alias("e");
    let check = lower_assertion(
        &s::parse_check(r#"every e named by k of tests whose kind is "unit" is 1"#)
            .unwrap()
            .assertions[0],
        &scope,
    );
    let Ok(Check::Walk(walk)) = check else {
        panic!("{check:?}");
    };
    let field = walk.field.unwrap().path;
    assert_eq!(field.start, Start::Alias("e".to_string()));
    assert_eq!(
        field.steps,
        [Step::Field(Box::new(
            scope.in_item().left_path(&path("k")).unwrap()
        ))]
    );
}

#[test]
fn a_sort_key_named_like_a_part_or_a_parent_is_a_field_of_the_item() {
    let item = scope().in_item();
    for (text, first) in [("cov.s", "cov"), ("artifact.s", "artifact")] {
        let written = path(text);
        let p = item
            .item_scope_for_sort_key(&written)
            .path(&item.sort_key_path(&written))
            .unwrap();
        assert_eq!(p.start, Start::Own, "{text}");
        assert_eq!(p.steps, [key(first), key("s")], "{text}");
    }
}

#[test]
fn a_for_alias_starts_at_the_alias() {
    let p = lowered(&scope(), "pr.author");
    assert_eq!(p.start, Start::Alias("pr".into()));
}

#[test]
fn the_left_of_a_condition_reads_parts_but_never_parents_or_for_aliases() {
    let left = |text: &str| scope().left_path(&path(text)).unwrap();
    assert!(matches!(left("cov.x").start, Start::Part(_)));
    let p = left("artifact.owner");
    assert_eq!(p.start, Start::Own);
    assert_eq!(p.steps, [key("artifact"), key("owner")]);
    assert_eq!(left("pr.author").start, Start::Own);
    assert_eq!(left("free.author").start, Start::Subject);
    assert!(matches!(left(".cov.x").start, Start::Own));
}

#[test]
fn steps_read_keys_brackets_indexes_and_refs() {
    let p = lowered(&Scope::new(), "a1.\"b c\"[\"k\"][2].d");
    assert_eq!(
        p.steps,
        [key("a1"), key("b c"), key("k"), Step::Index(2), key("d")]
    );
    let p = lowered(&Scope::new(), "m named by $params.k.v");
    assert_eq!(
        p.steps,
        [
            key("m"),
            Step::Ref(Box::new(path::Path {
                start: Start::Params,
                steps: vec![key("k")]
            })),
            key("v")
        ]
    );
    let p = lowered(&Scope::new(), "m[$input.k]");
    assert!(matches!(&p.steps[1], Step::Ref(r) if r.start == Start::Input));
}

#[test]
fn a_bare_name_after_named_by_is_a_field_step_unless_an_alias_has_the_name() {
    let p = lowered(&Scope::new(), "m named by sev");
    assert!(matches!(&p.steps[1], Step::Field(f) if f.steps == [key("sev")]));
    let p = lowered(&scope(), "m named by pr");
    assert!(matches!(&p.steps[1], Step::Ref(r) if r.start == Start::Alias("pr".into())));
}

#[test]
fn named_by_a_part_alias_is_written_wrong() {
    assert_eq!(
        scope().path(&path("m named by cov")).unwrap_err(),
        ["\"named by cov\" reads a part, which isn't supported yet"]
    );
}

#[test]
fn positions_become_a_last_step_counting_from_zero() {
    assert_eq!(
        lowered(&Scope::new(), "first of xs").steps,
        [key("xs"), Step::Index(0)]
    );
    assert_eq!(
        lowered(&Scope::new(), "item 3 of xs.ys").steps,
        [key("xs"), key("ys"), Step::Index(2)]
    );
    let p = Scope::new().path(&it(Some(s::Position::First))).unwrap();
    assert_eq!(p.steps, [Step::Index(0)]);
}

#[test]
fn a_last_position_and_one_counted_from_the_end_are_not_read_yet() {
    for text in ["last of xs", "item 2 from last of xs"] {
        let problems = Scope::new().path(&path(text)).unwrap_err();
        assert_eq!(
            problems,
            [
                "\"last of\" isn't supported yet here: pick the item on a for line, like \"for: last of commits as commit\""
            ]
        );
    }
}

#[test]
fn a_position_past_the_largest_a_float_holds_is_written_wrong() {
    let mut written = path("xs");
    written
        .steps
        .push(s::Step::Index("9007199254740992".to_string()));
    assert_eq!(
        Scope::new().path(&written).unwrap_err(),
        ["9007199254740992 can't be a list position"]
    );
    let picked = s::Position::Item {
        number: "9007199254740992".to_string(),
        from_last: false,
    };
    assert_eq!(
        Scope::new().path(&it(Some(picked))).unwrap_err(),
        ["9007199254740992 can't be a list position"]
    );
    assert_eq!(
        lowered(&Scope::new(), "xs[9007199254740991]").steps,
        [key("xs"), Step::Index(9_007_199_254_740_991)]
    );
    let zero = s::Position::Item {
        number: "0".to_string(),
        from_last: false,
    };
    assert!(Scope::new().path(&it(Some(zero))).is_err());
}

#[test]
fn the_aliases_a_scope_knows_are_listed_sorted_and_once() {
    assert_eq!(scope().aliases(), ["artifact", "cov", "pr"]);
    assert_eq!(scope().parts().keys().collect::<Vec<_>>(), ["cov"]);
}

#[test]
fn a_part_path_keeps_its_first_key_and_rejects_params_input_and_that() {
    let steps = part_steps(&path("d.b[1]")).unwrap();
    assert_eq!(steps, [key("d"), key("b"), Step::Index(1)]);
    assert_eq!(
        part_steps(&path("$params.x")).unwrap_err(),
        ["a part reads inside its subject, so it can't start at $params or $input"]
    );
    assert_eq!(
        part_steps(&path("$input.x")).unwrap_err(),
        ["a part reads inside its subject, so it can't start at $params or $input"]
    );
    assert_eq!(
        part_steps(&it(None)).unwrap_err(),
        ["that can only start a condition: write that first, like that is not empty"]
    );
    assert_eq!(
        part_steps(&path("a1 named by foo")).unwrap_err(),
        ["unknown alias foo"]
    );
}

#[test]
fn values_keep_their_type_and_numbers_as_they_were_written() {
    let scope = Scope::new();
    assert_eq!(
        scope.value(&s::Value::String("a".into())).unwrap(),
        json!("a")
    );
    assert_eq!(scope.value(&s::Value::True).unwrap(), json!(true));
    assert_eq!(scope.value(&s::Value::False).unwrap(), json!(false));
    assert_eq!(scope.value(&s::Value::Null).unwrap(), Value::Null);
    let number = scope.value(&s::Value::Number("1.50".into())).unwrap();
    assert_eq!(number.to_string(), "1.50");
    let number = scope.value(&s::Value::Number("1e2".into())).unwrap();
    assert_eq!(crate::value::equal(&number, &json!(100)), Some(true));
}

#[test]
fn a_number_a_float_cannot_hold_is_written_wrong() {
    let scope = Scope::new();
    for text in ["1e400", "-1e400", "1e-400"] {
        assert_eq!(
            scope.value(&s::Value::Number(text.into())).unwrap_err(),
            [format!("number out of range: {text}")],
            "{text}"
        );
    }
    for text in [
        "0",
        "0.0",
        "-0",
        "2.22507385850721e-308",
        "1.79769313486231e308",
        "0e500",
        "1.50000000000000000000",
    ] {
        assert!(
            scope.value(&s::Value::Number(text.into())).is_ok(),
            "{text}"
        );
    }
}

#[test]
fn a_number_with_more_than_15_significant_digits_is_written_wrong() {
    let scope = Scope::new();
    for text in [
        "1234567890.1209567890",
        "12345678901234567890",
        "2.2250738585072014e-308",
        "1.7976931348623157e308",
    ] {
        assert_eq!(
            scope.value(&s::Value::Number(text.into())).unwrap_err(),
            [format!(
                "number with more than 15 significant digits: {text}"
            )],
            "{text}"
        );
    }
}

fn condition(text: &str) -> s::Condition {
    let line = s::parse_from(&format!("xs whose {text}")).unwrap();
    match line.whose.into_iter().next().unwrap() {
        s::FromCondition::Condition(condition) => condition,
        other => panic!("{other:?}"),
    }
}

#[test]
fn exists_and_does_not_exist_lower_to_present_and_missing() {
    let Check::Present(found) = lower_condition(&condition("x exists"), &Scope::new()).unwrap()
    else {
        panic!("not present");
    };
    assert!(!found.missing);
    assert_eq!(found.path.steps, [key("x")]);
    let Check::Present(found) =
        lower_condition(&condition("x does not exist"), &Scope::new()).unwrap()
    else {
        panic!("not present");
    };
    assert!(found.missing);
}

#[test]
fn the_left_side_of_a_condition_is_read_without_parents() {
    let Check::Present(found) = lower_condition(&condition("artifact.x exists"), &scope()).unwrap()
    else {
        panic!("not present");
    };
    assert_eq!(found.path.start, Start::Own);
    assert_eq!(found.path.steps, [key("artifact"), key("x")]);
}

#[test]
fn a_problem_in_the_path_of_a_condition_comes_back() {
    assert_eq!(
        lower_condition(&condition("xs[9007199254740992] exists"), &Scope::new()).unwrap_err(),
        ["9007199254740992 can't be a list position"]
    );
}

#[test]
fn a_count_or_a_plus_on_the_right_of_a_from_condition_is_read_into_a_tally() {
    for text in [
        "x is at least count of ys",
        "x equals y plus 1",
        "x is less than sum of ys.n",
    ] {
        assert!(
            matches!(
                lower_condition(&condition(text), &Scope::new()),
                Ok(Check::Tally(_))
            ),
            "{text}"
        );
    }
}

#[test]
fn a_count_on_the_left_of_a_from_condition_never_reads_a_parent() {
    let Ok(Check::Tally(found)) =
        lower_condition(&condition("count of artifact.xs is at least 1"), &scope())
    else {
        panic!("not a tally");
    };
    let paths = found.paths();
    assert_eq!(paths[0].start, Start::Own);
    assert_eq!(paths[0].steps, [key("artifact"), key("xs")]);
}

#[test]
fn both_paths_of_an_elapsed_time_on_the_left_of_a_whose_are_fields_of_the_item_whatever_their_first_name()
 {
    for (text, first) in [
        ("days elapsed from artifact.t to t is at most 1", "artifact"),
        ("days elapsed from s to artifact.u is at most 1", "artifact"),
        ("days elapsed from cov.t to t is at most 1", "cov"),
        ("days elapsed from pr.t to t is at most 1", "pr"),
    ] {
        let Ok(Check::Tally(found)) = lower_condition(&condition(text), &scope().in_item()) else {
            panic!("not a tally: {text}");
        };
        let paths = found.paths();
        assert!(
            paths
                .iter()
                .all(|p| matches!(p.start, Start::Own | Start::Subject)),
            "{text}: {paths:?}"
        );
        assert!(
            paths
                .iter()
                .any(|p| p.start == Start::Own && p.steps.first() == Some(&key(first))),
            "{text}: {paths:?}"
        );
    }
}

#[test]
fn a_count_on_the_left_is_read_into_a_tally() {
    assert!(matches!(
        lower_condition(&condition("count of xs is at least 1"), &Scope::new()),
        Ok(Check::Tally(_))
    ));
    assert!(matches!(
        lower_condition(&condition("sum of xs.n is between 1 and 2"), &Scope::new()),
        Ok(Check::Tally(_))
    ));
}

#[test]
fn a_walk_counts_each_name_and_position_but_not_input_or_params() {
    let steps = |text: &str| walk_steps(&Scope::new().on_subject().path(&path(text)).unwrap());
    assert_eq!(steps("k1.k2.k3"), 3);
    assert_eq!(steps("first of k1.k2"), 3);
    assert_eq!(steps("$input.k1.k2"), 2);
    assert_eq!(steps("$params.k1"), 1);
}

#[test]
fn a_walk_of_ten_steps_reads_and_one_of_eleven_is_written_wrong() {
    let ten = path::Path {
        start: Start::Subject,
        steps: (1..=10).map(|n| Step::Key(format!("k{n}"))).collect(),
    };
    assert_eq!(walk_too_long(&ten), None);
    let mut eleven = ten.clone();
    eleven.steps.push(Step::Key("k11".into()));
    assert_eq!(
        walk_too_long(&eleven).as_deref(),
        Some("\"every\" and \"some\" over more than ten steps aren't supported yet")
    );
}

#[test]
fn a_field_in_front_of_a_list_with_a_whose_counts_the_steps_of_the_list_and_the_field_together() {
    let scope = Scope::new();
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    let too_long = Some(vec![
        "\"every\" and \"some\" over more than ten steps aren't supported yet".to_string(),
    ]);
    for text in [
        r#"count of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1"#,
        r#"sum of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1"#,
        r#"count of distinct k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1"#,
        r#"count of m of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 whose kind is "unit" is 1"#,
        r#"every distinct k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1"#,
        r#"every k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1"#,
        r#"some k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 of tests whose kind is "unit" is 1"#,
        r#"every m of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10.k11 whose kind is "unit" is 1"#,
    ] {
        assert_eq!(lower(text).err(), too_long, "{text:?}");
    }
    for text in [
        r#"count of k1.k2.k3.k4.k5.k6.k7.k8.k9 of tests whose kind is "unit" is 1"#,
        r#"every distinct k1.k2.k3.k4.k5.k6.k7.k8.k9 of tests whose kind is "unit" is 1"#,
        r#"some m of k1.k2.k3.k4.k5.k6.k7.k8.k9 whose kind is "unit" is 1"#,
    ] {
        assert!(lower(text).is_ok(), "{text:?}: {:?}", lower(text).err());
    }
}

#[test]
fn an_alias_is_a_step_and_a_part_counts_its_own_path_in_place_of_its_alias() {
    let alias = path::Path {
        start: Start::Alias("z".into()),
        steps: (1..=10).map(|n| Step::Key(format!("k{n}"))).collect(),
    };
    assert_eq!(walk_steps(&alias), 11);
    let part = path::Path {
        start: Start::Part(Box::new(PartStart {
            name: "x".into(),
            base: Start::Subject,
            steps: (1..=10).map(|n| Step::Key(format!("k{n}"))).collect(),
            id: None,
        })),
        steps: vec![Step::Key("z".into())],
    };
    assert_eq!(walk_steps(&part), 11);
}

#[test]
fn lookup_all_turns_every_kind_on_and_none_turns_every_kind_off() {
    assert_eq!(
        Lookup::ALL,
        Lookup {
            parents: true,
            parts: true,
            aliases: true
        }
    );
    assert_eq!(
        Lookup::NONE,
        Lookup {
            parents: false,
            parts: false,
            aliases: false
        }
    );
}

#[test]
fn member_of_ends_the_walked_path_with_its_members_and_is_not_one_of_the_ten_steps() {
    let scope = Scope::new();
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    let Ok(Check::Walk(walk)) = lower("every member of xs.y is 1") else {
        panic!("not a walk");
    };
    assert_eq!(walk.path.steps, vec![key("xs"), key("y"), Step::Members]);
    let Ok(Check::Walk(walk)) = lower("every xs is 1") else {
        panic!("not a walk");
    };
    assert_eq!(walk.path.steps, vec![key("xs")]);
    let Ok(Check::Tally(tally)) = lower("count of member of xs is 1") else {
        panic!("not a tally");
    };
    let counted = tally.counted_paths();
    assert_eq!(counted.len(), 1);
    assert_eq!(counted[0].steps, vec![key("xs"), Step::Members]);
    assert!(lower("every member of k1.k2.k3.k4.k5.k6.k7.k8.k9.k10 is 1").is_ok());
    let assertion = s::parse_check("m is 1").unwrap().assertions.remove(0);
    let Ok(Check::For(line)) = lower_for(
        &s::parse_for("every member of xs as m").unwrap(),
        &[assertion],
        &["c".to_string()],
        &scope,
    ) else {
        panic!("not a for line");
    };
    assert_eq!(line.items[0].path.steps, vec![key("xs"), Step::Members]);
}

#[test]
fn a_field_of_the_items_a_whose_keeps_lowers_in_a_tally_after_distinct_and_after_every_or_some() {
    let scope = Scope::new();
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    for text in [
        r#"sum of cost of tests whose kind is "unit" is at most 15"#,
        r#"count of distinct status of tests whose kind is "unit" is 2"#,
        r#"every status of tests whose kind is "unit" is "passed""#,
        r#"some status that is not "x" of tests whose kind is "unit" is "passed""#,
        r#"every status of tests is "passed""#,
    ] {
        assert!(lower(text).is_ok(), "{text:?}: {:?}", lower(text).err());
    }
}

#[test]
fn every_distinct_before_a_field_of_the_items_a_whose_keeps_lowers_to_a_distinct_walk_of_the_field()
{
    let scope = Scope::new();
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    for text in [
        r#"every distinct status of tests whose kind is "unit" is "passed""#,
        r#"every distinct status that is not "x" of tests whose kind is "unit", if any, is "passed""#,
        r#"some distinct commits.sha of prs whose state is "merged" is "ok""#,
    ] {
        let Ok(Check::Walk(walk)) = lower(text) else {
            panic!("{text:?}: {:?}", lower(text).err());
        };
        assert!(walk.distinct, "{text:?}");
        assert!(walk.field.is_some(), "{text:?}");
    }
}

#[test]
fn a_tally_of_a_field_of_the_items_a_whose_keeps_counts_the_dot_path_of_the_field_over_the_kept_items()
 {
    let scope = Scope::new();
    let counted = |text: &str| -> crate::ops::tally::Counted {
        let lowered = lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
        let Ok(Check::Tally(tally)) = lowered else {
            panic!("{text:?}: {:?}", lowered.err());
        };
        let crate::ops::tally::Side::Derived(derived) = tally.left else {
            panic!("{text:?}: no derived left side");
        };
        let [crate::ops::tally::Term::Counted(counted)] = derived.terms.as_slice() else {
            panic!("{text:?}: not one counted term");
        };
        counted.clone()
    };
    let kept = counted(r#"count of status that is "passed" of tests whose kind is "unit" is 1"#);
    let dotted = counted(r#"count of tests.status that is "passed" is 1"#);
    let items = counted(r#"count of tests whose kind is "unit" is 1"#);
    assert_eq!(kept.path, dotted.path);
    assert_eq!(kept.whose, dotted.whose);
    let keep = kept.keep.expect("no items kept");
    assert_eq!(keep.list, items.path);
    assert_eq!(keep.whose, items.whose);
    assert_eq!(
        keep.name,
        r#"status that is "passed" of tests whose kind is "unit""#
    );
    assert_eq!(dotted.keep, None);
    let summed = counted(r#"sum of distinct costs.usd of prs whose state is "merged" is 1"#);
    assert!(summed.distinct);
    assert_eq!(summed.kind, crate::ops::tally::Kind::Sum);
    assert_eq!(summed.path, counted("sum of prs.costs.usd is 1").path);
}

#[test]
fn a_named_by_in_front_of_a_list_with_a_whose_lowers_to_a_walk() {
    let scope = Scope::new();
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    for text in [
        r#"every m named by key of tests whose kind is "unit" is 1"#,
        r#"some m named by $params.k of tests whose kind is "unit" is 1"#,
        r#"every m named by $input.k of tests whose kind is "unit", if any, is 1"#,
        r#"every m[key] of tests whose kind is "unit" is 1"#,
        r#"every m[$params.k].v of tests whose kind is "unit" is 1"#,
        r#"every m named by key that exists of tests whose kind is "unit", if any, is 1"#,
        r#"every m that is not n named by $input.k of tests whose kind is "unit" is 1"#,
        r#"every m that is in $params.ls[$params.k] of tests whose kind is "unit" is 1"#,
    ] {
        assert!(
            matches!(lower(text), Ok(Check::Walk(_))),
            "{text:?}: {:?}",
            lower(text).err()
        );
    }
    assert!(matches!(
        lower(r#"sum of m named by key of tests whose kind is "unit" is 1"#),
        Ok(Check::Tally(_))
    ));
}

#[test]
fn the_subjects_name_as_a_key_of_the_field_in_front_of_a_list_is_outside_a_relative_clause() {
    let scope = Scope::new().with_subject("pr");
    let problems = |text: &str| -> BTreeSet<String> {
        lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope)
            .err()
            .unwrap_or_default()
            .into_iter()
            .collect()
    };
    let whole = "named by pr: pr is the whole subject, so it can't name a key".to_string();
    assert_eq!(
        problems(r#"every m named by pr.key of tests whose kind is "unit" is 1"#),
        BTreeSet::from([whole.clone()])
    );
    assert_eq!(
        problems("every tests.m named by pr.key is 1"),
        BTreeSet::from([whole])
    );
    assert_eq!(
        problems(r#"every m that is not n named by pr.key of tests whose kind is "unit" is 1"#),
        BTreeSet::new()
    );
}

#[test]
fn a_field_in_front_of_a_list_is_what_the_walk_checks_on_each_item_the_whose_keeps() {
    let scope = Scope::new();
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    let Ok(Check::Walk(kept)) = lower(r#"every status of tests whose kind is "unit" is "passed""#)
    else {
        panic!("the field in front of the list doesn't lower to a walk");
    };
    let Ok(Check::Walk(items)) = lower(r#"every tests whose kind is "unit" is "passed""#) else {
        panic!("the walk doesn't lower");
    };
    assert_eq!(kept.path, items.path);
    assert_eq!(kept.whose, items.whose);
    assert_eq!(kept.check, items.check);
    assert_eq!(
        kept.field.map(|field| field.path),
        Some(scope.in_item().left_path(&path("status")).unwrap())
    );
    assert_eq!(items.field, None);
}

#[test]
fn a_that_in_front_of_the_list_keeps_the_items_by_their_field() {
    let scope = Scope::new();
    let lower = |text: &str| lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope);
    let Ok(Check::Walk(that)) =
        lower(r#"every status that is not "skipped" of tests whose kind is "unit" is "passed""#)
    else {
        panic!("the that in front of the list doesn't lower");
    };
    let Ok(Check::Walk(items)) = lower(r#"every tests whose kind is "unit" is "passed""#) else {
        panic!("the walk doesn't lower");
    };
    let Ok(Check::Walk(dotted)) = lower(r#"every tests.status that is not "skipped" is "passed""#)
    else {
        panic!("the dot path doesn't lower");
    };
    assert_eq!(that.whose[..1], items.whose[..]);
    assert_eq!(that.whose[1..], dotted.whose[..]);
    assert_eq!(that.field.map(|field| field.that), Some(1));
}

#[test]
fn a_field_of_the_items_a_whose_keeps_names_every_other_problem_of_its_check_too() {
    let scope = Scope::new();
    for text in [
        r#"every distinct status of tests whose kind is "unit" is at least count of tests"#,
        r#"some distinct status of tests whose kind is "unit" is at least sum of $params.x plus 1"#,
    ] {
        let problems: BTreeSet<String> =
            lower_assertion(&s::parse_check(text).unwrap().assertions[0], &scope)
                .err()
                .unwrap_or_default()
                .into_iter()
                .collect();
        assert_eq!(
            problems,
            BTreeSet::from([AFTER_QUANTIFIER.to_string()]),
            "{text:?}"
        );
    }
}
