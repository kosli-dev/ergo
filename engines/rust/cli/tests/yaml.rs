use ergo_policy_engine::yaml::{Error, parse};
use serde_json::{Value, json};

fn value(text: &str) -> Value {
    parse(&format!("v: {text}\n")).unwrap()["v"].clone()
}

fn digits(text: &str) -> String {
    value(text).to_string()
}

fn digits_in_json(text: &str) -> String {
    serde_json::from_str::<Value>(text).unwrap().to_string()
}

fn same(text: &str, expected: Value) {
    let got = value(text);
    match (got.as_f64(), expected.as_f64()) {
        (Some(a), Some(b)) => assert_eq!(a, b, "{text}"),
        _ => assert_eq!(got, expected, "{text}"),
    }
}

#[test]
fn the_keys_written_twice_in_one_mapping_are_listed_with_where_they_are() {
    let text = "a: 1\na: 2\nb:\n  - {c: 1, d: 2}\n  - {c: 1, c: 2}\n";
    assert_eq!(
        parse(text),
        Ok(json!({"a": 2, "b": [{"c": 1, "d": 2}, {"c": 2}]}))
    );
    assert_eq!(
        ergo_policy_engine::yaml::repeated_keys(text),
        Ok(vec![
            vec!["a".to_string()],
            vec!["b".to_string(), "[1]".to_string(), "c".to_string()],
        ])
    );
    let merged = "x: &m {a: 1}\ny:\n  <<: *m\n  a: 2\n";
    assert_eq!(ergo_policy_engine::yaml::repeated_keys(merged), Ok(vec![]));
}

#[test]
fn only_true_and_false_are_booleans() {
    for t in ["true", "True", "TRUE"] {
        same(t, json!(true));
    }
    for t in ["false", "False", "FALSE"] {
        same(t, json!(false));
    }
}

#[test]
fn yes_no_on_and_off_are_strings_as_opa_1_22_reads_them() {
    for t in [
        "yes", "Yes", "YES", "on", "On", "ON", "y", "Y", "no", "No", "NO", "off", "Off", "OFF",
        "n", "N",
    ] {
        same(t, json!(t));
    }
    assert_eq!(
        parse("a: [yes, no, on, off, y, n]\n").unwrap(),
        json!({"a": ["yes", "no", "on", "off", "y", "n"]})
    );
    assert_eq!(parse("yes\n").unwrap(), json!("yes"));
}

#[test]
fn other_cases_of_the_words_are_strings() {
    same("tRUE", json!("tRUE"));
    same("yEs", json!("yEs"));
}

#[test]
fn null_forms() {
    for t in ["~", "null", "Null", "NULL", ""] {
        same(t, Value::Null);
    }
}

#[test]
fn boolean_keys_become_the_words() {
    let v = parse("False: 1\nTRUE: 2\n").unwrap();
    assert_eq!(v, json!({"false": 1, "true": 2}));
}

#[test]
fn yes_no_on_and_off_keys_keep_their_text() {
    let v = parse("n: 1\ny: 2\nyes: 3\noff: 4\n").unwrap();
    assert_eq!(v, json!({"n": 1, "y": 2, "yes": 3, "off": 4}));
    assert_eq!(
        parse("a: &k on\nb: {*k : 1}\n").unwrap()["b"],
        json!({"on": 1})
    );
}

#[test]
fn a_key_written_plain_and_quoted_is_one_key_and_the_last_wins() {
    assert_eq!(parse("on: 1\n'on': 2\n").unwrap(), json!({"on": 2}));
    assert_eq!(
        parse("true: a\nTrue: b\n'true': c\n").unwrap(),
        json!({"true": "c"})
    );
}

#[test]
fn number_keys_become_their_text() {
    assert_eq!(parse("1: a\n").unwrap(), json!({"1": "a"}));
    assert_eq!(parse("0x10: a\n").unwrap(), json!({"16": "a"}));
    assert_eq!(parse("1.5: a\n").unwrap(), json!({"1.5": "a"}));
}

#[test]
fn a_null_key_or_a_list_key_is_an_error() {
    assert!(parse("~: a\n").is_err());
    assert!(parse("? [1, 2]\n: a\n").is_err());
}

#[test]
fn radix_and_octal_integers() {
    same("010", json!(8));
    same("0o10", json!(8));
    same("0x10", json!(16));
    same("0x1F", json!(31));
    same("0b11", json!(3));
    same("007", json!(7));
    same("08", json!(8));
    same("-010", json!(-8));
    same("-0x10", json!(-16));
}

#[test]
fn underscores_signs_and_short_forms() {
    same("1_000", json!(1000));
    same("+1", json!(1));
    same(".5", json!(0.5));
    same("5.", json!(5));
    same("-0", json!(0));
    same("0.0", json!(0));
    same("-0.0", json!(0));
    same("0", json!(0));
}

