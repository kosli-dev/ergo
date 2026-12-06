use super::*;
use crate::args::{Parsed, parse};
use std::fs;

fn options(arguments: &[&str]) -> TestOptions {
    let arguments: Vec<String> = arguments.iter().map(|a| a.to_string()).collect();
    match parse(&arguments) {
        Ok(Parsed::Test(options)) => options,
        other => panic!("{other:?}"),
    }
}

fn temp(name: &str, text: &str) -> String {
    let dir = std::env::temp_dir().join(format!("ergo-watch-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn the_policy_is_the_only_file_the_rust_engine_reads() {
    let files = files(
        &options(&["test", "policy.yaml", "--watch"]),
        &Environment::default(),
    );
    assert_eq!(files, ["policy.yaml"]);
}

#[test]
fn the_ergo_rego_file_is_watched_with_the_rego_engine() {
    let files = files(
        &options(&[
            "test",
            "policy.yaml",
            "--watch",
            "--engine",
            "rego",
            "--ergo-rego",
            "ergo.rego",
        ]),
        &Environment::default(),
    );
    assert_eq!(files, ["policy.yaml", "ergo.rego"]);
}

#[test]
fn the_ergo_rego_file_comes_from_the_environment_when_the_flag_is_not_given() {
    let environment = Environment {
        ergo_rego: Some("/x/ergo.rego".to_string()),
        opa: None,
    };
    let files = files(
        &options(&["test", "p.yaml", "--watch", "--engine", "rego"]),
        &environment,
    );
    assert_eq!(files, ["p.yaml", "/x/ergo.rego"]);
}

#[test]
fn a_terminal_is_cleared_before_every_run() {
    assert_eq!(lead(true, true), "\u{1b}[2J\u{1b}[H");
    assert_eq!(lead(true, false), "\u{1b}[2J\u{1b}[H");
}

#[test]
fn a_pipe_gets_an_empty_line_between_runs_and_nothing_before_the_first() {
    assert_eq!(lead(false, true), "");
    assert_eq!(lead(false, false), "\n");
}

#[test]
fn the_footer_names_the_files() {
    assert_eq!(
        footer(&["policy.yaml".to_string()]),
        "watching policy.yaml, Ctrl-C to stop\n"
    );
    assert_eq!(
        footer(&["policy.yaml".to_string(), "ergo.rego".to_string()]),
        "watching policy.yaml and ergo.rego, Ctrl-C to stop\n"
    );
}

#[test]
fn a_save_changes_the_stamp_and_a_missing_file_has_none() {
    let path = temp("stamp.yaml", "a");
    let files = [path.clone(), format!("{path}.missing")];
    let before = stamps(&files);
    assert!(before[0].is_some());
    assert_eq!(before[1], None);
    assert_eq!(stamps(&files), before);
    fs::write(&path, "ab").unwrap();
    assert_ne!(stamps(&files), before);
}

#[test]
fn waiting_ends_soon_after_a_save() {
    let path = temp("wait.yaml", "a");
    let files = [path.clone()];
    let mut wait = until_changed(&files);
    let writer = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(150));
        fs::write(&path, "changed").unwrap();
    });
    let started = std::time::Instant::now();
    assert!(wait());
    writer.join().unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}

fn run_loop(terminal: bool, outcomes: Vec<Result<String, Failure>>) -> (String, String) {
    let mut outcomes = outcomes.into_iter();
    let mut run = || outcomes.next().unwrap();
    let mut waits = 0;
    let mut wait = || {
        waits += 1;
        waits < 3
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    forever(
        &["policy.yaml".to_string()],
        terminal,
        &mut run,
        &mut out,
        &mut err,
        &mut wait,
    )
    .unwrap();
    (
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn every_run_prints_its_output_and_the_footer_and_the_loop_ends_when_wait_says_stop() {
    let (out, err) = run_loop(
        false,
        vec![
            Ok("one\n".to_string()),
            Ok("two\n".to_string()),
            Ok("three\n".to_string()),
        ],
    );
    let footer = "watching policy.yaml, Ctrl-C to stop\n";
    assert_eq!(
        out,
        format!("one\n{footer}\ntwo\n{footer}\nthree\n{footer}")
    );
    assert_eq!(err, "");
}

#[test]
fn a_terminal_is_cleared_before_each_run_of_the_loop() {
    let (out, _) = run_loop(
        true,
        vec![
            Ok("one\n".to_string()),
            Ok("two\n".to_string()),
            Ok("three\n".to_string()),
        ],
    );
    assert_eq!(out.matches("\u{1b}[2J\u{1b}[H").count(), 3);
}

#[test]
fn a_failure_is_printed_as_ergo_prints_it_and_the_loop_keeps_watching() {
    let (out, err) = run_loop(
        false,
        vec![
            Err(Failure::File(
                "the policy file policy.yaml isn't valid YAML: x".to_string(),
            )),
            Ok("two\n".to_string()),
            Err(Failure::Usage("no".to_string())),
        ],
    );
    let footer = "watching policy.yaml, Ctrl-C to stop\n";
    assert_eq!(out, format!("{footer}\ntwo\n{footer}\n{footer}"));
    assert_eq!(
        err,
        "ergo: the policy file policy.yaml isn't valid YAML: x\nergo: no\n"
    );
}

struct Logged {
    name: &'static str,
    log: std::sync::mpsc::Sender<String>,
}

impl Write for Logged {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.log
            .send(format!(
                "{} write {}",
                self.name,
                String::from_utf8_lossy(bytes)
            ))
            .unwrap();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.log.send(format!("{} flush", self.name)).unwrap();
        Ok(())
    }
}

#[test]
fn the_screen_clear_is_flushed_before_a_failure_is_written_to_stderr() {
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut out = Logged {
        name: "out",
        log: sender.clone(),
    };
    let mut err = Logged {
        name: "err",
        log: sender,
    };
    let mut run = || Err(Failure::File("the examples are written wrong".to_string()));
    let mut wait = || false;
    forever(
        &["policy.yaml".to_string()],
        true,
        &mut run,
        &mut out,
        &mut err,
        &mut wait,
    )
    .unwrap();
    let log: Vec<String> = receiver.try_iter().collect();
    let flushed = log.iter().position(|entry| entry == "out flush").unwrap();
    let failed = log
        .iter()
        .position(|entry| entry.starts_with("err write"))
        .unwrap();
    assert!(flushed < failed, "{log:?}");
}
