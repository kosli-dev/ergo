//! Experimental: reads the examples of a policy and checks each one's outcome against its report.

use crate::Shape;
use crate::outcome::{self, Item, Region, heading, requirement_line};
use crate::pretty::{Mark, Show, Style, escape};
use ergo_policy_sentences::{
    ExampleForLine, SyntaxError, WhenLine, WhenValue, example_for_problems, parse_example_for,
    parse_when, unread_aliases, when_problems,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub use crate::variations::{Edit, PathStep, Variation};
pub use crate::vary::{Finding, Vary};

/// One example of a policy, with the params it runs with.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Example {
    /// The example's name, unique in the policy.
    pub name: String,
    /// The input to build the report from.
    pub input: Value,
    /// The name of the input in `tests.inputs` when the example gave one, and `None` when it wrote the input out.
    pub input_name: Option<String>,
    /// The example's own `params`, or else the policy's `tests.params`, or else `{}`.
    pub params: Value,
    /// The outcome as written, a list of lines and headings.
    pub outcome: Value,
    /// For an example with a `when` line, the variations of the input the outcome is checked on, or why none is run: its `for` or `when` lines are written wrong, or its change fails it. `None` without a `when` or a `for` line.
    pub variations: Option<Result<Vec<Variation>, NotRun>>,
}

/// Why an example with a `when` or a `for` line runs no variation.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum NotRun {
    /// Its `for` or `when` lines are written wrong, so the example is refused, and the others still run. Each problem is a line, like `when: doesn't parse`, and a line that doesn't parse is followed by a `hint:` line with where the reading stopped and the words it expected there.
    Refused(Vec<String>),
    /// Its change doesn't fit the input, changes nothing or makes too many variations, so the example fails, with why.
    Failed(String),
}

/// What checking an outcome against a report found.
#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct Checked {
    /// Each way the report differs from the outcome, empty when the example passes. A line the report has no row for says why when its subject's `$min_subjects` row failed, like `the report has no row for loan L1 and due_date_set in due, because $min_subjects fails: loan is missing`, followed by a `hint:` line when the subject has no `from`.
    pub problems: Vec<String>,
    /// The outcome as written.
    pub expected: Vec<Item>,
    /// The report's lines for the part the outcome covers.
    pub actual: Vec<Item>,
    /// Each check a check line shows, as requirement, check and whether the line says it passes.
    pub shown: BTreeSet<(String, String, bool)>,
    /// Each check a check line names whose row is missing or doesn't agree on whether it passed, and each check with a covered row that fails with no line naming it, as requirement and check.
    pub disagreed: BTreeSet<(String, String)>,
    /// The part of the report the outcome's lines cover.
    pub region: Region,
}

/// Says which key is written twice inside `tests`, given the paths that [crate::yaml::repeated_keys] gives, like `the key outcome is written twice in tests.examples[1]`.
pub fn repeated(paths: &[Vec<String>]) -> Result<(), String> {
    let Some((key, outer)) = paths
        .iter()
        .find(|path| matches!(path.first().map(String::as_str), Some("tests")))
        .and_then(|path| path.split_last())
    else {
        return Ok(());
    };
    let mut place = String::new();
    for step in outer {
        if !place.is_empty() && !step.starts_with('[') {
            place.push('.');
        }
        place.push_str(step);
    }
    Err(if place.is_empty() {
        format!("the key {key} is written twice")
    } else {
        format!("the key {key} is written twice in {place}")
    })
}

/// Reads the examples of a policy, or says why they're written wrong. With `name_unknown_fields`, a policy with no examples also lists the top-level fields the Rust engine doesn't take.
pub fn read(policy: &Value, name_unknown_fields: bool) -> Result<Vec<Example>, String> {
    let mut moved = Vec::new();
    if policy.get("examples").is_some() {
        moved.push("examples moved under tests, write it as tests.examples");
    }
    if policy.get("example_params").is_some() {
        moved.push("example_params moved under tests, write it as tests.params");
    }
    if !moved.is_empty() {
        return Err(moved.join("; "));
    }
    let tests = match policy.get("tests") {
        None => &serde_json::Map::new(),
        Some(Value::Object(tests)) => tests,
        Some(_) => return Err("tests isn't an object".to_string()),
    };
    if let Some(key) = tests
        .keys()
        .find(|k| !["examples", "params", "inputs", "values"].contains(&k.as_str()))
    {
        return Err(format!("tests has an unknown key {key}"));
    }
    let inputs = match tests.get("inputs") {
        None => &serde_json::Map::new(),
        Some(Value::Object(inputs)) => inputs,
        Some(_) => return Err("tests.inputs isn't an object".to_string()),
    };
    let values = match tests.get("values") {
        None => &serde_json::Map::new(),
        Some(Value::Object(values)) => values,
        Some(_) => return Err("tests.values isn't an object".to_string()),
    };
    let mut unwritable: Vec<String> = values
        .keys()
        .filter(|name| !nameable(name))
        .map(|name| {
            format!(
                "tests.values: {} can't name a value: a name is a bare word, not params, input or a word of the grammar",
                Value::String(name.to_string())
            )
        })
        .collect();
    if !unwritable.is_empty() {
        unwritable.sort();
        return Err(unwritable.join("; "));
    }
    let list = match tests.get("examples") {
        None | Some(Value::Null) => &Vec::new(),
        Some(Value::Array(list)) => list,
        _ => return Err("tests.examples isn't a list".to_string()),
    };
    if list.is_empty() {
        let mut problems = vec!["the policy has no examples".to_string()];
        if name_unknown_fields {
            problems.extend(crate::unknown_fields(policy));
        }
        return Err(problems.join("; "));
    }
    let shared = tests.get("params").cloned().unwrap_or(json!({}));
    let mut names = BTreeSet::new();
    let mut examples = Vec::new();
    for (n, example) in list.iter().enumerate() {
        let Some(map) = example.as_object() else {
            return Err(format!("example {} isn't an object", n + 1));
        };
        let name = match map.get("name") {
            Some(Value::String(name)) if !name.is_empty() => name.clone(),
            _ => return Err(format!("example {} has no name", n + 1)),
        };
        let fields = [
            "name",
            "description",
            "meta",
            "input",
            "params",
            "for",
            "when",
            "outcome",
        ];
        if let Some(field) = map.keys().find(|k| !fields.contains(&k.as_str())) {
            return Err(format!("example {name} has an unknown field {field}"));
        }
        if !matches!(map.get("description"), None | Some(Value::String(_))) {
            return Err(format!("example {name} has a description that isn't text"));
        }
        if !matches!(
            map.get("meta"),
            None | Some(Value::Null) | Some(Value::Object(_))
        ) {
            return Err(format!("example {name} has a meta that isn't an object"));
        }
        let (Some(input), Some(outcome)) = (map.get("input"), map.get("outcome")) else {
            let missing = if map.contains_key("input") {
                "outcome"
            } else {
                "input"
            };
            return Err(format!("example {name} has no {missing}"));
        };
        if !names.insert(name.clone()) {
            return Err(format!("two examples are called {name}"));
        }
        written(outcome, &policy["requirements"])
            .map_err(|problem| format!("example {name}: {problem}"))?;
        let input_name = input.as_str().map(str::to_string);
        let input = match input {
            Value::String(named) => inputs
                .get(named)
                .ok_or_else(|| format!("example {name}: no input named {named} in tests.inputs"))?,
            input => input,
        };
        let params = map.get("params").unwrap_or(&shared);
        let variations = match changes(map, values) {
            Ok(None) => None,
            Ok(Some((for_line, when))) => Some(
                crate::variations::make(for_line.as_ref(), &when, input, params, values)
                    .map_err(NotRun::Failed),
            ),
            Err(problems) => Some(Err(NotRun::Refused(problems))),
        };
        examples.push(Example {
            name,
            input: input.clone(),
            input_name,
            params: params.clone(),
            outcome: outcome.clone(),
            variations,
        });
    }
    Ok(examples)
}