#[test]
fn exponents() {
    same("1e3", json!(1000));
    same("1.5e-3", json!(0.0015));
    same("1E3", json!(1000));
}

#[test]
fn json_cannot_hold_forms_are_written_plain() {
    assert_eq!(digits("010"), "8");
    assert_eq!(digits("0x1F"), "31");
    assert_eq!(digits("1_000"), "1000");
    assert_eq!(digits("+1"), "1");
    assert_eq!(digits(".5"), "0.5");
    assert_eq!(digits("5."), "5");
    assert_eq!(digits("08"), "8");
    assert_eq!(digits("-.5"), "-0.5");
}

#[test]
fn digits_as_written_are_kept() {
    assert_eq!(digits("1.10"), "1.10");
    assert_eq!(digits("1e400"), digits_in_json("1e400"));
    assert_eq!(digits("-1e400"), digits_in_json("-1e400"));
    assert!(digits("1e400").starts_with("1e"));
    assert!(digits("1e400").ends_with("400"));
    assert!(value("1e400").is_number());
    assert_eq!(
        digits("123456789012345678901234567890"),
        "123456789012345678901234567890"
    );
    assert_eq!(digits("12345678901234567890"), "12345678901234567890");
    assert_eq!(
        digits("0.1000000000000000055511151231257827"),
        "0.1000000000000000055511151231257827"
    );
}

#[test]
fn a_radix_number_past_64_bits_is_a_string() {
    same("0x1ffffffffffffffff", json!("0x1ffffffffffffffff"));
}

#[test]
fn strings_stay_strings() {
    same("v0.2", json!("v0.2"));
    same("0.2.1", json!("0.2.1"));
    same("1:20", json!("1:20"));
    same("2026-10-29", json!("2026-10-29"));
    same("2026-10-29T10:00:00Z", json!("2026-10-29T10:00:00Z"));
    same("1_", json!(1));
    same("0x", json!("0x"));
}

#[test]
fn quoted_scalars_are_always_strings() {
    same("'yes'", json!("yes"));
    same("\"1e400\"", json!("1e400"));
    same("'~'", json!("~"));
    same("\"010\"", json!("010"));
}

#[test]
fn explicit_tags() {
    assert_eq!(
        parse("a: !!str 1\nb: !!int \"3\"\nc: !!float 1\n").unwrap()["a"],
        json!("1")
    );
    assert_eq!(parse("b: !!int \"3\"\n").unwrap()["b"], json!(3));
}

#[test]
fn a_tag_outside_the_core_schema_keeps_the_text_as_opa_does() {
    for (text, expected) in [
        ("!custom 1", json!("1")),
        ("!foo 010", json!("010")),
        ("!foo yes", json!("yes")),
        ("!<!foo> 5", json!("5")),
        ("!!foo 5", json!("5")),
        ("!!set a", json!("a")),
        ("!!merge 1", json!("1")),
        ("!!merge <<", json!("<<")),
        ("!foo [1, true]", json!([1, true])),
        ("!custom {x: 1}", json!({"x": 1})),
    ] {
        assert_eq!(value(text), expected, "{text}");
    }
    assert_eq!(
        parse("%TAG !e! tag:example.com,2000:\n---\na: !e!foo 5\n").unwrap(),
        json!({"a": "5"})
    );
}

#[test]
fn a_verbatim_core_tag_reads_like_its_short_form() {
    assert_eq!(value("!<tag:yaml.org,2002:int> 5"), json!(5));
    assert_eq!(value("!<tag:yaml.org,2002:str> 5"), json!("5"));
}

#[test]
fn a_timestamp_tag_writes_the_time_as_opa_1_22_does() {
    for (text, expected) in [
        ("2026-10-29", "2026-10-29T00:00:00Z"),
        ("'2001-12-14'", "2001-12-14T00:00:00Z"),
        ("0000-01-01", "0000-01-01T00:00:00Z"),
        ("2001-12-14 21:59:43", "2001-12-14T21:59:43Z"),
        ("2001-12-14  21:59:43", "2001-12-14T21:59:43Z"),
        ("2001-12-14 1:2:3", "2001-12-14T01:02:03Z"),
        ("2001-12-14 21:59:43,5", "2001-12-14T21:59:43.5Z"),
        ("2001-12-14T21:59:43+00:00", "2001-12-14T21:59:43Z"),
        ("2001-12-14T21:59:43-00:00", "2001-12-14T21:59:43Z"),
        ("2001-12-14t21:59:43Z", "2001-12-14T21:59:43Z"),
        ("2001-1-2T3:04:05.000Z", "2001-01-02T03:04:05Z"),
        ("2001-12-14T21:59:43.0Z", "2001-12-14T21:59:43Z"),
        (
            "2001-12-14T21:59:43.10-05:00",
            "2001-12-14T21:59:43.1-05:00",
        ),
        (
            "\"2001-12-14T01:02:03,25+01:00\"",
            "2001-12-14T01:02:03.25+01:00",
        ),
        (
            "2001-12-14T21:59:43.123456789123Z",
            "2001-12-14T21:59:43.123456789Z",
        ),
        ("2001-12-14T21:59:43.000+01:30", "2001-12-14T21:59:43+01:30"),
        ("2001-12-14T21:59:43+05:60", "2001-12-14T21:59:43+06:00"),
        ("2001-12-14T21:59:43+23:59", "2001-12-14T21:59:43+23:59"),
        (
            "9999-12-31T23:59:59.999999999-23:00",
            "9999-12-31T23:59:59.999999999-23:00",
        ),
    ] {
        assert_eq!(
            value(&format!("!!timestamp {text}")),
            json!(expected),
            "{text}"
        );
    }
}

