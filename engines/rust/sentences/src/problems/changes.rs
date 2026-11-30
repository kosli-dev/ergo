use super::*;

fn quotes(c: &[char]) -> Option<Vec<String>> {
    let closed = closed_length(c);
    if closed < c.len() {
        return Some(vec![format!("unclosed quote at column {}", closed + 1)]);
    }
    let invalid = invalid_strings(c);
    (!invalid.is_empty()).then_some(invalid)
}

pub(crate) fn when_errors(text: &str) -> Vec<SyntaxError> {
    when_messages(text)
        .into_iter()
        .map(SyntaxError::new)
        .collect()
}

fn when_messages(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    if let Some(found) = quotes(&c) {
        return found;
    }
    let parser = Parser::new(text, true);
    if let Some((line, refused)) = parser.read_when_loosely() {
        let mut found = rules::when_base(&line);
        found.extend(refused.into_iter().map(str::to_string));
        if !found.is_empty() {
            return found.into_iter().collect();
        }
    }
    if let Some(path) = parser.lone_when_path() {
        let found = rules::path_base(&path);
        if !found.is_empty() {
            return found.into_iter().collect();
        }
        return vec![format!(
            "nothing after the path at column {}: expected a change, like \"becomes\", \"gets\" or \"goes missing\"",
            c.len() + 1
        )];
    }
    vec!["doesn't parse".to_string()]
}
