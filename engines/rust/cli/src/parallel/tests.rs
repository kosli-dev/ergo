use super::*;
use std::time::Duration;

fn slow_double(value: &u64) -> u64 {
    std::thread::sleep(Duration::from_millis(20 - value % 20));
    value * 2
}

#[test]
fn results_come_back_in_the_order_of_the_inputs_whatever_order_they_finish_in() {
    let inputs: Vec<u64> = (0..23).collect();
    let expected: Vec<u64> = inputs.iter().map(|value| value * 2).collect();
    for workers in [1, 2, 3, 8] {
        assert_eq!(
            map_in_order(&inputs, workers, slow_double),
            Ok(expected.clone()),
            "{workers} workers"
        );
    }
}

#[test]
fn no_inputs_give_no_results() {
    for workers in [1, 2, 3, 8] {
        assert_eq!(map_in_order(&[], workers, slow_double), Ok(Vec::new()));
    }
}

#[test]
fn fewer_inputs_than_workers_still_give_every_result() {
    assert_eq!(map_in_order(&[5, 1, 3], 8, slow_double), Ok(vec![10, 2, 6]));
}

#[test]
fn zero_workers_still_give_every_result() {
    assert_eq!(map_in_order(&[5, 1, 3], 0, slow_double), Ok(vec![10, 2, 6]));
}

#[test]
fn a_panicking_input_gives_its_index_and_never_a_shorter_list() {
    let inputs: Vec<u64> = (0..10).collect();
    for workers in [1, 2, 3, 8] {
        let result = map_in_order(&inputs, workers, |value| {
            assert!(*value != 6 && *value != 8, "input {value}");
            *value
        });
        assert_eq!(result, Err(6), "{workers} workers");
    }
}

