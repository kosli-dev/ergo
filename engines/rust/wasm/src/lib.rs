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

fn vary_of(text: &str) -> Result<ergo_policy_engine::examples::Vary, String> {
    ergo_policy_engine::examples::Vary::named(text)
        .ok_or_else(|| "vary must be none, read or all".to_string())
}

/// Lists what a report is built for in the first round to run the examples of `policy`, given as JSON text, as JSON text: one `{"name", "when", "input", "params"}` for each run, in the order of [`ergo_policy_engine::examples::runs`], then, with a `vary` of `read` or `all`, one for each input the examples use as written, as [`ergo_policy_engine::vary::inputs`] gives them, with `when` `null`. `when` is what the variation changed, or `null` for an example without a `when` line. `vary` is `none`, `read` or `all`. When the examples are written wrong, the message is the one [`ergo_policy_engine::examples::read`] gives.
pub fn example_runs_text(policy: &str, vary: &str) -> Result<String, String> {
    let vary = vary_of(vary)?;
    let policy = policy_of(policy)?;
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    let mut when = whens(&examples);
    let mut runs = ergo_policy_engine::examples::runs(&examples);
    runs.extend(ergo_policy_engine::vary::inputs(&examples, vary));
    when.resize(runs.len(), Value::Null);
    let runs: Vec<Value> = runs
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

fn whens(examples: &[ergo_policy_engine::examples::Example]) -> Vec<Value> {
    let mut when = Vec::new();
    for example in examples {
        match &example.variations {
            None => when.push(Value::Null),
            Some(Err(_)) => {}
            Some(Ok(variations)) => {
                when.extend(variations.iter().map(|one| Value::String(one.changed())))
            }
        }
    }
    when
}

/// Lists what a report is built for in the second round, as JSON text: the same `{"name", "when", "input", "params"}` for each run of [`ergo_policy_engine::vary::runs`], where `when` is the change made, like `when pull_requests[0].approvers gets a copy of its last item at the end`. `reports` is a JSON list of the reports of the first round, those of [`example_runs_text`] with the same `vary`, and the list is empty for a `vary` of `none` or while an example fails.
pub fn example_second_runs_text(policy: &str, vary: &str, reports: &str) -> Result<String, String> {
    let vary = vary_of(vary)?;
    let policy = policy_of(policy)?;
    let reports = reports_of(reports)?;
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    let changes = ergo_policy_engine::vary::changes(&policy, &examples, vary, &reports);
    let runs = ergo_policy_engine::vary::runs(&policy, &examples, vary, &reports);
    Ok(Value::Array(
        runs.into_iter()
            .zip(changes)
            .map(|(run, change)| {
                serde_json::json!({
                    "name": run.name,
                    "when": change.said(),
                    "input": run.input,
                    "params": run.params,
                })
            })
            .collect(),
    )
    .to_string())
}

/// Lists what a report is built for in the third round, as JSON text: one `{"name", "when", "input", "params", "policy"}` for each run of [`ergo_policy_engine::examples::part_runs`], where `policy` is the policy with one option of an `any_of`, or one sentence of a check, left out, and the report is built with that policy. `reports` is a JSON list of the reports of the first and second rounds, and the list is empty while an example fails.
pub fn example_part_runs_text(policy: &str, vary: &str, reports: &str) -> Result<String, String> {
    vary_of(vary)?;
    let policy = policy_of(policy)?;
    let reports = reports_of(reports)?;
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    let first = ergo_policy_engine::examples::runs(&examples);
    let when = whens(&examples);
    let runs = ergo_policy_engine::examples::part_runs(&policy, &examples, &reports);
    Ok(Value::Array(
        runs.into_iter()
            .map(|one| {
                let at = first.iter().position(|run| run == &one.run);
                serde_json::json!({
                    "name": one.run.name,
                    "when": at.and_then(|at| when.get(at)).cloned().unwrap_or(Value::Null),
                    "input": one.run.input,
                    "params": one.run.params,
                    "policy": one.policy,
                })
            })
            .collect(),
    )
    .to_string())
}

fn reports_of(text: &str) -> Result<Vec<Value>, String> {
    let reports = serde_json::from_str::<Value>(text)
        .map_err(|e| format!("the reports aren't valid JSON: {e}"))?;
    let Value::Array(reports) = reports else {
        return Err("the reports aren't a list".to_string());
    };
    Ok(reports)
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

fn word_of(vary: ergo_policy_engine::vary::Vary) -> &'static str {
    match vary {
        ergo_policy_engine::vary::Vary::None => "none",
        ergo_policy_engine::vary::Vary::Read => "read",
        ergo_policy_engine::vary::Vary::All => "all",
    }
}

fn complete(
    policy: &Value,
    examples: &[ergo_policy_engine::examples::Example],
    vary: ergo_policy_engine::vary::Vary,
    reports: &[Value],
) -> Result<(), String> {
    if vary == ergo_policy_engine::vary::Vary::None {
        return Ok(());
    }
    let short = |needs: usize| {
        format!(
            "reports hold {} runs, but vary {} needs {needs}",
            reports.len(),
            word_of(vary)
        )
    };
    let ran = ergo_policy_engine::examples::runs(examples).len();
    let written = ergo_policy_engine::vary::inputs(examples, vary);
    let first = ran + written.len();
    if reports.len() < first {
        return Err(short(first));
    }
    for (example, report) in written.iter().zip(&reports[ran..first]) {
        if !report.is_object() {
            return Err(format!(
                "the report of the input as written of example {} is missing",
                example.name
            ));
        }
    }
    let second = ergo_policy_engine::vary::runs(policy, examples, vary, &reports[..first]).len();
    if reports.len() < first + second {
        return Err(short(first + second));
    }
    Ok(())
}

/// Checks the examples of `policy`, given as JSON text, against `reports`, a JSON list of reports in the order of [`example_runs_text`] followed by those of [`example_second_runs_text`] and those of [`example_part_runs_text`], and returns what each example found as JSON text: `{"examples", "missing", "findings", "summary"}`. `findings` lists each row a change of `vary` moved, as `{"text", "changes"}`, filled only when every example passed, and is empty for a `vary` of `none`. `missing` lists each check that no example shows failing, or none shows passing, like `no example shows approver_set of approved failing`, and each option of an `any_of` or sentence of a check that no example shows deciding its row, like `no example shows option authors of reviewed of four_eyes passing alone`, and is filled only when every example passed, and `summary` is `{"examples", "passed", "failed", "missing", "findings"}`, with how many of each. Each example is `{"name", "passed", "problems", "expected", "actual", "variations"}`, where `expected` and `actual` are outcomes as the YAML of `ergo report --format outcome` reads them, a list of lines and `{heading: [lines]}`, and `variations` is a list of `{"changed", "problems", "passed"}` or `null`. A report that is missing counts as `null`, so its example fails, or, for a run of [`example_part_runs_text`], its part is listed in `missing`, but with a `vary` of `read` or `all` the call fails when `reports` holds fewer runs than both rounds need, like `reports hold 1 runs, but vary read needs 2`, or the report of an input as written isn't an object. When the examples are written wrong, the message is the one [`ergo_policy_engine::examples::read`] gives.
pub fn example_results_text(policy: &str, reports: &str, vary: &str) -> Result<String, String> {
    let vary = vary_of(vary)?;
    let policy = policy_of(policy)?;
    let reports = reports_of(reports)?;
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    complete(&policy, &examples, vary, &reports)?;
    let found = ergo_policy_engine::examples::data(&policy, &examples, vary, &reports);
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
        "findings": found.findings.iter().map(|one| serde_json::json!({
            "text": one.text,
            "changes": one.changes,
        })).collect::<Vec<Value>>(),
        "summary": {
            "examples": found.summary.examples,
            "passed": found.summary.passed,
            "failed": found.summary.failed,
            "missing": found.summary.missing,
            "findings": found.summary.findings,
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

fn vary_option(value: JsValue) -> Result<String, JsValue> {
    if value.is_undefined() {
        return Ok(word_of(ergo_policy_engine::vary::Vary::default()).to_string());
    }
    string(value, "vary")
}

/// Lists the runs to build a report for in the first round, to run the examples of `policy`, given as JSON text, and returns them as JSON text: one `{"name", "when", "input", "params"}` for each, in order, where `when` is what the variation changed or `null`. `vary` is `"none"`, `"read"` or `"all"` and `"read"` when left out. With `"read"` or `"all"`, each input the examples use as written has one more run, with `when` `null`, after the others. Throws a `TypeError` when `policy` isn't a string or `vary` is neither a string nor left out, and an `Error` when `policy` isn't valid JSON, `vary` isn't one of the three words or its examples are written wrong, with the message of the examples' reader, and the module stays usable.
#[wasm_bindgen(js_name = exampleRuns)]
pub fn example_runs(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] vary: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let vary = vary_option(vary)?;
    example_runs_text(&policy, &vary).map_err(|message| JsError::new(&message).into())
}

/// Lists the runs to build a report for in the second round of a `vary` of `"read"` or `"all"`, and returns them as JSON text, like `exampleRuns`, with `when` the change made. `reports` is a JSON list of the reports built for the runs of `exampleRuns` with the same `vary`. The list is empty for `"none"`. Throws a `TypeError` when an argument isn't a string, and an `Error` when one isn't valid JSON, `vary` isn't one of the three words or `reports` isn't a list or the examples are written wrong, and the module stays usable.
#[wasm_bindgen(js_name = exampleSecondRuns)]
pub fn example_second_runs(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] vary: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] reports: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let vary = string(vary, "vary")?;
    let reports = string(reports, "reports")?;
    example_second_runs_text(&policy, &vary, &reports)
        .map_err(|message| JsError::new(&message).into())
}