#[test]
fn a_timestamp_tag_with_a_time_zone_of_24_hours_or_more_is_an_error_as_in_opa_1_22() {
    for text in [
        "2001-12-14T21:59:43+24:00",
        "2001-12-14T21:59:43+23:60",
        "2001-12-14T21:59:43-24:00",
    ] {
        assert!(
            matches!(
                parse(&format!("v: !!timestamp {text}\n")),
                Err(Error::NotJson(_))
            ),
            "{text}"
        );
    }
}

#[test]
fn a_date_written_plain_keeps_its_text() {
    for text in [
        "2001-12-14",
        "2001-12-14t21:59:43.10-05:00",
        "2001-12-14 21:59:43",
    ] {
        assert_eq!(value(text), json!(text));
    }
}

#[test]
fn a_timestamp_key_is_an_error_as_in_opa_1_22() {
    assert!(parse("!!timestamp 2001-12-14: a\n").is_err());
    assert_eq!(
        parse("2001-12-14: a\n").unwrap(),
        json!({"2001-12-14": "a"})
    );
}

#[test]
fn a_binary_tag_is_decoded_from_base64() {
    assert_eq!(parse("v: !!binary aGk=\n").unwrap()["v"], json!("hi"));
    assert_eq!(
        parse("v: !!binary |\n  aG\n  k=\n").unwrap()["v"],
        json!("hi")
    );
    assert_eq!(parse("v: !!binary /w==\n").unwrap()["v"], json!("\u{fffd}"));
    assert!(parse("v: !!binary '!!!'\n").is_err());
}

#[test]
fn a_binary_tag_takes_only_padded_standard_base64_as_opa_does() {
    for text in ["aGk", "a-_k", "'aG k='", "aG=k", "a==="] {
        assert!(parse(&format!("v: !!binary {text}\n")).is_err(), "{text}");
    }
}

#[test]
fn anchors_aliases_and_merge_keys() {
    let v = parse("base: &b\n  k: 1\ncopy: *b\nmerged:\n  <<: *b\n  j: 2\n").unwrap();
    assert_eq!(
        v,
        json!({"base": {"k": 1}, "copy": {"k": 1}, "merged": {"j": 2, "k": 1}})
    );
}

#[test]
fn a_key_written_in_the_map_wins_over_a_merged_one_wherever_it_is() {
    let v = parse("b: &b\n  k: 1\n  j: 1\nm:\n  k: 2\n  <<: *b\no:\n  <<: *b\n  k: 3\n").unwrap();
    assert_eq!(v["m"], json!({"k": 2, "j": 1}));
    assert_eq!(v["o"], json!({"k": 3, "j": 1}));
    let v = parse("a: &a {k: 1}\nm:\n  k: 0\n  k: 2\n  <<: *a\n").unwrap();
    assert_eq!(v["m"], json!({"k": 2}));
    assert_eq!(
        parse("m: {<<: {k: 1}, k: 2}\n").unwrap()["m"],
        json!({"k": 2})
    );
    let v = parse("x: &x {a: 1}\nm:\n  <<: *x\n  a: ~\n").unwrap();
    assert_eq!(v["m"], json!({"a": null}));
}

#[test]
fn the_first_of_several_merge_keys_wins() {
    let v = parse("a: &a {k: 1}\nb: &b {k: 2}\nm:\n  <<: *a\n  <<: *b\n").unwrap();
    assert_eq!(v["m"], json!({"k": 1}));
    let v = parse("m:\n  <<: {k: 1}\n  <<: {k: 2, j: 2}\n  j: 3\n").unwrap();
    assert_eq!(v["m"], json!({"k": 1, "j": 3}));
    let v = parse("m:\n  <<: {k: 1}\n  <<: [{k: 2}, {j: 1}]\n").unwrap();
    assert_eq!(v["m"], json!({"k": 1, "j": 1}));
}

