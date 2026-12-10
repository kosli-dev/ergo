use ergo_policy_cli::{Failure, Outcome, run};
use ergo_policy_engine::SPEC;
use std::fs;

const POLICY: &str = r#"ergo_spec: {{spec}}
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved:
    subject: deployment
    checks:
      approver_set: approver is a non-empty string
      not_self_approved: approver does not equal author
"#;

const EXAMPLES: &str = r#"tests:
  params: {}
  examples:
    - name: a deployment needs an approver
      input: {deployments: [{id: d1, author: ann}, {id: d2, author: ann, approver: bob}]}
      outcome:
        - approved:
            - deployment d1 fails approver_set because approver is missing
            - deployment d2 passes approver_set
    - name: nobody approves their own deployment
      input: {deployments: [{id: d1, author: ann, approver: ann}]}
      outcome:
        - approved is not met:
            - deployment d1 fails not_self_approved because approver is "ann", and author is "ann"
"#;

fn file(name: &str, file: &str, text: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "ergo-policy-cli-test-{}-{name}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file);
    fs::write(&path, text.replace("{{spec}}", SPEC)).unwrap();
    path.to_string_lossy().into_owned()
}

fn args(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| a.to_string()).collect()
}

#[test]
fn help_lists_test_and_format_outcome_as_experimental_and_what_fails_test() {
    let usage = ergo_policy_cli::USAGE;
    for needle in [
        "\n       ergo report --format outcome|pretty --policy <file> --input <file> [--params <file>] [--fail]\n       ergo report --format pretty ... [--show failed|all] [--color auto|always|never]\n       ergo test <policy file> [--watch] [--show failed|all] [--max-count <N|all>] [--color auto|always|never] [--engine rust|rego] [--ergo-rego <file>] [--stdin-format json|yaml] [--vary none|read|all]\n       ergo report|violations ... [--engine rust|rego] [--ergo-rego <file>]\n",
        "\n  test         experimental: run the examples in a policy\n",
        "\nExperimental: --format outcome prints the report as outcome lines in YAML,\nready to paste into an example. test also fails when every example passed\nand no example shows a check failing, or none shows it passing.\n",
        "\n--engine rego builds the report with ergo.rego through opa, in place of the\nRust engine, for report, violations and test. The path of ergo.rego is\n--ergo-rego, or ERGO_REGO when that flag isn't given, and it is never looked\nfor on its own. opa is the one on the PATH, or ERGO_OPA when it's set.\n",
        "\n  1  with --fail, a check failed; with test, an example failed, a check is\n     missing or a change made a finding\n",
    ] {
        assert!(usage.contains(needle), "{usage}");
    }
}

#[test]
fn help_does_not_call_format_pretty_experimental() {
    let usage = ergo_policy_cli::USAGE;
    assert!(
        usage.contains("\n--format pretty prints the failed requirements first"),
        "{usage}"
    );
    assert!(!usage.contains("Experimental: --format pretty"), "{usage}");
}

#[test]
fn report_with_format_outcome_prints_the_outcome_as_yaml() {
    let policy = file("format", "policy.yaml", POLICY);
    let input = file(
        "format",
        "input.json",
        r#"{"deployments": [{"id": "d1", "author": "ann", "approver": "ann"}]}"#,
    );
    assert_eq!(
        run(&args(&["report", "--policy", &policy, "--input", &input, "--format", "outcome"])),
        Ok(Outcome::Print(
            "- not compliant\n- approved is not met:\n    - deployment d1 passes approver_set\n    - deployment d1 fails not_self_approved because approver is \"ann\", and author is \"ann\"\n".to_string()
        ))
    );
    assert_eq!(
        run(&args(&["report", "--policy", &policy, "--input", &input, "--format=outcome", "--fail"])),
        Ok(Outcome::PrintAndFail(
            "- not compliant\n- approved is not met:\n    - deployment d1 passes approver_set\n    - deployment d1 fails not_self_approved because approver is \"ann\", and author is \"ann\"\n".to_string(),
            1
        ))
    );
    let json = run(&args(&[
        "report", "--policy", &policy, "--input", &input, "--format", "json",
    ]));
    assert!(matches!(json, Ok(Outcome::Print(text)) if text.starts_with('{')));
}

