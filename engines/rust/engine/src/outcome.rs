//! Experimental: turns a report into outcome lines, the form a policy's examples write what they expect in.

use crate::Shape;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

type Positions = BTreeSet<String>;

/// One item of an outcome: a line, or a heading with the lines under it.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Item {
    /// A line on its own, like `compliant` or `released is met`.
    Line(String),
    /// A requirement heading, like `approved is not met`, with its check lines.
    Group(String, Vec<String>),
}

fn word_value(word: &str) -> Value {
    match serde_json::from_str::<Value>(word) {
        Ok(value @ (Value::Number(_) | Value::Bool(_) | Value::Null)) => value,
        _ => Value::String(word.to_string()),
    }
}

/// Whether two ids are the same: numbers by value, so `7.0` is `7`, and anything else as JSON values.
pub fn same_id(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => crate::number::same_value(a, b),
        _ => a == b,
    }
}

/// The shortest text that reads back as `id`, or `None` for an object or a list.
pub fn id_text(id: &Value) -> Option<String> {
    id_text_quoted(id, &|text| Value::String(text.to_string()).to_string())
}

fn id_text_quoted(id: &Value, quote: &dyn Fn(&str) -> String) -> Option<String> {
    match id {
        Value::String(s) => {
            let word = !s.is_empty()
                && !s.starts_with('"')
                && !s.chars().any(|c| c.is_whitespace() || c.is_control());
            Some(if word && word_value(s) == *id {
                s.clone()
            } else {
                quote(s)
            })
        }
        Value::Number(_) | Value::Bool(_) | Value::Null => Some(id.to_string()),
        _ => None,
    }
}

/// Reads an id at the start of `text`, and gives it with the text after it.
pub fn read_id(text: &str) -> Option<(Value, &str)> {
    if text.starts_with('"') {
        let mut stream = serde_json::Deserializer::from_str(text).into_iter::<Value>();
        return match stream.next() {
            Some(Ok(value @ Value::String(_))) => Some((value, &text[stream.byte_offset()..])),
            _ => None,
        };
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    (end > 0).then(|| (word_value(&text[..end]), &text[end..]))
}

/// A check line, read: `<subject> <id> passes <check>`, or `fails <check>`, which may carry `with cause <cause>` before the optional `because <message>`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct CheckLine {
    /// The subject's name, as the policy writes it.
    pub subject: String,
    /// The subject's id, or `None` for a row of a check Ergo adds, which has none.
    pub id: Option<Value>,
    /// Whether the line says `passes`.
    pub passes: bool,
    /// The check's name.
    pub check: String,
    /// The cause after `with cause`, if the line has one.
    pub cause: Option<String>,
    /// The message after `because`, if the line has one.
    pub because: Option<String>,
    /// The type and id of each subject the line names after `in`, parent first.
    pub parents: Vec<(String, Value)>,
}

fn longest_first<'a>(names: &[&'a str]) -> Vec<&'a str> {
    let mut names = names.to_vec();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    names
}

fn subject_at<'a>(text: &str, subjects: &[&'a str]) -> Option<&'a str> {
    longest_first(subjects)
        .into_iter()
        .find(|name| text.starts_with(&format!("{name} ")))
}

/// The names of a policy's `subjects` or of a requirement's `checks`, leaving out Ergo's own.
pub(crate) fn names(map: &Value) -> Vec<&str> {
    map.as_object()
        .into_iter()
        .flat_map(|m| m.keys().map(String::as_str))
        .filter(|name| !name.starts_with('$'))
        .collect()
}

/// The checks Ergo adds whose rows have no id, so their lines have none: `$min_subjects`, `$unique_ids`, `$unique_ancestor_ids` and `$well_formed`.
pub(crate) const ADDED: [&str; 4] = [
    "$min_subjects",
    "$unique_ids",
    "$unique_ancestor_ids",
    "$well_formed",
];

const APPLIES: &str = "$applies";

const SCOPE_WORDS: &str = "a subject in or out of scope is written with is in scope or is out of scope, not with passes or fails";

type Parents = Vec<(String, Value)>;

fn read_id_of<'t>(text: &'t str, subject: &str, positions: &Positions) -> Option<(Value, &'t str)> {
    if positions.contains(subject) {
        read_position(text)
    } else {
        read_id(text)
    }
}

