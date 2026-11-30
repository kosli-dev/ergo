/// Why a line did not read, in the words `ergo.rego` uses.
///
/// ```text
/// unclosed quote at column 14
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SyntaxError {
    /// The place in the trimmed line, counted in characters from 1. It is set when the message names a column, and on `doesn't parse`, where it is the place the reading that got furthest stopped.
    pub column: Option<usize>,
    /// On `doesn't parse`, the words the line could have taken at `column`, sorted, with `a path`, `a number`, `a string` and `a name` where one of those could go. Empty for every other message.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub expected: Vec<String>,
    /// What is wrong.
    pub message: String,
}

impl SyntaxError {
    pub(crate) fn new(message: String) -> Self {
        let column = column_of(&message);
        SyntaxError {
            column,
            expected: Vec::new(),
            message,
        }
    }
}

impl std::fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SyntaxError {}

fn column_of(message: &str) -> Option<usize> {
    let rest = [
        "unclosed quote at column ",
        "invalid string at column ",
        "nothing after the path at column ",
    ]
    .iter()
    .find_map(|prefix| message.strip_prefix(prefix))?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}