fn nameable(name: &str) -> bool {
    parse_when(&format!("x becomes the value {name}"))
        .is_ok_and(|line| named(&line) == Some(name) && when_problems(&line).is_empty())
}

fn named(line: &WhenLine) -> Option<&str> {
    match line {
        WhenLine::Becomes {
            value: WhenValue::Named(name),
            ..
        }
        | WhenLine::Gets {
            value: WhenValue::Named(name),
            ..
        } => Some(name),
        _ => None,
    }
}

fn prefixed(place: &str, problems: impl IntoIterator<Item = String>) -> Vec<String> {
    problems
        .into_iter()
        .map(|problem| format!("{place}: {problem}"))
        .collect()
}

fn said(place: &str, named: &str, text: &str, errors: Vec<SyntaxError>) -> Vec<String> {
    let mut lines = Vec::new();
    for error in errors {
        let hint = match (error.message.as_str(), error.column) {
            ("doesn't parse", Some(column)) => {
                let expected: Vec<&str> = error.expected.iter().map(String::as_str).collect();
                crate::pretty::stopped(named, text, column, &expected)
            }
            _ => None,
        };
        lines.push(format!("{place}: {}", error.message));
        lines.extend(hint);
    }
    lines
}

pub(crate) type Changes = Option<(Option<ExampleForLine>, Vec<WhenLine>)>;

fn when_texts(when: &Value) -> Result<Vec<(Option<usize>, &str)>, Vec<String>> {
    match when {
        Value::String(line) => Ok(vec![(None, line.as_str())]),
        Value::Array(lines) if lines.is_empty() => Err(vec!["when lists no lines".to_string()]),
        Value::Array(lines) => lines
            .iter()
            .enumerate()
            .map(|(n, line)| match line {
                Value::String(line) => Ok((Some(n + 1), line.as_str())),
                _ => Err(vec![format!("when line {} isn't text", n + 1)]),
            })
            .collect(),
        _ => Err(vec!["when isn't a line or a list of lines".to_string()]),
    }
}

fn changes(
    map: &serde_json::Map<String, Value>,
    values: &serde_json::Map<String, Value>,
) -> Result<Changes, Vec<String>> {
    let for_text = match map.get("for") {
        None => None,
        Some(Value::String(line)) => Some(line.as_str()),
        Some(_) => return Err(vec!["for isn't text".to_string()]),
    };
    let Some(when) = map.get("when") else {
        return match for_text {
            Some(_) => Err(vec!["it has for but no when".to_string()]),
            None => Ok(None),
        };
    };
    let when_texts = when_texts(when)?;
    let mut problems = Vec::new();
    let for_line = match for_text.map(|text| (text, parse_example_for(text))) {
        None => None,
        Some((_, Ok(line))) => {
            problems.extend(prefixed("for", example_for_problems(&line)));
            Some(line)
        }
        Some((text, Err(errors))) => {
            problems.extend(said("for", "", text, errors));
            None
        }
    };
    let mut when = Vec::new();
    for (number, text) in when_texts {
        let place = match number {
            None => "when".to_string(),
            Some(number) => format!("when line {number}"),
        };
        match parse_when(text) {
            Ok(line) => {
                problems.extend(prefixed(&place, when_problems(&line)));
                when.push(line);
            }
            Err(errors) => {
                let named = match number {
                    None => String::new(),
                    Some(_) => format!("{place} "),
                };
                problems.extend(said(&place, &named, text, errors));
            }
        }
    }
    if problems.is_empty()
        && let Some(for_line) = &for_line
    {
        problems.extend(prefixed("for", unread_aliases(for_line, &when)));
    }
    for unknown in when
        .iter()
        .filter_map(named)
        .filter(|value| !values.contains_key(*value) && nameable(value))
    {
        let problem = format!("no value named {unknown} in tests.values");
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    }
    if problems.is_empty() {
        Ok(Some((for_line, when)))
    } else {
        Err(problems)
    }
}

pub(crate) fn lines(policy: &Value, name: &str) -> Changes {
    let tests = &policy["tests"];
    let map = tests["examples"]
        .as_array()?
        .iter()
        .find(|one| one["name"] == name)?
        .as_object()?;
    let empty = serde_json::Map::new();
    let values = tests["values"].as_object().unwrap_or(&empty);
    changes(map, values).ok().flatten()
}

struct Line {
    requirement: String,
    subject: String,
    id: Option<Value>,
    passes: bool,
    check: String,
    cause: Option<String>,
    because: Option<String>,
    parents: Vec<(String, Value)>,
}

fn read_line(text: &str, requirement: &str, policy_shape: &Shape) -> Result<Line, String> {
    read_line_with(text, requirement, policy_shape, None)
}

fn names_an_unknown_check(text: &str, requirement: &str, policy_shape: &Shape) -> bool {
    let head = text.find(" because ").map_or(text, |at| &text[..at]);
    let head = head.find(" with cause").map_or(head, |at| &head[..at]);
    let Some(check) = [" passes ", " fails "]
        .iter()
        .find_map(|verb| head.split_once(verb).map(|(_, rest)| rest))
    else {
        return false;
    };
    read_line_with(text, requirement, policy_shape, Some(check)).is_ok()
}

fn read_line_with(
    text: &str,
    requirement: &str,
    policy_shape: &Shape,
    also: Option<&str>,
) -> Result<Line, String> {
    let mut checks = policy_shape.checks(requirement);
    checks.extend(also);
    let line = outcome::read_check_line(
        text,
        requirement,
        policy_shape.own(requirement),
        &policy_shape.subjects(),
        &checks,
        &policy_shape.positions,
    )?;
    let ancestors = policy_shape.ancestors(&line.subject);
    let named: Vec<&String> = line.parents.iter().map(|(name, _)| name).collect();
    let no_parent_at_all = line.id.is_none() && named.is_empty();
    if named != ancestors.iter().collect::<Vec<_>>() && !no_parent_at_all {
        let what = if line.id.is_some() { "its id" } else { "it" };
        return Err(if ancestors.is_empty() {
            format!(
                "{} isn't read inside another subject, so nothing follows {what} but passes or fails",
                line.subject
            )
        } else {
            let needed: String = ancestors
                .iter()
                .map(|name| format!(" in {name} <id>"))
                .collect();
            format!(
                "{} is read inside {}, so {what} is followed by{needed}",
                line.subject,
                ancestors.join(" inside ")
            )
        });
    }
    Ok(Line {
        requirement: requirement.to_string(),
        subject: line.subject,
        id: line.id,
        passes: line.passes,
        check: line.check,
        cause: line.cause,
        because: line.because,
        parents: line.parents,
    })
}

