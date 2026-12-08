use super::*;
use ergo_policy_sentences::{parse_example_for, parse_when};
use serde_json::json;

fn run(
    for_line: Option<&str>,
    when: &str,
    input: &Value,
    params: &Value,
) -> Result<Vec<Variation>, String> {
    run_lines(for_line, &[when], input, params)
}

fn run_lines(
    for_line: Option<&str>,
    lines: &[&str],
    input: &Value,
    params: &Value,
) -> Result<Vec<Variation>, String> {
    run_with_values(for_line, lines, input, params, &json!({}))
}

fn run_with_values(
    for_line: Option<&str>,
    lines: &[&str],
    input: &Value,
    params: &Value,
    values: &Value,
) -> Result<Vec<Variation>, String> {
    let for_line = for_line.map(|line| parse_example_for(line).unwrap());
    let lines: Vec<WhenLine> = lines.iter().map(|line| parse_when(line).unwrap()).collect();
    make(
        for_line.as_ref(),
        &lines,
        input,
        params,
        values.as_object().unwrap(),
    )
}

fn said_with_values(
    for_line: Option<&str>,
    lines: &[&str],
    input: Value,
    values: Value,
) -> Vec<String> {
    run_with_values(for_line, lines, &input, &json!({}), &values)
        .unwrap()
        .into_iter()
        .map(|variation| variation.changed())
        .collect()
}

#[test]
fn a_named_value_of_any_shape_is_set_or_added_as_written() {
    let input = json!({"prs": [{"reviews": [{"by": "bob"}]}]});
    let values = json!({"own": {"by": "ann"}, "nothing": null, "pair": [1, 2]});
    assert_eq!(
        said_with_values(
            Some("every prs as pr"),
            &["pr.reviews gets the value own"],
            input.clone(),
            values.clone()
        ),
        [
            "prs[0].reviews is now [{\"by\": \"ann\"}, {\"by\": \"bob\"}]",
            "prs[0].reviews is now [{\"by\": \"bob\"}, {\"by\": \"ann\"}]",
        ]
    );
    assert_eq!(
        said_with_values(
            None,
            &[
                "prs[0].reviews becomes the value nothing",
                "prs[0].by becomes the value pair"
            ],
            json!({"prs": [{"reviews": [], "by": 0}]}),
            values
        ),
        ["prs[0].reviews is now null, and prs[0].by is now [1, 2]"]
    );
}

#[test]
fn a_name_that_is_not_in_tests_values_never_fits() {
    assert_eq!(
        run_with_values(
            None,
            &["x becomes the value own"],
            &json!({"x": 1}),
            &json!({}),
            &json!({"owner": 2})
        ),
        Err("the change doesn't fit the input: no value named own in tests.values".to_string())
    );
}

fn lines_said(for_line: Option<&str>, lines: &[&str], input: Value) -> Vec<String> {
    run_lines(for_line, lines, &input, &json!({}))
        .unwrap()
        .into_iter()
        .map(|variation| variation.changed())
        .collect()
}

fn lines_refusal(for_line: Option<&str>, lines: &[&str], input: Value) -> String {
    run_lines(for_line, lines, &input, &json!({})).unwrap_err()
}

fn inputs(for_line: Option<&str>, when: &str, input: Value) -> Vec<Value> {
    run(for_line, when, &input, &json!({}))
        .unwrap()
        .into_iter()
        .map(|variation| variation.input)
        .collect()
}

fn refusal(for_line: Option<&str>, when: &str, input: Value) -> String {
    run(for_line, when, &input, &json!({})).unwrap_err()
}

fn said(for_line: Option<&str>, when: &str, input: Value) -> Vec<String> {
    run(for_line, when, &input, &json!({}))
        .unwrap()
        .into_iter()
        .map(|variation| variation.changed())
        .collect()
}

fn one_deployment() -> Value {
    json!({"deployments": [{"id": "d1", "author": "ann", "approvers": ["bob", "cat"]}]})
}

fn two_deployments() -> Value {
    json!({"deployments": [
        {"id": "d1", "author": "ann", "approvers": ["bob", "cat"]},
        {"id": "d2", "author": "dan", "approvers": ["eve"]}
    ]})
}

fn approvers(lists: &[Value]) -> Value {
    let authors = ["ann", "dan"];
    let deployments: Vec<Value> = lists
        .iter()
        .enumerate()
        .map(|(n, list)| json!({"id": format!("d{}", n + 1), "author": authors[n], "approvers": list}))
        .collect();
    json!({"deployments": deployments})
}

#[test]
fn gets_adds_the_value_at_every_place_from_start_to_end() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "d.approvers gets \"Ann\"",
            one_deployment()
        ),
        [
            approvers(&[json!(["Ann", "bob", "cat"])]),
            approvers(&[json!(["bob", "Ann", "cat"])]),
            approvers(&[json!(["bob", "cat", "Ann"])]),
        ]
    );
}

#[test]
fn gets_on_an_empty_list_makes_one_variation() {
    assert_eq!(
        inputs(None, "approvers gets \"Ann\"", json!({"approvers": []})),
        [json!({"approvers": ["Ann"]})]
    );
}

#[test]
fn a_path_value_is_read_on_the_input_as_written() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "d.approvers gets d.author",
            one_deployment()
        )[1],
        approvers(&[json!(["bob", "ann", "cat"])])
    );
}

#[test]
fn a_value_can_be_read_from_the_params() {
    let made = run(
        None,
        "owner becomes $params.name",
        &json!({"owner": "ann"}),
        &json!({"name": "bob"}),
    )
    .unwrap();
    assert_eq!(made[0].input, json!({"owner": "bob"}));
}

#[test]
fn becomes_on_its_own_sets_the_value_null_included() {
    assert_eq!(
        inputs(
            None,
            "deployments[0].author becomes \"zed\"",
            json!({"deployments": [{"author": "ann"}]})
        ),
        [json!({"deployments": [{"author": "zed"}]})]
    );
    assert_eq!(
        inputs(None, "p.b becomes null", json!({"p": {"b": [1]}})),
        [json!({"p": {"b": null}})]
    );
    assert_eq!(
        inputs(None, "p becomes b", json!({"p": 1, "b": {"c": [2]}})),
        [json!({"p": {"c": [2]}, "b": {"c": [2]}})]
    );
}

#[test]
fn goes_missing_on_its_own_removes_the_field() {
    assert_eq!(
        inputs(None, "p.b goes missing", json!({"p": {"b": 1, "c": 2}})),
        [json!({"p": {"c": 2}})]
    );
}

#[test]
fn every_becomes_replaces_each_item_in_one_variation() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "every d.approvers becomes d.author",
            one_deployment()
        ),
        [approvers(&[json!(["ann", "ann"])])]
    );
}

#[test]
fn one_of_becomes_replaces_one_item_at_a_time_in_list_order() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "one of d.approvers becomes d.author",
            one_deployment()
        ),
        [
            approvers(&[json!(["ann", "cat"])]),
            approvers(&[json!(["bob", "ann"])]),
        ]
    );
}

#[test]
fn an_item_that_goes_missing_leaves_the_list() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "every d.approvers goes missing",
            one_deployment()
        ),
        [approvers(&[json!([])])]
    );
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "one of d.approvers goes missing",
            one_deployment()
        ),
        [approvers(&[json!(["cat"])]), approvers(&[json!(["bob"])])]
    );
}

#[test]
fn every_and_one_of_change_the_value_the_path_ends_at_in_each_item() {
    let input = json!({"reviews": [{"state": "ok", "by": "a"}, {"state": "no", "by": "b"}]});
    assert_eq!(
        inputs(None, "one of reviews.state goes missing", input.clone()),
        [
            json!({"reviews": [{"by": "a"}, {"state": "no", "by": "b"}]}),
            json!({"reviews": [{"state": "ok", "by": "a"}, {"by": "b"}]}),
        ]
    );
    assert_eq!(
        inputs(None, "every reviews.state becomes 1", input),
        [json!({"reviews": [{"state": 1, "by": "a"}, {"state": 1, "by": "b"}]})]
    );
}

#[test]
fn every_on_the_for_line_and_one_of_in_the_when_line_make_every_combination() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "one of d.approvers becomes d.author",
            two_deployments()
        ),
        [
            approvers(&[json!(["ann", "cat"]), json!(["dan"])]),
            approvers(&[json!(["bob", "ann"]), json!(["dan"])]),
        ]
    );
}

#[test]
fn one_of_on_the_for_line_changes_one_item_and_leaves_the_others_as_written() {
    assert_eq!(
        inputs(
            Some("one of deployments as d"),
            "one of d.approvers becomes d.author",
            two_deployments()
        ),
        [
            approvers(&[json!(["ann", "cat"]), json!(["eve"])]),
            approvers(&[json!(["bob", "ann"]), json!(["eve"])]),
            approvers(&[json!(["bob", "cat"]), json!(["dan"])]),
        ]
    );
}

#[test]
fn the_first_place_changes_slowest() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "d.approvers gets \"x\"",
            approvers(&[json!(["a"]), json!(["b"])])
        ),
        [
            approvers(&[json!(["x", "a"]), json!(["x", "b"])]),
            approvers(&[json!(["x", "a"]), json!(["b", "x"])]),
            approvers(&[json!(["a", "x"]), json!(["x", "b"])]),
            approvers(&[json!(["a", "x"]), json!(["b", "x"])]),
        ]
    );
}

#[test]
fn a_position_changes_only_that_item() {
    assert_eq!(
        inputs(
            Some("last of deployments as d"),
            "first of d.approvers becomes \"x\"",
            two_deployments()
        ),
        [approvers(&[json!(["bob", "cat"]), json!(["x"])])]
    );
    assert_eq!(
        inputs(
            Some("item 1 of deployments as d"),
            "item 1 from last of d.approvers goes missing",
            two_deployments()
        ),
        [approvers(&[json!(["bob"]), json!(["eve"])])]
    );
}