fn failing_from(first_failing: usize) -> impl Fn(usize) -> io::Result<()> {
    move |chunk| {
        if chunk >= first_failing {
            Err(io::Error::other("no thread"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn a_chunk_that_cannot_start_gives_the_index_of_its_first_input_and_never_a_shorter_list() {
    let inputs: Vec<u64> = (0..10).collect();
    assert_eq!(
        map_in_order_with(&inputs, 5, failing_from(2), |value| *value),
        Err(4)
    );
    assert_eq!(
        map_in_order_with(&inputs, 5, failing_from(4), |value| *value),
        Err(8)
    );
}

#[test]
fn the_first_chunk_failing_to_start_gives_index_zero() {
    let inputs: Vec<u64> = (0..10).collect();
    assert_eq!(
        map_in_order_with(&inputs, 3, failing_from(0), |value| *value),
        Err(0)
    );
}

#[test]
fn a_panic_in_an_earlier_chunk_wins_over_a_later_chunk_that_cannot_start() {
    let inputs: Vec<u64> = (0..10).collect();
    let result = map_in_order_with(&inputs, 5, failing_from(3), |value| {
        assert!(*value != 1, "input {value}");
        *value
    });
    assert_eq!(result, Err(1));
}

#[test]
fn results_equal_the_sequential_map() {
    let inputs: Vec<String> = (0..40).map(|n| format!("run {n}")).collect();
    let sequential: Vec<usize> = inputs.iter().map(String::len).collect();
    for workers in [1, 2, 3, 8, workers()] {
        assert_eq!(
            map_in_order(&inputs, workers, String::len),
            Ok(sequential.clone())
        );
    }
}

#[test]
fn there_is_at_least_one_worker() {
    assert!(workers() >= 1);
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
        - number: 9
          approvers: [cid, dan]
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
            - pr 9 passes two
    - name: one
      input: one_approver
      outcome:
        - approved:
            - pr 8 fails two
"#;

fn ergo_test_text(vary: &str, workers: usize) -> String {
    ergo_test_text_of("small", POLICY, vary, workers)
}

fn ergo_test_text_of(tag: &str, policy: &str, vary: &str, workers: usize) -> String {
    let dir = std::env::temp_dir().join(format!(
        "ergo-parallel-{}-{tag}-{vary}-{workers}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("policy.yaml");
    std::fs::write(&path, policy.replace("{{spec}}", ergo_policy_engine::SPEC)).unwrap();
    let arguments: Vec<String> = [
        "test",
        &path.to_string_lossy(),
        "--vary",
        vary,
        "--show",
        "all",
    ]
    .iter()
    .map(|a| a.to_string())
    .collect();
    let options = match crate::args::parse(&arguments) {
        Ok(crate::args::Parsed::Test(options)) => options,
        other => panic!("{other:?}"),
    };
    let text = match crate::test_on(
        options,
        &crate::Environment::default(),
        &crate::Terminal::default(),
        workers,
    ) {
        Ok(crate::Outcome::Print(text)) => format!("0 {text}"),
        Ok(crate::Outcome::PrintAndFail(text, code)) => format!("{code} {text}"),
        Err(failure) => panic!("{failure:?}"),
    };
    std::fs::remove_dir_all(&dir).unwrap();
    text
}

#[test]
fn ergo_test_prints_the_same_text_on_one_worker_and_on_several() {
    for vary in ["none", "read", "all"] {
        let one = ergo_test_text(vary, 1);
        assert!(one.contains("2 examples"), "{one}");
        for workers in [2, 3, workers()] {
            assert_eq!(
                ergo_test_text(vary, workers),
                one,
                "--vary {vary}, {workers} workers"
            );
        }
    }
}

const BIG_POLICY: &str = r#"
ergo_spec: "{{spec}}"
subjects:
  pr:
    from: pull_requests
    identified_by: number
requirements:
  approved:
    subject: pr
    checks:
      three: count of approvers is 3
      labelled: count of labels is 2
tests:
  inputs:
    many:
      pull_requests:
        - number: 1
          approvers: [a1, b1, c1]
          labels: [x1, y1]
        - number: 2
          approvers: [a2, b2, c2]
          labels: [x2, y2]
        - number: 3
          approvers: [a3, b3, c3]
          labels: [x3, y3]
        - number: 4
          approvers: [a4, b4, c4]
          labels: [x4, y4]
        - number: 5
          approvers: [a5, b5, c5]
          labels: [x5, y5]
        - number: 6
          approvers: [a6, b6, c6]
          labels: [x6, y6]
        - number: 7
          approvers: [a7, b7, c7]
          labels: [x7, y7]
        - number: 8
          approvers: [a8, b8, c8]
          labels: [x8, y8]
  examples:
    - name: many
      input: many
      outcome:
        - approved:
            - pr 1 passes three
            - pr 1 passes labelled
            - pr 2 passes three
            - pr 2 passes labelled
            - pr 3 passes three
            - pr 3 passes labelled
            - pr 4 passes three
            - pr 4 passes labelled
            - pr 5 passes three
            - pr 5 passes labelled
            - pr 6 passes three
            - pr 6 passes labelled
            - pr 7 passes three
            - pr 7 passes labelled
            - pr 8 passes three
            - pr 8 passes labelled
"#;

#[test]
fn ergo_test_gives_the_same_text_and_exit_code_on_one_to_sixty_four_workers_with_many_variations_and_a_finding()
 {
    for vary in ["read", "all"] {
        let one = ergo_test_text_of("big", BIG_POLICY, vary, 1);
        assert!(one.starts_with("1 "), "{one}");
        assert!(one.contains("finding: "), "{one}");
        let variations = one.matches("\n  when ").count();
        assert!(variations >= 20, "{variations} variations in {one}");
        for workers in [2, 3, 7, 64] {
            assert_eq!(
                ergo_test_text_of("big", BIG_POLICY, vary, workers),
                one,
                "--vary {vary}, {workers} workers"
            );
        }
    }
}

fn big_plan_findings(
    vary: ergo_policy_engine::vary::Vary,
    workers: usize,
) -> (
    usize,
    Vec<Option<ChangeFindings>>,
    Vec<Option<ChangeFindings>>,
) {
    let text = BIG_POLICY.replace("{{spec}}", ergo_policy_engine::SPEC);
    let policy = crate::files::parse_stdin("policy", &text, crate::StdinFormat::Yaml).unwrap();
    let examples = ergo_policy_engine::examples::read(&policy, true).unwrap();
    let mut runs = ergo_policy_engine::examples::runs(&examples);
    runs.extend(ergo_policy_engine::vary::inputs(&examples, vary));
    let reports: Vec<Value> = runs
        .iter()
        .map(|e| ergo_policy_engine::report(&e.input, &policy, &e.params))
        .collect();
    let plan = Plan::of(&policy, &examples, vary, &reports);
    let build = |run: &Example| ergo_policy_engine::report(&run.input, &policy, &run.params);
    let sequential = (0..plan.len())
        .map(|at| plan.findings_by(at, build))
        .collect();
    let threaded = findings_in_order(&plan, workers, build).unwrap();
    (plan.len(), sequential, threaded)
}

#[test]
fn the_findings_of_every_change_come_back_in_change_order_on_one_to_sixty_four_workers() {
    for vary in [
        ergo_policy_engine::vary::Vary::Read,
        ergo_policy_engine::vary::Vary::All,
    ] {
        for workers in [1, 2, 7, 64] {
            let (changes, sequential, threaded) = big_plan_findings(vary, workers);
            assert!(changes >= 20, "{changes} changes");
            assert!(sequential.iter().all(Option::is_some));
            assert_eq!(threaded, sequential, "{vary:?}, {workers} workers");
        }
    }
}