fn written(outcome: &Value, requirements: &Value) -> Result<(), String> {
    for item in shape(outcome)? {
        if let Item::Group(text, lines) = item
            && !matches!(heading(&text, requirements)?, Some((_, Some(_))))
            && lines.is_empty()
        {
            return Err(format!("the heading {text} lists no lines"));
        }
    }
    Ok(())
}

fn shape(outcome: &Value) -> Result<Vec<Item>, String> {
    let Some(list) = outcome.as_array() else {
        return Err("the outcome isn't a list".to_string());
    };
    if list.is_empty() {
        return Err("the outcome is empty".to_string());
    }
    let wrong = |n: usize| format!("outcome item {n} isn't a line or a heading with its lines");
    let mut items = Vec::new();
    for (n, item) in list.iter().enumerate() {
        items.push(match item {
            Value::String(line) => Item::Line(line.clone()),
            Value::Object(map) if map.len() == 1 => {
                let (heading, lines) = map.iter().next().ok_or_else(|| wrong(n + 1))?;
                let lines = match lines {
                    Value::Null => Vec::new(),
                    Value::Array(lines) => lines
                        .iter()
                        .map(|line| {
                            line.as_str()
                                .map(str::to_string)
                                .ok_or_else(|| wrong(n + 1))
                        })
                        .collect::<Result<_, _>>()?,
                    _ => return Err(wrong(n + 1)),
                };
                Item::Group(heading.clone(), lines)
            }
            _ => return Err(wrong(n + 1)),
        });
    }
    Ok(items)
}

fn same_row(row: &Value, line: &Line) -> bool {
    row["requirement"] == line.requirement.as_str()
        && row["check"] == line.check.as_str()
        && row["subject"]["type"] == line.subject.as_str()
        && match &line.id {
            Some(id) => outcome::same_id(&row["subject"]["id"], id),
            None => row["subject"]["id"].is_null(),
        }
        && same_parents(&row["subject"], &line.parents)
}

fn same_parents(subject: &Value, parents: &[(String, Value)]) -> bool {
    match subject.get("in") {
        None => parents.is_empty(),
        Some(Value::Object(given)) => {
            given.len() == parents.len()
                && parents.iter().all(|(name, id)| {
                    given
                        .get(name)
                        .is_some_and(|given| outcome::same_id(given, id))
                })
        }
        Some(_) => false,
    }
}

fn agrees(row: &Value, line: &Line) -> bool {
    let out_of_scope = line.check == "$applies" && !line.passes;
    (row["passed"] == true) == line.passes
        && (!out_of_scope || row["cause"] == "value")
        && line
            .cause
            .as_ref()
            .is_none_or(|cause| row["cause"] == cause.as_str())
        && line
            .because
            .as_ref()
            .is_none_or(|because| row["message"] == because.as_str())
}

type Given<'a> = Option<(&'a Value, &'a Value)>;

fn reached<'a>(location: &str, (input, params): (&'a Value, &'a Value)) -> Option<&'a Value> {
    match location.strip_prefix("$params:") {
        Some(inside) => params.pointer(inside),
        None => input.pointer(location),
    }
}

fn stops_before_its_field(entry: &Value, given: Given) -> bool {
    let (Some(given), Some(locations)) = (given, entry["locations"].as_array()) else {
        return false;
    };
    entry["value"].is_null()
        && !locations.is_empty()
        && locations.iter().all(|location| {
            location
                .as_str()
                .and_then(|location| reached(location, given))
                .is_some_and(|value| value.is_object() || value.is_array())
        })
}

fn what_it_read(row: &Value, given: Given) -> Option<String> {
    let read: Vec<String> = row["inputs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let name = entry["name"].as_str()?;
            entry.get("value")?;
            Some(crate::ops::message::one_line(
                &if stops_before_its_field(entry, given) {
                    format!("{name} is missing")
                } else {
                    crate::ops::message::is(name, &entry["value"])
                },
            ))
        })
        .collect();
    (!read.is_empty()).then(|| read.join(", and "))
}

fn disagreement(row: &Value, policy_shape: &Shape, given: Given) -> Vec<String> {
    match outcome::said(row, policy_shape) {
        Ok(line) => {
            let mut lines = vec![format!("the report says {line}")];
            if row["passed"] == true {
                lines.extend(what_it_read(row, given).map(|read| format!("  {read}")));
            }
            lines
        }
        Err(reason) => vec![format!("can't check this yet: {reason}")],
    }
}

/// Checks an outcome against a report made from `policy`, by the matching and coverage rules of the spec, reading its lines with the subject and check names of `policy`. Without the input the report was built from, what a passed row read names each input as `<name> is <value>`, so a missing field reads `is null`; [data] tells a missing field from a `null` with each example's input.
pub fn check(outcome: &Value, report: &Value, policy: &Value) -> Checked {
    checking(outcome, report, policy, None)
}

fn written_wrong(report: &Value) -> bool {
    report["results"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|row| row["check"] == "$well_formed" && row["passed"] != true)
    })
}

fn policy_problems(report: &Value, policy: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let rows = report["results"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    for row in rows {
        if row["check"] == "$well_formed" && row["passed"] != true {
            let requirement = row["requirement"].as_str().unwrap_or_default();
            let message = row["message"].as_str().unwrap_or_default();
            problems.push(format!(
                "the policy is written wrong: {requirement}: {message}"
            ));
            for hint in crate::pretty::hints(policy, row) {
                problems.push(format!("  {hint}"));
            }
        }
    }
    problems
}

fn not_a_status_line(text: &str) -> String {
    format!(
        "can't read the line '{text}': it isn't compliant, not compliant or a requirement of the policy followed by is met, is not met or is not applicable"
    )
}

fn unreadable(outcome: &Value, requirements: &Value, policy_shape: &Shape) -> Vec<String> {
    let items = match shape(outcome) {
        Ok(items) => items,
        Err(problem) => return vec![problem],
    };
    let mut problems = Vec::new();
    for item in &items {
        match item {
            Item::Line(text) if text == "compliant" || text == "not compliant" => {}
            Item::Line(text) => {
                if requirement_line(text, requirements).is_none() {
                    problems.push(not_a_status_line(text));
                }
            }
            Item::Group(text, group) => match heading(text, requirements) {
                Err(problem) => problems.push(problem),
                Ok(None) => problems.push(format!("no requirement is called {text}")),
                Ok(Some((_, None))) if group.is_empty() => {
                    problems.push(format!("the heading {text} lists no lines"))
                }
                Ok(Some((name, _))) => {
                    for text in group {
                        if let Err(reason) = read_line(text, name, policy_shape) {
                            problems.push(format!("can't read the line '{text}': {reason}"));
                        }
                    }
                }
            },
        }
    }
    problems
}

fn inside_parents(subject: &Value, parents: &[(String, Value)]) -> bool {
    match subject.get("in") {
        None => true,
        Some(Value::Object(given)) => given.iter().all(|(name, id)| {
            parents
                .iter()
                .any(|(parent, own)| parent == name && outcome::same_id(own, id))
        }),
        Some(_) => false,
    }
}

fn failed_count<'a>(line: &Line, rows: &'a [Value]) -> Option<&'a Value> {
    rows.iter()
        .filter(|row| {
            line.check != "$min_subjects"
                && row["check"] == "$min_subjects"
                && row["passed"] != true
                && row["requirement"] == line.requirement.as_str()
                && row["subject"]["type"] == line.subject.as_str()
                && inside_parents(&row["subject"], &line.parents)
        })
        .max_by_key(|row| row["subject"]["in"].as_object().map_or(0, |given| given.len()))
}

