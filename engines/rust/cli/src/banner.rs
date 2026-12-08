//! The logo in the banner of `ergo --version` and `ergo --help`.

use crate::Terminal;
use crate::pretty::{Color, color_on, utf8};

/// How much colour the banner is written with.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Depth {
    /// No mark: the plain text.
    Plain,
    /// The 256-colour codes.
    Palette,
    /// The 24-bit codes.
    TrueColor,
}

/// How much colour the banner gets: none when the locale can't show the therefore sign or when `choice` and `terminal` say no colour, the 24-bit codes when `terminal` has true colour, and the 256-colour codes otherwise.
pub fn depth(choice: Color, terminal: &Terminal) -> Depth {
    if !utf8(terminal.locale.as_deref()) || !color_on(choice, terminal.stdout, terminal.no_color) {
        Depth::Plain
    } else if terminal.truecolor {
        Depth::TrueColor
    } else {
        Depth::Palette
    }
}

fn painted(codes: &str, text: &str) -> String {
    format!("\x1b[{codes}m{text}\x1b[0m")
}

/// The mark `[∴]` written in `depth`, and `None` for [`Depth::Plain`].
pub fn mark(depth: Depth) -> Option<String> {
    let (cream, dots) = match depth {
        Depth::Plain => return None,
        Depth::Palette => ("38;5;15", "38;5;0;48;5;191"),
        Depth::TrueColor => ("38;2;247;247;240", "38;2;9;15;25;48;2;222;254;109"),
    };
    Some(format!(
        "{}{}{}",
        painted(cream, "["),
        painted(dots, "∴"),
        painted(cream, "]")
    ))
}

/// The line `ergo --version` prints, with the mark in front of `ergo` when `depth` has one.
pub fn version_line(version: &str, commit: Option<&str>, depth: Depth) -> String {
    let line = crate::version::line(version, commit);
    match mark(depth) {
        Some(mark) => format!("{mark} {line}"),
        None => line,
    }
}

/// The usage text with the mark in place of its first therefore sign when `depth` has one.
pub fn help(usage: &str, depth: Depth) -> String {
    match mark(depth) {
        Some(mark) => usage.replacen('∴', &mark, 1),
        None => usage.to_string(),
    }
}

#[cfg(test)]
mod tests;
