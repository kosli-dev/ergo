use serde_json::Value;

pub fn of(_policy: &Value) -> Value {
    Value::Array(Vec::new())
}

#[cfg(test)]
mod tests;