fn no_row(line: &Line, rows: &[Value], policy: &Value, policy_shape: &Shape) -> Vec<String> {
    let said = format!(
        "the report has no row for {} and {} in {}",
        outcome::subject_words(
            &line.subject,
            line.id.as_ref(),
            &line.parents,
            &policy_shape.positions
        ),
        line.check,
        line.requirement
    );
    let Some(count) = failed_count(line, rows) else {
        return vec![said];
    };
    let mut problems = vec![match count["message"].as_str().unwrap_or_default() {
        "" => format!("{said}, because $min_subjects fails"),
        message => format!("{said}, because $min_subjects fails: {message}"),
    }];
    if policy["subjects"][&line.subject]
        .as_object()
        .is_some_and(|definition| !definition.contains_key("from"))
    {
        problems.push(format!(
            "hint: {} has no \"from\", so it reads the input's field {}: write \"from\" to name the list its subjects are in",
            line.subject,
            outcome::json_quoted(&line.subject)
        ));
    }
    problems
}

fn checking(outcome: &Value, report: &Value, policy: &Value, given: Given) -> Checked {
    checking_in(outcome, report, policy, &Shape::of(policy), given)
}

pub(crate) fn checking_in(
    outcome: &Value,
    report: &Value,
    policy: &Value,
    policy_shape: &Shape,
    given: Given,
) -> Checked {
    let mut checked = Checked::default();
    let rows = report["results"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    checked.problems = policy_problems(report, policy);
    if !checked.problems.is_empty() {
        checked
            .problems
            .extend(unreadable(outcome, &policy["requirements"], policy_shape));
        return checked;
    }
    checked.expected = match shape(outcome) {
        Ok(items) => items,
        Err(problem) => {
            checked.problems.push(problem);
            return checked;
        }
    };
    let mut region = Region::default();
    let mut lines = Vec::new();
    let mut problems = Vec::new();
    let mut said: Vec<&Value> = Vec::new();
    let mut status = |name: &str, words: &str, problems: &mut Vec<String>| {
        region.requirements.insert(name.to_string());
        let actual = outcome::status_words(&report["requirements"][name]["status"]);
        if actual != Some(words) {
            problems.push(match actual {
                Some(actual) => format!("the report says {name} {actual}"),
                None => format!(
                    "the report says {}",
                    outcome::status_problem(name, &report["requirements"][name]["status"])
                ),
            });
        }
    };
    for item in &checked.expected {
        match item {
            Item::Line(text) if text == "compliant" || text == "not compliant" => {
                region.compliant = true;
                let actual = if report["compliant"] == true {
                    "compliant"
                } else {
                    "not compliant"
                };
                if text != actual {
                    problems.push(format!("the report says {actual}"));
                }
            }
            Item::Line(text) => match requirement_line(text, &report["requirements"]) {
                Some((name, words)) => status(name, words, &mut problems),
                None => problems.push(not_a_status_line(text)),
            },
            Item::Group(text, group) => {
                let name = match heading(text, &report["requirements"]) {
                    Err(problem) => {
                        problems.push(problem);
                        continue;
                    }
                    Ok(Some((name, Some(words)))) => {
                        status(name, words, &mut problems);
                        name
                    }
                    Ok(None) => {
                        problems.push(format!("no requirement is called {text}"));
                        continue;
                    }
                    Ok(Some(_)) if group.is_empty() => {
                        problems.push(format!("the heading {text} lists no lines"));
                        continue;
                    }
                    Ok(Some((name, None))) => name,
                };
                for text in group {
                    match read_line(text, name, policy_shape) {
                        Ok(line) => lines.push(line),
                        Err(reason) => {
                            if names_an_unknown_check(text, name, policy_shape) {
                                region.listed.insert(name.to_string());
                            }
                            problems.push(format!("can't read the line '{text}': {reason}"));
                        }
                    }
                }
            }
        }
    }
    for line in &lines {
        region
            .checks
            .insert((line.requirement.clone(), line.check.clone()));
        region.forms.push((
            line.requirement.clone(),
            outcome::CheckLine {
                subject: line.subject.clone(),
                id: line.id.clone(),
                passes: line.passes,
                check: line.check.clone(),
                cause: line.cause.clone(),
                because: line.because.clone(),
                parents: line.parents.clone(),
            },
        ));
        let matching: Vec<&Value> = rows.iter().filter(|row| same_row(row, line)).collect();
        if matching.is_empty() {
            problems.extend(no_row(line, rows, policy, policy_shape));
        }
        let mut agreed = !matching.is_empty();
        if matching.is_empty()
            || matching
                .iter()
                .any(|row| (row["passed"] == true) != line.passes)
        {
            checked
                .disagreed
                .insert((line.requirement.clone(), line.check.clone()));
        }
        for row in matching {
            if !agrees(row, line) {
                agreed = false;
                said.push(row);
                problems.extend(disagreement(row, policy_shape, given));
            }
        }
        if agreed {
            checked
                .shown
                .insert((line.requirement.clone(), line.check.clone(), line.passes));
        }
    }
    for row in rows {
        let requirement = row["requirement"].as_str().unwrap_or_default();
        let check = row["check"].as_str().unwrap_or_default();
        let out_of_scope = check == "$applies" && row["cause"] == "value";
        let covered = region.covers(requirement, check);
        let again = said.iter().any(|one| std::ptr::eq(*one, row));
        if row["passed"] == true || out_of_scope || !covered || again {
            continue;
        }
        match outcome::line_for_in(row, policy_shape) {
            Err(reason) => problems.push(format!("can't check this yet: {reason}")),
            Ok(Some(line)) if !lines.iter().any(|l| !l.passes && same_row(row, l)) => {
                checked
                    .disagreed
                    .insert((requirement.to_string(), check.to_string()));
                problems.push(format!("no line says {line}"))
            }
            Ok(_) => {}
        }
    }
    checked.actual = outcome::part(report, policy, &region);
    checked.region = region;
    let mut seen = BTreeSet::new();
    let mut kept = true;
    problems.retain(|problem| {
        if !problem.starts_with("  ") {
            kept = seen.insert(problem.clone());
        }
        kept
    });
    checked.problems = problems;
    checked
}

fn shown_block(items: &[Item], style: Option<&Style>) -> String {
    let block = indented(items);
    match style {
        None => block,
        Some(_) => block
            .lines()
            .map(|line| format!("{}\n", escape(line)))
            .collect(),
    }
}

fn titled(example: &ExampleResult, style: &Style) -> String {
    match (&example.input_name, style.show) {
        (Some(input), Show::All) => format!("{} ({input})", example.name),
        _ => example.name.clone(),
    }
}

fn report_lines(items: &[Item]) -> String {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Line(line) => vec![line.as_str()],
            Item::Group(_, lines) => lines.iter().map(String::as_str).collect(),
        })
        .map(|line| format!("  {}\n", escape(line)))
        .collect()
}

