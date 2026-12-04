//! `ergo test --watch`: runs the examples again each time a file they read changes.

use crate::args::{Engine, TestOptions};
use crate::{Environment, Failure, Outcome, error_line};
use std::io::Write;
use std::time::{Duration, SystemTime};

/// What is known about a file between two looks: when it was last changed and how long it is, or nothing when it can't be read.
pub type Stamp = Option<(SystemTime, u64)>;

/// The files a run of `ergo test` reads: the policy, and `ergo.rego` with `--engine rego`.
pub fn files(options: &TestOptions, environment: &Environment) -> Vec<String> {
    let mut files = vec![options.policy.clone()];
    if options.engine == Engine::Rego {
        files.extend(
            options
                .ergo_rego
                .clone()
                .or_else(|| environment.ergo_rego.clone()),
        );
    }
    files
}

/// What comes before a run's output: the codes that clear the screen on a terminal, an empty line between runs in a pipe, and nothing before the first run in a pipe.
pub fn lead(terminal: bool, first: bool) -> &'static str {
    match (terminal, first) {
        (true, _) => "\u{1b}[2J\u{1b}[H",
        (false, true) => "",
        (false, false) => "\n",
    }
}

/// The line that says which `files` are watched.
pub fn footer(files: &[String]) -> String {
    let names = match files {
        [] => String::new(),
        [only] => only.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    };
    format!("watching {names}, Ctrl-C to stop\n")
}

/// The stamp of each of `files`.
pub fn stamps(files: &[String]) -> Vec<Stamp> {
    files
        .iter()
        .map(|file| {
            let meta = std::fs::metadata(file).ok()?;
            Some((meta.modified().ok()?, meta.len()))
        })
        .collect()
}

/// Gives a function that waits until a file of `files` differs from how it was when the function was made or last returned, which is within a tenth of a second of a save, then gives the writer a moment to finish and returns `true`. It never returns `false`.
pub fn until_changed(files: &[String]) -> impl FnMut() -> bool {
    let files = files.to_vec();
    let mut seen = stamps(&files);
    move || {
        while stamps(&files) == seen {
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(Duration::from_millis(50));
        seen = stamps(&files);
        true
    }
}

/// Runs `run`, prints its output, and runs it again each time `wait` says a file changed, until `wait` says to stop. A failure goes to `err` as `ergo` prints it and doesn't end the loop.
pub fn forever(
    files: &[String],
    terminal: bool,
    run: &mut dyn FnMut() -> Result<Outcome, Failure>,
    out: &mut dyn Write,
    err: &mut dyn Write,
    wait: &mut dyn FnMut() -> bool,
) -> std::io::Result<()> {
    let mut first = true;
    loop {
        out.write_all(lead(terminal, first).as_bytes())?;
        first = false;
        match run() {
            Ok(Outcome::Print(text) | Outcome::PrintAndFail(text, _)) => {
                out.write_all(text.as_bytes())?;
            }
            Err(failure) => err.write_all(error_line(failure.message()).as_bytes())?,
        }
        out.write_all(footer(files).as_bytes())?;
        out.flush()?;
        if !wait() {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests;