#[test]
fn a_position_on_the_for_line_counts_the_items_its_walk_reads() {
    let input = json!({"ds": [{"rs": []}, {"rs": [{"n": 1}, {"n": 2}]}, {"rs": [{"n": 3}]}]});
    assert_eq!(
        inputs(Some("item 3 of ds.rs as r"), "r.n becomes 0", input),
        [json!({"ds": [{"rs": []}, {"rs": [{"n": 1}, {"n": 2}]}, {"rs": [{"n": 0}]}]})]
    );
}

#[test]
fn a_second_item_is_walked_again_for_each_item_of_the_first() {
    let input = json!({"deployments": [
        {"reviews": [{"approvers": []}, {"approvers": ["b"]}]},
        {"reviews": [{"approvers": ["c"]}]}
    ]});
    assert_eq!(
        inputs(
            Some("every deployments as d, one of d.reviews as r"),
            "r.approvers becomes 0",
            input
        ),
        [
            json!({"deployments": [
                {"reviews": [{"approvers": 0}, {"approvers": ["b"]}]},
                {"reviews": [{"approvers": 0}]}
            ]}),
            json!({"deployments": [
                {"reviews": [{"approvers": []}, {"approvers": 0}]},
                {"reviews": [{"approvers": 0}]}
            ]}),
        ]
    );
}

#[test]
fn member_of_changes_the_members_of_an_object_in_key_order() {
    let input = json!({"statuses": {"sign-off": "FAILED", "build": "DONE"}});
    assert_eq!(
        inputs(
            None,
            "every member of statuses becomes \"X\"",
            input.clone()
        ),
        [json!({"statuses": {"build": "X", "sign-off": "X"}})]
    );
    assert_eq!(
        inputs(
            None,
            "one of member of statuses goes missing",
            input.clone()
        ),
        [
            json!({"statuses": {"sign-off": "FAILED"}}),
            json!({"statuses": {"build": "DONE"}}),
        ]
    );
    assert_eq!(
        inputs(
            Some("one of member of statuses as s"),
            "s becomes null",
            input
        ),
        [
            json!({"statuses": {"build": null, "sign-off": "FAILED"}}),
            json!({"statuses": {"build": "DONE", "sign-off": null}}),
        ]
    );
}

#[test]
fn an_input_that_is_a_list_is_walked_from_its_start() {
    assert_eq!(
        inputs(
            None,
            "one of $input.n becomes 0",
            json!([{"n": 1}, {"n": 2}])
        ),
        [json!([{"n": 0}, {"n": 2}]), json!([{"n": 1}, {"n": 0}])]
    );
    assert_eq!(
        inputs(
            Some("first of $input as x"),
            "x goes missing",
            json!([{"n": 1}, {"n": 2}])
        ),
        [json!([{"n": 2}])]
    );
}

#[test]
fn a_key_read_from_elsewhere_is_read_on_the_input_as_written() {
    let made = run(
        None,
        "m named by $params.k becomes m named by other",
        &json!({"m": {"a": 1, "b": 2}, "other": "b"}),
        &json!({"k": "a"}),
    )
    .unwrap();
    assert_eq!(made[0].input, json!({"m": {"a": 2, "b": 2}, "other": "b"}));
}

#[test]
fn a_number_in_brackets_is_one_more_step_of_the_path() {
    assert_eq!(
        inputs(
            None,
            "every ds[1].xs becomes 0",
            json!({"ds": [{"xs": [1]}, {"xs": [2, 3]}]})
        ),
        [json!({"ds": [{"xs": [1]}, {"xs": [0, 0]}]})]
    );
}

#[test]
fn a_path_that_is_missing_never_fits() {
    assert_eq!(
        refusal(
            None,
            "every deployments.approved_at becomes \"2026-01-01\"",
            one_deployment()
        ),
        "the change doesn't fit the input: deployments[0].approved_at is missing"
    );
    assert_eq!(
        refusal(None, "aproved_at becomes 1", json!({"approved_at": null})),
        "the change doesn't fit the input: aproved_at is missing"
    );
    assert_eq!(
        refusal(None, "p.b goes missing", json!({"p": {}})),
        "the change doesn't fit the input: p.b is missing"
    );
    assert_eq!(
        refusal(None, "p gets 1", json!({})),
        "the change doesn't fit the input: p is missing"
    );
    assert_eq!(
        refusal(Some("every ds as d"), "d.a becomes 1", json!({})),
        "the change doesn't fit the input: ds is missing"
    );
    assert_eq!(
        refusal(None, "p becomes b.c", json!({"p": 1, "b": {}})),
        "the change doesn't fit the input: b.c is missing"
    );
    assert_eq!(
        refusal(None, "p becomes $params.c", json!({"p": 1})),
        "the change doesn't fit the input: $params.c is missing"
    );
    assert_eq!(
        refusal(None, "xs[2] becomes 1", json!({"xs": [0, 0]})),
        "the change doesn't fit the input: xs[2] is missing"
    );
}

#[test]
fn a_value_of_the_wrong_type_never_fits() {
    assert_eq!(
        refusal(
            Some("every deployments as d"),
            "d.author gets \"x\"",
            one_deployment()
        ),
        "the change doesn't fit the input: deployments[0].author is \"ann\", which isn't a list"
    );
    assert_eq!(
        refusal(None, "p gets 1", json!({"p": null})),
        "the change doesn't fit the input: p is null"
    );
    assert_eq!(
        refusal(None, "every p becomes 1", json!({"p": {"b": 1}})),
        "the change doesn't fit the input: p is {\"b\": 1}, which isn't a list"
    );
    assert_eq!(
        refusal(None, "one of p goes missing", json!({"p": null})),
        "the change doesn't fit the input: p is null"
    );
    assert_eq!(
        refusal(None, "p.b becomes 1", json!({"p": [{"b": 0}]})),
        "the change doesn't fit the input: p is [{\"b\": 0}], which isn't an object"
    );
    assert_eq!(
        refusal(None, "p.b.c becomes 1", json!({"p": {"b": null}})),
        "the change doesn't fit the input: p.b is null"
    );
    assert_eq!(
        refusal(None, "every xs.a.b becomes 1", json!({"xs": [{"a": 3}]})),
        "the change doesn't fit the input: xs[0].a is 3, which isn't an object"
    );
    assert_eq!(
        refusal(
            None,
            "every xs.ys becomes 1",
            json!({"xs": [{"ys": [1]}, {"ys": 2}]})
        ),
        "the change doesn't fit the input: xs[1].ys is 2, which isn't a list"
    );
    assert_eq!(
        refusal(None, "every member of p becomes 1", json!({"p": [1]})),
        "the change doesn't fit the input: p is [1], which isn't an object"
    );
    assert_eq!(
        refusal(None, "m named by k becomes 1", json!({"m": {}, "k": 3})),
        "the change doesn't fit the input: k is 3, which isn't text"
    );
}

#[test]
fn a_value_read_from_a_path_that_ends_at_null_never_fits() {
    assert_eq!(
        refusal(None, "p becomes b", json!({"p": 1, "b": null})),
        "the change doesn't fit the input: b is null"
    );
    assert_eq!(
        refusal(None, "xs gets b.c", json!({"xs": [], "b": {"c": null}})),
        "the change doesn't fit the input: b.c is null"
    );
    let made = run(
        None,
        "p becomes $params.name",
        &json!({"p": 1}),
        &json!({"name": null}),
    );
    assert_eq!(
        made.unwrap_err(),
        "the change doesn't fit the input: $params.name is null"
    );
    assert_eq!(
        refusal(
            Some("every ds as d"),
            "d.by becomes d.zz",
            json!({"ds": [{"by": "a", "zz": "b"}, {"by": "c", "zz": null}]})
        ),
        "the change doesn't fit the input: ds[1].zz is null"
    );
}

#[test]
fn a_value_written_as_null_still_fits() {
    assert_eq!(
        inputs(None, "p becomes null", json!({"p": 1})),
        [json!({"p": null})]
    );
    assert_eq!(
        inputs(None, "xs gets null", json!({"xs": []})),
        [json!({"xs": [null]})]
    );
}

#[test]
fn an_empty_list_has_no_item_to_change() {
    assert_eq!(
        refusal(None, "every p becomes 1", json!({"p": []})),
        "the change doesn't fit the input: p is []"
    );
    assert_eq!(
        refusal(
            Some("every deployments as d"),
            "one of d.approvers goes missing",
            approvers(&[json!(["bob"]), json!([])])
        ),
        "the change doesn't fit the input: deployments[1].approvers is []"
    );
    assert_eq!(
        refusal(
            Some("one of deployments as d"),
            "d.id becomes 1",
            json!({"deployments": []})
        ),
        "the change doesn't fit the input: deployments is []"
    );
    assert_eq!(
        refusal(None, "one of member of p goes missing", json!({"p": {}})),
        "the change doesn't fit the input: p is {}"
    );
}

#[test]
fn a_position_past_the_end_never_fits() {
    assert_eq!(
        refusal(None, "item 3 of xs becomes 1", json!({"xs": [0, 0]})),
        "the change doesn't fit the input: item 3 of xs is missing"
    );
    assert_eq!(
        refusal(None, "last of xs goes missing", json!({"xs": []})),
        "the change doesn't fit the input: last of xs is missing"
    );
    assert_eq!(
        refusal(
            Some("item 2 from last of xs as x"),
            "x becomes 1",
            json!({"xs": [0]})
        ),
        "the change doesn't fit the input: item 2 from last of xs is missing"
    );
    assert_eq!(
        refusal(Some("first of xs as x"), "x becomes 1", json!({"xs": 3})),
        "the change doesn't fit the input: xs is 3, which isn't a list"
    );
}