fn indented(items: &[Item]) -> String {
    outcome::yaml(items)
        .lines()
        .map(|line| format!("    {line}\n"))
        .collect()
}

/// Gives what a report is built for, in order: an example without a `when` line as it is, and for one with a `when` line one copy of it for each variation, with the variation as its input. An example whose change failed gives none.
pub fn runs(examples: &[Example]) -> Vec<Example> {
    let mut runs = Vec::new();
    for example in examples {
        match &example.variations {
            None => runs.push(example.clone()),
            Some(Err(_)) => {}
            Some(Ok(variations)) => runs.extend(variations.iter().map(|variation| Example {
                name: example.name.clone(),
                input: variation.input.clone(),
                input_name: example.input_name.clone(),
                params: example.params.clone(),
                outcome: example.outcome.clone(),
                variations: None,
            })),
        }
    }
    runs
}

pub(crate) fn run_count(examples: &[Example]) -> usize {
    examples
        .iter()
        .map(|example| match &example.variations {
            None => 1,
            Some(Err(_)) => 0,
            Some(Ok(variations)) => variations.len(),
        })
        .sum()
}

const VARIATIONS_SHOWN: usize = 3;

struct Tried {
    changed: String,
    problems: Vec<String>,
    shown: BTreeSet<(String, String, bool)>,
}

/// What one variation of an example's input found.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct VariationResult {
    /// What changed in the input, like `deployments[0].approver is now "ann"`.
    pub changed: String,
    /// Each way the report differs from the outcome on this variation, empty when it agrees.
    pub problems: Vec<String>,
    /// Whether the outcome agrees with the report on this variation.
    pub passed: bool,
}

/// What one example found.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ExampleResult {
    /// The example's name.
    pub name: String,
    /// The name of the example's input in `tests.inputs`, when it gave one.
    pub input_name: Option<String>,
    /// Whether the example passed.
    pub passed: bool,
    /// Whether the example was refused because its `for` or `when` lines are written wrong, so it didn't run. A refused example hasn't passed.
    pub refused: bool,
    /// Each way the report differs from the outcome, why the example's change failed, or why it was refused, each line that doesn't parse, and each line the report has no row for whose subject has no `from` and failed its `$min_subjects` row, followed by a `hint:` line. Empty when it passed.
    pub problems: Vec<String>,
    /// The outcome as written. Empty when the outcome couldn't be read.
    pub expected: Vec<Item>,
    /// The report's lines for the part the outcome covers. Empty for an example with a `when` line.
    pub actual: Vec<Item>,
    /// Every variation of an example with a `when` line, in the order they are made, whether or not it agrees. `None` without a `when` line, and when its change failed.
    pub variations: Option<Vec<VariationResult>>,
}

/// How many examples ran and how they came out.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Summary {
    /// How many examples the policy has.
    pub examples: usize,
    /// How many passed.
    pub passed: usize,
    /// How many failed.
    pub failed: usize,
    /// How many were refused, because their `for` or `when` lines are written wrong.
    pub refused: usize,
    /// How many entries [Results::missing] has.
    pub missing: usize,
    /// How many entries [Results::findings] has.
    pub findings: usize,
    /// How many examples were not run because the policy is written wrong, all of them or none.
    pub not_run: usize,
}

/// What checking the examples of a policy found, before any text is made from it.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Results {
    /// One entry for each example, in the policy's order.
    pub examples: Vec<ExampleResult>,
    /// Each check that no passed example shows failing or passing, like `no example shows approver_set of approved failing`.
    pub missing: Vec<String>,
    /// Each row a change of `--vary` moved, filled only when every example passed.
    pub findings: Vec<Finding>,
    /// The counts.
    pub summary: Summary,
    /// Why the policy is written wrong, each problem with its hints, said once. When it isn't empty no example was run, so [Results::examples] is empty.
    pub policy_problems: Vec<String>,
}

fn listed(
    tried: &[VariationResult],
    style: Option<&Style>,
    plain_show: Show,
    most: Option<usize>,
) -> Vec<String> {
    let every = style.map_or(plain_show, |style| style.show) == Show::All;
    let picked: Vec<&VariationResult> = tried
        .iter()
        .filter(|one| every || !one.problems.is_empty())
        .collect();
    let most = most.unwrap_or(picked.len());
    let mut lines = Vec::new();
    for one in picked.iter().take(most) {
        let mark = if one.problems.is_empty() {
            Mark::Pass
        } else {
            Mark::Fail
        };
        lines.push(match style {
            None => format!("  {}", one.changed),
            Some(style) => format!("  {}", style.line(mark, &one.changed)),
        });
        lines.extend(one.problems.iter().map(|problem| match style {
            None => format!("    {problem}"),
            Some(_) => format!("    {}", escape(problem)),
        }));
    }
    let more = picked.len().saturating_sub(most);
    if more > 0 {
        lines.push(format!("  and {more} more"));
    }
    lines
}

fn varied(
    example: &Example,
    variations: &[Variation],
    reports: &mut std::slice::Iter<Value>,
    policy: &Value,
) -> (Checked, Vec<Tried>) {
    let mut checked = Checked::default();
    let mut tried = Vec::new();
    let own: Vec<&Value> = reports.by_ref().take(variations.len()).collect();
    if let Some(first) = own.first().filter(|report| written_wrong(report)) {
        checked.problems = checking(&example.outcome, first, policy, None).problems;
        return (checked, tried);
    }
    for (variation, report) in variations
        .iter()
        .zip(own.into_iter().chain(std::iter::repeat(&Value::Null)))
    {
        let one = checking(
            &example.outcome,
            report,
            policy,
            Some((&variation.input, &example.params)),
        );
        if checked.expected.is_empty() {
            checked.expected = one.expected;
        }
        tried.push(Tried {
            changed: variation.changed(),
            problems: one.problems,
            shown: one.shown,
        });
    }
    let broke = tried.iter().filter(|one| !one.problems.is_empty()).count();
    if broke == 0 {
        for one in &tried {
            checked.shown.extend(one.shown.iter().cloned());
        }
        return (checked, tried);
    }
    checked.problems.push(if variations.len() == 1 {
        "the outcome doesn't agree on the variation".to_string()
    } else {
        format!(
            "the outcome doesn't agree on {broke} of {} variations",
            variations.len()
        )
    });
    (checked, tried)
}

