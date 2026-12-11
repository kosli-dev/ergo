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

/// Lists what a report is built for in the first round to run the examples of `policy`, given as JSON text, as JSON text: one `{"name", "when", "input", "params"}` for each run, in the order of [`ergo_policy_engine::examples::runs`], then, with a `vary` of `read` or `all`, one for each input the examples use as written, as [`ergo_policy_engine::vary::inputs`] gives them, with `when` `null`. `when` is what the variation changed, or `null` for an example without a `when` line. An example whose `for` or `when` lines are written wrong has no run, and [`example_results_text`] reports it as refused. `vary` is `none`, `read` or `all`. When the examples are written wrong as a whole, the message is the one [`ergo_policy_engine::examples::read`] gives.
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

/// Builds the reports of runs `from` to `from + count` of the second round, one at a time, with `build`, reduces each to what its change moved and drops it before the next, and returns JSON text: `{"total", "findings"}`, where `total` is how many runs the second round has and `findings` holds one `{"base", "change", "texts"}` for each run, as [`ergo_policy_engine::vary::Plan::findings_on`] gives it, where `texts` lists the text of each row the change moved. `build` takes the input and the params of a run, as JSON text, and gives its report as JSON text, built with `policy`. `first` is a JSON list of the reports of the first round, those of [`example_runs_text`] with the same `vary`. `total` is 0 for a `vary` of `none` or while an example fails, and a `count` of 0 gives only `total`. It fails like [`example_results_text`] when `first` is short, when there is no run at a place asked for, like `there is no change 4`, when `build` fails and when a report isn't valid JSON.
pub fn example_change_findings_text(
    policy: &str,
    vary: &str,
    first: &str,
    from: usize,
    count: usize,
    build: impl Fn(&str, &str) -> Result<String, String>,
) -> Result<String, String> {
    change_findings(policy, vary, first, from, count, |at, _, run| {
        let text = build(&run.input.to_string(), &run.params.to_string())
            .map_err(|e| format!("the report of change {at} wasn't built: {e}"))?;
        serde_json::from_str::<Value>(&text)
            .map_err(|e| format!("the report of change {at} isn't valid JSON: {e}"))
    })
}

/// Does what [`example_change_findings_text`] does, with each report built by the Rust engine, so no report is written as text.
pub fn example_change_findings_by_rust_text(
    policy: &str,
    vary: &str,
    first: &str,
    from: usize,
    count: usize,
) -> Result<String, String> {
    change_findings(policy, vary, first, from, count, |_, policy, run| {
        Ok(ergo_policy_engine::report(&run.input, policy, &run.params))
    })
}

fn change_findings(
    policy: &str,
    vary: &str,
    first: &str,
    from: usize,
    count: usize,
    build: impl Fn(usize, &Value, &ergo_policy_engine::examples::Example) -> Result<Value, String>,
) -> Result<String, String> {
    let vary = vary_of(vary)?;
    let policy = policy_of(policy)?;
    let first = reports_of(first)?;
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    first_complete(&examples, vary, &first)?;
    let plan = ergo_policy_engine::vary::Plan::of(&policy, &examples, vary, &first);
    let missing = |at: usize| format!("there is no change {at}");
    let mut found = Vec::with_capacity(count.min(plan.len()));
    for at in from..from.saturating_add(count) {
        let run = plan.run(at).ok_or_else(|| missing(at))?;
        let report = build(at, &policy, &run)?;
        let one = plan
            .findings_on(at, &run.input, &report)
            .ok_or_else(|| missing(at))?;
        found.push(serde_json::json!({
            "base": one.base(),
            "change": one.change(),
            "texts": one.texts(),
        }));
    }
    Ok(serde_json::json!({"total": plan.len(), "findings": found}).to_string())
}

/// Lists what a report is built for in the third round, as JSON text: one `{"name", "when", "input", "params", "policy"}` for each run of [`ergo_policy_engine::examples::part_runs`], where `policy` is the policy with one option of an `any_of`, or one sentence of a check, left out, and the report is built with that policy. `reports` is a JSON list of the reports of the first round, and the list is empty while an example fails.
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