fn read_parents<'t>(
    mut rest: &'t str,
    subjects: &[&str],
    positions: &Positions,
) -> Result<(Parents, &'t str), String> {
    let mut parents = Vec::new();
    while let Some(after) = rest.strip_prefix(" in ") {
        let Some(parent) = subject_at(after, subjects).or_else(|| {
            longest_first(subjects)
                .into_iter()
                .find(|name| after == *name)
        }) else {
            return Err("it has no subject of the policy after in".to_string());
        };
        let Some((parent_id, after)) = read_id_of(
            after.get(parent.len() + 1..).unwrap_or_default(),
            parent,
            positions,
        ) else {
            return Err(format!("it has no id after in {parent}"));
        };
        parents.push((parent.to_string(), parent_id));
        rest = after;
    }
    Ok((parents, rest))
}

fn verb(rest: &str) -> Option<(bool, &str)> {
    if let Some(rest) = rest.strip_prefix(" passes ") {
        Some((true, rest))
    } else {
        rest.strip_prefix(" fails ").map(|rest| (false, rest))
    }
}

const CAUSES: [&str; 6] = [
    "not_an_object",
    "ambiguous",
    "unusable",
    "absent",
    "null",
    "value",
];

type Named<'a> = (&'a str, Option<String>, Option<String>);

fn cause_named(said: &str) -> Result<(String, Option<String>), Option<String>> {
    let (word, because) = match said.split_once(" because ") {
        Some((word, because)) => (word, Some(because.to_string())),
        None => (said, None),
    };
    if CAUSES.contains(&word) {
        Ok((word.to_string(), because))
    } else {
        Err(Some(
            "it names no cause after with cause: write not_an_object, ambiguous, unusable, absent, null or value".to_string(),
        ))
    }
}

fn check_named<'a>(
    rest: &str,
    passes: bool,
    checks: &[&'a str],
) -> Result<Named<'a>, Option<String>> {
    for check in longest_first(checks) {
        let Some(after) = rest.strip_prefix(check) else {
            continue;
        };
        if after.is_empty() {
            return Ok((check, None, None));
        }
        if after == " with cause" || after.starts_with(" with cause ") {
            if passes {
                return Err(Some(
                    "a line that passes has no cause, so with cause goes only after fails"
                        .to_string(),
                ));
            }
            let said = after.strip_prefix(" with cause ").unwrap_or_default();
            let (cause, because) = cause_named(said)?;
            return Ok((check, Some(cause), because));
        }
        if let Some(because) = after.strip_prefix(" because ")
            && !passes
        {
            return Ok((check, None, Some(because.to_string())));
        }
    }
    let Some((check, after)) = longest_first(checks).into_iter().find_map(|check| {
        rest.strip_prefix(check)
            .and_then(|after| after.strip_prefix(' '))
            .map(|after| (check, after))
    }) else {
        return Err(None);
    };
    if !passes && after == "because" {
        return Err(Some("it has nothing after because".to_string()));
    }
    let word = after.split(' ').next().unwrap_or_default();
    let expected = if passes {
        "the end of the line"
    } else {
        "\"with cause\" or \"because\""
    };
    Err(Some(format!(
        "after {check}, expected {expected}, found \"{word}\""
    )))
}

fn names_applies(rest: &str) -> bool {
    rest == APPLIES || rest.starts_with(&format!("{APPLIES} "))
}

fn read_with_id(
    text: &str,
    requirement: &str,
    subjects: &[&str],
    checks: &[&str],
    positions: &Positions,
) -> Result<CheckLine, String> {
    let Some(subject) = subject_at(text, subjects) else {
        return Err("it doesn't start with a subject of the policy".to_string());
    };
    let Some((id, rest)) = read_id_of(&text[subject.len() + 1..], subject, positions) else {
        return Err(format!("it has no id after {subject}"));
    };
    let (parents, rest) = read_parents(rest, subjects, positions)?;
    let line = |passes: bool, check: &str, because: Option<&str>| CheckLine {
        subject: subject.to_string(),
        id: Some(id.clone()),
        passes,
        check: check.to_string(),
        cause: None,
        because: because.map(str::to_string),
        parents: parents.clone(),
    };
    if rest == " is in scope" {
        return Ok(line(true, APPLIES, None));
    }
    if rest.starts_with(" is in scope ") {
        return Err("is in scope has nothing after it".to_string());
    }
    if let Some(after) = rest.strip_prefix(" is out of scope") {
        if after.is_empty() {
            return Ok(line(false, APPLIES, None));
        }
        if let Some(because) = after.strip_prefix(" because ") {
            if because.is_empty() {
                return Err("it has nothing after because".to_string());
            }
            return Ok(line(false, APPLIES, Some(because)));
        }
        if after == " because" {
            return Err("it has nothing after because".to_string());
        }
    }
    let Some((passes, rest)) = verb(rest) else {
        return Err("it needs passes or fails after the id".to_string());
    };
    if names_applies(rest) {
        return Err(SCOPE_WORDS.to_string());
    }
    let (check, cause, because) = check_named(rest, passes, checks)
        .map_err(|why| why.unwrap_or_else(|| format!("it names no check of {requirement}")))?;
    Ok(CheckLine {
        cause,
        ..line(passes, check, because.as_deref())
    })
}

