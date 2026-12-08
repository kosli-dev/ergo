use ergo_policy_engine::SPEC;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const POLICY_YAML: &str = r#"ergo_spec: {{spec}}
subjects:
  deployment:
    from: deployments whose environment is "prod"
    identified_by: id
requirements:
  prod_deploy:
    description: Every production deployment is approved
    subject: deployment
    checks:
      approved:
        description: Someone approved the deployment
        assert: approved_by is a non-empty string
"#;

const INPUT_JSON: &str = r#"{
  "deployments": [
    { "id": "d-1", "environment": "prod", "approved_by": "alice" },
    { "id": "d-2", "environment": "prod" },
    { "id": "d-3", "environment": "staging" }
  ]
}
"#;

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ergo-policy-cli-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, file: &str, text: &str) -> String {
    let path = dir.join(file);
    fs::write(&path, text.replace("{{spec}}", SPEC)).unwrap();
    path.to_string_lossy().into_owned()
}

fn ergo(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ergo"))
        .args(args)
        .output()
        .unwrap()
}

fn out(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn err(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

fn readme(name: &str) -> (String, String) {
    let dir = dir(name);
    (
        write(&dir, "policy.yaml", POLICY_YAML),
        write(&dir, "deployments.json", INPUT_JSON),
    )
}

fn rows(report: &Value) -> Vec<(String, String, bool, String)> {
    report["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["subject"]["id"].as_str().unwrap_or("").to_string(),
                row["check"].as_str().unwrap().to_string(),
                row["passed"].as_bool().unwrap(),
                row["cause"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn report_gives_the_rows_the_readme_shows() {
    let (policy, input) = readme("readme-report");
    let output = ergo(&["report", "--policy", &policy, "--input", &input]);
    assert!(output.status.success(), "{}", err(&output));
    let report: Value = serde_json::from_str(&out(&output)).unwrap();
    assert_eq!(report["compliant"], false);
    let row = |s: &str, c: &str, p: bool, k: &str| (s.to_string(), c.to_string(), p, k.to_string());
    let mut expected = vec![
        row("", "$well_formed", true, "satisfied"),
        row("", "$min_subjects", true, "satisfied"),
        row("", "$unique_ids", true, "satisfied"),
        row("d-1", "$applies", true, "satisfied"),
        row("d-2", "$applies", true, "satisfied"),
        row("d-3", "$applies", false, "value"),
        row("d-1", "approved", true, "satisfied"),
        row("d-2", "approved", false, "absent"),
    ];
    let mut got = rows(&report);
    expected.sort();
    got.sort();
    assert_eq!(got, expected);
}

#[test]
fn violations_gives_the_one_violation_the_readme_shows() {
    let (policy, input) = readme("readme-violations");
    let output = ergo(&["violations", "--policy", &policy, "--input", &input]);
    assert!(output.status.success(), "{}", err(&output));
    let violations: Value = serde_json::from_str(&out(&output)).unwrap();
    assert_eq!(
        violations,
        json!([{
            "cause": "absent",
            "check": "approved",
            "description": "Someone approved the deployment",
            "expression": "approved_by is a non-empty string",
            "failures": [{
                "kind": "assertion",
                "name": "approved_by is a non-empty string",
                "cause": "absent",
                "inputs": [{"name": "approved_by", "value": null, "locations": ["/deployments/1"], "outcome": "absent"}],
                "failures": [],
                "message": "approved_by is missing",
                "locations": ["$policy:/requirements/prod_deploy/checks/approved/assert"]
            }],
            "inputs": [{"name": "approved_by", "value": null, "locations": ["/deployments/1"], "outcome": "absent"}],
            "message": "approved_by is missing",
            "requirement": "prod_deploy",
            "subject": {"id": "d-2", "type": "deployment"}
        }])
    );
}

#[test]
fn a_report_that_is_not_compliant_still_exits_zero() {
    let (policy, input) = readme("exit-zero");
    let output = ergo(&["report", "--policy", &policy, "--input", &input]);
    assert_eq!(output.status.code(), Some(0));
    assert!(out(&output).contains("\"compliant\": false"));
}

const COMMANDS: [&str; 2] = ["report", "violations"];

fn exits(command: &str, policy: &str, input: &str, fail: bool) -> Output {
    let mut args = vec![command, "--policy", policy, "--input", input];
    if fail {
        args.push("--fail");
    }
    ergo(&args)
}

fn approved_input(name: &str) -> String {
    write(
        &dir(name),
        "approved.json",
        r#"{"deployments": [{"id": "d-1", "environment": "prod", "approved_by": "alice"}]}"#,
    )
}

fn written_wrong_policy(name: &str) -> String {
    write(
        &dir(name),
        "wrong.yaml",
        &POLICY_YAML.replace("{{spec}}", "v0.1"),
    )
}

fn one_requirement_written_wrong_policy(name: &str) -> String {
    write(
        &dir(name),
        "half-wrong.yaml",
        &format!(
            "{POLICY_YAML}  named:\n    subject: deployment\n    checks:\n      named:\n        assert: name sparkles brightly\n"
        ),
    )
}

#[test]
fn without_fail_every_report_exits_zero_whatever_it_says() {
    let (policy, input) = readme("no-fail");
    let wrong = written_wrong_policy("no-fail");
    for command in COMMANDS {
        for policy in [&policy, &wrong] {
            assert_eq!(
                exits(command, policy, &input, false).status.code(),
                Some(0),
                "{command} {policy}"
            );
        }
    }
}

#[test]
fn fail_exits_zero_when_the_policy_is_met() {
    let (policy, _) = readme("fail-met");
    let input = approved_input("fail-met");
    for command in COMMANDS {
        let output = exits(command, &policy, &input, true);
        assert_eq!(output.status.code(), Some(0), "{command}");
        assert_eq!(out(&output), out(&exits(command, &policy, &input, false)));
    }
}

#[test]
fn fail_exits_one_when_a_check_failed_and_still_prints_everything() {
    let (policy, input) = readme("fail-check");
    for command in COMMANDS {
        let output = exits(command, &policy, &input, true);
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert!(err(&output).is_empty());
        assert_eq!(out(&output), out(&exits(command, &policy, &input, false)));
    }
}

#[test]
fn fail_exits_one_when_the_input_cannot_be_read_because_that_is_a_check_failing() {
    let (policy, _) = readme("fail-null-input");
    let dir = dir("fail-null-input");
    for (file, text) in [
        ("null.json", "null"),
        ("list.json", "[1]"),
        ("prod.json", r#"{"deployments": 7}"#),
    ] {
        let input = write(&dir, file, text);
        for command in COMMANDS {
            assert_eq!(
                exits(command, &policy, &input, true).status.code(),
                Some(1),
                "{command} {file}"
            );
        }
    }
}

#[test]
fn fail_exits_two_when_a_file_cannot_be_read() {
    let (policy, _) = readme("fail-file");
    let bad = write(&dir("fail-file"), "bad.json", "{not json");
    for command in COMMANDS {
        for input in [bad.as_str(), "/nonexistent/in.json"] {
            let output = exits(command, &policy, input, true);
            assert_eq!(output.status.code(), Some(2), "{command} {input}");
            assert!(out(&output).is_empty());
        }
    }
}

#[test]
fn fail_exits_two_when_the_command_line_is_wrong() {
    let (policy, input) = readme("fail-usage");
    for command in COMMANDS {
        for args in [
            vec![command, "--policy", &policy, "--fail"],
            vec![
                command,
                "--policy",
                &policy,
                "--input",
                &input,
                "--fail=yes",
            ],
        ] {
            let output = ergo(&args);
            assert_eq!(output.status.code(), Some(2), "{args:?}");
            assert!(out(&output).is_empty());
        }
    }
}

#[test]
fn fail_exits_three_when_the_policy_is_written_wrong() {
    let (_, input) = readme("fail-wrong");
    let policy = written_wrong_policy("fail-wrong");
    for command in COMMANDS {
        let output = exits(command, &policy, &input, true);
        assert_eq!(output.status.code(), Some(3), "{command}");
        assert_eq!(out(&output), out(&exits(command, &policy, &input, false)));
    }
}

#[test]
fn fail_exits_three_when_the_policy_has_no_requirements_because_no_check_ran() {
    let (_, input) = readme("fail-empty");
    let dir = dir("fail-empty");
    for (file, text) in [
        ("empty.json", "{}"),
        ("future.json", r#"{"ergo_spec": "v9.9"}"#),
        ("none.json", r#"{"ergo_spec": "{{spec}}"}"#),
        ("null.yaml", "null\n"),
        ("list.yaml", "- 1\n"),
    ] {
        let policy = write(&dir, file, text);
        for command in COMMANDS {
            assert_eq!(
                exits(command, &policy, &input, true).status.code(),
                Some(3),
                "{command} {file}"
            );
        }
    }
}

#[test]
fn fail_exits_three_rather_than_one_when_a_check_failed_and_a_requirement_is_written_wrong() {
    let (_, input) = readme("fail-both");
    let policy = one_requirement_written_wrong_policy("fail-both");
    let report: Value =
        serde_json::from_str(&out(&exits("report", &policy, &input, false))).unwrap();
    let failed: Vec<_> = rows(&report)
        .into_iter()
        .filter(|(_, _, passed, _)| !passed)
        .map(|(_, check, _, _)| check)
        .collect();
    assert!(failed.contains(&"$well_formed".to_string()), "{failed:?}");
    assert!(failed.contains(&"approved".to_string()), "{failed:?}");
    for command in COMMANDS {
        assert_eq!(
            exits(command, &policy, &input, true).status.code(),
            Some(3),
            "{command}"
        );
    }
}

#[test]
fn help_lists_fail_and_every_exit_code() {
    let usage = out(&ergo(&["--help"]));
    assert!(usage.starts_with("∴ ergo: what follows from the evidence\n\nUsage: ergo <command> --policy <file> --input <file> [--params <file>] [--compact] [--fail]\n"));
    assert!(usage.ends_with(
        "Exit codes:
  0  the output was printed: the policy is met, or --fail isn't given
  1  with --fail, a check failed; with test, an example failed, a check is
     missing or a change made a finding
  2  the command line is wrong, a file can't be read, the output couldn't be written,
     or, with test, the policy or its examples are written wrong
  3  with --fail, the policy is written wrong or has no requirements
"
    ));
}

#[test]
fn output_is_pretty_with_two_spaces_sorted_keys_and_a_trailing_newline() {
    let (policy, input) = readme("pretty");
    let text = out(&ergo(&[
        "violations",
        "--policy",
        &policy,
        "--input",
        &input,
    ]));
    let expected = r#"[
  {
    "cause": "absent",
    "check": "approved",
    "description": "Someone approved the deployment",
    "expression": "approved_by is a non-empty string",
    "failures": [
      {
        "cause": "absent",
        "failures": [],
        "inputs": [
          {
            "locations": [
              "/deployments/1"
            ],
            "name": "approved_by",
            "outcome": "absent",
            "value": null
          }
        ],
        "kind": "assertion",
        "locations": [
          "$policy:/requirements/prod_deploy/checks/approved/assert"
        ],
        "message": "approved_by is missing",
        "name": "approved_by is a non-empty string"
      }
    ],
    "inputs": [
      {
        "locations": [
          "/deployments/1"
        ],
        "name": "approved_by",
        "outcome": "absent",
        "value": null
      }
    ],
    "message": "approved_by is missing",
    "requirement": "prod_deploy",
    "subject": {
      "id": "d-2",
      "type": "deployment"
    }
  }
]
"#;
    assert_eq!(text, expected);
}

#[test]
fn compact_prints_one_line_with_sorted_keys() {
    let (policy, input) = readme("compact");
    let text = out(&ergo(&[
        "violations",
        "--policy",
        &policy,
        "--input",
        &input,
        "--compact",
    ]));
    assert_eq!(text.matches('\n').count(), 1);
    assert!(text.ends_with("]\n"));
    assert!(text.starts_with(r#"[{"cause":"absent","check":"approved","#));
}

#[test]
fn pretty_output_escapes_like_opa() {
    let dir = dir("escape");
    let policy = write(
        &dir,
        "policy.json",
        r#"{"ergo_spec":"{{spec}}","meta":{"k":"a<b>&c\u2028é"}}"#,
    );
    let input = write(&dir, "input.json", "{}");
    let text = out(&ergo(&["report", "--policy", &policy, "--input", &input]));
    assert!(
        text.contains(r#""k": "a\u003cb\u003e\u0026c\u2028é""#),
        "{text}"
    );
}

#[test]
fn params_are_read_from_the_params_file() {
    let dir = dir("params");
    let policy = write(
        &dir,
        "policy.yaml",
        "ergo_spec: {{spec}}\nsubjects:\n  item:\n    from: items\n    identified_by: id\nrequirements:\n  r:\n    subject: item\n    checks:\n      small: n is at most $params.limit\n",
    );
    let input = write(&dir, "input.json", r#"{"items":[{"id":"a","n":5}]}"#);
    let low = write(&dir, "low.yaml", "limit: 3\n");
    let high = write(&dir, "high.json", r#"{"limit": 9}"#);
    let run = |params: &str| -> Value {
        let o = ergo(&[
            "report", "--policy", &policy, "--input", &input, "--params", params,
        ]);
        assert!(o.status.success(), "{}", err(&o));
        serde_json::from_str(&out(&o)).unwrap()
    };
    assert_eq!(run(&low)["compliant"], false);
    assert_eq!(run(&high)["compliant"], true);
}

fn fails(args: &[&str], needle: &str) {
    let output = ergo(args);
    assert_eq!(output.status.code(), Some(2), "{args:?}");
    assert!(out(&output).is_empty(), "stdout: {}", out(&output));
    let message = err(&output);
    assert!(message.contains(needle), "{message:?} lacks {needle:?}");
    assert_eq!(message.trim_end().lines().count(), 1, "{message:?}");
}

#[test]
fn an_unknown_command_fails() {
    fails(&["frobnicate"], "unknown command 'frobnicate'");
}

#[test]
fn a_missing_policy_flag_fails() {
    let (_, input) = readme("no-policy");
    fails(&["report", "--input", &input], "--policy");
}

#[test]
fn a_missing_input_flag_fails() {
    let (policy, _) = readme("no-input");
    fails(&["violations", "--policy", &policy], "--input");
}

#[test]
fn a_flag_without_a_value_fails() {
    let (policy, _) = readme("no-value");
    fails(
        &["report", "--policy", &policy, "--input"],
        "--input needs a value",
    );
    fails(
        &["report", "--input", "--policy", &policy],
        "--input needs a value",
    );
}

#[test]
fn an_empty_value_after_an_equals_sign_is_a_missing_value() {
    let (policy, input) = readme("empty-value");
    for args in [
        ["report", "--policy=", "--input", &input],
        ["report", "--policy", &policy, "--input="],
    ] {
        let output = ergo(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(err(&output).contains("needs a value"), "{}", err(&output));
    }
}

#[test]
fn an_unknown_flag_fails() {
    let (policy, input) = readme("unknown-flag");
    fails(
        &[
            "report",
            "--policy",
            &policy,
            "--input",
            &input,
            "--verbose",
        ],
        "unknown flag '--verbose'",
    );
}

#[test]
fn test_refuses_strict_as_an_unknown_flag() {
    let (policy, _) = readme("strict");
    fails(&["test", &policy, "--strict"], "unknown flag '--strict'");
}

#[test]
fn a_repeated_flag_fails() {
    let (policy, input) = readme("repeated");
    fails(
        &[
            "report", "--policy", &policy, "--policy", &policy, "--input", &input,
        ],
        "--policy given twice",
    );
}

#[test]
fn a_missing_file_fails_and_names_it() {
    let (policy, _) = readme("missing-file");
    fails(
        &[
            "report",
            "--policy",
            &policy,
            "--input",
            "/nonexistent/in.json",
        ],
        "/nonexistent/in.json",
    );
}

#[test]
fn bad_json_fails_and_names_the_file() {
    let (policy, _) = readme("bad-json");
    let bad = write(&dir("bad-json"), "bad.json", "{not json");
    fails(
        &["report", "--policy", &policy, "--input", &bad],
        "bad.json",
    );
}

#[test]
fn bad_yaml_fails_and_names_the_file() {
    let (_, input) = readme("bad-yaml");
    let bad = write(&dir("bad-yaml"), "bad.yaml", "a: [1, 2\nb: : :\n");
    fails(&["report", "--policy", &bad, "--input", &input], "bad.yaml");
}

#[test]
fn yaml_that_json_cannot_hold_is_called_valid_yaml() {
    let (policy, _) = readme("not-json");
    let dir = dir("not-json");
    for (file, text, needle) in [
        ("inf.yaml", "v: .inf\n", ".inf"),
        ("null-key.yaml", "~: a\n", "null"),
    ] {
        let input = write(&dir, file, text);
        let output = ergo(&["report", "--policy", &policy, "--input", &input]);
        assert_eq!(output.status.code(), Some(2));
        let message = err(&output);
        assert!(
            message.contains("is valid YAML that JSON can't hold") && message.contains(needle),
            "{message:?}"
        );
    }
}

#[test]
fn deep_nesting_and_an_alias_bomb_fail_without_crashing() {
    let (policy, _) = readme("hostile");
    let dir = dir("hostile");
    let mut bomb = String::from("a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n");
    for level in 1..9 {
        let aliases = vec![format!("*a{}", level - 1); 10].join(", ");
        bomb += &format!("a{level}: &a{level} [{aliases}]\n");
    }
    for (file, text, needle) in [
        (
            "deep.yaml",
            "- ".repeat(1_000_000) + "1\n",
            "can't be read: it nests more than 10,000 levels",
        ),
        ("bomb.yaml", bomb, "can't be read: it uses too many aliases"),
    ] {
        let input = write(&dir, file, &text);
        let output = ergo(&["report", "--policy", &policy, "--input", &input]);
        assert_eq!(output.status.code(), Some(2), "{file}");
        assert!(err(&output).contains(needle), "{}", err(&output));
    }
}

const YAML_WORDS_POLICY: &str = r#"ergo_spec: {{spec}}
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  approved:
    description: Every deployment is approved
    subject: deployment
    checks:
      approved: approved is true
      state: state is one of "yes", "on"
"#;

#[test]
fn yes_and_on_in_a_yaml_input_are_strings_as_opa_1_21_reads_them() {
    let dir = dir("yaml-words");
    let policy = write(&dir, "policy.yaml", YAML_WORDS_POLICY);
    let input = write(
        &dir,
        "deployments.yaml",
        "deployments:\n  - id: d-1\n    approved: yes\n    state: on\n  - id: d-2\n    approved: true\n    state: yes\n",
    );
    let output = ergo(&["report", "--policy", &policy, "--input", &input]);
    assert!(output.status.success(), "{}", err(&output));
    let report: Value = serde_json::from_str(&out(&output)).unwrap();
    let mut got = rows(&report);
    got.sort();
    let mut expected = vec![
        (
            "d-1".to_string(),
            "approved".to_string(),
            false,
            "unusable".to_string(),
        ),
        (
            "d-1".to_string(),
            "state".to_string(),
            true,
            "satisfied".to_string(),
        ),
        (
            "d-2".to_string(),
            "approved".to_string(),
            true,
            "satisfied".to_string(),
        ),
        (
            "d-2".to_string(),
            "state".to_string(),
            true,
            "satisfied".to_string(),
        ),
    ];
    expected.sort();
    assert_eq!(
        got.into_iter()
            .filter(|row| !row.0.is_empty())
            .collect::<Vec<_>>(),
        expected
    );
    let output = ergo(&["violations", "--policy", &policy, "--input", &input]);
    assert!(output.status.success(), "{}", err(&output));
    let violations: Value = serde_json::from_str(&out(&output)).unwrap();
    assert_eq!(
        violations,
        json!([{
            "cause": "unusable",
            "check": "approved",
            "description": "",
            "expression": "approved is true",
            "failures": [{
                "kind": "assertion",
                "name": "approved is true",
                "cause": "unusable",
                "inputs": [{"name": "approved", "value": "yes", "locations": ["/deployments/0/approved"], "outcome": "unusable"}],
                "failures": [],
                "message": "approved is \"yes\", which isn't true or false",
                "locations": ["$policy:/requirements/approved/checks/approved"]
            }],
            "inputs": [{"name": "approved", "value": "yes", "locations": ["/deployments/0/approved"], "outcome": "unusable"}],
            "message": "approved is \"yes\", which isn't true or false",
            "requirement": "approved",
            "subject": {"id": "d-1", "type": "deployment"}
        }])
    );
}

#[test]
fn an_unknown_extension_fails_and_names_the_file() {
    let (policy, _) = readme("extension");
    let odd = write(&dir("extension"), "input.txt", "{}");
    fails(
        &["report", "--policy", &policy, "--input", &odd],
        "input.txt",
    );
}

#[test]
fn help_prints_usage_and_exits_zero() {
    for args in [&["--help"][..], &["help"][..], &["report", "--help"][..]] {
        let output = ergo(args);
        assert_eq!(output.status.code(), Some(0));
        assert!(out(&output).starts_with("∴ ergo: what follows from the evidence\n\nUsage: ergo"));
    }
}

#[test]
fn no_arguments_prints_usage_on_stderr_and_fails() {
    let output = ergo(&[]);
    assert!(!output.status.success());
    assert!(out(&output).is_empty());
    assert!(err(&output).contains("Usage: ergo"));
}

#[test]
fn version_prints_the_crate_version_and_the_commit_it_was_built_from() {
    let output = ergo(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    let text = out(&output);
    let plain = format!("ergo {}\n", env!("CARGO_PKG_VERSION"));
    if text == plain {
        return;
    }
    let prefix = format!("ergo {} (commit ", env!("CARGO_PKG_VERSION"));
    let commit = text
        .strip_prefix(&prefix)
        .and_then(|rest| rest.strip_suffix(")\n"))
        .unwrap_or_else(|| panic!("unexpected version line: {text:?}"));
    let looks_like_a_commit = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit());
    assert!(looks_like_a_commit, "unexpected commit: {commit:?}");
}

#[test]
fn version_commit_is_the_commit_of_the_tree_it_was_built_in() {
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(head) = head else { return };
    if !head.status.success() {
        return;
    }
    let head = String::from_utf8(head.stdout).unwrap();
    let output = ergo(&["--version"]);
    assert!(
        out(&output).contains(&format!("(commit {})", head.trim())),
        "{} should name {}",
        out(&output),
        head.trim()
    );
}
