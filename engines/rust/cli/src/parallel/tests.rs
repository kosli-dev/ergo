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
    let dir = std::env::temp_dir().join(format!(
        "ergo-parallel-{}-{vary}-{workers}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("policy.yaml");
    std::fs::write(&path, POLICY.replace("{{spec}}", ergo_policy_engine::SPEC)).unwrap();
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