fn read_without_id(
    text: &str,
    own: &str,
    subjects: &[&str],
    positions: &Positions,
) -> Result<CheckLine, String> {
    let spaced = format!(" {text}");
    let (subject, parents, rest) = if verb(&spaced).is_some() {
        (own, Vec::new(), spaced.as_str())
    } else {
        let Some(subject) = subject_at(text, subjects) else {
            return Err("it doesn't start with a subject of the policy".to_string());
        };
        let (parents, rest) = read_parents(&text[subject.len()..], subjects, positions)?;
        if verb(rest).is_some() && parents.is_empty() && subject == own {
            return Err(format!(
                "the row of a check Ergo adds for {own} itself has no subject to name, so its line starts with passes or fails"
            ));
        }
        (subject, parents, rest)
    };
    let Some((passes, rest)) = verb(rest) else {
        return Err("a line for a check Ergo adds has no id, so passes or fails comes right after the subject and its parents".to_string());
    };
    if names_applies(rest) {
        return Err(SCOPE_WORDS.to_string());
    }
    let (check, cause, because) = check_named(rest, passes, &ADDED)
        .map_err(|why| why.unwrap_or_else(|| "it names no check Ergo adds".to_string()))?;
    Ok(CheckLine {
        subject: subject.to_string(),
        id: None,
        passes,
        check: check.to_string(),
        cause,
        because,
        parents,
    })
}

fn names_a_check_ergo_adds(text: &str) -> bool {
    let head = text.find(" because ").map_or(text, |at| &text[..at]);
    ["passes ", "fails "].into_iter().any(|verb| {
        ADDED.iter().chain([&APPLIES]).any(|name| {
            let said = format!("{verb}{name}");
            head.starts_with(&said) || head.contains(&format!(" {said}"))
        })
    })
}

/// Reads a line under `requirement`, whose subject is `own`, against the policy's `subjects` and the requirement's `checks`. The id of a subject in `positions`, the subjects [crate::ids_by_position] gives, is read as [read_position] reads it. A check line is the longest of `subjects` it starts with, then an id, then for each ` in ` the longest of `subjects` that follows and an id, then `passes` or `fails`, and the longest of `checks` that the rest is or that is followed by ` because `. A scope line has `is in scope`, `is out of scope` or `is out of scope because <message>` in place of `passes` or `fails` and a check, and reads as the check `$applies`. A line for a check Ergo adds (`ADDED`) has no id, and starts with `passes` or `fails` when its row is for `own` and has no `in`. Gives why it can't be read otherwise.
pub fn read_check_line(
    text: &str,
    requirement: &str,
    own: &str,
    subjects: &[&str],
    checks: &[&str],
    positions: &Positions,
) -> Result<CheckLine, String> {
    let with_id = read_with_id(text, requirement, subjects, checks, positions);
    if with_id.is_ok() {
        return with_id;
    }
    let without_id = read_without_id(text, own, subjects, positions);
    if without_id.is_ok() || (names_a_check_ergo_adds(text) && with_id != Err(SCOPE_WORDS.into())) {
        return without_id;
    }
    with_id
}

fn parents_of(row: &Value, shape: &Shape) -> Result<Vec<(String, Value)>, String> {
    let positions = &shape.positions;
    let subject = &row["subject"];
    let kind = subject["type"].as_str().unwrap_or_default();
    let order = shape.ancestors(kind);
    let given = match subject.get("in") {
        None => Some(Map::new()),
        Some(Value::Object(given)) if !given.is_empty() => Some(given.clone()),
        Some(_) => None,
    };
    let added = row["check"].as_str().is_some_and(|c| ADDED.contains(&c));
    if added && subject.get("in").is_none() {
        return Ok(Vec::new());
    }
    let Some(given) = given.filter(|given| {
        given.len() == order.len() && order.iter().all(|name| given.contains_key(name))
    }) else {
        return Err(format!(
            "the in of a {kind} row doesn't name the subjects its from line is read inside, as for {} in {}",
            row["check"].as_str().unwrap_or_default(),
            row["requirement"].as_str().unwrap_or_default()
        ));
    };
    order
        .into_iter()
        .map(|name| {
            let id = given[&name].clone();
            match id_written(&id, positions.contains(&name), false, &json_quoted) {
                Some(_) => Ok((name, id)),
                None => Err(format!(
                    "lines for ids that are objects or lists aren't supported yet, as for {} in {}",
                    row["check"].as_str().unwrap_or_default(),
                    row["requirement"].as_str().unwrap_or_default()
                )),
            }
        })
        .collect()
}