#[test]
fn a_change_that_changes_nothing_fails() {
    let nothing = "the change changes nothing: every variation is the input as written";
    assert_eq!(refusal(None, "p becomes null", json!({"p": null})), nothing);
    assert_eq!(
        refusal(
            Some("every deployments as d"),
            "every d.approvers becomes d.author",
            approvers(&[json!(["ann", "ann"])])
        ),
        nothing
    );
    assert_eq!(refusal(None, "p becomes 1.0", json!({"p": 1})), nothing);
    assert_eq!(
        refusal(None, "one of xs becomes 1", json!({"xs": [1, 1e0]})),
        nothing
    );
}

#[test]
fn a_change_that_may_change_nothing_fails_as_one_that_changes_nothing() {
    let huge = "1e9999999999999999999999999999999999999999999999";
    let input: Value = serde_json::from_str(&format!("{{\"p\": {huge}, \"n\": {huge}}}")).unwrap();
    assert_eq!(
        refusal(None, "p becomes n", input),
        "the change changes nothing: every variation is the input as written"
    );
}

#[test]
fn a_change_to_a_number_that_cant_be_compared_says_so_and_still_fails() {
    let huge = "1e9999999999999999999999999999999999999999999999";
    let uncompared =
        "the change may change nothing: a variation holds a number Ergo can't compare exactly";
    let input: Value = serde_json::from_str(&format!("{{\"p\": {huge}}}")).unwrap();
    assert_eq!(refusal(None, "p becomes 1", input), uncompared);
    let input: Value = serde_json::from_str(&format!("{{\"xs\": [{huge}, 1]}}")).unwrap();
    assert_eq!(refusal(None, "one of xs becomes 1", input), uncompared);
}

#[test]
fn some_variations_equal_to_the_input_are_fine() {
    assert_eq!(
        inputs(
            Some("every deployments as d"),
            "one of d.approvers becomes d.author",
            approvers(&[json!(["ann", "bob"])])
        ),
        [
            approvers(&[json!(["ann", "bob"])]),
            approvers(&[json!(["ann", "ann"])]),
        ]
    );
}

fn list_of(count: usize) -> Value {
    json!({"xs": vec![0; count]})
}

#[test]
fn a_hundred_variations_are_made() {
    assert_eq!(inputs(None, "xs gets 1", list_of(99)).len(), 100);
    assert_eq!(inputs(None, "one of xs becomes 1", list_of(100)).len(), 100);
}

#[test]
fn more_than_a_hundred_variations_fail_with_the_count() {
    assert_eq!(
        refusal(None, "xs gets 1", list_of(100)),
        "this when makes 101 variations; at most 100"
    );
    assert_eq!(
        refusal(None, "one of xs goes missing", list_of(101)),
        "this when makes 101 variations; at most 100"
    );
    let rows = |count: usize| json!({"ds": vec![json!({"xs": [0, 0]}); count]});
    assert_eq!(
        refusal(Some("every ds as d"), "d.xs gets 1", rows(20)),
        "this when makes 3486784401 variations; at most 100"
    );
    assert_eq!(
        refusal(Some("one of ds as d"), "d.xs gets 1", rows(34)),
        "this when makes 102 variations; at most 100"
    );
    assert_eq!(
        refusal(Some("every ds as d"), "d.xs gets 1", rows(200)),
        "this when makes 265613988875874769338781322035779626829233452653394495974574961739092490901302182994384699044001 variations; at most 100"
    );
}

fn counted(for_line: Option<&str>, when: &str, input: &Value) -> Result<String, String> {
    let for_line = for_line.map(|line| parse_example_for(line).unwrap());
    let when = parse_when(when).unwrap();
    count(
        for_line.as_ref(),
        std::slice::from_ref(&when),
        &Env {
            input,
            params: &json!({}),
            values: &Map::new(),
            aliases: Vec::new(),
        },
    )
    .map(|count| count.to_string())
}

#[test]
fn the_count_comes_from_the_sizes_of_the_lists_with_no_variation_made() {
    let xs: Vec<Value> = (0..100_000).map(|id| json!({"id": id})).collect();
    assert_eq!(
        counted(None, "xs gets xs", &json!({"xs": xs})),
        Ok("100001".to_string())
    );
    let ds: Vec<Value> = (0..200).map(|v| json!({"v": v})).collect();
    assert_eq!(
        counted(
            Some("one of ds as d, one of es as e"),
            "e.v becomes d.v",
            &json!({"ds": ds, "es": ds})
        ),
        Ok("40000".to_string())
    );
    let rows = json!({"ds": vec![json!({"xs": [0, 0]}); 10_000]});
    let two = counted(Some("every ds as d"), "one of d.xs becomes 1", &rows).unwrap();
    assert_eq!((two.len(), &two[..5]), (3011, "19950"));
    assert_eq!(
        counted(
            Some("one of ds as d"),
            "one of d.xs goes missing",
            &json!({"ds": [{"xs": [1, 2]}, {"xs": [3]}, {"xs": [4, 5, 6]}]})
        ),
        Ok("6".to_string())
    );
    assert_eq!(
        counted(
            Some("every ds as d, one of d.xs as x"),
            "x.v becomes 0",
            &json!({"ds": [{"xs": [{"v": 1}, {"v": 2}]}, {"xs": [{"v": 3}, {"v": 4}, {"v": 5}]}]})
        ),
        Ok("6".to_string())
    );
}

#[test]
fn a_second_item_that_does_not_read_the_first_is_counted_once_for_all_of_its_items() {
    let ds: Vec<Value> = (0..2000).map(|v| json!({"v": v})).collect();
    assert_eq!(
        counted(
            Some("one of ds as d, one of es as e"),
            "e.v becomes d.v",
            &json!({"ds": ds, "es": ds})
        ),
        Ok("4000000".to_string())
    );
    let two = json!({"ds": [{"v": 1}, {"v": 2}, {"v": 3}], "es": [{"v": 4}, {"v": 5}]});
    assert_eq!(
        counted(
            Some("every ds as d, one of es as e"),
            "e.v becomes d.v",
            &two
        ),
        Ok("8".to_string())
    );
    assert_eq!(
        counted(
            Some("every ds as d, first of es as e"),
            "e.v gets d.v",
            &json!({"ds": [{"v": 1}, {"v": 2}], "es": [{"v": [0, 0]}]})
        ),
        Ok("9".to_string())
    );
}

#[test]
fn a_value_read_through_the_first_item_is_read_for_each_of_its_items_in_order() {
    let input = json!({"ds": [{"v": 1}, {"w": 2}, {}], "es": [{"v": 4}, {"v": 5}]});
    assert_eq!(
        counted(
            Some("one of ds as d, one of es as e"),
            "e.v becomes d.v",
            &input
        ),
        Err("ds[1].v is missing".to_string())
    );
    let input = json!({"ds": [{"v": 1}, {"v": null}], "es": [{"v": 4}, {}]});
    assert_eq!(
        counted(
            Some("one of ds as d, one of es as e"),
            "e.v becomes d.v",
            &input
        ),
        Err("es[1].v is missing".to_string())
    );
    let input = json!({"ds": [{"m": {"a": 1, "b": 2}}, {"m": {"a": 3}}], "es": ["a", "b"]});
    assert_eq!(
        counted(
            Some("every ds as d, one of es as e"),
            "e becomes d.m named by e",
            &input
        ),
        Err("ds[1].m.b is missing".to_string())
    );
}

#[test]
fn an_example_over_the_limit_never_copies_its_value_for_each_choice() {
    let xs: Vec<Value> = (0..100_000).map(|id| json!({"id": id})).collect();
    assert_eq!(
        refusal(None, "xs gets xs", json!({"xs": xs})),
        "this when makes 100001 variations; at most 100"
    );
}

#[test]
fn the_count_fails_where_the_change_does_not_fit() {
    assert_eq!(
        counted(
            Some("every ds as d"),
            "d.xs gets d.zz",
            &json!({"ds": [{"xs": [], "zz": 1}, {"xs": []}]})
        ),
        Err("ds[1].zz is missing".to_string())
    );
    assert_eq!(
        counted(None, "xs gets b", &json!({"xs": [], "b": null})),
        Err("b is null".to_string())
    );
    assert_eq!(
        counted(None, "one of xs becomes 1", &json!({"xs": []})),
        Err("xs is []".to_string())
    );
}

#[test]
fn the_count_is_said_before_a_change_that_changes_nothing() {
    assert_eq!(
        refusal(None, "one of xs becomes 0", list_of(101)),
        "this when makes 101 variations; at most 100"
    );
}

#[test]
fn one_place_changed_twice_in_a_variation_never_fits() {
    assert_eq!(
        refusal(
            Some("every deployments as d"),
            "owners gets d.author",
            json!({"owners": [], "deployments": [{"author": "ann"}, {"author": "dan"}]})
        ),
        "the change doesn't fit the input: owners is changed more than once in one variation"
    );
    assert_eq!(
        inputs(
            Some("one of deployments as d"),
            "owner becomes d.author",
            json!({"owner": null, "deployments": [{"author": "ann"}, {"author": "dan"}]})
        )
        .len(),
        2
    );
}