/// One option of an `any_of`, or one sentence of a check with two or more, that [outcome.parts] asks an example to show deciding its row.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Part {
    /// The requirement the check is in.
    pub requirement: String,
    /// The check.
    pub check: String,
    /// What the part is, like `option authors`, `sentence 2` or `sentence 1 of option authors`.
    pub name: String,
    /// `passing` for an option, which decides the row by holding alone, and `failing` for a sentence, which decides it by failing alone.
    pub alone: &'static str,
    /// The policy with the part left out, or `None` when it can't be made, so the part can't be shown.
    pub policy: Option<Value>,
}

impl Part {
    /// The line `ergo test` lists after `missing: `, like `no example shows option authors of reviewed of four_eyes passing alone`.
    pub fn said(&self) -> String {
        format!(
            "no example shows {} of {} of {} {} alone",
            self.name, self.check, self.requirement, self.alone
        )
    }
}

/// A report to build in the third round: an example's input, or one of its variations, on the policy with [Part] `part` of [parts] left out.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct PartRun {
    /// The index of the part in [parts].
    pub part: usize,
    /// The policy with the part left out.
    pub policy: Value,
    /// The run, as [runs] gives it.
    pub run: Example,
}

/// Each option of an `any_of` with two or more, and each sentence of a check, or of an option, with two or more, in the order of the requirements and their checks, with the policy that leaves it out.
pub fn parts(policy: &Value) -> Vec<Part> {
    let mut found = Vec::new();
    let requirements = policy["requirements"].as_object().into_iter().flatten();
    for (requirement, entry) in requirements.filter(|(name, _)| !name.starts_with('$')) {
        let checks = entry["checks"].as_object().into_iter().flatten();
        for (check, written) in checks.filter(|(name, _)| !name.starts_with('$')) {
            let part = |name: String, alone, policy| Part {
                requirement: requirement.clone(),
                check: check.clone(),
                name,
                alone,
                policy,
            };
            let left_with = |replace: &dyn Fn(&mut Value)| {
                let mut left = policy.clone();
                replace(&mut left["requirements"][requirement]["checks"][check]);
                left
            };
            if let Some(options) = written["any_of"].as_object() {
                if options.len() > 1 {
                    for option in options.keys() {
                        let left = left_with(&|check| {
                            if let Some(map) = check["any_of"].as_object_mut() {
                                map.remove(option);
                            }
                        });
                        found.push(part(format!("option {option}"), "passing", Some(left)));
                    }
                }
                for (option, lines) in options {
                    for n in 0..sentences(lines) {
                        let left = without(lines, n)
                            .map(|kept| left_with(&|check| check["any_of"][option] = kept.clone()));
                        let name = format!("sentence {} of option {option}", n + 1);
                        found.push(part(name, "failing", left));
                    }
                }
                continue;
            }
            let lines = match written {
                Value::Object(_) => &written["assert"],
                _ => written,
            };
            for n in 0..sentences(lines) {
                let left = without(lines, n).map(|kept| {
                    left_with(&|check| match check {
                        Value::Object(map) => {
                            map.insert("assert".to_string(), kept.clone());
                        }
                        other => *other = kept.clone(),
                    })
                });
                found.push(part(format!("sentence {}", n + 1), "failing", left));
            }
        }
    }
    found
}

fn line_texts(lines: &Value) -> Option<Vec<&str>> {
    match lines {
        Value::String(text) => Some(vec![text.as_str()]),
        Value::Array(list) => list.iter().map(Value::as_str).collect(),
        _ => None,
    }
}

fn assertions_in(text: &str) -> usize {
    ergo_policy_sentences::parse_check(text).map_or(1, |check| check.assertions.len())
}

fn sentences(lines: &Value) -> usize {
    let count: usize = line_texts(lines)
        .unwrap_or_default()
        .into_iter()
        .map(assertions_in)
        .sum();
    if count > 1 { count } else { 0 }
}

fn joints(text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    text.match_indices("and")
        .map(|(at, _)| at)
        .filter(|&at| {
            at > 0
                && bytes[at - 1].is_ascii_whitespace()
                && bytes.get(at + 3).is_some_and(u8::is_ascii_whitespace)
        })
        .collect()
}

fn pieces<'a>(text: &'a str, check: &ergo_policy_sentences::Check) -> Option<Vec<&'a str>> {
    let ends: Vec<usize> = joints(text).into_iter().chain([text.len()]).collect();
    let mut found = Vec::new();
    let mut start = 0;
    for assertion in &check.assertions {
        let alone = ergo_policy_sentences::Check {
            assertions: vec![assertion.clone()],
        };
        let end = ends.iter().copied().find(|&end| {
            end > start
                && ergo_policy_sentences::parse_check(text[start..end].trim()).ok()
                    == Some(alone.clone())
        })?;
        found.push(text[start..end].trim());
        start = end + 3;
    }
    (start >= text.len()).then_some(found)
}

fn without(lines: &Value, n: usize) -> Option<Value> {
    let texts = line_texts(lines)?;
    let mut kept = Vec::new();
    let mut before = 0;
    for text in texts {
        let count = assertions_in(text);
        if n < before || n >= before + count {
            kept.push(text.to_string());
        } else if count > 1 {
            let mut check = ergo_policy_sentences::parse_check(text).ok()?;
            let mut said = pieces(text, &check)?;
            check.assertions.remove(n - before);
            said.remove(n - before);
            let left = said.join(" and ");
            if ergo_policy_sentences::parse_check(&left).ok()? != check {
                return None;
            }
            kept.push(left);
        }
        before += count;
    }
    Some(match lines {
        Value::String(_) => Value::String(kept.concat()),
        _ => Value::Array(kept.into_iter().map(Value::String).collect()),
    })
}

/// What a report is built for in the third round, from `first`, the reports of [runs]: for each part of [parts], each run of an example that passed and has a check line on the part's check, on the policy with the part left out. Nothing while an example fails.
pub fn part_runs(policy: &Value, examples: &[Example], first: &[Value]) -> Vec<PartRun> {
    part_runs_of(policy, &parts(policy), examples, first)
}

fn part_runs_of(
    policy: &Value,
    parts: &[Part],
    examples: &[Example],
    first: &[Value],
) -> Vec<PartRun> {
    if examples
        .iter()
        .any(|example| matches!(example.variations, Some(Err(_))))
    {
        return Vec::new();
    }
    let mut lined: Vec<(Example, BTreeSet<(String, String)>)> = Vec::new();
    let reports = first.iter().chain(std::iter::repeat(&Value::Null));
    for (run, report) in runs(examples).into_iter().zip(reports) {
        let given = Some((&run.input, &run.params));
        let checked = checking(&run.outcome, report, policy, given);
        if !checked.problems.is_empty() {
            return Vec::new();
        }
        let checks = checked.shown.into_iter().map(|(r, c, _)| (r, c)).collect();
        lined.push((run, checks));
    }
    let mut out = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        let Some(left) = &part.policy else {
            continue;
        };
        let check = (part.requirement.clone(), part.check.clone());
        for (run, checks) in &lined {
            if checks.contains(&check) {
                out.push(PartRun {
                    part: index,
                    policy: left.clone(),
                    run: run.clone(),
                });
            }
        }
    }
    out
}

