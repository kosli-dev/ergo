//! Builds Ergo reports in a browser. The input, the policy and the params go in as JSON text and the report comes out as JSON text, so no number passes through a JavaScript number.

use serde_json::Value;
use wasm_bindgen::prelude::*;

/// Builds the report for `input`, `policy` and `params`, each given as JSON text, and returns it as JSON text. When one of them isn't valid JSON, the message says which.
pub fn report_text(input: &str, policy: &str, params: &str) -> Result<String, String> {
    let read = |what: &str, text: &str| {
        serde_json::from_str::<Value>(text).map_err(|e| format!("{what} valid JSON: {e}"))
    };
    let report = ergo_policy_engine::report(
        &read("the input isn't", input)?,
        &read("the policy isn't", policy)?,
        &read("the params aren't", params)?,
    );
    Ok(report.to_string())
}

/// Lists the sentences of `policy`, given as JSON text, that don't read, as JSON text: what [`ergo_policy_engine::sentence_problems`] gives. When the policy isn't valid JSON, the message says so.
pub fn sentence_problems_text(policy: &str) -> Result<String, String> {
    let policy = serde_json::from_str::<Value>(policy)
        .map_err(|e| format!("the policy isn't valid JSON: {e}"))?;
    Ok(ergo_policy_engine::sentence_problems(&policy).to_string())
}

fn policy_of(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("the policy isn't valid JSON: {e}"))
}

/// Lists what a report is built for to run the examples of `policy`, given as JSON text, as JSON text: one `{"name", "when", "input", "params"}` for each run, in the order of [`ergo_policy_engine::examples::runs`]. `when` is what the variation changed, or `null` for an example without a `when` line. When the examples are written wrong, the message is the one [`ergo_policy_engine::examples::read`] gives.
pub fn example_runs_text(policy: &str) -> Result<String, String> {
    let policy = policy_of(policy)?;
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    let mut when = Vec::new();
    for example in &examples {
        match &example.variations {
            None => when.push(Value::Null),
            Some(Err(_)) => {}
            Some(Ok(variations)) => {
                when.extend(variations.iter().map(|one| Value::String(one.changed())))
            }
        }
    }
    let runs: Vec<Value> = ergo_policy_engine::examples::runs(&examples)
        .into_iter()
        .zip(when)
        .map(|(run, when)| {
            serde_json::json!({
                "name": run.name,
                "when": when,
                "input": run.input,
                "params": run.params,
            })
        })
        .collect();
    Ok(Value::Array(runs).to_string())
}

fn items_value(items: &[ergo_policy_engine::outcome::Item]) -> Value {
    use ergo_policy_engine::outcome::Item;
    Value::Array(
        items
            .iter()
            .map(|item| match item {
                Item::Line(line) => Value::String(line.clone()),
                Item::Group(heading, lines) => {
                    let mut group = serde_json::Map::new();
                    group.insert(
                        heading.clone(),
                        Value::Array(lines.iter().cloned().map(Value::String).collect()),
                    );
                    Value::Object(group)
                }
            })
            .collect(),
    )
}

/// Checks the examples of `policy`, given as JSON text, against `reports`, a JSON list of reports in the order of [`example_runs_text`], and returns what each example found as JSON text: `{"examples", "missing", "summary"}`. `missing` lists each check that no example shows failing, or none shows passing, like `no example shows approver_set of approved failing`, and is filled only when every example passed, and `summary` is `{"examples", "passed", "failed", "missing"}`, with how many of each. Each example is `{"name", "passed", "problems", "expected", "actual", "variations"}`, where `expected` and `actual` are outcomes as the YAML of `ergo report --format outcome` reads them, a list of lines and `{heading: [lines]}`, and `variations` is a list of `{"changed", "problems", "passed"}` or `null`. A report that is missing counts as `null`, so its example fails. When the examples are written wrong, the message is the one [`ergo_policy_engine::examples::read`] gives.
pub fn example_results_text(policy: &str, reports: &str) -> Result<String, String> {
    let policy = policy_of(policy)?;
    let reports = serde_json::from_str::<Value>(reports)
        .map_err(|e| format!("the reports aren't valid JSON: {e}"))?;
    let Value::Array(reports) = reports else {
        return Err("the reports aren't a list".to_string());
    };
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    let found = ergo_policy_engine::examples::data(
        &policy,
        &examples,
        ergo_policy_engine::examples::Vary::None,
        &reports,
    );
    let listed: Vec<Value> = found
        .examples
        .iter()
        .map(|one| {
            serde_json::json!({
                "name": one.name,
                "passed": one.passed,
                "problems": one.problems,
                "expected": items_value(&one.expected),
                "actual": items_value(&one.actual),
                "variations": one.variations.as_ref().map(|variations| {
                    variations
                        .iter()
                        .map(|v| serde_json::json!({
                            "changed": v.changed,
                            "problems": v.problems,
                            "passed": v.passed,
                        }))
                        .collect::<Vec<Value>>()
                }),
            })
        })
        .collect();
    Ok(serde_json::json!({
        "examples": listed,
        "missing": found.missing,
        "summary": {
            "examples": found.summary.examples,
            "passed": found.summary.passed,
            "failed": found.summary.failed,
            "missing": found.summary.missing,
        },
    })
    .to_string())
}

