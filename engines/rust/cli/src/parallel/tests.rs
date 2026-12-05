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
