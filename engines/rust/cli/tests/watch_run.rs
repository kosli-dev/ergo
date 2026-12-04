use ergo_policy_cli::args::{Parsed, parse};
use ergo_policy_cli::{Environment, Terminal, watch_with, watching};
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
tests:
  params: {}
  examples:
    - name: a deployment needs an approver
      input: {deployments: [{id: d1}]}
      outcome:
        - approved:
            - deployment d1 PLACEHOLDER approver_set
"#;

fn policy(verdict: &str) -> String {
    POLICY
        .replace("{{spec}}", SPEC)
        .replace("PLACEHOLDER", verdict)
}

fn args(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| a.to_string()).collect()
}

#[test]
fn watching_gives_the_options_only_for_test_with_watch() {
    let options = watching(&args(&["test", "p.yaml", "--watch"])).unwrap();
    assert_eq!(options.policy, "p.yaml");
    assert!(watching(&args(&["test", "p.yaml"])).is_none());
    assert!(watching(&args(&["test", "-", "--stdin-format", "json", "--watch"])).is_none());
    assert!(watching(&args(&["report", "--watch"])).is_none());
}

#[test]
fn a_save_that_fixes_the_policy_changes_the_next_run_and_a_half_saved_file_keeps_the_watch_going() {
    let dir = std::env::temp_dir().join(format!("ergo-watch-run-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("policy.yaml");
    fs::write(&path, policy("fails")).unwrap();
    let Ok(Parsed::Test(options)) = parse(&args(&["test", path.to_str().unwrap(), "--watch"]))
    else {
        panic!("not a test")
    };
    let mut saves = vec![policy("passes"), "tests: [".to_string(), policy("fails")];
    saves.reverse();
    let mut wait = || match saves.pop() {
        Some(text) => {
            fs::write(&path, text).unwrap();
            true
        }
        None => false,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    watch_with(
        options,
        &Environment::default(),
        &Terminal::default(),
        &mut out,
        &mut err,
        &mut wait,
    )
    .unwrap();
    let out = String::from_utf8(out).unwrap();
    let err = String::from_utf8(err).unwrap();
    let _ = fs::remove_dir_all(&dir);
    let footer = format!("watching {}, Ctrl-C to stop\n", path.to_str().unwrap());
    assert_eq!(out.matches(&footer).count(), 4, "{out}");
    assert_eq!(
        out.matches("1 example: 1 passed, 0 failed").count(),
        2,
        "{out}"
    );
    assert_eq!(
        out.matches("1 example: 0 passed, 1 failed").count(),
        1,
        "{out}"
    );
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.starts_with("ergo: the policy file"), "{err}");
}