fn row_parts(row: &Value, shape: &Shape) -> Result<CheckLine, String> {
    let positions = &shape.positions;
    let check = row["check"].as_str().unwrap_or_default();
    let requirement = row["requirement"].as_str().unwrap_or_default();
    let passed = row["passed"] == true;
    let not_yet = |what: &str| {
        Err(format!(
            "lines for {what} aren't supported yet, as for {check} in {requirement}"
        ))
    };
    let id = &row["subject"]["id"];
    let added = ADDED.contains(&check);
    if check.starts_with('$') && check != APPLIES && !added {
        return not_yet("this check");
    }
    if added && !id.is_null() {
        return not_yet("a row of a check Ergo adds that has an id");
    }
    let subject = row["subject"]["type"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let by_position = positions.contains(&subject);
    if !added && id_written(id, by_position, false, &json_quoted).is_none() {
        return not_yet(if by_position {
            "a position id that isn't a number, a key or two or more of them"
        } else {
            "ids that are objects or lists"
        });
    }
    let parents = parents_of(row, shape)?;
    if check == APPLIES && !passed && row["cause"] != "value" {
        return Err(format!(
            "lines for an $applies row that failed with {}, not value, aren't supported yet, as for {} in {requirement}",
            row["cause"].as_str().unwrap_or("no cause"),
            subject_words(&subject, Some(id), &parents, positions)
        ));
    }
    Ok(CheckLine {
        subject,
        id: (!added).then(|| id.clone()),
        passes: passed,
        check: check.to_string(),
        cause: None,
        because: row["message"]
            .as_str()
            .filter(|message| !passed && !message.is_empty())
            .map(str::to_string),
        parents,
    })
}

fn same_row_of(a: &Value, b: &Value) -> bool {
    let ids = |a: &Value, b: &Value| (a.is_null() && b.is_null()) || same_id(a, b);
    if a["check"] != b["check"] {
        return false;
    }
    let (a, b) = (&a["subject"], &b["subject"]);
    let same_in = match (a.get("in"), b.get("in")) {
        (None, None) => true,
        (Some(Value::Object(x)), Some(Value::Object(y))) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(name, id)| y.get(name).is_some_and(|other| ids(id, other)))
        }
        _ => false,
    };
    a["type"] == b["type"] && ids(&a["id"], &b["id"]) && same_in
}

fn left_out(row: &Value) -> bool {
    row["passed"] == true && row["check"].as_str().is_some_and(|c| c.starts_with('$'))
}

fn id_written(
    id: &Value,
    by_position: bool,
    quoted: bool,
    quote: &dyn Fn(&str) -> String,
) -> Option<String> {
    match id {
        Value::String(_) if quoted => Some(id.to_string()),
        Value::Array(_) if by_position => position_text_quoted(id, quoted, quote),
        Value::String(text) if by_position && text.contains('.') => Some(quote(text)),
        Value::Number(_) if by_position && id.to_string().contains('.') => None,
        id => id_text_quoted(id, quote),
    }
}

/// The subject of a report row as `subject_words` writes it, with the parents in the order the policy reads them in. A row whose parents the policy can't place gets the ones the row gives, in the order of their names, an id that isn't a scalar is written as JSON, and the id of a subject identified by its position is written as its parts joined by dots.
pub fn row_subject_words(row: &Value, policy: &Value) -> String {
    row_subject_words_quoted(row, &Shape::of(policy), &json_quoted)
}

/// `row_subject_words`, with an id that needs quotes written by `quote` in place of JSON.
pub(crate) fn row_subject_words_quoted(
    row: &Value,
    shape: &Shape,
    quote: &dyn Fn(&str) -> String,
) -> String {
    let subject = &row["subject"];
    let kind = subject["type"].as_str().unwrap_or_default();
    let positions = &shape.positions;
    let plain = |name: &str, id: &Value| {
        id_written(id, positions.contains(name), false, &json_quoted)
            .map_or_else(|| Value::String(id.to_string()), |_| id.clone())
    };
    let id = match &subject["id"] {
        Value::Null => None,
        Value::String(own) if own == kind && kind.starts_with('$') => None,
        id => Some(plain(kind, id)),
    };
    let parents = parents_of(row, shape).unwrap_or_else(|_| {
        subject["in"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, id)| (name.clone(), plain(name, id)))
            .collect()
    });
    written_subject(kind, id.as_ref(), &parents, None, false, positions, quote)
}