#[test]
fn a_variation_is_said_by_the_place_that_changed_and_its_new_value() {
    assert_eq!(
        said(
            Some("every deployments as d"),
            "d.approvers gets d.author",
            one_deployment()
        ),
        [
            "deployments[0].approvers is now [\"ann\", \"bob\", \"cat\"]",
            "deployments[0].approvers is now [\"bob\", \"ann\", \"cat\"]",
            "deployments[0].approvers is now [\"bob\", \"cat\", \"ann\"]",
        ]
    );
    assert_eq!(
        said(
            Some("every deployments as d"),
            "every d.approvers becomes d.author",
            one_deployment()
        ),
        [
            "deployments[0].approvers[0] is now \"ann\", and deployments[0].approvers[1] is now \"ann\""
        ]
    );
    assert_eq!(
        said(None, "p.\"b c\" goes missing", json!({"p": {"b c": 1}})),
        ["p.\"b c\" is now missing"]
    );
    assert_eq!(
        said(None, "first of $input becomes 1", json!([0])),
        ["$input[0] is now 1"]
    );
}

fn key(name: &str) -> PathStep {
    PathStep::Key(name.to_string())
}

fn edits(for_line: Option<&str>, when: &str, input: Value) -> Vec<Vec<Edit>> {
    run(for_line, when, &input, &json!({}))
        .unwrap()
        .into_iter()
        .map(|variation| variation.edits)
        .collect()
}

#[test]
fn a_variation_keeps_each_edit_as_a_path_in_the_input_and_a_new_value() {
    let approvers = vec![key("deployments"), PathStep::Index(0), key("approvers")];
    let at = |index: usize| [approvers.clone(), vec![PathStep::Index(index)]].concat();
    assert_eq!(
        edits(
            Some("every deployments as d"),
            "every d.approvers becomes d.author",
            one_deployment()
        ),
        [vec![
            Edit::Becomes {
                path: at(0),
                value: json!("ann")
            },
            Edit::Becomes {
                path: at(1),
                value: json!("ann")
            },
        ]]
    );
    assert_eq!(
        edits(None, "one of xs goes missing", json!({"xs": [1, 2]})),
        [
            vec![Edit::GoesMissing {
                path: vec![key("xs"), PathStep::Index(0)]
            }],
            vec![Edit::GoesMissing {
                path: vec![key("xs"), PathStep::Index(1)]
            }],
        ]
    );
    assert_eq!(
        edits(None, "p.\"b c\" goes missing", json!({"p": {"b c": 1}})),
        [vec![Edit::GoesMissing {
            path: vec![key("p"), key("b c")]
        }]]
    );
}

#[test]
fn a_gets_edit_keeps_the_index_where_the_value_goes_and_the_value_not_the_whole_list() {
    let approvers = vec![key("deployments"), PathStep::Index(0), key("approvers")];
    let gets = |index: usize| {
        vec![Edit::Gets {
            path: approvers.clone(),
            index,
            value: json!("ann"),
        }]
    };
    assert_eq!(
        edits(
            Some("every deployments as d"),
            "d.approvers gets d.author",
            one_deployment()
        ),
        [gets(0), gets(1), gets(2)]
    );
}

#[test]
fn one_variation_that_changes_every_item_of_a_long_list_takes_time_that_grows_with_the_items_not_their_square()
 {
    let items: Vec<Value> = (0..10_000).map(|v| json!({"v": v})).collect();
    let started = std::time::Instant::now();
    let made = run(
        Some("every ds as d"),
        "d.v becomes -1",
        &json!({"ds": items}),
        &json!({}),
    )
    .unwrap();
    let took = started.elapsed();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].edits.len(), 10_000);
    assert!(took < std::time::Duration::from_secs(3), "took {took:?}");
}

#[test]
fn a_count_raised_to_a_power_equals_the_count_multiplied_that_many_times() {
    let base = Count::of(999_999_937);
    let mut slow = Count::of(1);
    for _ in 0..700 {
        slow = slow.times(&base);
    }
    assert_eq!(base.power(700).to_string(), slow.to_string());
    assert_eq!(
        Count::of(0).power(3).to_string(),
        "0",
        "a list with no items gives no variation"
    );
}

#[test]
fn a_count_with_hundreds_of_thousands_of_digits_keeps_every_digit() {
    let count = Count::of(59_999).power(59_999).to_string();
    assert_eq!(count.len(), 286_684);
    assert!(count.starts_with("728753922699"));
    assert!(count.ends_with("999999939999"));
}

#[test]
fn a_gets_edit_whose_list_is_not_in_the_input_says_the_value_it_adds() {
    let variation = Variation {
        input: json!({}),
        edits: vec![Edit::Gets {
            path: vec![key("xs")],
            index: 0,
            value: json!("ann"),
        }],
    };
    assert_eq!(variation.changed(), "xs gets \"ann\"");
}

#[test]
fn a_gets_on_a_list_of_more_than_five_items_shows_the_added_item_between_its_neighbours_and_counts_two_or_more_others()
 {
    assert_eq!(
        said(
            None,
            "approvers gets \"ann\"",
            json!({"approvers": ["bob", "cat", "dan", "eve", "fay"]})
        ),
        [
            "approvers is now [\"ann\", \"bob\", 4 more]",
            "approvers is now [\"bob\", \"ann\", \"cat\", 3 more]",
            "approvers is now [\"bob\", \"cat\", \"ann\", \"dan\", 2 more]",
            "approvers is now [2 items, \"dan\", \"ann\", \"eve\", \"fay\"]",
            "approvers is now [3 items, \"eve\", \"ann\", \"fay\"]",
            "approvers is now [4 items, \"fay\", \"ann\"]",
        ]
    );
}

#[test]
fn a_gets_places_the_added_item_by_its_index_even_when_a_neighbour_holds_the_same_value() {
    assert_eq!(
        said(
            None,
            "approvers gets \"ann\"",
            json!({"approvers": ["bob", "ann", "cat", "ann", "dan"]})
        ),
        [
            "approvers is now [\"ann\", \"bob\", 4 more]",
            "approvers is now [\"bob\", \"ann\", \"ann\", 3 more]",
            "approvers is now [\"bob\", \"ann\", \"ann\", \"cat\", 2 more]",
            "approvers is now [2 items, \"cat\", \"ann\", \"ann\", \"dan\"]",
            "approvers is now [3 items, \"ann\", \"ann\", \"dan\"]",
            "approvers is now [4 items, \"dan\", \"ann\"]",
        ]
    );
}

#[test]
fn a_gets_on_a_list_of_five_items_or_fewer_shows_every_item() {
    assert_eq!(
        said(
            None,
            "approvers gets \"ann\"",
            json!({"approvers": ["bob", "cat", "dan", "eve"]})
        )[4],
        "approvers is now [\"bob\", \"cat\", \"dan\", \"eve\", \"ann\"]"
    );
    assert_eq!(
        said(None, "approvers gets \"ann\"", json!({"approvers": []})),
        ["approvers is now [\"ann\"]"]
    );
}

#[test]
fn a_gets_prints_each_shown_item_as_a_message_prints_a_value() {
    let long = "x".repeat(70);
    assert_eq!(
        said(
            None,
            "xs gets 1",
            json!({"xs": [long, 2, [3, 4, 5, 6], 7, 8]})
        )[1],
        format!("xs is now [\"{}…\", 1, 2, 3 more]", "x".repeat(60))
    );
}

#[test]
fn a_line_separator_in_a_key_is_written_escaped_in_the_path_as_in_a_name() {
    for (separator, written) in [
        ('\u{2028}', "\\u2028"),
        ('\u{2029}', "\\u2029"),
        ('\u{85}', "\\u0085"),
    ] {
        let odd = format!("a{separator}b");
        let variation = Variation {
            input: json!({"p": {odd.clone(): [1]}}),
            edits: vec![
                Edit::Becomes {
                    path: vec![key("p"), key(&odd)],
                    value: json!(1),
                },
                Edit::GoesMissing {
                    path: vec![key(&odd)],
                },
                Edit::Gets {
                    path: vec![key("p"), key(&odd)],
                    index: 0,
                    value: json!(1),
                },
                Edit::Gets {
                    path: vec![key(&odd)],
                    index: 0,
                    value: json!(1),
                },
            ],
        };
        assert_eq!(
            variation.changed(),
            format!(
                "p.\"a{written}b\" is now 1, and \"a{written}b\" is now missing, and p.\"a{written}b\" is now [1], and \"a{written}b\" gets 1"
            )
        );
        assert_eq!(
            refusal(
                None,
                &format!("p.\"a{separator}b\".c becomes 1"),
                json!({"p": {}})
            ),
            format!("the change doesn't fit the input: p.\"a{written}b\" is missing")
        );
    }
}

#[test]
fn several_when_lines_take_one_choice_from_each_line_with_the_first_line_changing_slowest() {
    let input = json!({"deployments": [
        {"author": "ann", "environment": "prod", "approvers": ["bob", "cat"]}
    ]});
    assert_eq!(
        lines_said(
            Some("every deployments as d"),
            &[
                "one of d.approvers becomes d.author",
                "d.environment becomes \"dev\""
            ],
            input.clone()
        ),
        [
            "deployments[0].approvers[0] is now \"ann\", and deployments[0].environment is now \"dev\"",
            "deployments[0].approvers[1] is now \"ann\", and deployments[0].environment is now \"dev\"",
        ]
    );
    assert_eq!(
        lines_said(
            None,
            &["one of xs becomes 0", "one of ys goes missing"],
            json!({"xs": [1, 2], "ys": [3, 4, 5]})
        ),
        [
            "xs[0] is now 0, and ys[0] is now missing",
            "xs[0] is now 0, and ys[1] is now missing",
            "xs[0] is now 0, and ys[2] is now missing",
            "xs[1] is now 0, and ys[0] is now missing",
            "xs[1] is now 0, and ys[1] is now missing",
            "xs[1] is now 0, and ys[2] is now missing",
        ]
    );
}

#[test]
fn every_when_line_is_read_on_the_input_as_written_and_never_sees_the_change_of_another() {
    assert_eq!(
        run_lines(
            None,
            &["p becomes \"x\"", "q becomes p"],
            &json!({"p": "ann", "q": "bob"}),
            &json!({})
        )
        .unwrap()
        .into_iter()
        .map(|variation| variation.input)
        .collect::<Vec<_>>(),
        [json!({"p": "x", "q": "ann"})]
    );
}

