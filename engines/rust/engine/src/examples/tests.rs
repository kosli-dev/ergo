use super::*;

fn tried(changed: &str, problems: &[&str]) -> Tried {
    Tried {
        changed: changed.to_string(),
        problems: problems.iter().map(|problem| problem.to_string()).collect(),
        shown: BTreeSet::new(),
    }
}

fn five() -> Vec<Tried> {
    vec![
        tried("xs is now 1", &["the report says a"]),
        tried("xs is now 2", &[]),
        tried("xs is now 3", &["the report says b", "no line says c"]),
        tried("xs is now 4", &["the report says d"]),
        tried("xs is now 5", &["the report says e"]),
    ]
}

fn style(show: Show) -> Style {
    Style {
        color: false,
        glyphs: true,
        show,
    }
}

#[test]
fn the_variations_that_broke_an_example_are_listed_in_order_each_with_everything_that_did_not_agree()
 {
    assert_eq!(
        listed(&five(), None, Some(3)),
        [
            "  xs is now 1",
            "    the report says a",
            "  xs is now 3",
            "    the report says b",
            "    no line says c",
            "  xs is now 4",
            "    the report says d",
            "  and 1 more",
        ]
    );
}

#[test]
fn and_n_more_counts_every_variation_that_broke_the_example_and_is_not_listed() {
    assert_eq!(
        listed(&five(), None, Some(1)),
        ["  xs is now 1", "    the report says a", "  and 3 more"]
    );
    assert_eq!(listed(&five(), None, None).len(), 9);
    assert_eq!(listed(&five(), None, Some(4)).len(), 9);
}

#[test]
fn on_a_terminal_each_variation_is_marked_and_show_all_lists_the_ones_that_agree_too() {
    assert_eq!(
        listed(&five(), Some(&style(Show::Failed)), Some(1)),
        ["  ✗ xs is now 1", "    the report says a", "  and 3 more"]
    );
    assert_eq!(
        listed(&five(), Some(&style(Show::All)), Some(2)),
        [
            "  ✗ xs is now 1",
            "    the report says a",
            "  ✓ xs is now 2",
            "  and 3 more",
        ]
    );
}

#[test]
fn a_variation_and_what_did_not_agree_are_escaped_on_a_terminal() {
    let odd = vec![tried("xs is now \"\u{1b}\"", &["the report says \u{1b}"])];
    assert_eq!(
        listed(&odd, Some(&style(Show::Failed)), Some(3)),
        ["  ✗ xs is now \"\\u{1b}\"", "    the report says \\u{1b}"]
    );
}

#[test]
fn an_example_whose_variations_all_agree_lists_none_unless_show_is_all() {
    let agreed = vec![tried("xs is now 1", &[]), tried("xs is now 2", &[])];
    assert!(listed(&agreed, None, Some(3)).is_empty());
    assert!(listed(&agreed, Some(&style(Show::Failed)), Some(3)).is_empty());
    assert_eq!(
        listed(&agreed, Some(&style(Show::All)), Some(3)),
        ["  ✓ xs is now 1", "  ✓ xs is now 2"]
    );
}

fn two_deployments_policy() -> Value {
    json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"deployment": {"from": "deployments", "identified_by": "id"}},
        "requirements": {"four_eyes": {"subject": "deployment", "checks": {
            "c": "approver does not equal author",
            "has_ticket": "ticket exists"
        }}}
    })
}

fn tried_on(outcome: Value, inputs: &[Value]) -> Vec<Vec<String>> {
    let policy = two_deployments_policy();
    let variations: Vec<Variation> = inputs
        .iter()
        .map(|input| Variation {
            input: input.clone(),
            edits: Vec::new(),
        })
        .collect();
    let reports: Vec<Value> = variations
        .iter()
        .map(|variation| crate::report(&variation.input, &policy, &json!({})))
        .collect();
    let example = Example {
        name: "e".to_string(),
        input: json!({}),
        params: json!({}),
        outcome,
        variations: Some(Ok(variations.clone())),
    };
    varied(&example, &variations, &mut reports.iter(), &policy)
        .1
        .into_iter()
        .map(|one| one.problems)
        .collect()
}

#[test]
fn a_variation_that_breaks_two_rows_names_both_and_says_each_row_once() {
    let both = json!({"deployments": [
        {"id": "d1", "author": "ann", "approver": "ann", "ticket": "t1"},
        {"id": "d2", "author": "ann", "approver": "ann", "ticket": "t2"}
    ]});
    assert_eq!(
        tried_on(
            json!([{"four_eyes": ["deployment d1 passes c", "deployment d2 passes c"]}]),
            &[both]
        ),
        [[
            "the report says deployment d1 fails c because approver is \"ann\", and author is \"ann\"",
            "the report says deployment d2 fails c because approver is \"ann\", and author is \"ann\"",
        ]]
    );
}

#[test]
fn a_variation_that_breaks_a_status_line_also_names_the_row_with_its_message() {
    let no_ticket = json!({"deployments": [
        {"id": "d1", "author": "ann", "approver": "bob"},
        {"id": "d2", "author": "ann", "approver": "bob", "ticket": "t2"}
    ]});
    assert_eq!(
        tried_on(json!(["four_eyes is met"]), &[no_ticket]),
        [[
            "the report says four_eyes is not met",
            "no line says deployment d1 fails has_ticket because ticket is missing",
        ]]
    );
}
