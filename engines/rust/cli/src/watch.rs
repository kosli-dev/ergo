//! `ergo test --watch`: runs the examples again each time a file they read changes.

use crate::args::{Engine, TestOptions};
use crate::{Environment, Failure, Outcome, error_line};
use std::io::Write;
use std::time::SystemTime;

/// What is known about a file between two looks: when it was last changed and how long it is, or nothing when it can't be read.
pub type Stamp = Option<(SystemTime, u64)>;

/// The files a run of `ergo test` reads: the policy, and `ergo.rego` with `--engine rego`.
pub fn files(_options: &TestOptions, _environment: &Environment) -> Vec<String> {
    let _ = Engine::Rust;
    Vec::new()
}

/// What comes before a run's output: the codes that clear the screen on a terminal, an empty line between runs in a pipe, and nothing before the first run in a pipe.
pub fn lead(_terminal: bool, _first: bool) -> &'static str {
    "?"
}

/// The line that says which `files` are watched.
pub fn footer(_files: &[String]) -> String {
    String::new()
}

/// The stamp of each of `files`.
pub fn stamps(_files: &[String]) -> Vec<Stamp> {
    Vec::new()
}

/// Runs `run`, prints its output, and runs it again each time `wait` says a file changed, until `wait` says to stop. A failure goes to `err` as `ergo` prints it and doesn't end the loop.
pub fn forever(
    _files: &[String],
    _terminal: bool,
    _run: &mut dyn FnMut() -> Result<Outcome, Failure>,
    _out: &mut dyn Write,
    _err: &mut dyn Write,
    _wait: &mut dyn FnMut() -> bool,
) -> std::io::Result<()> {
    let _ = error_line;
    Ok(())
}

#[cfg(test)]
mod tests;