#[test]
fn a_place_two_when_lines_change_never_fits() {
    let input = json!({"deployments": [{"reviews": ["ok"]}]});
    assert_eq!(
        lines_refusal(
            Some("every deployments as d"),
            &["d.reviews goes missing", "d.reviews gets \"x\""],
            input.clone()
        ),
        "the change doesn't fit the input: deployments[0].reviews is changed more than once in one variation"
    );
    assert_eq!(
        lines_inputs(
            Some("every deployments as d"),
            &["d.reviews gets \"x\"", "every d.reviews becomes \"y\""],
            input
        ),
        [
            json!({"deployments": [{"reviews": ["x", "y"]}]}),
            json!({"deployments": [{"reviews": ["y", "x"]}]})
        ]
    );
}

#[test]
fn the_limit_counts_the_variations_of_every_when_line_together() {
    assert_eq!(
        lines_refusal(
            None,
            &["one of xs becomes 0", "one of ys becomes 0"],
            json!({"xs": vec![1; 11], "ys": vec![1; 10]})
        ),
        "this when makes 110 variations; at most 100"
    );
    assert_eq!(
        run_lines(
            None,
            &["one of xs becomes 0", "one of ys becomes 0"],
            &json!({"xs": vec![1; 10], "ys": vec![1; 10]}),
            &json!({})
        )
        .unwrap()
        .len(),
        100
    );
}

#[test]
fn a_later_when_line_that_reads_an_alias_is_read_for_each_item_of_the_for_line() {
    assert_eq!(
        lines_refusal(
            Some("every ds as d"),
            &["one of d.xs becomes 1", "d.y becomes d.v"],
            json!({"ds": [{"xs": [0], "y": 0, "v": 1}, {"xs": [0], "y": 0}]})
        ),
        "the change doesn't fit the input: ds[1].v is missing"
    );
}

#[test]
fn when_lines_that_together_leave_every_variation_equal_to_the_input_fail() {
    assert_eq!(
        lines_refusal(
            None,
            &["p becomes 1", "q becomes 2"],
            json!({"p": 1, "q": 2})
        ),
        NOTHING
    );
}

#[test]
fn a_gets_after_an_earlier_item_of_its_list_goes_missing_shows_the_list_it_added_to() {
    assert_eq!(
        lines_said(
            None,
            &["first of xs goes missing", "xs[2].list gets 9"],
            json!({"xs": [{"list": [0]}, {"list": [1]}, {"list": [2]}]})
        ),
        [
            "xs[0] is now missing, and xs[2].list is now [9, 2]",
            "xs[0] is now missing, and xs[2].list is now [2, 9]",
        ]
    );
}

#[test]
fn goes_in_reverse_order_makes_one_variation_with_the_items_of_the_list_in_reverse_order() {
    assert_eq!(
        inputs(
            None,
            "xs goes in reverse order",
            json!({"xs": [1, 2, 3], "y": 1})
        ),
        [json!({"xs": [3, 2, 1], "y": 1})]
    );
    assert_eq!(
        inputs(
            Some("every prs as pr"),
            "pr.commits goes in reverse order",
            json!({"prs": [{"commits": [1, 2]}, {"commits": [3, 4]}]})
        ),
        [json!({"prs": [{"commits": [2, 1]}, {"commits": [4, 3]}]})]
    );
    assert_eq!(
        inputs(
            Some("one of prs as pr"),
            "pr.commits goes in reverse order",
            json!({"prs": [{"commits": [1, 2]}, {"commits": [3, 4]}]})
        ),
        [
            json!({"prs": [{"commits": [2, 1]}, {"commits": [3, 4]}]}),
            json!({"prs": [{"commits": [1, 2]}, {"commits": [4, 3]}]})
        ]
    );
    assert_eq!(
        inputs(
            None,
            "first of xs goes in reverse order",
            json!({"xs": [[1, 2], [3, 4]]})
        ),
        [json!({"xs": [[2, 1], [3, 4]]})]
    );
}

#[test]
fn goes_in_reverse_order_is_said_as_the_list_now_in_reverse_order() {
    assert_eq!(
        said(
            Some("every prs as pr"),
            "pr.commits goes in reverse order",
            json!({"prs": [{"commits": [1, 2]}]})
        ),
        ["prs[0].commits is now in reverse order"]
    );
    assert_eq!(
        edits(None, "xs goes in reverse order", json!({"xs": [1, 2]})),
        [vec![Edit::GoesInReverseOrder {
            path: vec![key("xs")]
        }]]
    );
}

#[test]
fn goes_in_reverse_order_never_fits_a_place_that_is_not_a_list() {
    for (input, message) in [
        (json!({"xs": 1}), "xs is 1, which isn't a list"),
        (
            json!({"xs": {"a": 1, "b": 2}}),
            "xs is {\"a\": 1, \"b\": 2}, which isn't a list",
        ),
        (json!({"xs": "ab"}), "xs is \"ab\", which isn't a list"),
        (json!({"xs": null}), "xs is null"),
        (json!({"ys": [1, 2]}), "xs is missing"),
    ] {
        assert_eq!(
            refusal(None, "xs goes in reverse order", input.clone()),
            format!("the change doesn't fit the input: {message}"),
            "{input}"
        );
    }
    assert_eq!(
        refusal(None, "p.xs goes in reverse order", json!({"p": null})),
        "the change doesn't fit the input: p is null"
    );
}

#[test]
fn a_list_that_is_the_same_in_reverse_order_goes_in_reverse_order_and_changes_nothing() {
    for input in [
        json!({"xs": []}),
        json!({"xs": [1]}),
        json!({"xs": [1, 2, 1]}),
        json!({"xs": [1, 1.0]}),
        json!({"xs": [{"a": 1}, {"a": 1}]}),
    ] {
        assert_eq!(
            refusal(None, "xs goes in reverse order", input.clone()),
            NOTHING,
            "{input}"
        );
    }
    assert_eq!(
        inputs(
            Some("every prs as pr"),
            "pr.commits goes in reverse order",
            json!({"prs": [{"commits": ["a", "b"]}, {"commits": ["c"]}]})
        ),
        [json!({"prs": [{"commits": ["b", "a"]}, {"commits": ["c"]}]})]
    );
    assert_eq!(
        refusal(
            Some("every prs as pr"),
            "pr.commits goes in reverse order",
            json!({"prs": [{"commits": ["c"]}]})
        ),
        NOTHING
    );
    assert_eq!(
        counted(None, "xs goes in reverse order", &json!({"xs": [1]})),
        Ok("1".to_string())
    );
}

#[test]
fn a_list_is_judged_after_every_change_of_the_variation_so_a_change_inside_it_can_make_its_reversal_count()
 {
    let a = json!({"sha": "a", "verified": true});
    let b = json!({"sha": "b", "verified": true});
    let changed_a = json!({"sha": "a", "verified": false});
    assert_eq!(
        lines_inputs(
            Some("every pull_requests as pr, last of pr.commits as c"),
            &[
                "c.verified becomes false",
                "pr.commits goes in reverse order"
            ],
            json!({"pull_requests": [{"commits": [&a, &b, &a]}]})
        ),
        [json!({"pull_requests": [{"commits": [&changed_a, &b, &a]}]})]
    );
}

#[test]
fn goes_in_reverse_order_counts_one_variation_for_the_limit() {
    assert_eq!(
        counted(
            Some("one of prs as pr"),
            "pr.commits goes in reverse order",
            &json!({"prs": vec![json!({"commits": [1, 2]}); 7]})
        ),
        Ok("7".to_string())
    );
    assert_eq!(
        lines_refusal(
            None,
            &["one of xs becomes 0", "ys goes in reverse order"],
            json!({"xs": vec![1; 101], "ys": [1, 2]})
        ),
        "this when makes 101 variations; at most 100"
    );
}

#[test]
fn appears_as_adds_a_field_that_is_not_there_with_the_value_read_as_after_becomes() {
    assert_eq!(
        inputs(None, "p.b appears as 1", json!({"p": {"a": 0}})),
        [json!({"p": {"a": 0, "b": 1}})]
    );
    assert_eq!(
        inputs(None, "p.b appears as null", json!({"p": {}})),
        [json!({"p": {"b": null}})]
    );
    assert_eq!(
        inputs(None, "p.b appears as p.a", json!({"p": {"a": "x"}})),
        [json!({"p": {"a": "x", "b": "x"}})]
    );
    assert_eq!(
        inputs(
            Some("every prs as pr"),
            "pr.approved_at appears as \"2026-01-01\"",
            json!({"prs": [{"id": 1}, {"id": 2}]})
        ),
        [json!({"prs": [
            {"id": 1, "approved_at": "2026-01-01"},
            {"id": 2, "approved_at": "2026-01-01"}
        ]})]
    );
    assert_eq!(
        inputs(None, "b appears as 1", json!({"a": 0})),
        [json!({"a": 0, "b": 1})]
    );
    assert_eq!(
        said_with_values(
            None,
            &["p.review appears as the value own"],
            json!({"p": {}}),
            json!({"own": {"by": "ann"}})
        ),
        ["p.review is now added as {\"by\": \"ann\"}"]
    );
}

#[test]
fn appears_as_is_said_as_the_field_now_added_as_its_value() {
    assert_eq!(
        said(None, "p.\"b c\" appears as \"x\"", json!({"p": {}})),
        ["p.\"b c\" is now added as \"x\""]
    );
    assert_eq!(
        edits(None, "p.b appears as 1", json!({"p": {}})),
        [vec![Edit::AppearsAs {
            path: vec![key("p"), key("b")],
            value: json!(1)
        }]]
    );
}