#[test]
fn a_merged_map_keeps_its_own_keys_over_what_it_merges() {
    let v = parse("a: &a {k: 1, <<: {k: 9, z: 9}}\nm:\n  <<: *a\n").unwrap();
    assert_eq!(v["a"], json!({"k": 1, "z": 9}));
    assert_eq!(v["m"], json!({"k": 1, "z": 9}));
    let v = parse("m:\n  <<: {<<: {k: 1, z: 1}, k: 2}\n").unwrap();
    assert_eq!(v["m"], json!({"k": 2, "z": 1}));
}

#[test]
fn a_key_next_to_a_merge_key_keeps_its_text() {
    let v = parse("base: &b {k: 1}\nm:\n  <<: *b\n  y: 2\n").unwrap();
    assert_eq!(v["m"], json!({"k": 1, "y": 2}));
    assert_eq!(parse("m:\n  <<: {on: 1}\n").unwrap()["m"], json!({"on": 1}));
    let v = parse("m: &m\n  <<: {k: 1}\nn: *m\n").unwrap();
    assert_eq!(v, json!({"m": {"k": 1}, "n": {"k": 1}}));
}

#[test]
fn a_merge_key_is_plain_or_tagged_merge() {
    assert_eq!(
        parse("m:\n  !!merge <<: {k: 1}\n").unwrap()["m"],
        json!({"k": 1})
    );
    assert_eq!(
        parse("m:\n  !!merge '<<': {k: 1}\n").unwrap()["m"],
        json!({"k": 1})
    );
    assert_eq!(parse("m:\n  ! <<: {k: 1}\n").unwrap()["m"], json!({"k": 1}));
    assert_eq!(
        parse("m:\n  <<: {k: 1}\n  !!merge <<: {k: 2}\n").unwrap()["m"],
        json!({"k": 1})
    );
    for text in ["'<<'", "! '<<'", "!!str <<"] {
        assert_eq!(
            parse(&format!("m:\n  {text}: {{k: 1}}\n")).unwrap()["m"],
            json!({"<<": {"k": 1}}),
            "{text}"
        );
    }
    assert_eq!(
        parse("m:\n  !!merge foo: {k: 1}\n").unwrap()["m"],
        json!({"foo": {"k": 1}})
    );
}

#[test]
fn earlier_maps_in_a_merge_list_win() {
    let v = parse("a: &a {k: 1}\nb: &b {k: 2, j: 3}\nm:\n  <<: [*a, *b]\n").unwrap();
    assert_eq!(v["m"], json!({"k": 1, "j": 3}));
}

#[test]
fn the_first_map_of_a_merge_list_wins_over_a_later_explicit_key_only_before_it() {
    let v = parse("a: &a {k: 1}\nb: &b {k: 2, z: 3}\nm:\n  <<: [*a, *b]\n").unwrap();
    assert_eq!(v["m"], json!({"k": 1, "z": 3}));
}

