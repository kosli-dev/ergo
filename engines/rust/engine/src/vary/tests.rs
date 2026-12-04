use super::*;
use serde_json::json;

fn key(name: &str) -> PathStep {
    PathStep::Key(name.to_string())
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
        xs(&[Kind::Rotated(1), Kind::LastCopiedAtEnd, Kind::FirstCopiedAtStart])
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
    assert_eq!(kinds[..2], xs(&[Kind::LastCopiedAtEnd, Kind::FirstCopiedAtStart]));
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
fn within_keeps_only_the_lists_and_objects_on_the_path_to_a_place() {
    let input = json!({"ps": [{"cs": [1, 2], "ds": [3, 4]}]});
    let within = vec![vec![key("ps"), PathStep::Index(0), key("cs"), PathStep::Index(1)]];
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