/// The subject a check line names, with its id, if it has one, and each parent after `in`, like `artifact web in deployment d1`, with the id of a subject in `positions` written as a position.
pub(crate) fn subject_words(
    subject: &str,
    id: Option<&Value>,
    parents: &[(String, Value)],
    positions: &Positions,
) -> String {
    written_subject(subject, id, parents, None, false, positions, &json_quoted)
}

fn written_subject(
    subject: &str,
    id: Option<&Value>,
    parents: &[(String, Value)],
    own: Option<&str>,
    quoted: bool,
    positions: &Positions,
    quote: &dyn Fn(&str) -> String,
) -> String {
    let written = |name: &str, id: &Value| {
        id_written(id, positions.contains(name), quoted, quote).unwrap_or_else(|| id.to_string())
    };
    let mut text = match id {
        Some(id) => format!("{subject} {}", written(subject, id)),
        None if parents.is_empty() && own == Some(subject) => String::new(),
        None => subject.to_string(),
    };
    for (parent, parent_id) in parents {
        text.push_str(&format!(" in {parent} {}", written(parent, parent_id)));
    }
    text
}

fn write(line: &CheckLine, own: &str, quoted: bool, positions: &Positions) -> String {
    let who = written_subject(
        &line.subject,
        line.id.as_ref(),
        &line.parents,
        Some(own),
        quoted,
        positions,
        &json_quoted,
    );
    let check = &line.check;
    let cause = line
        .cause
        .as_ref()
        .map(|cause| format!(" with cause {cause}"))
        .unwrap_or_default();
    let said = match (check == APPLIES, line.passes, &line.because) {
        (true, true, _) => "is in scope".to_string(),
        (true, false, Some(message)) => format!("is out of scope because {message}"),
        (true, false, None) => "is out of scope".to_string(),
        (false, true, _) => format!("passes {check}"),
        (false, false, Some(message)) => format!("fails {check}{cause} because {message}"),
        (false, false, None) => format!("fails {check}{cause}"),
    };
    if who.is_empty() {
        said
    } else {
        format!("{who} {said}")
    }
}

fn same_ids(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same_id(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// Whether two check lines say the same, with ids compared as [same_id] does.
pub(crate) fn same_line(a: &CheckLine, b: &CheckLine) -> bool {
    a.subject == b.subject
        && same_ids(a.id.as_ref(), b.id.as_ref())
        && a.passes == b.passes
        && a.check == b.check
        && a.cause == b.cause
        && a.because == b.because
        && a.parents.len() == b.parents.len()
        && a.parents
            .iter()
            .zip(&b.parents)
            .all(|((x, i), (y, j))| x == y && same_id(i, j))
}

/// The line for a report row as it is, with the parents the `from` lines in `policy` give, `None` for a passed row of a check Ergo adds, a subject in scope included, or why the line can't be written yet.
pub fn row_line(row: &Value, policy: &Value) -> Result<Option<String>, String> {
    if left_out(row) {
        return Ok(None);
    }
    let shape = Shape::of(policy);
    let own = own_subject(row, &shape);
    Ok(Some(write(
        &row_parts(row, &shape)?,
        own,
        false,
        &shape.positions,
    )))
}

/// The line for any report row, even one `--format outcome` leaves out, like a subject in scope, the one that reads back as the row, as [line_for] gives it, or else the row's line as it is, or why it can't be written yet.
pub(crate) fn said(row: &Value, shape: &Shape) -> Result<String, String> {
    said_line(row, shape, true)
}

fn said_line(row: &Value, shape: &Shape, with_cause: bool) -> Result<String, String> {
    let positions = &shape.positions;
    let parts = row_parts(row, shape)?;
    let line = CheckLine {
        cause: row["cause"]
            .as_str()
            .filter(|_| with_cause && !parts.passes && parts.check != APPLIES)
            .map(str::to_string),
        ..parts
    };
    Ok(read_back(row, shape, &line)
        .unwrap_or_else(|_| write(&line, own_subject(row, shape), false, positions)))
}

fn own_subject<'a>(row: &Value, shape: &'a Shape) -> &'a str {
    shape.own(row["requirement"].as_str().unwrap_or_default())
}