fn decides(run: &PartRun, part: &Part, report: &Value) -> bool {
    if !report["results"].is_array() || !report["requirements"].is_object() {
        return false;
    }
    let given = Some((&run.run.input, &run.run.params));
    checking(&run.run.outcome, report, &run.policy, given)
        .disagreed
        .contains(&(part.requirement.clone(), part.check.clone()))
}

fn unshown(parts: &[Part], ran: &[PartRun], reports: &[Value]) -> Vec<Part> {
    let reports = reports.iter().chain(std::iter::repeat(&Value::Null));
    let decided = |index: usize, part: &Part| {
        ran.iter()
            .zip(reports.clone())
            .any(|(run, report)| run.part == index && decides(run, part, report))
    };
    parts
        .iter()
        .enumerate()
        .filter(|(index, part)| !decided(*index, part))
        .map(|(_, part)| part.clone())
        .collect()
}

/// Runs every example of a policy with the Rust engine, and with `vary` each input again on its changes, and gives what [results] gives. Gives why the examples are written wrong when they are.
pub fn run(policy: &Value, vary: Vary) -> Result<(String, u8), String> {
    let examples = read(policy, true)?;
    let build = |run: &Example| crate::report(&run.input, policy, &run.params);
    let mut first = runs(&examples);
    first.extend(crate::vary::inputs(&examples, vary));
    let first: Vec<Value> = first.iter().map(build).collect();
    let plan = crate::vary::Plan::of(policy, &examples, vary, &first);
    let changes: Vec<crate::vary::ChangeFindings> = (0..plan.len())
        .filter_map(|at| plan.findings_by(at, build))
        .collect();
    let parts: Vec<Value> = part_runs(policy, &examples, &first)
        .iter()
        .map(|one| crate::report(&one.run.input, &one.policy, &one.run.params))
        .collect();
    let found = data_from(policy, &examples, &first, &changes, &parts);
    Ok(results_text(&found, None, Some(VARIATIONS_SHOWN)))
}

/// Checks each example of a policy against its reports, which are in the order of [runs]: one report for an example without a `when` line, and one for each variation of an example with one, which passes only when its outcome agrees with every one of them. An example whose change failed has no report and fails with that message. Gives the text to print with the exit code: 2 when the policy is written wrong and no example ran, 1 when an example failed, or when every example passed and a check is missing, and 0 otherwise.
pub fn results(policy: &Value, examples: &[Example], reports: &[Value]) -> (String, u8) {
    results_styled(
        policy,
        examples,
        Vary::None,
        reports,
        None,
        Some(VARIATIONS_SHOWN),
    )
}

fn checked_examples(
    policy: &Value,
    examples: &[Example],
    reports: &[Value],
) -> (Vec<ExampleResult>, BTreeSet<(String, String, bool)>) {
    let mut found = Vec::new();
    let mut shown = BTreeSet::new();
    let mut reports = reports.iter();
    for example in examples {
        let (checked, tried) = match &example.variations {
            None => (
                checking(
                    &example.outcome,
                    reports.next().unwrap_or(&Value::Null),
                    policy,
                    Some((&example.input, &example.params)),
                ),
                None,
            ),
            Some(Err(NotRun::Failed(problem))) => (
                Checked {
                    problems: vec![problem.clone()],
                    ..Checked::default()
                },
                None,
            ),
            Some(Err(NotRun::Refused(problems))) => (
                Checked {
                    problems: problems.clone(),
                    ..Checked::default()
                },
                None,
            ),
            Some(Ok(variations)) => {
                let (checked, tried) = varied(example, variations, &mut reports, policy);
                (checked, Some(tried))
            }
        };
        let passed = checked.problems.is_empty();
        if passed {
            shown.extend(checked.shown);
        }
        found.push(ExampleResult {
            name: example.name.clone(),
            input_name: example.input_name.clone(),
            passed,
            refused: matches!(example.variations, Some(Err(NotRun::Refused(_)))),
            problems: checked.problems,
            expected: checked.expected,
            actual: checked.actual,
            variations: tried.map(|tried| {
                tried
                    .into_iter()
                    .map(|one| VariationResult {
                        passed: one.problems.is_empty(),
                        changed: one.changed,
                        problems: one.problems,
                    })
                    .collect()
            }),
        });
    }
    (found, shown)
}

pub(crate) fn failed(policy: &Value, examples: &[Example], reports: &[Value]) -> usize {
    let (found, _) = checked_examples(policy, examples, reports);
    found.iter().filter(|one| !one.passed).count()
}

/// Checks each example of a policy against its reports, which are in the order of [runs], and gives what each found, with no text made from it: one report for an example without a `when` line, and one for each variation of an example with one, which passes only when its outcome agrees with every one of them. An example whose change failed has no report and fails with that message. Every variation is kept, with no cap on how many. A report that is missing counts as `null`, so its example fails.
pub fn data(policy: &Value, examples: &[Example], vary: Vary, reports: &[Value]) -> Results {
    let ran = run_count(examples).min(reports.len());
    let written = (ran + crate::vary::written_count(examples, vary)).min(reports.len());
    let first = &reports[..written];
    data_with(policy, examples, first, || {
        let planned = crate::vary::planned(policy, examples, vary, first);
        let second: usize = planned.iter().map(|(_, changes)| changes.len()).sum();
        let end = (written + second).min(reports.len());
        let plan = crate::vary::Plan::with(policy, examples, planned);
        let changes = crate::vary::reduced_all(&plan, &reports[written..]);
        (crate::vary::findings_from(&changes), &reports[end..])
    })
}

fn data_with<'a>(
    policy: &Value,
    examples: &[Example],
    first: &[Value],
    rest: impl FnOnce() -> (Vec<Finding>, &'a [Value]),
) -> Results {
    if let Some(report) = first.iter().find(|report| written_wrong(report)) {
        return Results {
            examples: Vec::new(),
            missing: Vec::new(),
            findings: Vec::new(),
            summary: Summary {
                examples: examples.len(),
                passed: 0,
                failed: 0,
                refused: 0,
                missing: 0,
                findings: 0,
                not_run: examples.len(),
            },
            policy_problems: policy_problems(report, policy),
        };
    }
    let (found, shown) = checked_examples(policy, examples, first);
    let refused = found.iter().filter(|one| one.refused).count();
    let failed = found.iter().filter(|one| !one.passed).count() - refused;
    let mut missing = Vec::new();
    let all_passed = failed + refused == 0;
    let (undecided, findings) = match all_passed {
        true => {
            let ran = run_count(examples).min(first.len());
            let parts = parts(policy);
            let (findings, third) = rest();
            (
                unshown(
                    &parts,
                    &part_runs_of(policy, &parts, examples, &first[..ran]),
                    third,
                ),
                findings,
            )
        }
        false => (Vec::new(), Vec::new()),
    };
    let requirements = policy["requirements"].as_object().into_iter().flatten();
    for (requirement, entry) in
        requirements.filter(|(name, _)| all_passed && !name.starts_with('$'))
    {
        let checks = entry["checks"].as_object().into_iter().flatten();
        for (check, _) in checks.filter(|(name, _)| !name.starts_with('$')) {
            for (passes, words) in [(false, "failing"), (true, "passing")] {
                if !shown.contains(&(requirement.clone(), check.clone(), passes)) {
                    missing.push(format!("no example shows {check} of {requirement} {words}"));
                }
            }
            missing.extend(
                undecided
                    .iter()
                    .filter(|part| &part.requirement == requirement && &part.check == check)
                    .map(Part::said),
            );
        }
    }
    Results {
        summary: Summary {
            examples: found.len(),
            passed: found.len() - failed - refused,
            failed,
            refused,
            missing: missing.len(),
            findings: findings.len(),
            not_run: 0,
        },
        examples: found,
        missing,
        findings,
        policy_problems: Vec::new(),
    }
}