#[test]
fn appears_as_never_fits_a_field_that_is_already_there() {
    for input in [
        json!({"p": {"b": 1}}),
        json!({"p": {"b": null}}),
        json!({"p": {"b": {}}}),
    ] {
        assert_eq!(
            refusal(None, "p.b appears as 2", input.clone()),
            "the change doesn't fit the input: p.b is already there",
            "{input}"
        );
    }
    assert_eq!(
        refusal(Some("every xs as x"), "x appears as 2", json!({"xs": [{}]})),
        "the change doesn't fit the input: xs[0] is already there"
    );
}

#[test]
fn appears_as_never_fits_a_place_that_is_not_in_an_object() {
    for (when, input, message) in [
        (
            "p.b appears as 1",
            json!({"p": 1}),
            "p is 1, which isn't an object",
        ),
        (
            "p.b appears as 1",
            json!({"p": [1]}),
            "p is [1], which isn't an object",
        ),
        (
            "p.b appears as 1",
            json!({"p": "ab"}),
            "p is \"ab\", which isn't an object",
        ),
        ("p.b appears as 1", json!({"p": null}), "p is null"),
        ("p.b appears as 1", json!({"q": {}}), "p is missing"),
        ("p.b.c appears as 1", json!({"p": {}}), "p.b is missing"),
        (
            "b appears as 1",
            json!([1]),
            "$input is [1], which isn't an object",
        ),
        (
            "xs[1] appears as 1",
            json!({"xs": [0]}),
            "xs is [0], which isn't an object",
        ),
        (
            "p[0] appears as 1",
            json!({"p": {}}),
            "p is {}, which isn't a list",
        ),
        (
            "first of xs appears as 1",
            json!({"xs": [0]}),
            "xs is [0], which isn't an object",
        ),
        (
            "first of xs appears as 1",
            json!({"xs": {}}),
            "xs is {}, which isn't a list",
        ),
        (
            "first of xs appears as 1",
            json!({"xs": null}),
            "xs is null",
        ),
    ] {
        assert_eq!(
            refusal(None, when, input.clone()),
            format!("the change doesn't fit the input: {message}"),
            "{when} on {input}"
        );
    }
}

#[test]
fn appears_as_never_fits_a_value_that_does_not_fit() {
    assert_eq!(
        refusal(None, "p.b appears as p.a", json!({"p": {"a": null}})),
        "the change doesn't fit the input: p.a is null"
    );
    assert_eq!(
        refusal(None, "p.b appears as p.c", json!({"p": {"a": 1}})),
        "the change doesn't fit the input: p.c is missing"
    );
    assert_eq!(
        run_with_values(
            None,
            &["p.b appears as the value own"],
            &json!({"p": {}}),
            &json!({}),
            &json!({})
        ),
        Err("the change doesn't fit the input: no value named own in tests.values".to_string())
    );
}

#[test]
fn appears_as_counts_one_variation_for_the_limit() {
    assert_eq!(
        counted(
            Some("one of prs as pr"),
            "pr.b appears as 1",
            &json!({"prs": vec![json!({}); 7]})
        ),
        Ok("7".to_string())
    );
    assert_eq!(
        counted(None, "p.b appears as 1", &json!({"p": {"b": 1}})),
        Err("p.b is already there".to_string())
    );
}

#[test]
fn a_list_goes_in_reverse_order_after_the_changes_inside_it() {
    let input = json!({"pull_requests": [{"commits": [
        {"sha": "a", "verified": true},
        {"sha": "b", "verified": true}
    ]}]});
    let lines = [
        "c.verified becomes false",
        "pr.commits goes in reverse order",
    ];
    let for_line = Some("every pull_requests as pr, last of pr.commits as c");
    assert_eq!(
        run_lines(for_line, &lines, &input, &json!({}))
            .unwrap()
            .into_iter()
            .map(|variation| variation.input)
            .collect::<Vec<_>>(),
        [json!({"pull_requests": [{"commits": [
            {"sha": "b", "verified": false},
            {"sha": "a", "verified": true}
        ]}]})]
    );
    assert_eq!(
        lines_said(for_line, &lines, input),
        [
            "pull_requests[0].commits[1].verified is now false, and pull_requests[0].commits is now in reverse order"
        ]
    );
    assert_eq!(
        run_lines(
            None,
            &["one of xs goes missing", "xs goes in reverse order"],
            &json!({"xs": [1, 2, 3]}),
            &json!({})
        )
        .unwrap()
        .into_iter()
        .map(|variation| variation.input)
        .collect::<Vec<_>>(),
        [
            json!({"xs": [3, 2]}),
            json!({"xs": [3, 1]}),
            json!({"xs": [2, 1]})
        ]
    );
}

#[test]
fn a_list_goes_in_reverse_order_after_the_value_it_gets_is_added_and_is_said_last() {
    let lines = ["xs goes in reverse order", "xs gets 0"];
    let input = json!({"xs": [1, 2]});
    assert_eq!(
        run_lines(None, &lines, &input, &json!({}))
            .unwrap()
            .into_iter()
            .map(|variation| variation.input)
            .collect::<Vec<_>>(),
        [
            json!({"xs": [2, 1, 0]}),
            json!({"xs": [2, 0, 1]}),
            json!({"xs": [0, 2, 1]})
        ]
    );
    assert_eq!(
        lines_said(None, &lines, input),
        [
            "xs is now [0, 1, 2], and xs is now in reverse order",
            "xs is now [1, 0, 2], and xs is now in reverse order",
            "xs is now [1, 2, 0], and xs is now in reverse order",
        ]
    );
}

#[test]
fn a_list_goes_in_reverse_order_where_an_earlier_item_went_missing() {
    let input = json!({"prs": [{"c": [1, 2]}, {"c": [3, 4]}]});
    let lines = [
        "first of prs goes missing",
        "prs[1].c goes in reverse order",
    ];
    assert_eq!(
        run_lines(None, &lines, &input, &json!({}))
            .unwrap()
            .into_iter()
            .map(|variation| variation.input)
            .collect::<Vec<_>>(),
        [json!({"prs": [{"c": [4, 3]}]})]
    );
    assert_eq!(
        lines_said(None, &lines, input),
        ["prs[0] is now missing, and prs[1].c is now in reverse order"]
    );
}

#[test]
fn lists_inside_a_list_go_in_reverse_order_and_so_does_the_list() {
    let input = json!({"prs": [{"c": [1, 2]}, {"c": [3, 4]}]});
    assert_eq!(
        run_lines(
            None,
            &[
                "prs goes in reverse order",
                "prs[0].c goes in reverse order",
                "prs[1].c goes in reverse order"
            ],
            &input,
            &json!({})
        )
        .unwrap()
        .into_iter()
        .map(|variation| variation.input)
        .collect::<Vec<_>>(),
        [json!({"prs": [{"c": [4, 3]}, {"c": [2, 1]}]})]
    );
}

#[test]
fn a_gets_inside_a_list_that_goes_in_reverse_order_shows_the_list_it_added_to() {
    let lines = ["prs[0].c gets 0", "prs goes in reverse order"];
    let input = json!({"prs": [{"c": [1]}, {"c": [2]}]});
    assert_eq!(
        run_lines(None, &lines, &input, &json!({}))
            .unwrap()
            .into_iter()
            .map(|variation| variation.input)
            .collect::<Vec<_>>(),
        [
            json!({"prs": [{"c": [2]}, {"c": [0, 1]}]}),
            json!({"prs": [{"c": [2]}, {"c": [1, 0]}]})
        ]
    );
    assert_eq!(
        lines_said(None, &lines, input),
        [
            "prs[0].c is now [0, 1], and prs is now in reverse order",
            "prs[0].c is now [1, 0], and prs is now in reverse order",
        ]
    );
}

#[test]
fn a_place_changed_twice_the_same_way_or_a_change_inside_a_place_that_becomes_a_value_or_goes_missing_never_fits()
 {
    for (lines, input, place) in [
        (
            vec!["xs gets 0", "xs becomes 1"],
            json!({"xs": [1, 2]}),
            "xs",
        ),
        (vec!["x becomes 1", "x becomes 2"], json!({"x": 0}), "x"),
        (
            vec!["x goes missing", "x goes missing"],
            json!({"x": 0}),
            "x",
        ),
        (
            vec!["xs[0] becomes 1", "xs goes missing"],
            json!({"xs": [1, 2]}),
            "xs",
        ),
        (
            vec!["xs[0].a becomes 1", "xs becomes 0"],
            json!({"xs": [{"a": 0}]}),
            "xs",
        ),
        (
            vec!["xs goes in reverse order", "xs goes in reverse order"],
            json!({"xs": [1, 2]}),
            "xs",
        ),
        (
            vec!["xs goes missing", "xs goes in reverse order"],
            json!({"xs": [1, 2]}),
            "xs",
        ),
        (
            vec!["xs goes in reverse order", "xs becomes 1"],
            json!({"xs": [1, 2]}),
            "xs",
        ),
        (
            vec!["xs gets 0", "xs gets 1", "xs goes in reverse order"],
            json!({"xs": [1, 2]}),
            "xs",
        ),
        (
            vec!["p becomes 1", "p.xs goes in reverse order"],
            json!({"p": {"xs": [1, 2]}}),
            "p",
        ),
        (
            vec!["p goes missing", "p.b appears as 1"],
            json!({"p": {}}),
            "p",
        ),
        (
            vec!["p.b appears as 1", "p.b appears as 2"],
            json!({"p": {}}),
            "p.b",
        ),
    ] {
        assert_eq!(
            lines_refusal(None, &lines, input),
            format!(
                "the change doesn't fit the input: {place} is changed more than once in one variation"
            ),
            "{lines:?}"
        );
    }
    assert_eq!(
        lines_refusal(
            Some("every pull_requests as pr, last of pr.commits as c"),
            &["c.verified becomes false", "pr.commits goes missing"],
            json!({"pull_requests": [{"commits": [{"verified": true}, {"verified": true}]}]})
        ),
        "the change doesn't fit the input: pull_requests[0].commits is changed more than once in one variation"
    );
}