/// The line for a report row that reads back as that row against the subject and check names in `policy`: it quotes an id that would read as part of a longer subject name, and leaves out a `because` that would read as part of a longer check name. `None` for a passed row of a check Ergo adds, a subject in scope included, or why no such line can be written.
pub fn line_for(row: &Value, policy: &Value) -> Result<Option<String>, String> {
    line_for_in(row, &Shape::of(policy))
}

pub(crate) fn line_for_in(row: &Value, shape: &Shape) -> Result<Option<String>, String> {
    if left_out(row) {
        return Ok(None);
    }
    read_back(row, shape, &row_parts(row, shape)?).map(Some)
}

fn line_in_form(
    row: &Value,
    shape: &Shape,
    forms: &[(String, CheckLine)],
) -> Result<Option<String>, String> {
    if left_out(row) {
        return Ok(None);
    }
    let parts = row_parts(row, shape)?;
    let requirement = row["requirement"].as_str().unwrap_or_default();
    let form = forms.iter().find(|(name, line)| {
        name == requirement
            && !line.passes
            && !parts.passes
            && parts.check != APPLIES
            && line.subject == parts.subject
            && same_ids(line.id.as_ref(), parts.id.as_ref())
            && line.check == parts.check
            && line.parents.len() == parts.parents.len()
            && line
                .parents
                .iter()
                .zip(&parts.parents)
                .all(|((x, i), (y, j))| x == y && same_id(i, j))
    });
    let Some((_, form)) = form else {
        return read_back(row, shape, &parts).map(Some);
    };
    let line = CheckLine {
        cause: form
            .cause
            .as_ref()
            .and_then(|_| row["cause"].as_str().map(str::to_string)),
        because: form.because.as_ref().and(parts.because.clone()),
        ..parts
    };
    read_back(row, shape, &line).map(Some)
}

fn read_back(row: &Value, shape: &Shape, line: &CheckLine) -> Result<String, String> {
    let positions = &shape.positions;
    let requirement = row["requirement"].as_str().unwrap_or_default();
    let own = own_subject(row, shape);
    let subjects = shape.subjects();
    let checks = shape.checks(requirement);
    let without_because = CheckLine {
        because: None,
        ..line.clone()
    };
    let without_cause = CheckLine {
        cause: None,
        ..line.clone()
    };
    let without_both = CheckLine {
        cause: None,
        ..without_because.clone()
    };
    for (want, quoted) in [
        (line, false),
        (line, true),
        (&without_because, false),
        (&without_because, true),
        (&without_cause, false),
        (&without_cause, true),
        (&without_both, false),
        (&without_both, true),
    ] {
        let text = write(want, own, quoted, positions);
        let read = read_check_line(&text, requirement, own, &subjects, &checks, positions);
        if read.is_ok_and(|read| same_line(&read, want)) {
            return Ok(text);
        }
    }
    Err(format!(
        "no line for {} and {} in {requirement} reads back as its row, because a longer subject or check name starts the same way",
        subject_words(&line.subject, line.id.as_ref(), &line.parents, positions),
        line.check
    ))
}

fn escaped(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}'
        )
}

fn double_quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            c if escaped(c) => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn scalar(text: &str) -> String {
    let reads_back = |source: String, want: Value| crate::yaml::parse(&source).ok() == Some(want);
    let needs_escapes = text.chars().any(escaped);
    let plain = !needs_escapes
        && reads_back(format!("- {text}\n"), Value::from(vec![text]))
        && reads_back(
            format!("{text}: 0\n"),
            Value::Object(Map::from_iter([(text.to_string(), Value::from(0))])),
        );
    if plain {
        text.to_string()
    } else if needs_escapes {
        double_quoted(text)
    } else {
        format!("'{}'", text.replace('\'', "''"))
    }
}

/// Writes items as a YAML list, quoting a line or a heading only when YAML would read it otherwise.
pub fn yaml(items: &[Item]) -> String {
    let mut out = String::new();
    for item in items {
        match item {
            Item::Line(line) => out.push_str(&format!("- {}\n", scalar(line))),
            Item::Group(heading, lines) => {
                out.push_str(&format!("- {}:\n", scalar(heading)));
                for line in lines {
                    out.push_str(&format!("    - {}\n", scalar(line)));
                }
            }
        }
    }
    out
}

/// The items as JSON, as YAML would read them.
pub fn to_json(items: &[Item]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|item| match item {
                Item::Line(line) => Value::from(line.as_str()),
                Item::Group(heading, lines) => Value::Object(Map::from_iter([(
                    heading.clone(),
                    Value::from(lines.clone()),
                )])),
            })
            .collect(),
    )
}