/// Does what [data] does, from the reports of each round apart: `first`, those of [runs] followed by those of [crate::vary::inputs], `changes`, what [crate::vary::Plan::findings_of] gave for each report of the second round, and `parts`, those of [part_runs].
pub fn data_from(
    policy: &Value,
    examples: &[Example],
    first: &[Value],
    changes: &[crate::vary::ChangeFindings],
    parts: &[Value],
) -> Results {
    data_with(policy, examples, first, || {
        (crate::vary::findings_from(changes), parts)
    })
}

/// Does what [results] does, and when `style` is given writes the lines for a terminal: a mark in place of `passed:`, `failed:` and `missing:`, the fail mark for a missing check, only the failed examples unless `style.show` is all, and a summary line that starts with the therefore sign, after an empty line. Under an example with a `when` line it lists the variations that broke it, or with `style.show` all every variation, each marked, and `most` says how many of them before `and N more`: `None` lists every one.
pub fn results_styled(
    policy: &Value,
    examples: &[Example],
    vary: Vary,
    reports: &[Value],
    style: Option<&Style>,
    most: Option<usize>,
) -> (String, u8) {
    results_text(&data(policy, examples, vary, reports), style, most)
}

fn policy_text(found: &Results, style: Option<&Style>) -> (String, u8) {
    let mut text = String::new();
    for problem in &found.policy_problems {
        match style {
            None => text.push_str(&format!("{problem}\n")),
            Some(_) if problem.starts_with("  ") => {
                text.push_str(&format!("{}\n", escape(problem)));
            }
            Some(style) => text.push_str(&format!("{}\n", style.line(Mark::Fail, problem))),
        }
    }
    let summary = format!(
        "{} example{}: not run",
        found.summary.examples,
        if found.summary.examples == 1 { "" } else { "s" }
    );
    match style {
        None => text.push_str(&format!("{summary}\n")),
        Some(style) => {
            text.push('\n');
            text.push_str(&format!("{}\n", style.line(Mark::NotCompliant, &summary)));
        }
    }
    (text, 2)
}

/// The text [results_styled] writes for `found`, with the exit code.
pub fn results_text(found: &Results, style: Option<&Style>, most: Option<usize>) -> (String, u8) {
    results_text_shown(found, style, Show::Failed, most)
}

/// Like [results_text], with the `show` that plain output takes: with no `style`, [Show::All] lists the variations of an example that passed too. A `style` brings its own `show`.
pub fn results_text_shown(
    found: &Results,
    style: Option<&Style>,
    plain_show: Show,
    most: Option<usize>,
) -> (String, u8) {
    if !found.policy_problems.is_empty() {
        return policy_text(found, style);
    }
    let mut text = String::new();
    for example in &found.examples {
        let lines: Vec<String> = example
            .variations
            .as_deref()
            .map(|tried| listed(tried, style, plain_show, most))
            .unwrap_or_default();
        if example.passed {
            match style {
                None => {
                    text.push_str(&format!("passed: {}\n", example.name));
                    lines
                        .iter()
                        .for_each(|line| text.push_str(&format!("{line}\n")));
                }
                Some(style) if style.show == Show::All => {
                    text.push_str(&format!(
                        "{}\n",
                        style.line(Mark::Pass, &titled(example, style))
                    ));
                    text.push_str(&report_lines(&example.actual));
                    lines
                        .iter()
                        .for_each(|line| text.push_str(&format!("{line}\n")));
                }
                Some(_) => {}
            }
            continue;
        }
        match style {
            None if example.refused => text.push_str(&format!("refused: {}\n", example.name)),
            None => text.push_str(&format!("failed: {}\n", example.name)),
            Some(style) => text.push_str(&format!(
                "{}\n",
                style.line(Mark::Fail, &titled(example, style))
            )),
        }
        for problem in &example.problems {
            match style {
                None => text.push_str(&format!("  {problem}\n")),
                Some(_) => text.push_str(&format!("  {}\n", escape(problem))),
            }
        }
        lines
            .iter()
            .for_each(|line| text.push_str(&format!("{line}\n")));
        if !example.expected.is_empty() {
            text.push_str("  expected:\n");
            text.push_str(&shown_block(&example.expected, style));
            if example.variations.is_none() {
                text.push_str("  actual:\n");
                text.push_str(&shown_block(&example.actual, style));
            }
        }
    }
    for missing in &found.missing {
        match style {
            None => text.push_str(&format!("missing: {missing}\n")),
            Some(style) => {
                text.push_str(&format!("{}\n", style.line(Mark::Fail, missing)));
            }
        }
    }
    for finding in &found.findings {
        match style {
            None => text.push_str(&format!("finding: {}\n", finding.text)),
            Some(style) => text.push_str(&format!("{}\n", style.line(Mark::Fail, &finding.text))),
        }
        for change in &finding.changes {
            match style {
                None => text.push_str(&format!("  {change}\n")),
                Some(_) => text.push_str(&format!("  {}\n", escape(change))),
            }
        }
    }
    let mut summary = format!(
        "{} example{}: {} passed, {} failed",
        found.summary.examples,
        if found.summary.examples == 1 { "" } else { "s" },
        found.summary.passed,
        found.summary.failed
    );
    if found.summary.refused > 0 {
        summary.push_str(&format!(", {} refused", found.summary.refused));
    }
    if found.summary.missing > 0 {
        summary.push_str(&format!(
            ", {} check{} without an example",
            found.summary.missing,
            if found.summary.missing == 1 { "" } else { "s" }
        ));
    }
    if found.summary.findings > 0 {
        summary.push_str(&format!(
            ", {} finding{}",
            found.summary.findings,
            if found.summary.findings == 1 { "" } else { "s" }
        ));
    }
    match style {
        None => text.push_str(&format!("{summary}\n")),
        Some(style) => {
            if !text.is_empty() {
                text.push('\n');
            }
            let mark = if found.summary.failed > 0 || found.summary.refused > 0 {
                Mark::NotCompliant
            } else if found.summary.missing > 0 || found.summary.findings > 0 {
                Mark::Caution
            } else {
                Mark::Compliant
            };
            text.push_str(&format!("{}\n", style.line(mark, &summary)));
        }
    }
    let code = if found.summary.refused > 0 {
        2
    } else if found.summary.failed > 0 || found.summary.missing > 0 || found.summary.findings > 0 {
        1
    } else {
        0
    };
    (text, code)
}

#[cfg(test)]
mod tests;