fn first_complete(
    examples: &[ergo_policy_engine::examples::Example],
    vary: ergo_policy_engine::vary::Vary,
    reports: &[Value],
) -> Result<(), String> {
    if vary == ergo_policy_engine::vary::Vary::None {
        return Ok(());
    }
    let ran = ergo_policy_engine::examples::runs(examples).len();
    let written = ergo_policy_engine::vary::inputs(examples, vary);
    let first = ran + written.len();
    if reports.len() < first {
        return Err(format!(
            "reports hold {} runs, but vary {} needs {first}",
            reports.len(),
            word_of(vary)
        ));
    }
    for (example, report) in written.iter().zip(&reports[ran..first]) {
        if !report.is_object() {
            return Err(format!(
                "the report of the input as written of example {} is missing",
                example.name
            ));
        }
    }
    Ok(())
}

fn changes_of(
    policy: &Value,
    examples: &[ergo_policy_engine::examples::Example],
    vary: ergo_policy_engine::vary::Vary,
    first: &[Value],
    changes: &str,
) -> Result<Vec<ergo_policy_engine::vary::ChangeFindings>, String> {
    let changes = serde_json::from_str::<Value>(changes)
        .map_err(|e| format!("the findings aren't valid JSON: {e}"))?;
    let Value::Array(changes) = changes else {
        return Err("the findings aren't a list".to_string());
    };
    let plan = ergo_policy_engine::vary::Plan::of(policy, examples, vary, first);
    if changes.len() != plan.len() {
        return Err(format!(
            "the findings hold {} changes, but the plan has {}",
            changes.len(),
            plan.len()
        ));
    }
    changes
        .iter()
        .enumerate()
        .map(|(at, one)| {
            let wrong = || format!("the findings of change {at} don't match the plan");
            let base = one["base"].as_u64().ok_or_else(wrong)? as usize;
            let change = one["change"].as_str().ok_or_else(wrong)?;
            let texts = one["texts"]
                .as_array()
                .ok_or_else(wrong)?
                .iter()
                .map(|text| text.as_str().map(str::to_string).ok_or_else(wrong))
                .collect::<Result<Vec<String>, String>>()?;
            plan.finding(at, base, change, texts)
        })
        .collect()
}