/// The part of a report an example's lines cover.
#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct Region {
    /// The whole policy, as `compliant` or `not compliant` covers it.
    pub compliant: bool,
    /// Whole requirements, as a requirement line or a heading with a status covers one.
    pub requirements: BTreeSet<String>,
    /// Checks, as requirement and check, as a check line covers one.
    pub checks: BTreeSet<(String, String)>,
    /// Requirements whose every row is shown, as a group of lines, because a heading names a check the requirement lacks, like a typo in a check name. A line that is unreadable for another reason adds none.
    pub listed: BTreeSet<String>,
    /// The failing lines an example expects, as requirement and line: a failed row they name is written in the form of its line, with `with cause` and `because` only when the line has them.
    pub forms: Vec<(String, CheckLine)>,
}

impl Region {
    /// Whether the lines cover the check `check` of the requirement `requirement`, as [outcome.coverage] says.
    pub fn covers(&self, requirement: &str, check: &str) -> bool {
        self.compliant
            || self.requirements.contains(requirement)
            || self
                .checks
                .contains(&(requirement.to_string(), check.to_string()))
    }
}

/// The whole outcome of a report made from `policy`, as `ergo report --format outcome` prints it, or why a row can't be shown yet.
pub fn of(report: &Value, policy: &Value) -> Result<Vec<Item>, String> {
    let whole = Region {
        compliant: true,
        ..Region::default()
    };
    items(report, policy, &whole, true)
}

/// The items of a report made from `policy` inside `region`, leaving out the rows that can't be shown yet.
pub fn part(report: &Value, policy: &Value, region: &Region) -> Vec<Item> {
    items(report, policy, region, false).unwrap_or_default()
}

/// The words a requirement line puts after the requirement's name for a report status, like `is not met` for `not_met`.
pub(crate) fn status_words(status: &Value) -> Option<&'static str> {
    match status.as_str()? {
        "met" => Some("is met"),
        "not_met" => Some("is not met"),
        "not_applicable" => Some("is not applicable"),
        _ => None,
    }
}

/// What is wrong with the `status` of requirement `name`: it has none, or it isn't one this ergo knows.
pub(crate) fn status_problem(name: &str, status: &Value) -> String {
    match status.as_str() {
        Some(text) => format!("{name}: status {text:?} is not one this ergo knows"),
        None => format!("{name} has no status"),
    }
}

/// Reads a requirement line, like `released is met`, against the `requirements` of a policy or a report, and gives the requirement's name and the status words.
pub(crate) fn requirement_line<'a>(
    text: &'a str,
    requirements: &Value,
) -> Option<(&'a str, &'static str)> {
    ["is met", "is not met", "is not applicable"]
        .into_iter()
        .find_map(|words| {
            let name = text.strip_suffix(words)?.strip_suffix(' ')?;
            requirements.get(name).map(|_| (name, words))
        })
}

/// What a heading reads as: a requirement's name with its status words, a requirement's name on its own, or `None` when it names no requirement.
pub type Heading<'a> = Option<(&'a str, Option<&'static str>)>;

/// Reads a heading against `requirements`, or gives why it is written wrong when it is one requirement's name and also another's name with a status.
pub(crate) fn heading<'a>(text: &'a str, requirements: &Value) -> Result<Heading<'a>, String> {
    match (
        requirement_line(text, requirements),
        requirements.get(text).is_some(),
    ) {
        (Some((name, _)), true) => Err(format!(
            "the heading {text} could name the requirement {text} or the status of {name}: write the requirement's whole name and a status, like {text} is met, or for {name} write the line {text} and the heading {name}"
        )),
        (Some((name, words)), false) => Ok(Some((name, Some(words)))),
        (None, true) => Ok(Some((text, None))),
        (None, false) => Ok(None),
    }
}

