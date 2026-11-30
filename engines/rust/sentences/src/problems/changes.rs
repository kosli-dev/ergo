use super::*;
use std::collections::BTreeSet;

fn quotes(c: &[char]) -> Option<Vec<String>> {
    let closed = closed_length(c);
    if closed < c.len() {
        return Some(vec![format!("unclosed quote at column {}", closed + 1)]);
    }
    let invalid = invalid_strings(c);
    (!invalid.is_empty()).then_some(invalid)
}

pub(crate) fn when_errors(text: &str) -> Vec<SyntaxError> {
    with_stop(when_messages(text), || {
        let parser = Parser::probe(text);
        parser.read_when();
        Some(parser.stop())
    })
}

pub(crate) fn example_for_errors(text: &str) -> Vec<SyntaxError> {
    with_stop(example_for_messages(text), || {
        let parser = Parser::probe(text);
        parser.read_example_for(2);
        Some(parser.stop())
    })
}

fn written_first(refused: Vec<&str>, found: BTreeSet<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for message in refused.into_iter().map(str::to_string).chain(found) {
        if !out.contains(&message) {
            out.push(message);
        }
    }
    out
}

fn starts_with_example_item_word(text: &str) -> bool {
    ["every ", "one ", "some ", "first ", "last ", "item "]
        .iter()
        .any(|word| text.starts_with(word))
}

fn example_for_messages(text: &str) -> Vec<String> {
    let parser = Parser::new(text, true);
    let read = parser.read_example_for(usize::MAX);
    if let Some((line, _)) = &read
        && line.items.len() > 2
    {
        return vec!["a for line holds two items at most".to_string()];
    }
    if !starts_with_example_item_word(text) {
        return vec![parse::EXAMPLE_ITEM_START.to_string()];
    }
    if !ends_with_as_name(text) {
        return vec![
            r#"an item ends with "as" and a name, like "every deployments as d""#.to_string(),
        ];
    }
    let c: Vec<char> = text.chars().collect();
    if let Some(found) = quotes(&c) {
        return found;
    }
    if let Some((line, refused)) = read {
        let found = written_first(refused, rules::example_for_base(&line));
        if !found.is_empty() {
            return found;
        }
    }
    vec!["doesn't parse".to_string()]
}

fn when_messages(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    if let Some(found) = quotes(&c) {
        return found;
    }
    let parser = Parser::new(text, true);
    if let Some((line, refused)) = parser.read_when_loosely() {
        let found = written_first(refused, rules::when_base(&line));
        if !found.is_empty() {
            return found;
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
