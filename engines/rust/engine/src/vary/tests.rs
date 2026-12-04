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