/// Checks the examples of `policy`, given as JSON text, against the reports of each round apart, and returns what each example found as JSON text: `{"examples", "missing", "findings", "policy_problems", "summary"}`. `first` is a JSON list of the reports of [`example_runs_text`], `changes` a JSON list of the `findings` [`example_change_findings_text`] gave for every change of the second round, in order and joined, and `parts` a JSON list of the reports of [`example_part_runs_text`]. `findings` lists each row a change of `vary` moved, as `{"text", "changes"}`, filled only when every example passed, and is empty for a `vary` of `none`. `missing` lists each check that no example shows failing, or none shows passing, like `no example shows approver_set of approved failing`, and each option of an `any_of` or sentence of a check that no example shows deciding its row, like `no example shows option authors of reviewed of four_eyes passing alone`, and is filled only when every example passed, and `summary` is `{"examples", "passed", "failed", "refused", "missing", "findings", "not_run"}`, with how many of each. When the policy is written wrong, `policy_problems` lists why, each problem with its hints, once, `examples` is empty and `not_run` counts every example, which ran none. Each example is `{"name", "input_name", "passed", "refused", "problems", "expected", "actual", "variations"}`, where `refused` is `true` for an example whose `for` or `when` lines are written wrong, which didn't run and whose `problems` say why, each line that doesn't parse followed by a `hint:` line, a line the report has no row for says why when its subject's `$min_subjects` row failed, and, once for the example, a `hint:` line when the subject has no `from`, and `expected` and `actual` are outcomes as the YAML of `ergo report --format outcome` reads them, a list of lines and `{heading: [lines]}`, and `variations` is a list of `{"changed", "problems", "passed"}` or `null`. A report that is missing counts as `null`, so its example fails, or, for a run of [`example_part_runs_text`], its part is listed in `missing`. With a `vary` of `read` or `all` the call fails when `first` holds fewer runs than the first round needs, like `reports hold 1 runs, but vary read needs 2`, or the report of an input as written isn't an object, and when `changes` doesn't hold one entry for each change of the plan, in its order, like `the findings of change 12 don't match the plan`. When the examples are written wrong as a whole, the message is the one [`ergo_policy_engine::examples::read`] gives.
pub fn example_results_text(
    policy: &str,
    vary: &str,
    first: &str,
    changes: &str,
    parts: &str,
) -> Result<String, String> {
    let vary = vary_of(vary)?;
    let policy = policy_of(policy)?;
    let first = reports_of(first)?;
    let parts = reports_of(parts)?;
    let examples = ergo_policy_engine::examples::read(&policy, true)?;
    first_complete(&examples, vary, &first)?;
    let changes = changes_of(&policy, &examples, vary, &first, changes)?;
    let found =
        ergo_policy_engine::examples::data_from(&policy, &examples, &first, &changes, &parts);
    let listed: Vec<Value> = found
        .examples
        .iter()
        .map(|one| {
            serde_json::json!({
                "name": one.name,
                "input_name": one.input_name,
                "passed": one.passed,
                "refused": one.refused,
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
        "policy_problems": found.policy_problems,
        "findings": found.findings.iter().map(|one| serde_json::json!({
            "text": one.text,
            "changes": one.changes,
        })).collect::<Vec<Value>>(),
        "summary": {
            "examples": found.summary.examples,
            "passed": found.summary.passed,
            "failed": found.summary.failed,
            "refused": found.summary.refused,
            "missing": found.summary.missing,
            "findings": found.summary.findings,
            "not_run": found.summary.not_run,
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

#[wasm_bindgen(
    inline_js = "export function not_a_function(value) { return typeof value === 'function' ? undefined : new TypeError(`build must be a function, not ${value === null ? 'null' : typeof value}`); } export function build_report(build, input, params) { const text = build(input, params); if (typeof text !== 'string') { throw new TypeError(`build must return a string, not ${text === null ? 'null' : typeof text}`); } return text; } export function error_message(error) { return error instanceof Error ? error.message : String(error); }"
)]
extern "C" {
    fn not_a_function(value: &JsValue) -> Option<JsValue>;
    #[wasm_bindgen(catch)]
    fn build_report(build: &JsValue, input: &str, params: &str) -> Result<String, JsValue>;
    fn error_message(error: &JsValue) -> String;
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

/// Lists the runs to build a report for in the first round, to run the examples of `policy`, given as JSON text, and returns them as JSON text: one `{"name", "when", "input", "params"}` for each, in order, where `when` is what the variation changed or `null`. `vary` is `"none"`, `"read"` or `"all"` and `"read"` when left out. With `"read"` or `"all"`, each input the examples use as written has one more run, with `when` `null`, after the others. An example whose `for` or `when` lines are written wrong has no run, and `exampleResults` reports it as refused. Throws a `TypeError` when `policy` isn't a string or `vary` is neither a string nor left out, and an `Error` when `policy` isn't valid JSON, `vary` isn't one of the three words or its examples are written wrong as a whole, like two examples with one name, with the message of the examples' reader, and the module stays usable.
#[wasm_bindgen(js_name = exampleRuns)]
pub fn example_runs(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] vary: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let vary = vary_option(vary)?;
    example_runs_text(&policy, &vary).map_err(|message| JsError::new(&message).into())
}

/// Builds the reports of runs `from` to `from + count` of the second round of a `vary` of `"read"` or `"all"`, one at a time, reduces each to what its change moved and drops it before the next, and returns JSON text: `{"total", "findings"}`, where `total` is how many runs the second round has and `findings` holds one `{"base", "change", "texts"}` for each run. Join the `findings` of every call, in order, and give them to `exampleResults`. `first` is a JSON list of the reports built for the runs of `exampleRuns` with the same `vary`. `total` is 0 for `"none"` or while an example fails, and a `count` of 0 gives only `total`. `build(input, params)` takes the input and the params of a run as JSON text and returns its report, built with `policy`, as JSON text, like the `report` of another engine. Left out, the Rust engine builds each report inside the module, so no report crosses as text. `build` must not call this module. Throws a `TypeError` when an argument isn't a string or `build` is neither a function nor left out, and an `Error` when one isn't valid JSON, `vary` isn't one of the three words, `first` isn't a list or is short, a run asked for doesn't exist, `build` throws or returns what isn't a JSON string, or the examples are written wrong, and the module stays usable.
#[wasm_bindgen(js_name = exampleChangeFindings)]
pub fn example_change_findings(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] vary: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] first: JsValue,
    from: u32,
    count: u32,
    #[wasm_bindgen(
        unchecked_param_type = "((input: string, params: string) => string) | undefined"
    )]
    build: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let vary = string(vary, "vary")?;
    let first = string(first, "first")?;
    let (from, count) = (from as usize, count as usize);
    let found = if build.is_undefined() {
        example_change_findings_by_rust_text(&policy, &vary, &first, from, count)
    } else {
        if let Some(error) = not_a_function(&build) {
            return Err(error);
        }
        example_change_findings_text(&policy, &vary, &first, from, count, |input, params| {
            build_report(&build, input, params).map_err(|error| error_message(&error))
        })
    };
    found.map_err(|message| JsError::new(&message).into())
}