#[test]
fn format_outcome_prints_a_check_ergo_adds_that_failed() {
    let policy = file("format-added", "policy.yaml", POLICY);
    let input = file("format-added", "input.json", r#"{"deployments": []}"#);
    assert_eq!(
        run(&args(&[
            "report", "--policy", &policy, "--input", &input, "--format", "outcome",
        ])),
        Ok(Outcome::Print(
            "- not compliant\n- approved is not met:\n    - fails $min_subjects because in-scope deployment count is 0\n".to_string()
        ))
    );
}

#[test]
fn format_outcome_fails_on_a_row_it_cannot_show_yet() {
    let scoped = POLICY.replace(
        "from: deployments",
        "from: deployments whose env is \"prod\"",
    );
    let policy = file("format-not-yet", "policy.yaml", &scoped);
    let input = file(
        "format-not-yet",
        "input.json",
        r#"{"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]}"#,
    );
    let got = run(&args(&[
        "report", "--policy", &policy, "--input", &input, "--format", "outcome",
    ]));
    let Err(Failure::Unsupported(message)) = got else {
        panic!("{got:?}");
    };
    assert_eq!(
        message,
        "lines for an $applies row that failed with absent, not value, aren't supported yet, as for deployment d1 in approved"
    );
}

const NAMED_WITH_A_STATUS: &str = r#"ergo_spec: {{spec}}
subjects:
  t: {from: ts, identified_by: id}
requirements:
  x: {subject: t, checks: {c: p is true}}
  x is met: {subject: t, checks: {c: w is true}}
"#;

#[test]
fn format_outcome_refuses_a_heading_that_could_name_two_requirements() {
    let policy = file("format-two-names", "policy.yaml", NAMED_WITH_A_STATUS);
    let input = file(
        "format-two-names",
        "input.json",
        r#"{"ts": [{"id": "t1", "p": true, "w": false}]}"#,
    );
    let got = run(&args(&[
        "report", "--policy", &policy, "--input", &input, "--format", "outcome",
    ]));
    let Err(failure) = got else {
        panic!("{got:?}");
    };
    assert_eq!(failure.code(), 2, "{failure:?}");
    assert!(
        failure.message().contains(
            "the heading x is met, for the status of x, would also name the requirement x is met"
        ),
        "{failure:?}"
    );
}

#[test]
fn format_outcome_with_fail_exits_three_on_a_policy_written_wrong_as_json_does() {
    let wrong = POLICY.replace("approver is a non-empty string", "approver sparkles");
    let policy = file("format-written-wrong", "policy.yaml", &wrong);
    let input = file(
        "format-written-wrong",
        "input.json",
        r#"{"deployments": [{"id": "d1", "author": "ann", "approver": "bob"}]}"#,
    );
    let json = run(&args(&[
        "report", "--policy", &policy, "--input", &input, "--fail",
    ]));
    assert!(matches!(json, Ok(Outcome::PrintAndFail(_, 3))), "{json:?}");
    let got = run(&args(&[
        "report", "--policy", &policy, "--input", &input, "--format", "outcome", "--fail",
    ]));
    let Err(failure) = got else {
        panic!("{got:?}");
    };
    assert_eq!(failure.code(), 3, "{failure:?}");
    assert!(
        failure.message().starts_with(&format!(
            "the policy file {policy} is written wrong, so the report can't be shown as an outcome: "
        )),
        "{failure:?}"
    );
    let without_fail = run(&args(&[
        "report", "--policy", &policy, "--input", &input, "--format", "outcome",
    ]));
    assert!(
        matches!(&without_fail, Err(failure) if failure.code() == 2),
        "{without_fail:?}"
    );
}

#[test]
fn format_takes_json_or_outcome_and_outcome_only_with_report() {
    let policy = file("format-wrong", "policy.yaml", POLICY);
    let input = file("format-wrong", "input.json", r#"{"deployments": []}"#);
    let cases = [
        (
            vec!["report", "--format", "xml"],
            "--format must be json, outcome or pretty",
        ),
        (
            vec!["violations", "--format", "outcome"],
            "--format outcome only goes with report",
        ),
        (
            vec!["report", "--format", "outcome", "--compact"],
            "--compact can't go with --format outcome",
        ),
        (vec!["report", "--strict"], "unknown flag '--strict'"),
    ];
    for (start, message) in cases {
        let mut all = start.clone();
        all.extend(["--policy", &policy, "--input", &input]);
        assert_eq!(
            run(&args(&all)),
            Err(Failure::Usage(message.to_string())),
            "{start:?}"
        );
    }
}

#[test]
fn test_runs_every_example_and_passes_when_each_says_what_its_report_says() {
    let policy = file("test-pass", "policy.yaml", &format!("{POLICY}{EXAMPLES}"));
    assert_eq!(
        run(&args(&["test", &policy])),
        Ok(Outcome::PrintAndFail(
            "passed: a deployment needs an approver\npassed: nobody approves their own deployment\nmissing: no example shows not_self_approved of approved passing\n2 examples: 2 passed, 0 failed, 1 check without an example\n".to_string(),
            1
        ))
    );
}

#[test]
fn test_shows_a_failed_example_with_its_lines_next_to_the_report_and_exits_one() {
    let failing = EXAMPLES.replace(
        "deployment d2 passes approver_set",
        "deployment d2 fails approver_set",
    );
    let policy = file("test-fail", "policy.yaml", &format!("{POLICY}{failing}"));
    assert_eq!(
        run(&args(&["test", &policy])),
        Ok(Outcome::PrintAndFail(
            "failed: a deployment needs an approver
  the report says deployment d2 passes approver_set
    approver is \"bob\"
  expected:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 fails approver_set
  actual:
    - approved:
        - deployment d1 fails approver_set because approver is missing
        - deployment d2 passes approver_set
passed: nobody approves their own deployment
2 examples: 1 passed, 1 failed
"
            .to_string(),
            1
        ))
    );
}

#[test]
fn test_counts_one_example_as_one_example() {
    let one = EXAMPLES.split("    - name: nobody").next().unwrap();
    let policy = file("test-one", "policy.yaml", &format!("{POLICY}{one}"));
    let Ok(Outcome::PrintAndFail(text, 1)) = run(&args(&["test", &policy])) else {
        panic!();
    };
    assert!(
        text.ends_with("\n1 example: 1 passed, 0 failed, 2 checks without an example\n"),
        "{text}"
    );
}

#[test]
fn test_refuses_examples_written_wrong() {
    let twice = EXAMPLES.replace(
        "nobody approves their own deployment",
        "a deployment needs an approver",
    );
    let policy = file("test-twice", "policy.yaml", &format!("{POLICY}{twice}"));
    assert_eq!(
        run(&args(&["test", &policy])),
        Err(Failure::File(format!(
            "the examples in the policy file {policy} are written wrong: two examples are called a deployment needs an approver"
        )))
    );
}

#[test]
fn test_says_once_that_the_policy_is_written_wrong_and_runs_no_example_exiting_two() {
    let wrong = POLICY.replace("{{spec}}", "v0.0");
    let policy = file("test-wrong", "policy.yaml", &format!("{wrong}{EXAMPLES}"));
    let Ok(Outcome::PrintAndFail(text, 2)) = run(&args(&["test", &policy])) else {
        panic!();
    };
    assert_eq!(
        text.matches("the policy is written wrong").count(),
        1,
        "{text}"
    );
    assert!(text.ends_with("\n2 examples: not run\n"), "{text}");
    assert!(!text.contains("failed:"), "{text}");
}

#[test]
fn test_refuses_a_key_written_twice_under_tests() {
    let cases = [
        (
            format!("{EXAMPLES}      outcome:\n        - compliant\n"),
            "the key outcome is written twice in tests.examples[1]",
        ),
        (
            EXAMPLES.replace("params: {}", "params: {a: 1, a: 2}"),
            "the key a is written twice in tests.params",
        ),
        (
            EXAMPLES.replace(
                "{id: d1, author: ann}",
                "{id: d1, author: ann, author: bob}",
            ),
            "the key author is written twice in tests.examples[0].input.deployments[0]",
        ),
        (
            format!("{EXAMPLES}  examples: []\n"),
            "the key examples is written twice in tests",
        ),
    ];
    for (n, (examples, problem)) in cases.into_iter().enumerate() {
        let policy = file(
            &format!("test-key-twice-{n}"),
            "policy.yaml",
            &format!("{POLICY}{examples}"),
        );
        assert_eq!(
            run(&args(&["test", &policy])),
            Err(Failure::File(format!(
                "the examples in the policy file {policy} are written wrong: {problem}"
            ))),
            "{problem}"
        );
    }
    let elsewhere = POLICY.replace(
        "    identified_by: id\n",
        "    identified_by: id\n    identified_by: id\n",
    );
    let policy = file(
        "test-key-twice-elsewhere",
        "policy.yaml",
        &format!("{elsewhere}{EXAMPLES}"),
    );
    assert!(matches!(
        run(&args(&["test", &policy])),
        Ok(Outcome::PrintAndFail(_, 1))
    ));
}

#[test]
fn test_refuses_an_outcome_written_wrong_as_it_refuses_a_missing_one() {
    for (n, (outcome, problem)) in [
        ("      outcome:\n", "example e: the outcome isn't a list"),
        ("      outcome: []\n", "example e: the outcome is empty"),
        (
            "      outcome: compliant\n",
            "example e: the outcome isn't a list",
        ),
        (
            "      outcome:\n        - approved:\n",
            "example e: the heading approved lists no lines",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let examples = format!("tests:\n  examples:\n    - name: e\n      input: {{}}\n{outcome}");
        let policy = file(
            &format!("test-outcome-wrong-{n}"),
            "policy.yaml",
            &format!("{POLICY}{examples}"),
        );
        let got = run(&args(&["test", &policy]));
        assert_eq!(
            got,
            Err(Failure::File(format!(
                "the examples in the policy file {policy} are written wrong: {problem}"
            ))),
            "{outcome}"
        );
        assert_eq!(got.unwrap_err().code(), 2);
    }
}

#[test]
fn test_takes_one_policy_file_and_no_strict() {
    let cases = [
        (vec!["test"], "test needs a policy file"),
        (
            vec!["test", "a.yaml", "b.yaml"],
            "unexpected argument 'b.yaml'",
        ),
        (
            vec!["test", "a.yaml", "--input", "i.json"],
            "--input only goes with report and violations",
        ),
        (
            vec!["test", "a.yaml", "--strict"],
            "unknown flag '--strict'",
        ),
        (
            vec!["test", "a.yaml", "--strict=yes"],
            "unknown flag '--strict'",
        ),
    ];
    for (all, message) in cases {
        assert_eq!(
            run(&args(&all)),
            Err(Failure::Usage(message.to_string())),
            "{all:?}"
        );
    }
}

const ODD_POLICY: &str = r#"ergo_spec: {{spec}}
subjects:
  pull:
    from: pulls
    identified_by: id
  pull request:
    from: prs
    identified_by: id
  t:
    from: ts
    identified_by: id
  t x:
    from: txs
    identified_by: id
requirements:
  pulled:
    subject: pull
    checks:
      c: name is "ok"
  reviewed:
    subject: pull request
    min_subjects: 0
    checks:
      c: name is "ok"
  checked:
    subject: t
    checks:
      c: name is "ok"
      'c because name is "x"': name exists
  'a: b':
    subject: t x
    checks:
      'c #1': name is "ok"
"#;

fn ascii_json(value: &serde_json::Value) -> String {
    value
        .to_string()
        .chars()
        .map(|c| {
            if c.is_ascii() && !c.is_control() {
                c.to_string()
            } else {
                format!("\\u{:04x}", c as u32)
            }
        })
        .collect()
}

fn odd_input() -> serde_json::Value {
    let mut odd = vec!["request".to_string()];
    for c in [
        '\u{7f}', '\u{80}', '\u{85}', '\u{9b}', '\u{9f}', '\u{2028}', '\u{2029}', '\u{1}', '\t',
        '\n', '"', '\\', ':', '#', '\'',
    ] {
        odd.push(format!("a{c}b"));
        odd.push(c.to_string());
    }
    let pulls: Vec<serde_json::Value> = odd
        .iter()
        .enumerate()
        .map(|(n, id)| serde_json::json!({"id": id, "name": if n % 2 == 0 { "ok" } else { id }}))
        .collect();
    let txs: Vec<serde_json::Value> = ["7.0", "1.50", "1e3", "-0", "1e400"]
        .iter()
        .map(|n| serde_json::json!({"id": serde_json::from_str::<serde_json::Value>(n).unwrap(), "name": "no"}))
        .collect();
    serde_json::json!({
        "pulls": pulls,
        "prs": [],
        "ts": [{"id": "x", "name": "x"}, {"id": "y", "name": "ok"}],
        "txs": txs,
    })
}

enum RoundTrip {
    PastedBack,
    Refused,
}

fn round_trip(name: &str, policy_text: &str, input: &serde_json::Value) -> RoundTrip {
    let policy = file(name, "policy.yaml", policy_text);
    let input_file = file(name, "input.json", &ascii_json(input));
    let printed = match run(&args(&[
        "report",
        "--policy",
        &policy,
        "--input",
        &input_file,
        "--format",
        "outcome",
    ])) {
        Ok(Outcome::Print(printed)) => printed,
        Err(failure) if failure.code() == 2 => return RoundTrip::Refused,
        got => panic!("{name}: --format outcome gave {got:?}"),
    };
    let pasted: String = printed
        .lines()
        .map(|line| format!("        {line}\n"))
        .collect();
    let with_example = format!(
        "{policy_text}tests:\n  examples:\n    - name: round trip\n      input: {}\n      outcome:\n{pasted}",
        ascii_json(input)
    );
    let tested = file(name, "tested.yaml", &with_example);
    let got = run(&args(&["test", &tested]));
    assert!(
        matches!(&got, Ok(Outcome::Print(text) | Outcome::PrintAndFail(text, 1)) if text.starts_with("passed: round trip\n")),
        "{name}: printed\n{printed}\nbut ergo test gave {got:?}"
    );
    RoundTrip::PastedBack
}

const NAMED_NOT_MET: &str = r#"ergo_spec: {{spec}}
subjects:
  t: {from: ts, identified_by: id}
requirements:
  a: {subject: t, checks: {c: p is true}}
  a is not met: {subject: t, checks: {c: w is true}}
"#;

const CHILD_POLICY: &str = r#"ergo_spec: {{spec}}
subjects:
  pull request:
    from: prs
    identified_by: number
  release:
    from: 'every "pull request".releases'
    identified_by: tag
  test run:
    from: every release.runs
    identified_by: id
  release train:
    from: trains
    identified_by: id
requirements:
  shipped:
    subject: release
    checks:
      signed: signed is true
  ran:
    subject: test run
    checks:
      ok: ok is true
  spare:
    subject: release train
    min_subjects: 0
    checks:
      ok: ok is true
"#;

fn child_input() -> serde_json::Value {
    serde_json::json!({"trains": [], "prs": [
        {"number": 7, "releases": [
            {"tag": "release", "signed": true, "runs": [
                {"id": true, "ok": true},
                {"id": "pull request", "ok": false},
                {"id": "in", "ok": true}
            ]},
            {"tag": "train", "signed": false, "runs": [{"id": 1.50, "ok": true}]},
            {"tag": "v 1", "signed": true, "runs": [{"id": "release", "ok": false}]}
        ]},
        {"number": 8, "releases": [
            {"tag": "release", "signed": true, "runs": [{"id": true, "ok": false}]}
        ]}
    ]})
}

const SCOPED_POLICY: &str = r#"ergo_spec: {{spec}}
subjects:
  deployment:
    from: deployments whose env is "prod"
    identified_by: id
  deployment d3 is out of:
    from: others
    identified_by: id
  artifact:
    from: every deployment.artifacts
    identified_by: name
requirements:
  approved:
    subject: deployment
    checks:
      approver_set: approver is a non-empty string
  tested:
    subject: artifact
    checks:
      scanned: scan is 0
"#;

const NUMBER_PARENT_POLICY: &str = r#"ergo_spec: {{spec}}
subjects:
  deployment:
    from: deployments
    identified_by: id
  deployment 7:
    from: sevens
    identified_by: id
  artifact:
    from: every deployment.artifacts
    identified_by: name
requirements:
  tested:
    subject: artifact
    checks:
      ok: ok is true
  spare:
    subject: deployment 7
    min_subjects: 0
    checks:
      ok: ok is true
"#;

#[test]
fn format_outcome_prints_a_child_subject_with_each_parent_after_in() {
    let policy = file("format-child", "policy.yaml", CHILD_POLICY);
    let input = file("format-child", "input.json", &ascii_json(&child_input()));
    let Ok(Outcome::Print(printed)) = run(&args(&[
        "report", "--policy", &policy, "--input", &input, "--format", "outcome",
    ])) else {
        panic!();
    };
    assert_eq!(
        printed,
        r#"- not compliant
- ran is not met:
    - test run true in release release in pull request 7 passes ok
    - test run "pull request" in release release in pull request 7 fails ok because ok is false
    - test run in in release release in pull request 7 passes ok
    - test run 1.5 in release "train" in pull request 7 passes ok
    - test run release in release "v 1" in pull request 7 fails ok because ok is false
    - test run true in release release in pull request 8 fails ok because ok is false
- shipped is not met:
    - release release in pull request 7 passes signed
    - release "train" in pull request 7 fails signed because signed is false
    - release "v 1" in pull request 7 passes signed
    - release release in pull request 8 passes signed
- spare is not applicable
"#
    );
}

fn without_spare(policy: &str) -> &str {
    policy.split("  spare:\n").next().unwrap()
}

#[test]
fn format_outcome_prints_the_same_lines_whether_or_not_a_requirement_uses_every_subject() {
    let input = file("format-unused", "input.json", &ascii_json(&child_input()));
    let printed = |policy_text: &str| {
        let policy = file("format-unused", "policy.yaml", policy_text);
        let Ok(Outcome::Print(printed)) = run(&args(&[
            "report", "--policy", &policy, "--input", &input, "--format", "outcome",
        ])) else {
            panic!();
        };
        printed
    };
    let used = printed(CHILD_POLICY);
    assert_eq!(
        printed(without_spare(CHILD_POLICY)),
        used.strip_suffix("- spare is not applicable\n").unwrap()
    );
}

#[test]
fn what_format_outcome_prints_pasted_under_outcome_passes_ergo_test_or_is_refused() {
    let met = serde_json::json!({"ts": [{"id": "t1", "p": true, "w": false}]});
    let not_met = serde_json::json!({"ts": [{"id": "t1", "p": false, "w": false}]});
    let number_parent = serde_json::json!({"sevens": [], "deployments": [
        {"id": 7, "artifacts": [{"name": "a", "ok": true}]}
    ]});
    for (name, policy, input, pasted_back) in [
        ("round-trip", ODD_POLICY, odd_input(), true),
        ("round-trip-child", CHILD_POLICY, child_input(), true),
        (
            "round-trip-child-unused",
            without_spare(CHILD_POLICY),
            child_input(),
            true,
        ),
        (
            "round-trip-number-parent",
            NUMBER_PARENT_POLICY,
            number_parent.clone(),
            false,
        ),
        (
            "round-trip-number-parent-unused",
            without_spare(NUMBER_PARENT_POLICY),
            number_parent,
            false,
        ),
        ("round-trip-x-met", NAMED_WITH_A_STATUS, met.clone(), false),
        (
            "round-trip-x-not-met",
            NAMED_WITH_A_STATUS,
            not_met.clone(),
            true,
        ),
        ("round-trip-a-met", NAMED_NOT_MET, met, true),
        ("round-trip-a-not-met", NAMED_NOT_MET, not_met, false),
        (
            "round-trip-scoped-empty",
            SCOPED_POLICY,
            serde_json::json!({"others": [], "deployments": []}),
            true,
        ),
        (
            "round-trip-scoped",
            SCOPED_POLICY,
            serde_json::json!({"others": [], "deployments": [
                {"id": "d1", "env": "prod", "approver": "a", "artifacts": []},
                {"id": "d3", "env": "dev"},
                {"id": "in", "env": "prod", "approver": "", "artifacts": [{"name": "in", "scan": 1}, {"name": "in", "scan": 1}]}
            ]}),
            true,
        ),
        (
            "round-trip-scoped-twins",
            SCOPED_POLICY,
            serde_json::json!({"others": [], "deployments": [
                {"id": "d1", "env": "prod", "approver": "a", "artifacts": [{"name": "x", "scan": 0}]},
                {"id": "d1", "env": "prod", "approver": "a", "artifacts": [{"name": "x", "scan": 0}]}
            ]}),
            true,
        ),
        (
            "round-trip-scoped-twins-differ",
            SCOPED_POLICY,
            serde_json::json!({"others": [], "deployments": [
                {"id": "d1", "env": "prod", "approver": "a", "artifacts": []},
                {"id": "d1", "env": "prod", "approver": "a", "artifacts": [{"name": "x", "scan": 0}]}
            ]}),
            false,
        ),
        (
            "round-trip-scoped-unreadable",
            SCOPED_POLICY,
            serde_json::json!({"others": [], "deployments": [{"id": "d4", "approver": "a"}]}),
            false,
        ),
    ] {
        let got = round_trip(name, policy, &input);
        assert_eq!(matches!(got, RoundTrip::PastedBack), pasted_back, "{name}");
    }
}

fn examples_failure(policy: &str, problem: &str) -> Result<Outcome, Failure> {
    Err(Failure::File(format!(
        "the examples in the policy file {policy} are written wrong: {problem}"
    )))
}

#[test]
fn test_names_an_unknown_top_level_field_when_the_policy_has_no_examples() {
    let policy = file(
        "test-typo",
        "policy.yaml",
        &format!("{POLICY}{}", EXAMPLES.replacen("tests:", "test:", 1)),
    );
    let got = run(&args(&["test", &policy]));
    assert_eq!(
        got,
        examples_failure(
            &policy,
            "the policy has no examples; policy test: unknown field"
        )
    );
    assert_eq!(got.unwrap_err().code(), 2);
}

#[test]
fn test_refuses_examples_left_at_the_top_level_and_says_they_moved_under_tests() {
    let cases = [
        (
            "example_params: {}\nexamples:\n  - name: e\n    input: {}\n    outcome: [compliant]\n"
                .to_string(),
            "examples moved under tests, write it as tests.examples; example_params moved under tests, write it as tests.params",
        ),
        (
            "examples: []\n".to_string(),
            "examples moved under tests, write it as tests.examples",
        ),
        (
            "example_params: {}\n".to_string(),
            "example_params moved under tests, write it as tests.params",
        ),
        (
            format!("{EXAMPLES}examples: []\n"),
            "examples moved under tests, write it as tests.examples",
        ),
    ];
    for (n, (text, problem)) in cases.into_iter().enumerate() {
        let policy = file(
            &format!("test-moved-{n}"),
            "policy.yaml",
            &format!("{POLICY}{text}"),
        );
        assert_eq!(
            run(&args(&["test", &policy])),
            examples_failure(&policy, problem),
            "{n}"
        );
    }
}

#[test]
fn test_refuses_a_key_under_tests_that_is_not_one_of_its_fields() {
    let cases = [
        (
            "tests:\n  exmples: []\n",
            "tests has an unknown key exmples",
        ),
        ("tests:\n  inputs:\n", "tests.inputs isn't an object"),
        ("tests:\n  rules: []\n", "tests has an unknown key rules"),
        ("tests: []\n", "tests isn't an object"),
        (
            "tests:\n  examples: []\n  params: {}\n  zzz: 1\n",
            "tests has an unknown key zzz",
        ),
    ];
    for (n, (text, problem)) in cases.into_iter().enumerate() {
        let policy = file(
            &format!("test-tests-key-{n}"),
            "policy.yaml",
            &format!("{POLICY}{text}"),
        );
        assert_eq!(
            run(&args(&["test", &policy])),
            examples_failure(&policy, problem),
            "{text}"
        );
    }
}

const NAMED_INPUTS: &str = r#"tests:
  inputs:
    self_approved:
      deployments:
        - {id: d1, author: ann, approver: ann}
  examples:
    - name: nobody approves their own deployment
      input: self_approved
      outcome:
        - approved is not met:
            - deployment d1 fails not_self_approved because approver is "ann", and author is "ann"
"#;

#[test]
fn test_runs_an_example_on_the_input_its_text_names_in_tests_inputs() {
    let policy = file(
        "test-named-input",
        "policy.yaml",
        &format!("{POLICY}{NAMED_INPUTS}"),
    );
    assert_eq!(
        run(&args(&["test", &policy])),
        Ok(Outcome::PrintAndFail(
            "passed: nobody approves their own deployment\nmissing: no example shows approver_set of approved failing\nmissing: no example shows approver_set of approved passing\nmissing: no example shows not_self_approved of approved passing\n1 example: 1 passed, 0 failed, 3 checks without an example\n".to_string(),
            1
        ))
    );
    let typo = file(
        "test-named-input-typo",
        "policy.yaml",
        &format!(
            "{POLICY}{}",
            NAMED_INPUTS.replace("input: self_approved", "input: self_aproved")
        ),
    );
    assert_eq!(
        run(&args(&["test", &typo])),
        examples_failure(
            &typo,
            "example nobody approves their own deployment: no input named self_aproved in tests.inputs"
        )
    );
    let twice = file(
        "test-named-input-twice",
        "policy.yaml",
        &format!(
            "{POLICY}{}",
            NAMED_INPUTS.replace("  examples:\n", "    self_approved: {}\n  examples:\n")
        ),
    );
    assert_eq!(
        run(&args(&["test", &twice])),
        examples_failure(
            &twice,
            "the key self_approved is written twice in tests.inputs"
        )
    );
}

#[test]
fn test_refuses_only_the_example_whose_for_or_when_line_is_written_wrong_and_exits_two() {
    let cases = [
        (
            "      when: some deployments.approvers goes missing\n",
            "when: in a when line, write one of instead of some",
        ),
        (
            "      for: every deployments as d\n",
            "it has for but no when",
        ),
    ];
    for (n, (lines, problem)) in cases.into_iter().enumerate() {
        let examples =
            EXAMPLES.replacen("      outcome:\n", &format!("{lines}      outcome:\n"), 1);
        let policy = file(
            &format!("test-when-{n}"),
            "policy.yaml",
            &format!("{POLICY}{examples}"),
        );
        assert_eq!(
            run(&args(&["test", &policy])),
            Ok(Outcome::PrintAndFail(
                format!(
                    "refused: a deployment needs an approver\n  {problem}\npassed: nobody approves their own deployment\n2 examples: 1 passed, 0 failed, 1 refused\n"
                ),
                2
            )),
            "{lines}"
        );
    }
}

const LOANS: &str = r#"ergo_spec: {{spec}}
subjects:
  loan:
    from: loans
    identified_by: id
requirements:
  due:
    subject: loan
    checks:
      due_date_set: due exists
tests:
  examples:
    - name: bad when
      input: {loans: [{id: L1, due: "2026-12-21"}]}
      when: loans[0].due becomes 202612-21
      outcome:
        - due is met
    - name: a loan needs a due date
      input: {loans: [{id: L1}]}
      outcome:
        - due:
            - loan L1 fails due_date_set because due is missing
"#;

const HINT: &str = r#"stops reading at column 22 ("202612-21"), where it expected a number, a path, a string, false, first, item, last, null, the or true"#;

#[test]
fn test_runs_the_other_examples_when_a_when_line_does_not_parse_and_hints_where_it_stopped() {
    let policy = file("test-bad-when", "policy.yaml", LOANS);
    assert_eq!(
        run(&args(&["test", &policy])),
        Ok(Outcome::PrintAndFail(
            format!(
                "refused: bad when\n  when: doesn't parse\n  hint: {HINT}\npassed: a loan needs a due date\n2 examples: 1 passed, 0 failed, 1 refused\n"
            ),
            2
        ))
    );
}

#[test]
fn test_names_the_line_of_a_when_list_that_does_not_parse_in_its_hint() {
    let listed = LOANS.replace(
        "      when: loans[0].due becomes 202612-21\n",
        "      when:\n        - loans[0].id becomes L2\n        - loans[0].due becomes 202612-21\n",
    );
    let policy = file("test-bad-when-list", "policy.yaml", &listed);
    assert_eq!(
        run(&args(&["test", &policy])),
        Ok(Outcome::PrintAndFail(
            format!(
                "refused: bad when\n  when line 2: doesn't parse\n  hint: when line 2 {HINT}\npassed: a loan needs a due date\n2 examples: 1 passed, 0 failed, 1 refused\n"
            ),
            2
        ))
    );
}

#[test]
fn test_says_what_an_outcome_line_expected_after_the_check_it_names() {
    let cases = [
        (
            "loan L1 fails due_date_set becuase due is missing",
            r#"after due_date_set, expected "with cause" or "because", found "becuase""#,
        ),
        (
            "loan L1 fails due_date_set wiht cause absent",
            r#"after due_date_set, expected "with cause" or "because", found "wiht""#,
        ),
        (
            "loan L1 passes due_date_set becuase due is set",
            r#"after due_date_set, expected the end of the line, found "becuase""#,
        ),
        (
            "loan L1 fails due_date_sett because due is missing",
            "it names no check of due",
        ),
    ];
    for (n, (line, problem)) in cases.into_iter().enumerate() {
        let written = LOANS.replace(
            "            - loan L1 fails due_date_set because due is missing\n",
            &format!("            - {line}\n"),
        );
        let policy = file(&format!("test-after-check-{n}"), "policy.yaml", &written);
        let Ok(Outcome::PrintAndFail(text, 2)) = run(&args(&["test", &policy])) else {
            panic!("{line}");
        };
        assert!(
            text.contains(&format!(
                "failed: a loan needs a due date\n  can't read the line '{line}': {problem}\n"
            )),
            "{line}\n{text}"
        );
    }
}

#[test]
fn test_names_the_longest_check_that_fits_before_the_word_it_cannot_read() {
    let two = LOANS
        .replace(
            "      due_date_set: due exists\n",
            "      due_date_set: due exists\n      due_date_set twice: due exists\n",
        )
        .replace(
            "            - loan L1 fails due_date_set because due is missing\n",
            "            - loan L1 fails due_date_set twice becuase due is missing\n",
        );
    let policy = file("test-after-longest", "policy.yaml", &two);
    let Ok(Outcome::PrintAndFail(text, 2)) = run(&args(&["test", &policy])) else {
        panic!();
    };
    assert!(
        text.contains(
            r#"after due_date_set twice, expected "with cause" or "because", found "becuase""#
        ),
        "{text}"
    );
}

#[test]
fn test_says_why_the_report_has_no_row_for_a_subject_without_from_and_hints_at_from() {
    let no_from = LOANS
        .replace("    from: loans\n", "")
        .replace(
            "            - loan L1 fails due_date_set because due is missing\n",
            "            - loan L1 fails due_date_set\n",
        );
    let policy = file("test-no-from", "policy.yaml", &no_from);
    let Ok(Outcome::PrintAndFail(text, 2)) = run(&args(&["test", &policy])) else {
        panic!();
    };
    assert!(
        text.contains(concat!(
            "failed: a loan needs a due date\n",
            "  the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing\n",
            "  hint: loan has no \"from\", so it reads the input's field \"loan\": write \"from\" to name the list its subjects are in\n",
            "  expected:\n",
        )),
        "{text}"
    );
}

const ARTIFACTS: &str = r#"ergo_spec: {{spec}}
subjects:
  deployment:
    from: deployments
    identified_by: id
  artifact:
    from: every deployment.artifacts
    identified_by: name
requirements:
  signed:
    subject: artifact
    checks:
      is_signed: signed is true
tests:
  examples:
    - name: a parent with no artifact
      input: {deployments: [{id: d1, artifacts: []}, {id: d2, artifacts: [{name: web, signed: true}]}]}
      outcome:
        - signed:
            - artifact web in deployment d1 fails is_signed
    - name: no parent at all
      input: {deployments: []}
      outcome:
        - signed:
            - artifact web in deployment d1 fails is_signed
    - name: a parent whose artifacts are not a list
      input: {deployments: [{id: d1, artifacts: 3}]}
      outcome:
        - signed:
            - artifact web in deployment d1 fails is_signed
    - name: another parent with no artifact
      input: {deployments: [{id: d1, artifacts: [{name: api, signed: true}]}, {id: d2, artifacts: []}]}
      outcome:
        - signed:
            - artifact web in deployment d1 fails is_signed
"#;

#[test]
fn test_says_why_a_child_has_no_row_with_the_failed_min_subjects_row_of_its_parent_or_with_no_in() {
    let policy = file("test-no-row-child", "policy.yaml", ARTIFACTS);
    let Ok(Outcome::PrintAndFail(text, 1)) = run(&args(&["test", &policy])) else {
        panic!();
    };
    let said = "the report has no row for artifact web in deployment d1 and is_signed in signed";
    let found: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("no row for"))
        .collect();
    assert_eq!(
        found,
        [
            format!("  {said}, because $min_subjects fails: in-scope artifact count is 0"),
            format!("  {said}, because $min_subjects fails: in-scope artifact count is 0"),
            format!(
                "  {said}, because $min_subjects fails: artifacts is 3, which isn't a list or an object"
            ),
            format!("  {said}"),
        ],
        "{text}"
    );
    assert!(!text.contains("hint:"), "{text}");
}

const VARIED: &str = r#"tests:
  inputs:
    approved_by_bob:
      deployments:
        - {id: d1, author: ann, approver: bob}
        - {id: d2, author: cat, approver: bob}
  examples:
    - name: nobody approves their own deployment
      input: approved_by_bob
      for: every deployments as d
      when: d.approver becomes d.author
      outcome:
        - approved:
            - deployment d1 fails not_self_approved
            - deployment d2 fails not_self_approved
    - name: an approver is optional
      input: approved_by_bob
      for: every deployments as d
      when: d.approver goes missing
      outcome:
        - approved:
            - deployment d1 passes approver_set
            - deployment d2 passes approver_set
    - name: a reviewer can be added
      input: approved_by_bob
      for: every deployments as d
      when: d.reviewers gets "eve"
      outcome:
        - approved is met
"#;

#[test]
fn test_checks_the_outcome_of_an_example_with_a_when_line_on_each_variation() {
    let policy = file("test-varied", "policy.yaml", &format!("{POLICY}{VARIED}"));
    assert_eq!(
        run(&args(&["test", &policy])),
        Ok(Outcome::PrintAndFail(
            "passed: nobody approves their own deployment\nfailed: an approver is optional\n  the outcome doesn't agree on the variation\n  deployments[0].approver is now missing, and deployments[1].approver is now missing\n    the report says deployment d1 fails approver_set with cause absent because approver is missing\n    the report says deployment d2 fails approver_set with cause absent because approver is missing\n  expected:\n    - approved:\n        - deployment d1 passes approver_set\n        - deployment d2 passes approver_set\nfailed: a reviewer can be added\n  the change doesn't fit the input: deployments[0].reviewers is missing\n3 examples: 1 passed, 2 failed\n".to_string(),
            1
        ))
    );
}

#[test]
fn test_refuses_tests_written_twice() {
    let policy = file(
        "test-tests-twice",
        "policy.yaml",
        &format!("{POLICY}{EXAMPLES}tests: {{}}\n"),
    );
    assert_eq!(
        run(&args(&["test", &policy])),
        examples_failure(&policy, "the key tests is written twice")
    );
}

#[test]
fn report_and_violations_ignore_tests_even_when_it_is_written_wrong() {
    let plain = file("ignore-plain", "policy.yaml", POLICY);
    let wrong = file(
        "ignore-wrong",
        "policy.yaml",
        &format!("{POLICY}tests:\n  exmples: 5\n  inputs: []\n"),
    );
    let input = file(
        "ignore",
        "input.json",
        r#"{"deployments": [{"id": "d1", "author": "ann", "approver": "ann"}]}"#,
    );
    for command in ["report", "violations"] {
        assert_eq!(
            run(&args(&[command, "--policy", &wrong, "--input", &input])),
            run(&args(&[command, "--policy", &plain, "--input", &input])),
            "{command}"
        );
    }
}
