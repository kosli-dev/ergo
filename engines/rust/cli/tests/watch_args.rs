use ergo_policy_cli::Failure;
use ergo_policy_cli::args::{Parsed, parse};

fn args(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| a.to_string()).collect()
}

#[test]
fn test_takes_watch() {
    match parse(&args(&["test", "policy.yaml", "--watch"])) {
        Ok(Parsed::Test(options)) => assert!(options.watch),
        other => panic!("{other:?}"),
    }
}

#[test]
fn test_does_not_watch_unless_asked() {
    match parse(&args(&["test", "policy.yaml"])) {
        Ok(Parsed::Test(options)) => assert!(!options.watch),
        other => panic!("{other:?}"),
    }
}

#[test]
fn watch_takes_no_value() {
    assert_eq!(
        parse(&args(&["test", "policy.yaml", "--watch=yes"])).unwrap_err(),
        Failure::Usage("--watch takes no value".to_string())
    );
}

#[test]
fn report_refuses_watch() {
    assert_eq!(
        parse(&args(&[
            "report", "--policy", "p.yaml", "--input", "i.json", "--watch"
        ]))
        .unwrap_err(),
        Failure::Usage("--watch only goes with test".to_string())
    );
}

#[test]
fn violations_refuses_watch() {
    assert_eq!(
        parse(&args(&[
            "violations",
            "--policy",
            "p.yaml",
            "--input",
            "i.json",
            "--watch"
        ]))
        .unwrap_err(),
        Failure::Usage("--watch only goes with test".to_string())
    );
}

#[test]
fn watch_refuses_a_policy_on_standard_input() {
    assert_eq!(
        parse(&args(&["test", "-", "--stdin-format", "yaml", "--watch"])).unwrap_err(),
        Failure::Usage("--watch can't watch the policy on standard input".to_string())
    );
}