/// Lists the runs to build a report for in the third round, and returns them as JSON text, like `exampleRuns`, each with one more field, `policy`: the policy with one option of an `any_of`, or one sentence of a check, left out. Build each report with the `policy` of its run, not the policy given here. `reports` is a JSON list of the reports built for the runs of `exampleRuns`, with the same `vary`. The list is empty while an example fails. Throws a `TypeError` when an argument isn't a string, and an `Error` when one isn't valid JSON, `vary` isn't one of the three words, `reports` isn't a list or the examples are written wrong, and the module stays usable.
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

/// Checks the examples of `policy`, given as JSON text, against the reports of each round, and returns what each example found as JSON text: `{"examples", "missing", "findings", "summary"}`, where `missing` lists each check no example shows failing or passing, and each option or sentence of a check no example shows deciding its row, filled only when every example passed, and a part whose report is missing is listed, `findings` lists each row a change of `vary` moved, as `{"text", "changes"}`, filled only when every example passed, `summary` counts the examples, those that passed, failed and were refused, the missing checks and the findings, and each example says whether it was `refused`, because its `for` or `when` lines are written wrong, with its `problems` and a `hint:` line under each line that doesn't parse, and under a line the report has no row for whose subject has no `from` and failed its `$min_subjects` row. `first` is a JSON list of the reports built for the runs of `exampleRuns`, `changes` a JSON list of the `findings` `exampleChangeFindings` returned for every change, joined in order, and `parts` a JSON list of the reports built for the runs of `examplePartRuns`. `vary` is `"none"`, `"read"` or `"all"`. A report that is missing counts as `null`, so its example fails. Throws a `TypeError` when an argument isn't a string, and an `Error` when one isn't valid JSON, a list isn't a list, `first` is short, `changes` doesn't hold one entry for each change in its order, like `the findings of change 12 don't match the plan`, or the examples are written wrong, and the module stays usable.
#[wasm_bindgen(js_name = exampleResults)]
pub fn example_results(
    #[wasm_bindgen(unchecked_param_type = "string")] policy: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] vary: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] first: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] changes: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] parts: JsValue,
) -> Result<String, JsValue> {
    let policy = string(policy, "policy")?;
    let vary = string(vary, "vary")?;
    let first = string(first, "first")?;
    let changes = string(changes, "changes")?;
    let parts = string(parts, "parts")?;
    example_results_text(&policy, &vary, &first, &changes, &parts)
        .map_err(|message| JsError::new(&message).into())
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
