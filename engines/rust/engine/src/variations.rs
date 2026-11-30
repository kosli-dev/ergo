use ergo_policy_sentences::{ExampleForLine, WhenLine};
use serde_json::Value;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Variation {
    pub input: Value,
    pub changed: String,
}

pub const MOST: u32 = 100;

pub fn make(
    _for_line: Option<&ExampleForLine>,
    _when: &WhenLine,
    _input: &Value,
    _params: &Value,
) -> Result<Vec<Variation>, String> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests;
