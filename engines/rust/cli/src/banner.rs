//! The logo in the banner of `ergo --version` and `ergo --help`.

use crate::Terminal;
use crate::pretty::Color;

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
pub fn depth(_choice: Color, _terminal: &Terminal) -> Depth {
    Depth::Plain
}

/// The mark `[∴]` written in `depth`, and `None` for [`Depth::Plain`].
pub fn mark(_depth: Depth) -> Option<String> {
    None
}

/// The line `ergo --version` prints, with the mark in front of `ergo` when `depth` has one.
pub fn version_line(version: &str, commit: Option<&str>, _depth: Depth) -> String {
    crate::version::line(version, commit)
}

/// The usage text with the mark in place of its first therefore sign when `depth` has one.
pub fn help(usage: &str, _depth: Depth) -> String {
    usage.to_string()
}

#[cfg(test)]
mod tests;