/// Writes the outcome of `report`, given as JSON text, as the YAML lines `ergo report --format outcome` prints for `policy`, given as JSON text. When a row can't be shown yet, the message says why.
pub fn outcome_text(report: &str, policy: &str) -> Result<String, String> {
    let report = serde_json::from_str::<Value>(report)
        .map_err(|e| format!("the report isn't valid JSON: {e}"))?;
    let policy = policy_of(policy)?;
    let items = ergo_policy_engine::outcome::of(&report, &policy)?;
    Ok(ergo_policy_engine::outcome::yaml(&items))
}

#[wasm_bindgen(
    inline_js = "export function not_a_string(name, value) { return new TypeError(`${name} must be a string, not ${value === null ? 'null' : typeof value}`); }"
)]
extern "C" {
    fn not_a_string(name: &str, value: &JsValue) -> JsValue;
}

fn string(value: JsValue, name: &str) -> Result<String, JsValue> {
    value.as_string().ok_or_else(|| not_a_string(name, &value))
}

/// Builds the report for `input`, `policy` and `params`, each given as JSON text, and returns it as JSON text. Throws a `TypeError` when one of them isn't a string, and an `Error` when one of them isn't valid JSON, and the module stays usable. If the engine panics, the `wasm` profile aborts, which a caller sees as a `WebAssembly.RuntimeError: unreachable`, and then the module must not be called again. `initSync` and `init` give back the same instance, so load the module again, in a browser by reloading the page.
#[wasm_bindgen]
pub fn report(
    #[wasm_bindgen(unchecked_param_type = "string")] input: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] params: JsValue,
) -> Result<String, JsValue> {
    let input = string(input, "input")?;
    let policy = string(policy, "policy")?;
    let params = string(params, "params")?;
    report_text(&input, &policy, &params).map_err(|message| JsError::new(&message).into())
}

/// Lists the sentences of `policy`, given as JSON text, that don't read, and returns the list as JSON text: one `{"place", "message", "column", "expected"}` for each problem, where `place` is the JSON pointer of the sentence, `column` is where the reading stopped and `expected` lists the words it could have taken there. It isn't part of the report. Throws a `TypeError` when `policy` isn't a string, and an `Error` when it isn't valid JSON.
#[wasm_bindgen(js_name = sentenceProblems)]
pub fn sentence_problems(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    sentence_problems_text(&policy).map_err(|message| JsError::new(&message).into())
}

/// Lists the runs to build a report for, to run the examples of `policy`, given as JSON text, and returns them as JSON text: one `{"name", "when", "input", "params"}` for each, in order, where `when` is what the variation changed or `null`. Throws a `TypeError` when `policy` isn't a string, and an `Error` when it isn't valid JSON or its examples are written wrong, with the message of the examples' reader, and the module stays usable.
#[wasm_bindgen(js_name = exampleRuns)]
pub fn example_runs(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    example_runs_text(&policy).map_err(|message| JsError::new(&message).into())
}

/// Checks the examples of `policy`, given as JSON text, against `reports`, a JSON list of the reports built for the runs of `exampleRuns`, and returns what each example found as JSON text: `{"examples", "missing", "summary"}`, where `missing` lists each check no example shows failing or passing, filled only when every example passed, and `summary` counts the examples, those that passed and failed, and the missing checks. A report that is missing counts as `null`, so its example fails. Throws a `TypeError` when an argument isn't a string, and an `Error` when one isn't valid JSON, `reports` isn't a list or the examples are written wrong, and the module stays usable.
#[wasm_bindgen(js_name = exampleResults)]
pub fn example_results(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] reports: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let reports = string(reports, "reports")?;
    example_results_text(&policy, &reports).map_err(|message| JsError::new(&message).into())
}

/// Writes the outcome of `report`, given as JSON text, as the YAML lines `ergo report --format outcome` prints for `policy`, given as JSON text. Throws a `TypeError` when an argument isn't a string, and an `Error` when one isn't valid JSON or a row can't be shown yet, with the reason.
#[wasm_bindgen]
pub fn outcome(
    #[wasm_bindgen(unchecked_param_type = "string")] report: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
) -> Result<String, JsValue> {
    let report = string(report, "report")?;
    let policy = string(policy, "policy")?;
    outcome_text(&report, &policy).map_err(|message| JsError::new(&message).into())
}