#[test]
fn a_merge_of_a_non_map_is_an_error() {
    for text in [
        "m:\n  <<: 1\n",
        "m:\n  <<: ~\n",
        "m:\n  <<: [{k: 1}, 5]\n",
        "m:\n  <<: {k: 1}\n  <<: 5\n",
        "a: &a [{k: 1}]\nm:\n  <<: *a\n",
    ] {
        assert!(parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn an_alias_to_an_unknown_anchor_is_an_error() {
    assert!(parse("a: *nope\n").is_err());
}

#[test]
fn the_last_duplicate_key_wins_even_nested() {
    assert_eq!(parse("a: 1\na: 2\n").unwrap(), json!({"a": 2}));
    assert_eq!(
        parse("x:\n  a: 1\n  a: 2\n").unwrap(),
        json!({"x": {"a": 2}})
    );
}

#[test]
fn infinity_and_nan_are_errors() {
    for t in [
        ".inf", "-.inf", "+.inf", ".Inf", ".INF", ".nan", ".NaN", ".NAN",
    ] {
        assert!(parse(&format!("v: {t}\n")).is_err(), "{t}");
    }
}

#[test]
fn only_the_first_document_is_read() {
    assert_eq!(parse("a: 1\n---\nb: 2\n").unwrap(), json!({"a": 1}));
    assert_eq!(parse("a: 1\n---\nb: !!int foo\n").unwrap(), json!({"a": 1}));
    assert_eq!(parse("a: 1\n---\nb: 1\nb: 2\n").unwrap(), json!({"a": 1}));
    assert_eq!(parse("a: &x 1\n---\nb: *x\n").unwrap(), json!({"a": 1}));
    assert_eq!(parse("a: 1\n---\nb: .inf\n").unwrap(), json!({"a": 1}));
    assert_eq!(parse("a: 1\n---\n").unwrap(), json!({"a": 1}));
    assert_eq!(parse("---\n---\na: 1\n").unwrap(), Value::Null);
}

#[test]
fn a_later_document_that_is_not_valid_yaml_is_an_error_as_in_opa_1_22() {
    for text in [
        "a: 1\n---\nb: [\n",
        "a: 1\n---\nb: &x [\n",
        "a: 1\n---\nb: *nope\n",
        "a: 1\n--- |\n  text\n---\nc: *nope\n",
    ] {
        assert!(matches!(parse(text), Err(Error::Invalid(_))), "{text:?}");
    }
}

#[test]
fn a_later_document_too_deep_or_of_another_yaml_version_is_refused_as_in_opa_1_22() {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(|| {
            refused(&format!("a: 1\n---\n{}", nested(10_001)), "10,000");
            assert_eq!(
                parse(&format!("a: 1\n---\n{}", nested(10_000))).unwrap(),
                json!({"a": 1})
            );
        })
        .unwrap()
        .join()
        .unwrap();
    refused("a: 1\n...\n%YAML 1.2\n---\nb: 1\n", "%YAML");
    assert_eq!(
        parse("a: 1\n...\n%YAML 1.1\n---\nb: 1\n").unwrap(),
        json!({"a": 1})
    );
}

#[test]
fn the_same_alias_twice_as_a_key_is_an_error_as_in_opa_1_22() {
    assert!(parse("a: &a k\nm:\n  *a : 1\n  *a : 2\n").is_err());
    assert_eq!(
        parse("a: &a k\nm:\n  *a : 1\n  k: 2\n").unwrap()["m"],
        json!({"k": 2})
    );
    assert_eq!(
        parse("a: &a k\nm:\n  k: 1\n  *a : 2\n").unwrap()["m"],
        json!({"k": 2})
    );
}

#[test]
fn an_alias_key_is_repeated_by_the_anchor_name_as_opa_1_22_compares_them() {
    for text in [
        "a: &k foo\nm:\n  *k : 1\n  x: &k bar\n  *k : 2\n",
        "x: &k foo\nm:\n  *k : 1\n  *k : 2\n",
        "a: &k foo\nb: &k foo\nm:\n  *k : 1\n  *k : 2\n",
        "&k foo: 1\nm:\n  *k : 1\n  *k : 2\n",
        "m:\n  x: &k foo\n  *k : 1\n  y: &k bar\n  *k : 2\n",
        "a: &k [1]\nm:\n  *k : 1\n  *k : 2\n",
        "a: &k foo\nm: {*k : 1, *k : 2}\n",
        "é: &k foo\nm:\n  *k : 1\n  *k : 2\n",
    ] {
        assert!(parse(text).is_err(), "{text:?}");
    }
    for (text, expected) in [
        ("m:\n  &k foo: 1\n  *k : 2\n", json!({"m": {"foo": 2}})),
        (
            "a: &k foo\nb: &j foo\nm:\n  *k : 1\n  *j : 2\n",
            json!({"a": "foo", "b": "foo", "m": {"foo": 2}}),
        ),
        (
            "a: &k foo\nm:\n  *k : 1\n  n:\n    *k : 2\n",
            json!({"a": "foo", "m": {"foo": 1, "n": {"foo": 2}}}),
        ),
        (
            "é: &kk foo\nm:\n  *kk : 1\n  x: &k foo\n  *k : 2\n",
            json!({"é": "foo", "m": {"foo": 2, "x": "foo"}}),
        ),
    ] {
        assert_eq!(parse(text).unwrap(), expected, "{text:?}");
    }
}

#[test]
fn a_bare_exclamation_mark_tag_reads_a_plain_value_as_if_it_had_no_tag_as_in_opa_1_21() {
    for (text, expected) in [
        ("! 5", json!(5)),
        ("! true", json!(true)),
        ("! ~", Value::Null),
        ("! null", Value::Null),
        ("!", Value::Null),
        ("! 0x10", json!(16)),
        ("! 010", json!(8)),
        ("! 1.5", json!(1.5)),
        ("! 9223372036854775808", json!(9223372036854775808u64)),
        ("! yes", json!("yes")),
        ("! 2001-12-14", json!("2001-12-14")),
        ("&a ! 5", json!(5)),
        ("! &a 5", json!(5)),
        ("! ''", json!("")),
        ("! '5'", json!("5")),
        ("! \"true\"", json!("true")),
        ("! |\n  5\n", json!("5\n")),
        ("! [1, true]", json!([1, true])),
        ("! {a: 1}", json!({"a": 1})),
    ] {
        same(text, expected);
    }
    assert_eq!(
        parse("a: &x ! 5\nb: *x\n").unwrap(),
        json!({"a": 5, "b": 5})
    );
    assert_eq!(parse("! 5\n").unwrap(), json!(5));
    assert_eq!(parse("! ~\n").unwrap(), Value::Null);
    assert_eq!(parse("v: !\n  - 1\n").unwrap(), json!({"v": [1]}));
    assert_eq!(parse("! 5: a\n").unwrap(), json!({"5": "a"}));
    assert_eq!(parse("! .inf: a\n").unwrap(), json!({".inf": "a"}));
    assert_eq!(parse("! '<<': 1\n").unwrap(), json!({"<<": 1}));
    assert!(parse("v: ! .inf\n").is_err());
    assert!(parse("! ~: 1\n").is_err());
}

#[test]
fn an_empty_file_is_null_and_a_top_level_list_or_scalar_is_kept() {
    assert_eq!(parse("").unwrap(), Value::Null);
    assert_eq!(parse("# nothing\n").unwrap(), Value::Null);
    assert_eq!(parse("- 1\n- 2\n").unwrap(), json!([1, 2]));
    assert_eq!(parse("hello\n").unwrap(), json!("hello"));
}

#[test]
fn nested_lists_and_flow_collections() {
    assert_eq!(
        parse("a: [1, {b: true}]\n").unwrap(),
        json!({"a": [1, {"b": true}]})
    );
}

fn nested(levels: usize) -> String {
    "- ".repeat(levels) + "1\n"
}

fn refused(text: &str, needle: &str) {
    match parse(text) {
        Err(Error::Refused(message)) => assert!(message.contains(needle), "{message}"),
        other => panic!("{needle}: {:?}", other.map(|_| ())),
    }
}

#[test]
fn ten_thousand_levels_of_nesting_are_read() {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(|| {
            let mut value = parse(&nested(10_000)).unwrap();
            let mut levels = 0;
            while let Value::Array(mut items) = value {
                levels += 1;
                value = items.pop().unwrap();
            }
            assert_eq!(levels, 10_000);
            assert_eq!(value, json!(1));
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn more_than_ten_thousand_levels_of_nesting_are_refused_as_opa_refuses_them() {
    for levels in [10_001, 1_000_000] {
        refused(&nested(levels), "10,000 levels");
    }
}

fn aliases(levels: usize) -> String {
    let mut text = String::from("a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n");
    for level in 1..levels {
        let previous = format!("*a{}", level - 1);
        text += &format!("a{level}: &a{level} [{}]\n", vec![previous; 10].join(", "));
    }
    text
}

#[test]
fn a_few_levels_of_aliases_are_read() {
    let value = parse(&aliases(3)).unwrap();
    assert_eq!(value["a2"].as_array().unwrap().len(), 10);
    assert_eq!(value["a2"][9][9][9], json!("x"));
}

#[test]
fn too_many_aliases_are_refused_as_opa_refuses_them() {
    for levels in [4, 6, 9] {
        refused(&aliases(levels), "aliases");
    }
}

#[test]
fn a_core_tag_that_does_not_fit_the_value_is_refused_as_opa_refuses_it() {
    for text in [
        "!!int abc",
        "!!int 1.5",
        "!!int",
        "!!int ''",
        "!!int 08",
        "!!int 1e3",
        "!!int 123456789012345678901",
        "!!float abc",
        "!!float yes",
        "!!float 12345678901234567890",
        "!!bool 1",
        "!!bool ''",
        "!!null foo",
        "!!null alice",
        "!!timestamp alice",
        "!!timestamp 123",
        "!!timestamp 2001-2-30",
        "!!timestamp 2001-13-01",
        "!!timestamp 2001-12-14T25:00:00Z",
        "!!timestamp 2001-12-14T21:60:00Z",
        "!!timestamp 2001-12-14 21:59:43.10 -5",
        "!!timestamp 02001-12-14",
        "!!timestamp 2001-12-14T21:59:43+0500",
        "!!timestamp 2001-12-14T21:59:43",
        "!!timestamp 2001-12-14T21:59:43.Z",
        "!!timestamp 2001-12-14T21:59Z",
        "!!timestamp 2001-12-14T21:59:43z",
        "!!timestamp 2001-12-14T21:59:43+5:00",
        "!!timestamp 2001-12-14T21:59:43.1+05:6",
        "!!timestamp 2001-12-14 21:59:43 Z",
        "!!timestamp 2001-12-14T24:00:00Z",
        "!!timestamp 2001-12-14T21:59:60Z",
        "!!timestamp 2001-012-14",
        "!!bool yes",
        "!!bool on",
        "!!bool 'yes'",
        "!!int yes",
    ] {
        match parse(&format!("v: {text}\n")) {
            Err(Error::Invalid(message)) => assert!(message.contains("!!"), "{text}: {message}"),
            other => panic!("{text}: {other:?}"),
        }
    }
}

#[test]
fn a_core_tag_that_fits_the_value_reads_as_opa_reads_it() {
    for (text, expected) in [
        ("!!float 1", json!(1)),
        ("!!float 0x10", json!(16)),
        ("!!float '1.5'", json!(1.5)),
        ("!!int 0x1F", json!(31)),
        ("!!int 1_000", json!(1000)),
        ("!!int '12'", json!(12)),
        ("!!int 12345678901234567890", json!(12345678901234567890u64)),
        ("!!bool true", json!(true)),
        ("!!bool 'True'", json!(true)),
        ("!!bool FALSE", json!(false)),
        ("!!null", Value::Null),
        ("!!null ''", Value::Null),
        ("!!null ~", Value::Null),
        ("!!str 123", json!("123")),
        ("!!str yes", json!("yes")),
        ("!!timestamp 2001-12-14", json!("2001-12-14T00:00:00Z")),
        ("!!timestamp 2000-02-29", json!("2000-02-29T00:00:00Z")),
        (
            "!!timestamp 2001-12-14t21:59:43.10-05:00",
            json!("2001-12-14T21:59:43.1-05:00"),
        ),
        (
            "!!timestamp 2001-12-14T1:2:3,5+01:00",
            json!("2001-12-14T01:02:03.5+01:00"),
        ),
    ] {
        same(text, expected);
    }
}

#[test]
fn a_scalar_starting_with_a_dot_takes_underscores_only_between_digits() {
    same("._5", json!("._5"));
    same(".5_", json!(".5_"));
    same(".5__0", json!(".5__0"));
    same(".5e_3", json!(".5e_3"));
    same(".5_0", json!(0.5));
    same(".1_2e1_0", json!(1.2e9));
}

#[test]
fn control_characters_are_refused_as_opa_refuses_them() {
    for text in [
        "a: x\u{1}y\n",
        "a: x\u{7f}y\n",
        "a: \"x\u{9f}y\"\n",
        "a: \u{fffe}\n",
        "a: 1 # x\u{1}\n",
        "a: 1\n---\nb: \u{1}\n",
    ] {
        match parse(text) {
            Err(Error::Invalid(message)) => {
                assert!(message.contains("control character"), "{message}")
            }
            other => panic!("{text:?}: {other:?}"),
        }
    }
}

#[test]
fn characters_yaml_allows_are_read() {
    assert_eq!(
        parse("a: \"x\ty\u{a0}\u{1f600}\"\n").unwrap(),
        json!({"a": "x\ty\u{a0}\u{1f600}"})
    );
    assert_eq!(parse("\u{feff}a: 1\r\n").unwrap(), json!({"a": 1}));
}

#[test]
fn a_yaml_version_other_than_1_1_is_refused_as_opa_refuses_it() {
    for version in [
        "1.2", "1.0", "2.0", "1.10", "1.1.1", "1", "1.1x", "+1.1", "001.1", "1.001", "",
    ] {
        refused(&format!("%YAML {version}\n---\na: 1\n"), "%YAML");
    }
    refused("# c\n\n%YAML 1.2\n---\na: 1\n", "%YAML");
}

#[test]
fn a_directive_other_than_yaml_and_tag_is_refused_as_opa_refuses_it() {
    for text in [
        "%FOO bar\n---\na: 1\n",
        "%FOO\n---\na: 1\n",
        "%YAMLX 1.1\n---\na: 1\n",
        "%TAGS a b\n---\na: 1\n",
        "%yaml 1.1\n---\na: 1\n",
        "%YAML 1.1\n%FOO\n---\na: 1\n",
        "a: 1\n...\n%FOO bar\n---\nb: 1\n",
    ] {
        assert!(matches!(parse(text), Err(Error::Invalid(_))), "{text:?}");
    }
}

#[test]
fn yaml_1_1_is_read() {
    for version in ["1.1", "01.1", "1.01", "01.01", "1.1 # c", "\t1.1"] {
        assert_eq!(
            parse(&format!("%YAML {version}\n---\na: 1\n")).unwrap(),
            json!({"a": 1}),
            "{version}"
        );
    }
    assert_eq!(
        parse("%TAG !e! tag:example.com,2000:\n---\na: 1\n").unwrap(),
        json!({"a": 1})
    );
    assert_eq!(
        parse("a: '%YAML 1.2'\n").unwrap(),
        json!({"a": "%YAML 1.2"})
    );
}

#[test]
fn a_merge_of_an_alias_to_a_list_is_refused_as_opa_refuses_it() {
    refused("l: &l [{a: 1}]\nm:\n  <<: *l\n", "merge");
}

#[test]
fn number_keys_are_named_as_opa_names_them() {
    for (text, name) in [
        ("1.0", "1"),
        ("1e3", "1000"),
        ("100000000.0", "1e+08"),
        ("3.14159265358979", "3.1415927"),
        ("1e-7", "1e-07"),
        ("-1.5e-5", "-1.5e-05"),
        ("1e21", "1e+21"),
        ("0.000123", "0.000123"),
        ("123456.7", "123456.7"),
        ("1234567.0", "1.234567e+06"),
        ("16777217.0", "1.6777216e+07"),
        ("-0", "0"),
        ("-0.0", "-0"),
        ("1e-50", "0"),
        ("-1e-50", "-0"),
        ("1e-400", "0"),
        ("18446744073709551616", "1.8446744e+19"),
        ("1e300", ".inf"),
        ("1e400", "1e400"),
        (".inf", ".inf"),
        ("+.inf", ".inf"),
        ("-.inf", "-.inf"),
        (".NaN", ".nan"),
        ("08", "8"),
        ("1_000", "1000"),
        ("0x10", "16"),
        ("._5", "._5"),
        ("!!float 1", "1"),
        ("9223372036854775807", "9223372036854775807"),
        ("-9223372036854775808", "-9223372036854775808"),
    ] {
        assert_eq!(
            parse(&format!("{text}: a\n")).unwrap(),
            json!({name: "a"}),
            "{text}"
        );
    }
}

#[test]
fn an_alias_used_as_a_key_is_named_like_the_scalar_it_points_to() {
    assert_eq!(
        parse("a: &x 1.0\n*x : b\n").unwrap(),
        json!({"a": 1.0, "1": "b"})
    );
}

#[test]
fn a_key_up_to_the_largest_unsigned_64_bit_integer_is_named_by_its_digits_as_in_opa_1_22() {
    for (text, name) in [
        ("9223372036854775808", "9223372036854775808"),
        ("18446744073709551615", "18446744073709551615"),
        ("0xffffffffffffffff", "18446744073709551615"),
        ("-9223372036854775809", "-9.223372e+18"),
    ] {
        assert_eq!(
            parse(&format!("{text}: a\n")).unwrap(),
            json!({name: "a"}),
            "{text}"
        );
    }
}

#[test]
fn nel_is_a_line_break_as_in_yaml_1_1() {
    assert_eq!(
        parse("a:\n  b: \"x\u{85}    y\"\n").unwrap(),
        json!({"a": {"b": "x y"}})
    );
    assert_eq!(parse("a: \"x\u{85}y\"\n").unwrap(), json!({"a": "x y"}));
    assert_eq!(
        parse("a: |\n  x\u{85}  y\n").unwrap(),
        json!({"a": "x\ny\n"})
    );
    assert_eq!(
        parse("a: x\u{85}b: 1\n").unwrap(),
        json!({"a": "x", "b": 1})
    );
}

#[test]
fn a_quoted_scalar_can_go_on_at_the_start_of_a_line_as_in_yaml_1_1() {
    for (text, expected) in [
        ("a: \"x\ny\"\n", json!({"a": "x y"})),
        ("a: 'x\ny'\n", json!({"a": "x y"})),
        ("a: \"x\n\ny\"\n", json!({"a": "x\ny"})),
        ("a: \"x\\\ny\"\n", json!({"a": "xy"})),
        ("a: \"x\n \ty\"\n", json!({"a": "x y"})),
        ("a:\n  b: \"x\ny\"\n", json!({"a": {"b": "x y"}})),
        ("- \"x\ny\"\n", json!(["x y"])),
        ("a: \"q\\\"\nz\"\n", json!({"a": "q\" z"})),
        ("a: 'it''s\nz'\n", json!({"a": "it's z"})),
        ("a: \"x\ny\"\nb: 'p\nq'\n", json!({"a": "x y", "b": "p q"})),
        ("a: \"x\n  ---\ny\"\n", json!({"a": "x --- y"})),
        ("a: \"x\n---y\"\n", json!({"a": "x ---y"})),
    ] {
        assert_eq!(parse(text).unwrap(), expected, "{text:?}");
    }
}

#[test]
fn a_quoted_scalar_still_stops_at_a_document_marker_or_the_end_of_the_file() {
    for text in ["a: \"x\n---\ny\"\n", "a: \"x\n...\ny\"\n", "a: \"x\ny\n"] {
        assert!(matches!(parse(text), Err(Error::Invalid(_))), "{text:?}");
    }
}

fn anchored(levels: usize) -> String {
    (0..levels)
        .map(|level| format!("{}k: &a{level}\n", " ".repeat(level)))
        .collect()
}

#[test]
fn an_anchor_on_every_level_of_a_deep_file_stays_cheap() {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(|| {
            let started = std::time::Instant::now();
            let mut value = parse(&anchored(5_000)).unwrap();
            let mut levels = 0;
            while let Value::Object(mut map) = value {
                levels += 1;
                value = map.remove("k").unwrap();
            }
            assert_eq!(levels, 5_000);
            assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
        })
        .unwrap()
        .join()
        .unwrap();
}
