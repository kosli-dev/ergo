use ergo_policy_cli::{Environment, Outcome, Terminal, run_with};
use ergo_policy_engine::SPEC;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const POLICY: &str = r#"ergo_spec: {{spec}}
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  four_eyes:
    subject: deployment
    checks:
      not_by_author:
        for: every approvers as approver
        assert: approver does not equal author
tests:
  inputs:
    four:
      deployments:
        - {id: d1, author: ann, approvers: [bob, cat, dan, eve]}
    with_author:
      deployments:
        - {id: d1, author: ann, approvers: [bob, ann]}
  examples:
    - name: the author may approve too
      input: four
      for: every deployments as d
      when: d.approvers gets d.author
      outcome:
        - four_eyes:
            - deployment d1 passes not_by_author
    - name: replacing the author fixes it
      input: with_author
      for: every deployments as d
      when: one of d.approvers becomes "zed"
      outcome:
        - four_eyes:
            - deployment d1 passes not_by_author
"#;

fn text(extra: &[&str], terminal: &Terminal) -> String {
    let dir = std::env::temp_dir().join(format!(
        "ergo-policy-cli-variations-shown-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("policy.yaml");
    fs::write(&path, POLICY.replace("{{spec}}", SPEC)).unwrap();
    let mut all = vec!["test".to_string(), path.to_string_lossy().into_owned()];
    all.extend(extra.iter().map(|a| a.to_string()));
    let result = run_with(&all, &Environment::default(), terminal);
    let _ = fs::remove_dir_all(&dir);
    match result {
        Ok(Outcome::PrintAndFail(text, 1)) => text,
        other => panic!("{other:?}"),
    }
}

fn piped() -> Terminal {
    Terminal::default()
}

fn on_a_terminal() -> Terminal {
    Terminal {
        stdout: true,
        no_color: false,
        locale: Some("en_US.UTF-8".to_string()),
    }
}

fn broke(item: usize) -> String {
    format!(
        "    the report says deployment d1 fails not_by_author because item {item} of approvers: approver is \"ann\", and author is \"ann\""
    )
}

#[test]
fn a_failed_example_lists_the_first_three_variations_that_broke_it_each_with_what_did_not_agree_then_its_outcome()
 {
    let expected = [
        "failed: the author may approve too".to_string(),
        "  the outcome doesn't agree on 5 of 5 variations".to_string(),
        "  deployments[0].approvers is now [\"ann\", \"bob\", \"cat\", and 2 more]".to_string(),
        broke(1),
        "  deployments[0].approvers is now [\"bob\", \"ann\", \"cat\", and 2 more]".to_string(),
        broke(2),
        "  deployments[0].approvers is now [\"bob\", \"cat\", \"ann\", and 2 more]".to_string(),
        broke(3),
        "  and 2 more".to_string(),
        "  expected:".to_string(),
        "    - four_eyes:".to_string(),
        "        - deployment d1 passes not_by_author".to_string(),
        "failed: replacing the author fixes it".to_string(),
        "  the outcome doesn't agree on 1 of 2 variations".to_string(),
        "  deployments[0].approvers[0] is now \"zed\"".to_string(),
        broke(2),
        "  expected:".to_string(),
        "    - four_eyes:".to_string(),
        "        - deployment d1 passes not_by_author".to_string(),
        "warning: no example shows not_by_author of four_eyes failing".to_string(),
        "warning: no example shows not_by_author of four_eyes passing".to_string(),
        "2 examples: 0 passed, 2 failed".to_string(),
    ];
    assert_eq!(text(&[], &piped()).lines().collect::<Vec<_>>(), expected);
}

#[test]
fn max_count_says_how_many_variations_are_listed_and_and_n_more_counts_the_rest() {
    let one = text(&["--max-count", "1"], &piped());
    let lines: Vec<&str> = one.lines().collect();
    assert_eq!(lines[3], broke(1));
    assert_eq!(lines[4], "  and 4 more");
    let all = text(&["--max-count", "all"], &piped());
    assert!(all.contains(&broke(5)), "{all}");
    assert!(!all.contains("more\n"), "{all}");
    assert_eq!(text(&["--max-count", "5"], &piped()), all);
}

#[test]
fn piped_output_lists_only_the_variations_that_broke_an_example_whatever_show_says() {
    assert_eq!(text(&["--show", "all"], &piped()), text(&[], &piped()));
}

#[test]
fn on_a_terminal_show_all_lists_the_variations_that_agree_too_and_max_count_caps_them() {
    let out = text(
        &["--show", "all", "--color", "never"],
        &on_a_terminal(),
    );
    let lines: Vec<&str> = out.lines().collect();
    let second = lines
        .iter()
        .position(|line| *line == "✗ replacing the author fixes it")
        .unwrap();
    assert_eq!(
        lines[second..second + 5],
        [
            "✗ replacing the author fixes it",
            "  the outcome doesn't agree on 1 of 2 variations",
            "  ✗ deployments[0].approvers[0] is now \"zed\"",
            &broke(2),
            "  ✓ deployments[0].approvers[1] is now \"zed\"",
        ]
    );
    let capped = text(
        &["--show", "all", "--color", "never", "--max-count", "1"],
        &on_a_terminal(),
    );
    assert!(
        capped.contains(&format!(
            "  ✗ deployments[0].approvers[0] is now \"zed\"\n{}\n  and 1 more\n",
            broke(2)
        )),
        "{capped}"
    );
}
