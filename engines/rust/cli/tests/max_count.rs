use ergo_policy_cli::Failure;
use ergo_policy_cli::args::{Parsed, parse};

fn args(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| a.to_string()).collect()
}

fn max_count(extra: &[&str]) -> Option<usize> {
    let mut all = vec!["test", "p.yaml"];
    all.extend(extra);
    match parse(&args(&all)) {
        Ok(Parsed::Test(options)) => options.max_count,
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
fn test_shows_three_variations_unless_max_count_says_how_many_or_all() {
    assert_eq!(max_count(&[]), Some(3));
    assert_eq!(max_count(&["--max-count", "1"]), Some(1));
    assert_eq!(max_count(&["--max-count", "12"]), Some(12));
    assert_eq!(max_count(&["--max-count=5"]), Some(5));
    assert_eq!(max_count(&["--max-count", "all"]), None);
    assert_eq!(max_count(&["--max-count=all", "--show", "all"]), None);
    assert_eq!(
        max_count(&["--max-count", "99999999999999999999999999"]),
        Some(usize::MAX)
    );
}

#[test]
fn max_count_is_refused_when_it_is_not_a_whole_number_of_at_least_one_or_all() {
    for value in [
        "0", "00", "-1", "-3", "x", "1.5", "+3", "3x", "1e2", "ALL", "All", " 3", "3 ", "٣", "none",
    ] {
        assert_eq!(
            refusal(&["test", "p.yaml", "--max-count", value]),
            "--max-count must be a whole number of at least 1, or all",
            "for {value:?}"
        );
    }
    assert_eq!(
        refusal(&["test", "p.yaml", "--max-count"]),
        "--max-count needs a value"
    );
    assert_eq!(
        refusal(&["test", "p.yaml", "--max-count="]),
        "--max-count needs a value"
    );
    assert_eq!(
        refusal(&["test", "p.yaml", "--max-count", "2", "--max-count", "3"]),
        "--max-count given twice"
    );
}

#[test]
fn help_says_what_max_count_caps_and_that_only_test_takes_it() {
    let usage = ergo_policy_cli::USAGE;
    for needle in [
        "ergo test <policy file> [--strict] [--watch] [--show failed|all] [--max-count <N|all>] [--color auto|always|never]",
        "\nUnder a failed example with a when line, test lists the variations that\nbroke it, the first 3, then \"and N more\". With --show all on a terminal it\nlists every variation. --max-count <N|all> says how many, and only test\ntakes it.\n",
    ] {
        assert!(usage.contains(needle), "{usage}");
    }
}

#[test]
fn every_output_with_no_list_it_caps_refuses_max_count() {
    let outputs: [&[&str]; 6] = [
        &["report"],
        &["report", "--compact"],
        &["report", "--format", "json"],
        &["report", "--format", "outcome"],
        &["report", "--format", "pretty"],
        &["violations"],
    ];
    for output in outputs {
        for value in ["3", "all", "0", "x"] {
            let mut all = output.to_vec();
            all.extend([
                "--policy",
                "p.yaml",
                "--input",
                "i.json",
                "--max-count",
                value,
            ]);
            assert_eq!(
                refusal(&all),
                "--max-count only goes with test",
                "for {all:?}"
            );
        }
    }
}
