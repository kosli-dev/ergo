use crate::parts::escaped;
use ergo_policy_sentences as s;
use serde_json::{Map, Value, json};

fn sorted(map: Option<&Map<String, Value>>) -> Vec<(&String, &Value)> {
    let mut entries: Vec<(&String, &Value)> = map.into_iter().flatten().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    entries
}

fn place(keys: &[&str]) -> String {
    keys.iter().map(|key| format!("/{}", escaped(key))).collect()
}

fn add<T>(out: &mut Vec<Value>, keys: &[&str], read: Result<T, Vec<s::SyntaxError>>) {
    for error in read.err().into_iter().flatten() {
        out.push(json!({
            "place": place(keys),
            "message": error.message,
            "column": error.column,
            "expected": error.expected,
        }));
    }
}

pub fn of(policy: &Value) -> Value {
    let mut out = Vec::new();
    for (requirement, entry) in sorted(policy["requirements"].as_object()) {
        for (check, written) in sorted(entry["checks"].as_object()) {
            let at = ["requirements", requirement, "checks", check];
            match written {
                Value::String(text) => add(&mut out, &at, s::parse_check(text)),
                Value::Object(fields) => {
                    if let Some(Value::String(text)) = fields.get("assert") {
                        add(&mut out, &[&at[..], &["assert"]].concat(), s::parse_check(text));
                    }
                }
                _ => {}
            }
        }
    }
    Value::Array(out)
}

#[cfg(test)]
mod tests;