#[test]
fn a_field_appears_beside_other_changes_and_inside_a_list_that_goes_in_reverse_order() {
    let input = json!({"xs": [{"a": 1}, {"a": 2}]});
    assert_eq!(
        run_lines(
            Some("every xs as x"),
            &["x.b appears as 0", "x.a becomes 5"],
            &input,
            &json!({})
        )
        .unwrap()
        .into_iter()
        .map(|variation| variation.input)
        .collect::<Vec<_>>(),
        [json!({"xs": [{"a": 5, "b": 0}, {"a": 5, "b": 0}]})]
    );
    assert_eq!(
        lines_said(
            None,
            &["xs[0].b appears as 0", "xs goes in reverse order"],
            input
        ),
        ["xs[0].b is now added as 0, and xs is now in reverse order"]
    );
}

fn lines_inputs(for_line: Option<&str>, lines: &[&str], input: Value) -> Vec<Value> {
    run_lines(for_line, lines, &input, &json!({}))
        .unwrap()
        .into_iter()
        .map(|variation| variation.input)
        .collect()
}

#[test]
fn a_change_inside_a_list_fits_with_a_gets_on_the_list_and_is_made_first() {
    let input = json!({"pull_requests": [{"commits": [
        {"sha": "a", "verified": true},
        {"sha": "b", "verified": true}
    ]}]});
    let values = json!({"z": {"sha": "z", "verified": true}});
    let z = json!({"sha": "z", "verified": true});
    let a = json!({"sha": "a", "verified": true});
    let changed_b = json!({"sha": "b", "verified": false});
    let made = |commits: [&Value; 3]| json!({"pull_requests": [{"commits": commits}]});
    for lines in [
        ["c.verified becomes false", "pr.commits gets the value z"],
        ["pr.commits gets the value z", "c.verified becomes false"],
    ] {
        assert_eq!(
            run_with_values(
                Some("every pull_requests as pr, last of pr.commits as c"),
                &lines,
                &input,
                &json!({}),
                &values
            )
            .unwrap()
            .into_iter()
            .map(|variation| variation.input)
            .collect::<Vec<_>>(),
            [
                made([&z, &a, &changed_b]),
                made([&a, &z, &changed_b]),
                made([&a, &changed_b, &z])
            ],
            "{lines:?}"
        );
    }
}

#[test]
fn a_gets_keeps_its_place_among_the_items_as_written_when_an_item_of_its_list_goes_missing() {
    let lines = ["one of xs goes missing", "xs gets 0"];
    assert_eq!(
        lines_inputs(None, &lines, json!({"xs": [1, 2]})),
        [
            json!({"xs": [0, 2]}),
            json!({"xs": [0, 2]}),
            json!({"xs": [2, 0]}),
            json!({"xs": [0, 1]}),
            json!({"xs": [1, 0]}),
            json!({"xs": [1, 0]})
        ]
    );
    assert_eq!(
        lines_said(None, &lines, json!({"xs": [1, 2]})),
        [
            "xs[0] is now missing, and xs is now [0, 2]",
            "xs[0] is now missing, and xs is now [0, 2]",
            "xs[0] is now missing, and xs is now [2, 0]",
            "xs[1] is now missing, and xs is now [0, 1]",
            "xs[1] is now missing, and xs is now [1, 0]",
            "xs[1] is now missing, and xs is now [1, 0]",
        ]
    );
}

#[test]
fn a_change_inside_an_item_fits_with_a_gets_on_its_list_and_is_said_at_its_place_as_written() {
    assert_eq!(
        lines_inputs(
            None,
            &["prs gets 0", "prs[0].c goes in reverse order"],
            json!({"prs": [{"c": [1, 2]}]})
        ),
        [
            json!({"prs": [0, {"c": [2, 1]}]}),
            json!({"prs": [{"c": [2, 1]}, 0]})
        ]
    );
    assert_eq!(
        lines_inputs(
            None,
            &["xs gets 0", "xs[0].b appears as 1"],
            json!({"xs": [{"a": 1}]})
        ),
        [
            json!({"xs": [0, {"a": 1, "b": 1}]}),
            json!({"xs": [{"a": 1, "b": 1}, 0]})
        ]
    );
    let lines = ["prs gets 0", "prs[0].c gets 9"];
    let input = json!({"prs": [{"c": [1]}]});
    assert_eq!(
        lines_inputs(None, &lines, input.clone()),
        [
            json!({"prs": [0, {"c": [9, 1]}]}),
            json!({"prs": [0, {"c": [1, 9]}]}),
            json!({"prs": [{"c": [9, 1]}, 0]}),
            json!({"prs": [{"c": [1, 9]}, 0]})
        ]
    );
    assert_eq!(
        lines_said(None, &lines, input),
        [
            "prs is now [0, {\"c\": [9, 1]}], and prs[0].c is now [9, 1]",
            "prs is now [0, {\"c\": [1, 9]}], and prs[0].c is now [1, 9]",
            "prs is now [{\"c\": [9, 1]}, 0], and prs[0].c is now [9, 1]",
            "prs is now [{\"c\": [1, 9]}, 0], and prs[0].c is now [1, 9]",
        ]
    );
}

fn two_pull_requests() -> Value {
    json!({"pull_requests": [
        {"number": 7, "commits": [{"sha": "a", "verified": true}, {"sha": "b", "verified": true}]},
        {"number": 8, "commits": [{"sha": "c", "verified": true}, {"sha": "d", "verified": true}]}
    ]})
}

#[test]
fn a_when_line_that_reads_no_alias_is_made_once_outside_the_for_line() {
    let lines = [
        "c.verified becomes false",
        "pull_requests goes in reverse order",
    ];
    let for_line = Some("every pull_requests as pr, last of pr.commits as c");
    assert_eq!(
        lines_said(for_line, &lines, two_pull_requests()),
        [
            "pull_requests[0].commits[1].verified is now false, and pull_requests[1].commits[1].verified is now false, and pull_requests is now in reverse order"
        ]
    );
    assert_eq!(
        lines_inputs(for_line, &lines, two_pull_requests()),
        [json!({"pull_requests": [
            {"number": 8, "commits": [{"sha": "c", "verified": true}, {"sha": "d", "verified": false}]},
            {"number": 7, "commits": [{"sha": "a", "verified": true}, {"sha": "b", "verified": false}]}
        ]})]
    );
}

#[test]
fn a_when_line_that_reads_only_the_outer_alias_is_made_once_under_each_item_of_the_outer_list() {
    let lines = [
        "c.verified becomes false",
        "pr.commits goes in reverse order",
    ];
    let for_line = Some("every pull_requests as pr, every pr.commits as c");
    assert_eq!(
        lines_said(for_line, &lines, two_pull_requests()),
        [
            "pull_requests[0].commits[0].verified is now false, and pull_requests[0].commits[1].verified is now false, and pull_requests[1].commits[0].verified is now false, and pull_requests[1].commits[1].verified is now false, and pull_requests[0].commits is now in reverse order, and pull_requests[1].commits is now in reverse order"
        ]
    );
    assert_eq!(
        lines_inputs(for_line, &lines, two_pull_requests()),
        [json!({"pull_requests": [
            {"number": 7, "commits": [{"sha": "b", "verified": false}, {"sha": "a", "verified": false}]},
            {"number": 8, "commits": [{"sha": "d", "verified": false}, {"sha": "c", "verified": false}]}
        ]})]
    );
}

#[test]
fn a_when_line_that_reads_an_alias_in_its_path_is_made_under_each_item_of_that_alias() {
    let input = json!({"ds": [{"v": 0, "xs": [1, 2]}, {"v": 0, "xs": [3]}], "flag": false});
    assert_eq!(
        lines_inputs(
            Some("every ds as d, every d.xs as x"),
            &["x becomes 0", "d.v becomes 1", "flag becomes true"],
            input
        ),
        [json!({"ds": [{"v": 1, "xs": [0, 0]}, {"v": 1, "xs": [0]}], "flag": true})]
    );
}

#[test]
fn a_when_line_that_reads_an_alias_in_its_value_is_still_made_under_each_item_and_changes_its_place_twice()
 {
    let input = json!({"deployments": [{"author": "ann", "x": 0}, {"author": "dan", "x": 0}]});
    assert_eq!(
        lines_refusal(
            Some("every deployments as d"),
            &["deployments[0].x becomes d.author"],
            input.clone()
        ),
        "the change doesn't fit the input: deployments[0].x is changed more than once in one variation"
    );
    assert_eq!(
        lines_said(
            Some("one of deployments as d"),
            &["deployments[0].x becomes d.author"],
            input
        ),
        [
            "deployments[0].x is now \"ann\"",
            "deployments[0].x is now \"dan\""
        ]
    );
}