fn items(
    report: &Value,
    policy: &Value,
    region: &Region,
    strict: bool,
) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    let shape = Shape::of(policy);
    if region.compliant {
        items.push(Item::Line(
            if report["compliant"] == true {
                "compliant"
            } else {
                "not compliant"
            }
            .to_string(),
        ));
    }
    let rows = report["results"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let written_wrong = rows
        .iter()
        .find(|row| row["check"] == "$well_formed" && row["passed"] != true);
    if let (true, Some(row)) = (strict, written_wrong) {
        return Err(format!(
            "requirement {} is written wrong: {}",
            row["requirement"].as_str().unwrap_or_default(),
            row["message"].as_str().unwrap_or_default()
        ));
    }
    let requirements = report["requirements"].as_object().into_iter().flatten();
    for (name, entry) in requirements {
        let whole = region.compliant || region.requirements.contains(name);
        let listed = region.listed.contains(name);
        let covers = |check: &str| {
            whole || listed || region.checks.contains(&(name.clone(), check.to_string()))
        };
        if !whole && !listed && !region.checks.iter().any(|(r, _)| r == name) {
            continue;
        }
        let mut lines = Vec::new();
        let mut said_before: Vec<(&Value, String)> = Vec::new();
        for row in rows {
            if row["requirement"] != name.as_str()
                || !covers(row["check"].as_str().unwrap_or_default())
            {
                continue;
            }
            if let (true, Ok(text)) = (strict, said_line(row, &shape, false)) {
                let twin = said_before
                    .iter()
                    .find(|(other, said)| *said != text && same_row_of(other, row));
                if let Some((other, said)) = twin {
                    return Err(format!(
                        "the rows of {} in {name} for {} don't all say the same, so no line agrees with every one of them: {said}, and {text}",
                        row["check"].as_str().unwrap_or_default(),
                        row_parts(other, &shape).map_or(String::new(), |line| {
                            subject_words(
                                &line.subject,
                                line.id.as_ref(),
                                &line.parents,
                                &shape.positions,
                            )
                        })
                    ));
                }
                said_before.push((row, text));
            }
            match line_in_form(row, &shape, &region.forms) {
                Ok(Some(line)) => lines.push(line),
                Ok(None) => {}
                Err(problem) if strict => return Err(problem),
                Err(_) => {}
            }
        }
        if !whole {
            items.push(Item::Group(name.clone(), lines));
            continue;
        }
        let Some(words) = status_words(&entry["status"]) else {
            return Err(format!(
                "requirement {}",
                status_problem(name, &entry["status"])
            ));
        };
        let text = format!("{name} {words}");
        if strict && !lines.is_empty() && heading(&text, &report["requirements"]).is_err() {
            return Err(format!(
                "the heading {text}, for the status of {name}, would also name the requirement {text}, so it can't read back"
            ));
        }
        items.push(if lines.is_empty() {
            Item::Line(text)
        } else {
            Item::Group(text, lines)
        });
    }
    Ok(items)
}

/// A position of two or more parts as the parts joined by `.`, like `1.sign-off`, or `None` when it can't be written.
pub fn position_text(parts: &Value) -> Option<String> {
    position_text_quoted(parts, false, &json_quoted)
}

/// Reads the id at the start of `text` for a subject identified by its position: a word with a `.` outside quotes as a list of parts, and any other word as [read_id] does.
pub fn read_position(text: &str) -> Option<(Value, &str)> {
    let mut parts = Vec::new();
    let mut rest = text;
    loop {
        let (part, after) = position_part(rest)?;
        parts.push(part);
        rest = after;
        match after.strip_prefix('.') {
            Some(next) => rest = next,
            None => break,
        }
    }
    if parts.len() == 1 {
        return read_id(text);
    }
    (rest.is_empty() || rest.starts_with(char::is_whitespace))
        .then_some((Value::Array(parts), rest))
}

fn position_part(text: &str) -> Option<(Value, &str)> {
    if text.starts_with('"') {
        let mut stream = serde_json::Deserializer::from_str(text).into_iter::<Value>();
        return match stream.next() {
            Some(Ok(value @ Value::String(_))) => Some((value, &text[stream.byte_offset()..])),
            _ => None,
        };
    }
    let end = text
        .find(|c: char| c == '.' || c == '"' || c.is_whitespace())
        .unwrap_or(text.len());
    let word = &text[..end];
    let part = match serde_json::from_str::<Value>(word) {
        Ok(number @ Value::Number(_)) => number,
        _ => Value::String(word.to_string()),
    };
    (end > 0).then_some((part, &text[end..]))
}

pub(crate) fn json_quoted(text: &str) -> String {
    Value::String(text.to_string()).to_string()
}

fn position_text_quoted(
    parts: &Value,
    quoted: bool,
    quote: &dyn Fn(&str) -> String,
) -> Option<String> {
    let parts = parts.as_array().filter(|parts| parts.len() > 1)?;
    let written = parts
        .iter()
        .map(|part| match part {
            Value::Number(number) => number.as_u64().map(|number| number.to_string()),
            Value::String(key) if !quoted && crate::name::key_text(key) == *key => {
                Some(key.clone())
            }
            Value::String(key) => Some(quote(key)),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some(written.join("."))
}

#[cfg(test)]
mod tests;
