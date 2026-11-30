use crate::parts::escaped;
use ergo_policy_sentences as s;
use serde_json::{Map, Value, json};

type Read = fn(&str) -> Result<(), Vec<s::SyntaxError>>;

fn check(text: &str) -> Result<(), Vec<s::SyntaxError>> {
    s::parse_check(text).map(|_| ())
}

fn for_line(text: &str) -> Result<(), Vec<s::SyntaxError>> {
    s::parse_for(text).map(|_| ())
}

fn from_line(text: &str) -> Result<(), Vec<s::SyntaxError>> {
    s::parse_from(text).map(|_| ())
}

fn when_line(text: &str) -> Result<(), Vec<s::SyntaxError>> {
    s::parse_when(text).map(|_| ())
}

fn example_for_line(text: &str) -> Result<(), Vec<s::SyntaxError>> {
    s::parse_example_for(text).map(|_| ())
}

fn sorted(value: &Value) -> Vec<(&String, &Value)> {
    let mut entries: Vec<(&String, &Value)> = value.as_object().into_iter().flatten().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    entries
}

struct Found {
    problems: Vec<Value>,
}

impl Found {
    fn add(&mut self, keys: &[&str], value: &Value, read: Read) {
        let Value::String(text) = value else { return };
        for error in read(text).err().into_iter().flatten() {
            let place: String = keys
                .iter()
                .map(|key| format!("/{}", escaped(key)))
                .collect();
            self.problems.push(json!({
                "place": place,
                "message": error.message,
                "column": error.column,
                "expected": error.expected,
            }));
        }
    }

    fn add_lines(&mut self, keys: &[&str], value: &Value, read: Read) {
        match value {
            Value::Array(lines) => {
                for (at, line) in lines.iter().enumerate() {
                    self.add(&[keys, &[&at.to_string()]].concat(), line, read);
                }
            }
            other => self.add(keys, other, read),
        }
    }

    fn field(&mut self, keys: &[&str], fields: &Map<String, Value>, name: &str, read: Read) {
        if let Some(value) = fields.get(name) {
            self.add(&[keys, &[name]].concat(), value, read);
        }
    }
}

pub fn of(policy: &Value) -> Value {
    let mut found = Found {
        problems: Vec::new(),
    };
    for (requirement, entry) in sorted(&policy["requirements"]) {
        for (name, written) in sorted(&entry["checks"]) {
            let at = ["requirements", requirement, "checks", name];
            let Value::Object(fields) = written else {
                found.add(&at, written, check);
                continue;
            };
            if let Some(lines) = fields.get("assert") {
                found.add_lines(&[&at[..], &["assert"]].concat(), lines, check);
            }
            found.field(&at, fields, "for", for_line);
            for (option, lines) in sorted(&written["any_of"]) {
                found.add_lines(&[&at[..], &["any_of", option]].concat(), lines, check);
            }
        }
    }
    for (subject, entry) in sorted(&policy["subjects"]) {
        let at = ["subjects", subject];
        let Value::Object(fields) = entry else {
            continue;
        };
        found.field(&at, fields, "from", from_line);
        for (part, written) in sorted(&entry["has"]) {
            let at = ["subjects", subject, "has", part];
            match written {
                Value::Object(fields) => {
                    found.field(&at, fields, "from", from_line);
                    found.field(&at, fields, "identified_by", from_line);
                }
                other => found.add(&at, other, from_line),
            }
        }
        found.field(&at, fields, "identified_by", from_line);
    }
    let examples = policy["tests"]["examples"].as_array().into_iter().flatten();
    for (index, example) in examples.enumerate() {
        let Value::Object(fields) = example else {
            continue;
        };
        let index = index.to_string();
        let at = ["tests", "examples", &index];
        found.field(&at, fields, "for", example_for_line);
        found.field(&at, fields, "when", when_line);
    }
    Value::Array(found.problems)
}

#[cfg(test)]
mod tests;