#[test]
fn under_one_of_a_position_or_one_item_the_variations_and_their_order_stay_as_they_were() {
    let input = json!({"ds": [{"v": 0}, {"v": 0}], "ts": [5, 6]});
    assert_eq!(
        lines_inputs(
            Some("one of ds as d"),
            &["d.v becomes 1", "one of ts becomes 0"],
            input.clone()
        ),
        [
            json!({"ds": [{"v": 1}, {"v": 0}], "ts": [0, 6]}),
            json!({"ds": [{"v": 1}, {"v": 0}], "ts": [5, 0]}),
            json!({"ds": [{"v": 0}, {"v": 1}], "ts": [0, 6]}),
            json!({"ds": [{"v": 0}, {"v": 1}], "ts": [5, 0]})
        ]
    );
    assert_eq!(
        lines_inputs(
            Some("last of ds as d"),
            &["one of ts becomes 0", "d.v becomes 1"],
            input
        ),
        [
            json!({"ds": [{"v": 0}, {"v": 1}], "ts": [0, 6]}),
            json!({"ds": [{"v": 0}, {"v": 1}], "ts": [5, 0]})
        ]
    );
    assert_eq!(
        lines_inputs(
            Some("every ds as d"),
            &["one of ts becomes 0", "d.v becomes 1"],
            json!({"ds": [{"v": 0}], "ts": [5, 6]})
        ),
        [
            json!({"ds": [{"v": 1}], "ts": [0, 6]}),
            json!({"ds": [{"v": 1}], "ts": [5, 0]})
        ]
    );
}

#[test]
fn a_line_made_outside_an_every_takes_its_choices_after_those_of_the_for_line_which_change_slowest()
{
    let input = json!({"ds": [{"xs": [{"v": 1}, {"v": 2}]}, {"xs": [{"v": 3}]}], "ts": [5, 6]});
    assert_eq!(
        lines_said(
            Some("every ds as d, one of d.xs as x"),
            &["one of ts becomes 0", "x.v becomes 0"],
            input
        ),
        [
            "ds[0].xs[0].v is now 0, and ds[1].xs[0].v is now 0, and ts[0] is now 0",
            "ds[0].xs[0].v is now 0, and ds[1].xs[0].v is now 0, and ts[1] is now 0",
            "ds[0].xs[1].v is now 0, and ds[1].xs[0].v is now 0, and ts[0] is now 0",
            "ds[0].xs[1].v is now 0, and ds[1].xs[0].v is now 0, and ts[1] is now 0",
        ]
    );
}

#[test]
fn lines_made_outside_an_every_of_two_items_are_said_after_the_changes_inside_in_the_order_they_are_written()
 {
    assert_eq!(
        lines_said(
            Some("every ds as d"),
            &["flag becomes true", "d.v becomes 1", "other becomes 2"],
            json!({"ds": [{"v": 0}, {"v": 0}], "flag": false, "other": 0})
        ),
        ["ds[0].v is now 1, and ds[1].v is now 1, and flag is now true, and other is now 2"]
    );
}

#[test]
fn on_one_item_the_places_are_said_in_the_order_the_lines_are_written() {
    assert_eq!(
        lines_said(
            Some("every ds as d"),
            &["flag becomes true", "d.v becomes 1", "other becomes 2"],
            json!({"ds": [{"v": 0}], "flag": false, "other": 0})
        ),
        ["flag is now true, and ds[0].v is now 1, and other is now 2"]
    );
}

#[test]
fn under_one_of_a_line_made_once_keeps_its_place_among_the_lines_in_the_order_of_the_variations() {
    assert_eq!(
        lines_said(
            Some("one of ds as d"),
            &["one of ts becomes 0", "one of d.ys becomes 0"],
            json!({"ds": [{"ys": [1, 2]}, {"ys": [3]}], "ts": [5, 6]})
        ),
        [
            "ts[0] is now 0, and ds[0].ys[0] is now 0",
            "ts[0] is now 0, and ds[0].ys[1] is now 0",
            "ts[1] is now 0, and ds[0].ys[0] is now 0",
            "ts[1] is now 0, and ds[0].ys[1] is now 0",
            "ts[0] is now 0, and ds[1].ys[0] is now 0",
            "ts[1] is now 0, and ds[1].ys[0] is now 0",
        ]
    );
}

#[test]
fn on_one_item_a_line_made_once_keeps_its_place_among_the_lines_in_the_order_of_the_variations() {
    assert_eq!(
        lines_said(
            Some("every ds as d"),
            &["one of ts becomes 0", "one of d.ys becomes 0"],
            json!({"ds": [{"ys": [1, 2]}], "ts": [5, 6]})
        ),
        [
            "ts[0] is now 0, and ds[0].ys[0] is now 0",
            "ts[0] is now 0, and ds[0].ys[1] is now 0",
            "ts[1] is now 0, and ds[0].ys[0] is now 0",
            "ts[1] is now 0, and ds[0].ys[1] is now 0",
        ]
    );
}

fn nested_ds() -> Value {
    json!({
        "ds": [
            {"ys": [1, 2], "xs": [{"ys": [3, 4]}, {"ys": [5]}]},
            {"ys": [6], "xs": [{"ys": [7]}]}
        ],
        "ts": [8, 9]
    })
}

#[test]
fn under_two_one_of_items_lines_of_both_levels_keep_the_order_they_are_written_in() {
    assert_eq!(
        lines_said(
            Some("one of ds as d, one of d.xs as x"),
            &["one of d.ys becomes 0", "one of x.ys becomes 0"],
            nested_ds()
        ),
        [
            "ds[0].ys[0] is now 0, and ds[0].xs[0].ys[0] is now 0",
            "ds[0].ys[0] is now 0, and ds[0].xs[0].ys[1] is now 0",
            "ds[0].ys[1] is now 0, and ds[0].xs[0].ys[0] is now 0",
            "ds[0].ys[1] is now 0, and ds[0].xs[0].ys[1] is now 0",
            "ds[0].ys[0] is now 0, and ds[0].xs[1].ys[0] is now 0",
            "ds[0].ys[1] is now 0, and ds[0].xs[1].ys[0] is now 0",
            "ds[1].ys[0] is now 0, and ds[1].xs[0].ys[0] is now 0",
        ]
    );
    assert_eq!(
        lines_said(
            Some("one of ds as d, one of d.xs as x"),
            &["one of ts becomes 0", "one of x.ys becomes 0"],
            nested_ds()
        ),
        [
            "ts[0] is now 0, and ds[0].xs[0].ys[0] is now 0",
            "ts[0] is now 0, and ds[0].xs[0].ys[1] is now 0",
            "ts[1] is now 0, and ds[0].xs[0].ys[0] is now 0",
            "ts[1] is now 0, and ds[0].xs[0].ys[1] is now 0",
            "ts[0] is now 0, and ds[0].xs[1].ys[0] is now 0",
            "ts[1] is now 0, and ds[0].xs[1].ys[0] is now 0",
            "ts[0] is now 0, and ds[1].xs[0].ys[0] is now 0",
            "ts[1] is now 0, and ds[1].xs[0].ys[0] is now 0",
        ]
    );
}

#[test]
fn under_one_of_two_gets_at_two_levels_keep_the_order_they_are_written_in() {
    assert_eq!(
        lines_inputs(
            Some("one of ds as d"),
            &["ts gets 9", "d.ys gets 9"],
            json!({"ds": [{"ys": [1]}, {"ys": [2]}], "ts": [5]})
        ),
        [
            json!({"ds": [{"ys": [9, 1]}, {"ys": [2]}], "ts": [9, 5]}),
            json!({"ds": [{"ys": [1, 9]}, {"ys": [2]}], "ts": [9, 5]}),
            json!({"ds": [{"ys": [9, 1]}, {"ys": [2]}], "ts": [5, 9]}),
            json!({"ds": [{"ys": [1, 9]}, {"ys": [2]}], "ts": [5, 9]}),
            json!({"ds": [{"ys": [1]}, {"ys": [9, 2]}], "ts": [9, 5]}),
            json!({"ds": [{"ys": [1]}, {"ys": [2, 9]}], "ts": [9, 5]}),
            json!({"ds": [{"ys": [1]}, {"ys": [9, 2]}], "ts": [5, 9]}),
            json!({"ds": [{"ys": [1]}, {"ys": [2, 9]}], "ts": [5, 9]}),
        ]
    );
}

#[test]
fn under_a_position_lines_one_level_apart_are_said_in_the_order_they_are_written() {
    assert_eq!(
        lines_said(
            Some("every ds as d, last of d.xs as x"),
            &["d.extra appears as 1", "x.v becomes 0"],
            json!({"ds": [{"xs": [{"v": 1}, {"v": 2}]}, {"xs": [{"v": 3}]}]})
        ),
        [
            "ds[0].extra is now added as 1, and ds[0].xs[1].v is now 0, and ds[1].extra is now added as 1, and ds[1].xs[0].v is now 0"
        ]
    );
}

fn counted_lines(for_line: &str, lines: &[&str], input: &Value) -> Result<String, String> {
    let for_line = parse_example_for(for_line).unwrap();
    let lines: Vec<WhenLine> = lines.iter().map(|line| parse_when(line).unwrap()).collect();
    count(
        Some(&for_line),
        &lines,
        &Env {
            input,
            params: &json!({}),
            values: &Map::new(),
            aliases: Vec::new(),
        },
    )
    .map(|count| count.to_string())
}

#[test]
fn a_line_made_outside_the_for_line_is_counted_once() {
    let ds: Vec<Value> = (0..10_000).map(|v| json!({"v": v})).collect();
    assert_eq!(
        counted_lines(
            "every ds as d",
            &["d.v becomes 1", "one of ts becomes 0"],
            &json!({"ds": ds, "ts": [5, 6]})
        ),
        Ok("2".to_string())
    );
    let input = json!({"ds": [{"xs": [1, 2], "ys": [1]}, {"xs": [3, 4, 5], "ys": [2]}]});
    assert_eq!(
        counted_lines(
            "every ds as d, one of d.xs as x",
            &["x becomes 0", "every d.ys goes missing"],
            &input
        ),
        Ok("6".to_string())
    );
    assert_eq!(
        counted_lines(
            "one of ds as d, one of d.xs as x",
            &["x becomes 0", "every d.ys goes missing"],
            &input
        ),
        Ok("5".to_string())
    );
}
