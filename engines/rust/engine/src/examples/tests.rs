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
fn the_variations_that_broke_an_example_are_listed_in_order_each_with_what_did_not_agree() {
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
    assert_eq!(listed(&five(), None, None).len(), 10);
    assert_eq!(listed(&five(), None, Some(4)).len(), 10);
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
        [
            "  ✗ xs is now \"\\u{1b}\"",
            "    the report says \\u{1b}"
        ]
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