/// Lists the runs to build a report for in the third round, and returns them as JSON text, like `exampleRuns`, each with one more field, `policy`: the policy with one option of an `any_of`, or one sentence of a check, left out. Build each report with the `policy` of its run, not the policy given here. `reports` is a JSON list of the reports built for the runs of `exampleRuns` followed by those of `exampleSecondRuns`, with the same `vary`. The list is empty while an example fails. Throws a `TypeError` when an argument isn't a string, and an `Error` when one isn't valid JSON, `vary` isn't one of the three words, `reports` isn't a list or the examples are written wrong, and the module stays usable.
#[wasm_bindgen(js_name = examplePartRuns)]
pub fn example_part_runs(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] vary: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] reports: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let vary = string(vary, "vary")?;
    let reports = string(reports, "reports")?;
    example_part_runs_text(&policy, &vary, &reports)
        .map_err(|message| JsError::new(&message).into())
}

/// Checks the examples of `policy`, given as JSON text, against `reports`, a JSON list of the reports built for the runs of `exampleRuns` followed by those of `exampleSecondRuns` and those of `examplePartRuns`, and returns what each example found as JSON text: `{"examples", "missing", "findings", "summary"}`, where `missing` lists each check no example shows failing or passing, and each option or sentence of a check no example shows deciding its row, filled only when every example passed, and a part whose report is missing is listed, `findings` lists each row a change of `vary` moved, as `{"text", "changes"}`, filled only when every example passed, and `summary` counts the examples, those that passed and failed, the missing checks and the findings. `vary` is `"none"`, `"read"` or `"all"` and `"read"` when left out. A report that is missing counts as `null`, so its example fails. Throws a `TypeError` when an argument isn't a string, and an `Error` when one isn't valid JSON, `reports` isn't a list or the examples are written wrong, and the module stays usable.
#[wasm_bindgen(js_name = exampleResults)]
pub fn example_results(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] reports: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] vary: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let reports = string(reports, "reports")?;
    let vary = vary_option(vary)?;
    example_results_text(&policy, &reports, &vary).map_err(|message| JsError::new(&message).into())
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
