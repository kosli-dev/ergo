use ergo_policy_cli::args::{Parsed, parse};
use ergo_policy_cli::{Environment, Failure, Outcome, run, run_in};
use ergo_policy_engine::examples::Vary;

fn args(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| a.to_string()).collect()
}

fn vary(extra: &[&str]) -> Vary {
    let mut all = vec!["test", "p.yaml"];
    all.extend(extra);
    match parse(&args(&all)) {
        Ok(Parsed::Test(options)) => options.vary,
        other => panic!("{other:?}"),
    }
}

fn refusal(all: &[&str]) -> String {
    match parse(&args(all)) {
        Err(Failure::Usage(message)) => message,
        other => panic!("{all:?} gave {other:?}"),
    }
}

#[test]
fn test_varies_what_the_reports_read_unless_vary_says_none_or_all() {
    assert_eq!(vary(&[]), Vary::Read);
    assert_eq!(vary(&["--vary", "none"]), Vary::None);
    assert_eq!(vary(&["--vary", "read"]), Vary::Read);
    assert_eq!(vary(&["--vary=all"]), Vary::All);
}

#[test]
fn vary_is_refused_with_another_value_and_outside_test() {
    assert_eq!(
        refusal(&["test", "p.yaml", "--vary", "some"]),
        "--vary must be none, read or all"
    );
    assert_eq!(
        refusal(&["report", "--policy", "p", "--input", "i", "--vary", "read"]),
        "--vary only goes with test"
    );
}

const POLICY: &str = r#"
ergo_spec: "{{spec}}"
subjects:
  pr:
    from: pull_requests
    identified_by: number
requirements:
  approved:
    subject: pr
    checks:
      two: count of approvers is 2
tests:
  inputs:
    two_approvers:
      pull_requests:
        - number: 7
          approvers: [ann, bob]
    one_approver:
      pull_requests:
        - number: 8
          approvers: [ann]
  examples:
    - name: two
      input: two_approvers
      outcome:
        - approved:
            - pr 7 passes two
    - name: one
      input: one_approver
      outcome:
        - approved:
            - pr 8 fails two
"#;

fn policy_file() -> tempfile_path::Path {
    tempfile_path::write(POLICY)
}

mod tempfile_path {
    pub struct Path(pub std::path::PathBuf);

    impl Drop for Path {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    pub fn write(text: &str) -> Path {
        let name = format!(
            "ergo-vary-{}-{:?}.yaml",
            std::process::id(),
            std::thread::current().id()
        );
        let path = std::env::temp_dir().join(name.replace(['(', ')'], ""));
        std::fs::write(&path, text.replace("{{spec}}", ergo_policy_engine::SPEC)).unwrap();
        Path(path)
    }
}

#[test]
fn test_with_vary_read_lists_each_finding_and_exits_1() {
    let policy = policy_file();
    let path = policy.0.to_string_lossy().into_owned();
    assert_eq!(
        run(&args(&["test", &path, "--vary", "read"])),
        Ok(Outcome::PrintAndFail(
            "passed: two\n\
             passed: one\n\
             finding: on input two_approvers, pr 7 passes two of approved, but fails it\n  \
             when pull_requests[0].approvers gets a copy of its last item at the end\n  \
             when pull_requests[0].approvers gets a copy of its first item at the start\n\
             finding: on input one_approver, pr 8 fails two of approved, but passes it\n  \
             when pull_requests[0].approvers gets a copy of its last item at the end\n\
             2 examples: 2 passed, 0 failed, 2 findings\n"
                .to_string(),
            1
        ))
    );
}

#[test]
fn test_without_vary_finds_what_vary_read_finds() {
    let policy = policy_file();
    let path = policy.0.to_string_lossy().into_owned();
    assert_eq!(
        run(&args(&["test", &path])),
        run(&args(&["test", &path, "--vary", "read"]))
    );
}

#[test]
fn test_with_vary_none_finds_nothing() {
    let policy = policy_file();
    let path = policy.0.to_string_lossy().into_owned();
    assert_eq!(
        run(&args(&["test", &path, "--vary", "none"])),
        Ok(Outcome::Print(
            "passed: two\npassed: one\n2 examples: 2 passed, 0 failed\n".to_string()
        ))
    );
}

#[test]
fn test_with_the_rego_engine_gives_the_same_findings() {
    if std::env::var_os("ERGO_TEST_NO_OPA").is_some() {
        return;
    }
    let ergo_rego = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../dist/ergo.rego");
    let policy = policy_file();
    let path = policy.0.to_string_lossy().into_owned();
    let rust = run(&args(&["test", &path, "--vary", "read"]));
    let rego = run_in(
        &args(&[
            "test",
            &path,
            "--vary",
            "read",
            "--engine",
            "rego",
            "--ergo-rego",
            ergo_rego,
        ]),
        &Environment::default(),
    );
    let Ok(Outcome::PrintAndFail(text, 1)) = rego else {
        panic!("{rego:?}");
    };
    let Ok(Outcome::PrintAndFail(expected, 1)) = rust else {
        panic!("{rust:?}");
    };
    assert_eq!(
        text.lines().skip(1).collect::<Vec<_>>(),
        expected.lines().collect::<Vec<_>>()
    );
}
