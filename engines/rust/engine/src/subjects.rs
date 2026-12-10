use crate::cause::Cause;
use crate::checks::{CheckRead, Plan, read_checks};
use crate::ops::clause::{self, Clause};
use crate::ops::message::{Piece, Said, said_as_text, said_text};
use crate::ops::walk;
use crate::ops::{self, Check, Input, Verdict};
use crate::parts::{self, Failure, Part};
use crate::path::{self, Ctx, Located, Location, Outcome, Path, Start, Step};
use crate::policy::{Policy, Requirement, SubjectName};
use crate::reading::{Filter, Id, Lowered, Reading, Source};
use crate::report::{
    Evaluation, IdFault, Row, min_subjects_row, no_subjects, row_of, unique_ancestor_ids_row,
    unique_ids_row, unreadable_params, with_id_faults,
};
use crate::value::{self, json_text};
use serde_json::{Map, Value, json};
use std::cmp::Ordering;
use std::collections::BTreeMap;

struct Env<'a> {
    reading: &'a Reading,
    requirement_name: &'a str,
    requirement: &'a Requirement,
    subject: &'a str,
    checks: BTreeMap<String, CheckRead>,
    input: &'a Value,
    params: Option<&'a Value>,
    unreadable: Vec<Value>,
}

#[derive(Clone)]
struct Anc<'a> {
    name: String,
    id: Value,
    at: Located<'a>,
}

struct Entry<'a> {
    at: Located<'a>,
    key: Option<String>,
    copies: Vec<Location>,
}

fn merged_copies(entries: Vec<Entry<'_>>) -> Vec<Entry<'_>> {
    let mut out: Vec<Entry> = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for entry in entries {
        let key = value::copy_key(entry.at.value);
        match seen.get(&key) {
            Some(&at) => out[at].copies.push(entry.at.location.clone()),
            None => {
                seen.insert(key, out.len());
                out.push(entry);
            }
        }
    }
    out
}

impl<'a> Entry<'a> {
    fn at_each(&self) -> Vec<Located<'a>> {
        std::iter::once(self.at.clone())
            .chain(self.copies.iter().map(|location| Located {
                value: self.at.value,
                location: location.clone(),
            }))
            .collect()
    }
}

fn merged_column(lists: &[&Vec<Value>]) -> Vec<Value> {
    let longest = lists.iter().map(|list| list.len()).max().unwrap_or(0);
    let mut out: Vec<Value> = Vec::new();
    for at in 0..longest {
        let mut column: Vec<Value> = Vec::new();
        for list in lists {
            if let Some(found) = list.get(at)
                && !column.contains(found)
            {
                column.push(found.clone());
            }
        }
        out.extend(column);
    }
    out
}

const MERGED_KEYS: [&str; 5] = [
    "locations",
    "inputs",
    "items",
    "failed_items",
    "failed_assertions",
];

fn merged_value(values: &[&Value]) -> Value {
    match values[0] {
        Value::Object(map) => {
            let mut out: Map<String, Value> = map
                .iter()
                .filter(|(key, _)| !MERGED_KEYS.contains(&key.as_str()))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect();
            for key in MERGED_KEYS {
                let Some(own) = map.get(key) else {
                    continue;
                };
                let found: Vec<&Vec<Value>> = values
                    .iter()
                    .filter_map(|value| value.get(key).and_then(Value::as_array))
                    .collect();
                if found.len() != values.len() {
                    out.insert(key.to_string(), own.clone());
                    continue;
                }
                let merged = if key == "locations" {
                    merged_column(&found)
                } else {
                    merged_list(&found)
                };
                out.insert(key.to_string(), Value::Array(merged));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn merged_list(lists: &[&Vec<Value>]) -> Vec<Value> {
    (0..lists[0].len())
        .map(|at| {
            let column: Vec<&Value> = lists.iter().filter_map(|list| list.get(at)).collect();
            merged_value(&column)
        })
        .collect()
}

fn merged_rows(mut row: Row, others: &[&Row]) -> Row {
    let rows: Vec<&Row> = std::iter::once(&row)
        .chain(others.iter().copied())
        .collect();
    let inputs: Vec<&Vec<Value>> = rows.iter().map(|row| &row.inputs).collect();
    let merged_inputs = merged_list(&inputs);
    let failed: Vec<&Value> = rows
        .iter()
        .filter_map(|row| row.failed_items.as_ref())
        .collect();
    let merged_failed = (failed.len() == rows.len() && !failed.is_empty()).then(|| {
        let lists: Vec<&Vec<Value>> = failed.iter().filter_map(|v| v.as_array()).collect();
        Value::Array(merged_list(&lists))
    });
    row.inputs = merged_inputs;
    if merged_failed.is_some() {
        row.failed_items = merged_failed;
    }
    row
}

fn merge_runs(first: Vec<Row>, rest: &[&Vec<Row>]) -> Vec<Row> {
    first
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            let others: Vec<&Row> = rest.iter().filter_map(|run| run.get(i)).collect();
            merged_rows(row, &others)
        })
        .collect()
}

fn merged_evaluations(runs: Vec<Vec<Evaluation>>) -> Vec<Evaluation> {
    let mut runs = runs.into_iter();
    let Some(first) = runs.next() else {
        return Vec::new();
    };
    let rest: Vec<Vec<Evaluation>> = runs.collect();
    first
        .into_iter()
        .enumerate()
        .map(|(at, evaluation)| {
            let others: Vec<&Evaluation> = rest.iter().filter_map(|run| run.get(at)).collect();
            let merge = |pick: &dyn Fn(&Evaluation) -> &Vec<Row>, mine: Vec<Row>| -> Vec<Row> {
                let rest: Vec<&Vec<Row>> = others.iter().map(|e| pick(e)).collect();
                merge_runs(mine, &rest)
            };
            Evaluation {
                total: evaluation.total,
                matching: evaluation.matching,
                min_subjects: merge(&|e| &e.min_subjects, evaluation.min_subjects),
                unique_ids: merge(&|e| &e.unique_ids, evaluation.unique_ids),
                unique_ancestor_ids: merge(
                    &|e| &e.unique_ancestor_ids,
                    evaluation.unique_ancestor_ids,
                ),
                applies: merge(&|e| &e.applies, evaluation.applies),
                subject_rows: evaluation
                    .subject_rows
                    .into_iter()
                    .enumerate()
                    .map(|(g, group)| {
                        let rest: Vec<&Vec<Row>> = others
                            .iter()
                            .filter_map(|e| e.subject_rows.get(g))
                            .collect();
                        merge_runs(group, &rest)
                    })
                    .collect(),
            }
        })
        .collect()
}

struct Broken {
    msg: String,
    rank: u8,
    listed: bool,
    order: Vec<walk::Seg>,
    path: String,
    cause: Cause,
    value: Value,
    location: Option<String>,
    clause: Option<String>,
    clauses: Vec<String>,
}

impl Broken {
    fn listed(msg: String, cause: Cause, value: Value, location: Option<String>) -> Broken {
        Broken {
            msg,
            rank: 0,
            listed: true,
            order: Vec::new(),
            path: String::new(),
            cause,
            value,
            location,
            clause: None,
            clauses: Vec::new(),
        }
    }

    fn to_json(&self) -> Value {
        let locations: Vec<String> = self.location.iter().cloned().collect();
        let mut out = json!({
            "path": self.path,
            "item": self.path,
            "cause": self.cause.name(),
            "value": self.value,
            "locations": locations,
            "ergo/text": self.clause.clone().unwrap_or_else(|| self.msg.clone()),
        });
        if self.clause.is_some() {
            out["ergo/outcome"] = json!("usable");
        }
        out
    }

    fn said_clauses(&self) -> Vec<String> {
        if self.clauses.is_empty() {
            vec![self.msg.clone()]
        } else {
            self.clauses.clone()
        }
    }
}

fn read_input(name: String, read: &path::Read, key: bool) -> Value {
    let outcome = match read.outcome {
        Outcome::Found if key && !read.value.is_some_and(Value::is_string) => "unusable",
        Outcome::Found => "usable",
        Outcome::Absent => "absent",
        Outcome::Null => "null",
        Outcome::Unusable => "unusable",
        Outcome::NotAnObject => "not_an_object",
    };
    json!({
        "name": name,
        "value": read.value.cloned().unwrap_or(Value::Null),
        "locations": read.location.iter().map(Location::render).collect::<Vec<_>>(),
        "outcome": outcome,
    })
}

fn from_reads(env: &Env, source: &Source, anc: &[Anc]) -> Vec<Value> {
    let (Source::Root { path, every, .. } | Source::Child { path, every, .. }) = source;
    let subject = match (source, anc.last()) {
        (Source::Child { .. }, Some(parent)) => parent.at.clone(),
        _ => input_root(env),
    };
    let ctx = context(env, subject, anc);
    let keys: Vec<Value> = path::step_refs(path)
        .iter()
        .filter_map(|key| {
            let read = path::read(key, &ctx);
            let fine = read.outcome == Outcome::Found && read.value.is_some_and(Value::is_string);
            (!fine).then(|| read_input(crate::name::name(key), &read, true))
        })
        .collect();
    if !keys.is_empty() || *every {
        return keys;
    }
    let read = path::read(path, &ctx);
    let name = crate::name::name(path);
    let name = match source {
        Source::Root { .. } => name.strip_prefix("$input.").unwrap_or(&name).to_string(),
        Source::Child { .. } => name,
    };
    match read.outcome {
        Outcome::Found => Vec::new(),
        _ => vec![read_input(name, &read, false)],
    }
}

fn last_index(path: &str) -> Option<(String, u64, String)> {
    let open = path.rfind('[')?;
    let close = open + path[open..].find(']')?;
    let at = path[open + 1..close].parse::<u64>().ok()?;
    let rest = path[close + 1..].trim_start_matches('.').to_string();
    Some((path[..open].to_string(), at, rest))
}

fn item_pointer(location: &str, at: u64, rest: &str) -> Option<String> {
    let tokens: Vec<&str> = location.split('/').collect();
    let fields: Vec<&str> = rest.split('.').filter(|f| !f.is_empty()).collect();
    let wanted = at.to_string();
    (0..tokens.len())
        .rev()
        .find(|k| {
            tokens[*k] == wanted
                && tokens[k + 1..].len() <= fields.len()
                && tokens[k + 1..].iter().zip(&fields).all(|(a, b)| a == b)
        })
        .map(|k| tokens[..=k].join("/"))
}

/// Turns the failed items of a failed `$min_subjects` row into its
/// `failures`, and puts the read of a list its `from` line can't walk on the
/// row's inputs too. A passed row gets neither.
pub fn min_failures(row: &mut Row, input: &Value) {
    if row.check != "$min_subjects" {
        return;
    }
    let failed = row.failed_items.take();
    if row.passed() {
        return;
    }
    let Some(Value::Array(failed)) = failed else {
        return;
    };
    let records: Vec<Value> = failed
        .into_iter()
        .map(|mut record| {
            let path = record
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if path.starts_with("item ") {
                if record.get("ergo/item").is_none() {
                    record["ergo/item"] = json!({
                        "value": record.get("value").cloned().unwrap_or(Value::Null),
                        "locations": record.get("locations").cloned().unwrap_or(json!([])),
                    });
                }
                return record;
            }
            if let Some((list, at, rest)) = last_index(&path) {
                record["item"] = json!(format!("item {} of {list}", at + 1));
                let location = record
                    .get("locations")
                    .and_then(|l| l.get(0))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                if let Some(pointer) = item_pointer(&location, at, &rest) {
                    record["ergo/item"] = json!({
                        "value": input.pointer(&pointer).cloned().unwrap_or(Value::Null),
                        "locations": [pointer],
                    });
                }
            }
            record
        })
        .collect();
    let walked = parts::walk_entries(&records, &parts::record_clauses(&records));
    let failures = parts::nest(walked.entries, input);
    for entry in &failures {
        if let Failure::List(part) = entry {
            for read in &part.inputs {
                let name = read.get("name");
                if !row.inputs.iter().any(|i| i.get("name") == name) {
                    row.inputs.push(read.clone());
                }
            }
        }
    }
    row.failures = Some(parts::to_json(&failures));
}

fn clauses_once<'b>(broken: impl Iterator<Item = &'b Broken>) -> Vec<String> {
    let mut said: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for each in broken {
        let fresh: Vec<String> = each
            .said_clauses()
            .into_iter()
            .filter(|clause| !said.contains(clause))
            .collect();
        if fresh.is_empty() {
            continue;
        }
        said.extend(fresh.iter().cloned());
        out.push(fresh.join(", "));
    }
    out
}

enum Read<'a> {
    Entries {
        entries: Vec<Entry<'a>>,
        broken: Vec<Broken>,
    },
    Failed(Cause),
}

fn context<'a>(env: &Env<'a>, subject: Located<'a>, anc: &[Anc<'a>]) -> Ctx<'a> {
    Ctx {
        label: None,
        item_by_item: true,
        subject,
        input: env.input,
        params: env.params,
        aliases: anc.iter().map(|a| (a.name.clone(), a.at.clone())).collect(),
    }
}

fn input_root<'a>(env: &Env<'a>) -> Located<'a> {
    Located {
        value: env.input,
        location: Location::input_root(),
    }
}

fn in_map(anc: &[Anc]) -> Option<Map<String, Value>> {
    if anc.is_empty() {
        None
    } else {
        Some(anc.iter().map(|a| (a.name.clone(), a.id.clone())).collect())
    }
}

fn with_in(mut row: Row, anc: &[Anc]) -> Row {
    row.subject_in = in_map(anc);
    row
}

fn plain_entries<'a>(read: &path::Read<'a>, scalar_ok: bool) -> Result<Vec<Entry<'a>>, Cause> {
    let (Some(value), Some(location)) = (read.value, read.location.clone()) else {
        return Err(Cause::Unusable);
    };
    match value {
        Value::Array(items) => Ok(items
            .iter()
            .enumerate()
            .map(|(at, item)| Entry {
                at: Located {
                    value: item,
                    location: location.index(at as u64),
                },
                key: None,
                copies: Vec::new(),
            })
            .collect()),
        Value::Object(_) => Ok(vec![Entry {
            at: Located { value, location },
            key: None,
            copies: Vec::new(),
        }]),
        Value::String(_) | Value::Number(_) | Value::Bool(_) if scalar_ok => Ok(vec![Entry {
            at: Located { value, location },
            key: None,
            copies: Vec::new(),
        }]),
        _ => Err(Cause::Unusable),
    }
}

fn each_of_entries<'a>(
    env: &Env<'a>,
    empty: &'a Value,
    source: &Source,
    path: &Path,
    each_of: &Path,
    anc: &[Anc<'a>],
) -> Read<'a> {
    if each_of.start == Start::Params && !env.unreadable.is_empty() {
        return Read::Failed(Cause::Unusable);
    }
    let ctx = context(env, input_root(env), anc);
    let object = read_from(path, &ctx);
    let keys = read_from(each_of, &ctx);
    if keys.outcome != Outcome::Found {
        return Read::Failed(keys.outcome.cause().unwrap_or(Cause::Unusable));
    }
    let Some(Value::Array(listed)) = keys.value else {
        return Read::Failed(Cause::Unusable);
    };
    let mut names: Vec<&str> = Vec::new();
    for key in listed {
        match key {
            Value::String(text) => names.push(text),
            _ => return Read::Failed(Cause::Unusable),
        }
    }
    names.sort();
    names.dedup();
    let alias_is_not_an_object = path.steps.is_empty()
        && matches!(path.start, Start::Alias(_))
        && object.value.is_some_and(|value| !value.is_object());
    if object.outcome == Outcome::NotAnObject || alias_is_not_an_object {
        return Read::Failed(Cause::NotAnObject);
    }
    let met = keyed_met(env, path, source, anc);
    let unread = match (object.outcome, object.value) {
        _ if met.is_some() => Some(Cause::Unusable),
        (Outcome::Found, Some(Value::Object(_))) => None,
        (Outcome::Found, _) => Some(Cause::Unusable),
        (other, _) => Some(other.cause().unwrap_or(Cause::Unusable)),
    };
    let target = object.value;
    let Some(location) = object.location else {
        return Read::Failed(unread.unwrap_or(Cause::Unusable));
    };
    let entries = names
        .into_iter()
        .map(|key| {
            let found = match target {
                Some(Value::Object(map)) => map.get(key),
                _ => None,
            };
            let at = match found {
                Some(value) => Located {
                    value,
                    location: location.key(key),
                },
                None => Located {
                    value: empty,
                    location: location.clone(),
                },
            };
            Entry {
                at,
                key: Some(key.to_string()),
                copies: Vec::new(),
            }
        })
        .collect();
    let shown_name = from_name(path, source, anc, &ctx, true);
    let broken = unread
        .map(|cause| {
            let msg = if let Some(said) = &met {
                said.clone()
            } else if matches!(object.value, Some(Value::Array(_))) {
                String::new()
            } else {
                target_message(env, empty, source, anc, cause).unwrap_or_else(|| {
                    ops::message::stated(
                        &shown_name,
                        cause,
                        object.value.unwrap_or(&Value::Null),
                        "a list or an object",
                    )
                })
            };
            Broken::listed(msg, cause, Value::Null, Some(location.render()))
        })
        .into_iter()
        .collect();
    Read::Entries { entries, broken }
}

fn broken_from(failure: &walk::Failure) -> Broken {
    let head = failure
        .msg
        .strip_suffix("which isn't a list or an object")
        .or_else(|| failure.msg.strip_suffix("which isn't a list"));
    let msg = match head {
        Some(head) if failure.value.is_object() => format!("{head}which isn't a list"),
        Some(head) => format!("{head}which isn't a list or an object"),
        None => failure.msg.clone(),
    };
    Broken {
        order: failure.order.clone(),
        path: failure.path.clone(),
        ..Broken::listed(
            msg,
            failure.cause,
            failure.value.clone(),
            failure.location.as_ref().map(Location::render),
        )
    }
}

fn steps_name(segs: &[walk::Seg]) -> String {
    crate::name::name(&Path {
        start: Start::Subject,
        steps: segs.iter().map(walk::Seg::to_step).collect(),
    })
}

fn start_name(segs: &[walk::Seg], root: &str, child: bool) -> String {
    match segs.first() {
        None => root.to_string(),
        Some(walk::Seg::Index(_)) => crate::name::name(&Path {
            start: if child {
                Start::Alias(root.to_string())
            } else {
                Start::Input
            },
            steps: segs.iter().map(walk::Seg::to_step).collect(),
        }),
        Some(_) => steps_name(segs),
    }
}

fn plain_item_name(segs: &[walk::Seg]) -> String {
    let indexes: Vec<usize> = segs
        .iter()
        .enumerate()
        .filter(|(_, seg)| matches!(seg, walk::Seg::Index(_)))
        .map(|(at, _)| at)
        .collect();
    let Some(first) = indexes.first() else {
        return steps_name(segs);
    };
    let mut parts = vec![steps_name(&segs[..=*first])];
    for pair in indexes.windows(2) {
        let walk::Seg::Index(at) = &segs[pair[1]] else {
            continue;
        };
        let between = &segs[pair[0] + 1..pair[1]];
        parts.push(format!(
            "item {} of {}",
            at + 1,
            if between.is_empty() {
                "it".to_string()
            } else {
                steps_name(between)
            }
        ));
    }
    let tail = &segs[indexes[indexes.len() - 1] + 1..];
    if !tail.is_empty() {
        parts.push(steps_name(tail));
    }
    parts.join(": ")
}

fn from_item_name(segs: &[walk::Seg], root: &str, child: bool) -> String {
    match segs.first() {
        None => root.to_string(),
        Some(walk::Seg::Index(_)) if segs.len() == 1 => start_name(segs, root, child),
        Some(walk::Seg::Index(_)) => format!(
            "{}: {}",
            start_name(&segs[..1], root, child),
            plain_item_name(&segs[1..])
        ),
        Some(_) => plain_item_name(segs),
    }
}

fn type_word(value: &Value) -> &'static str {
    match value {
        Value::Object(_) => "an object",
        Value::Array(_) => "a list",
        Value::String(_) => "text",
        Value::Number(_) => "a number",
        _ => "true or false",
    }
}

struct Note {
    items: Vec<(Vec<walk::Seg>, Value, Location, String)>,
}

impl Note {
    fn brokens(self, root: &str, child: bool) -> Vec<Broken> {
        let clauses: Vec<String> = self.items.iter().map(|item| item.3.clone()).collect();
        let mut out: Vec<Broken> = self
            .items
            .into_iter()
            .map(|(segs, value, at, clause)| Broken {
                rank: 1,
                path: start_name(&segs, root, child),
                order: segs,
                clause: Some(clause),
                ..Broken::listed(String::new(), Cause::Unusable, value, Some(at.render()))
            })
            .collect();
        out.push(Broken {
            clauses: clauses.clone(),
            ..note_broken(clauses.join(", "))
        });
        out
    }
}

fn types_note<'v>(
    values: impl Iterator<Item = (Vec<walk::Seg>, &'v Value, Location)>,
    root: &str,
    child: bool,
    plain: bool,
) -> Option<Note> {
    let mut seen: Vec<&'static str> = Vec::new();
    let mut items = Vec::new();
    for (segs, value, at) in values {
        if value.is_null() {
            continue;
        }
        let word = type_word(value);
        if !seen.contains(&word) {
            seen.push(word);
            let name = if plain {
                start_name(&segs, root, child)
            } else {
                from_item_name(&segs, root, child)
            };
            items.push((segs, value.clone(), at, format!("{name} is {word}")));
        }
    }
    (items.len() > 1).then_some(Note { items })
}

fn root_name(child: bool, anc: &[Anc]) -> String {
    if child {
        from_root(anc)
    } else {
        "$input".to_string()
    }
}

fn resolved_segs(steps: &[Step], ctx: &Ctx) -> Option<Vec<walk::Seg>> {
    steps
        .iter()
        .map(|step| match path::resolve(step, ctx) {
            Ok(path::Resolved::Key(key)) => Some(walk::Seg::Key(key)),
            Ok(path::Resolved::Index(at)) => Some(walk::Seg::Index(at)),
            Err(_) => None,
        })
        .collect()
}

fn flat_path(path: &Path) -> Path {
    match &path.start {
        Start::Part(part) => Path {
            start: part.base.clone(),
            steps: part
                .steps
                .iter()
                .chain(path.steps.iter())
                .cloned()
                .collect(),
        },
        _ => path.clone(),
    }
}

fn found_list(path: &Path, j: usize, ctx: &Ctx) -> bool {
    let prefix = Path {
        start: path.start.clone(),
        steps: path.steps[..j].to_vec(),
    };
    let read = read_from(&prefix, ctx);
    read.outcome == Outcome::Found && matches!(read.value, Some(Value::Array(_)))
}

fn named_steps(steps: &[Step]) -> usize {
    steps
        .iter()
        .filter(|step| !matches!(step, Step::Index(_)))
        .count()
}

fn keyed_message(env: &Env, source: &Source, anc: &[Anc]) -> Option<String> {
    if !source.is_keyed() {
        return None;
    }
    let (Source::Root { path, .. } | Source::Child { path, .. }) = source;
    keyed_met(env, path, source, anc)
}

fn plain_met(env: &Env, source: &Source, anc: &[Anc]) -> Option<(usize, String)> {
    let (path, names, every_text, child) = match source {
        Source::Root {
            path,
            every: false,
            each_of: None,
            names,
            every_text,
            ..
        } => (path, *names, every_text, false),
        Source::Child {
            path,
            every: false,
            each_of: None,
            names,
            every_text,
            ..
        } => (path, *names, every_text, true),
        _ => return None,
    };
    if names < 2 {
        return None;
    }
    let path = &flat_path(path);
    let named_start = child || names > named_steps(&path.steps);
    let ctx = context(env, input_root(env), anc);
    let n = path.steps.len();
    let at = (0..=n).find(|&j| {
        let point = j == n || (!matches!(path.steps[j], Step::Index(_)) && (j > 0 || named_start));
        point && found_list(path, j, &ctx)
    })?;
    let root = root_name(child, anc);
    let segs = resolved_segs(&path.steps[..at], &ctx)?;
    let name = start_name(&segs, &root, child);
    Some((
        at,
        format!("{name} is a list: write {every_text} to read each item"),
    ))
}

fn keyed_met(env: &Env, path: &Path, source: &Source, anc: &[Anc]) -> Option<String> {
    let names = match source {
        Source::Root { names, .. } | Source::Child { names, .. } => *names,
    };
    let path = &flat_path(path);
    let child = matches!(path.start, Start::Alias(_));
    let named_start = child || names > named_steps(&path.steps);
    let ctx = context(env, input_root(env), anc);
    let n = path.steps.len();
    let at = (0..=n).find(|&j| {
        let point = if j == 0 {
            named_start && !matches!(path.steps.first(), Some(Step::Index(_)))
        } else {
            j == n || !matches!(path.steps[j], Step::Index(_))
        };
        point && found_list(path, j, &ctx)
    })?;
    let segs = resolved_segs(&path.steps[..at], &ctx)?;
    let name = start_name(&segs, &root_name(child, anc), child);
    Some(format!(
        "{name} is a list, but named by each of reads the keys of one object: make each item a subject and read the keys in it"
    ))
}

fn plain_types(read: &path::Read, path: &Path, ctx: &Ctx, anc: &[Anc]) -> Vec<Broken> {
    let (Some(Value::Array(items)), Some(location)) = (read.value, read.location.as_ref()) else {
        return Vec::new();
    };
    let path = &flat_path(path);
    let child = matches!(path.start, Start::Alias(_));
    let Some(segs) = resolved_segs(&path.steps, ctx) else {
        return Vec::new();
    };
    let root = root_name(child, anc);
    types_note(
        items.iter().enumerate().map(|(at, item)| {
            let mut here = segs.clone();
            here.push(walk::Seg::Index(at as u64));
            (here, item, location.index(at as u64))
        }),
        &root,
        child,
        true,
    )
    .map(|note| note.brokens(&root, child))
    .unwrap_or_default()
}

#[derive(Clone)]
enum Fv<'a> {
    Val(&'a Value),
    Absent,
    Unusable,
}

#[derive(Clone)]
struct Why {
    segs: Vec<walk::Seg>,
    value: Value,
    kind: &'static str,
}

#[derive(Clone)]
struct Fe<'a> {
    segs: Vec<walk::Seg>,
    item: usize,
    v: Fv<'a>,
    listed: bool,
    at: Location,
    why: Option<Why>,
}

fn fv_gone(v: &Fv) -> bool {
    matches!(v, Fv::Absent | Fv::Unusable | Fv::Val(Value::Null))
}

fn fv_list(v: &Fv) -> bool {
    matches!(v, Fv::Val(Value::Array(_)))
}

fn fv_cause(v: &Fv) -> Cause {
    match v {
        Fv::Absent => Cause::Absent,
        Fv::Val(Value::Null) => Cause::Null,
        _ => Cause::Unusable,
    }
}

fn fv_shown(v: &Fv) -> Value {
    match v {
        Fv::Val(value) => (*value).clone(),
        _ => Value::Null,
    }
}

fn fl_read<'a>(e: &Fe<'a>, seg: &walk::Seg) -> Fe<'a> {
    let mut segs = e.segs.clone();
    segs.push(seg.clone());
    let (v, at) = match (&e.v, seg) {
        (Fv::Val(Value::Object(map)), walk::Seg::Key(key)) => match map.get(key) {
            Some(found) => (Fv::Val(found), e.at.key(key)),
            None => (Fv::Absent, e.at.clone()),
        },
        (Fv::Val(Value::Array(items)), walk::Seg::Index(index)) => {
            match usize::try_from(*index).ok().and_then(|i| items.get(i)) {
                Some(found) => (Fv::Val(found), e.at.index(*index)),
                None => (Fv::Absent, e.at.clone()),
            }
        }
        (Fv::Absent | Fv::Val(Value::Null), _) => (Fv::Absent, e.at.clone()),
        _ => (Fv::Unusable, e.at.clone()),
    };
    let why = match (&e.v, seg) {
        (Fv::Unusable, _) => e.why.clone(),
        (Fv::Val(value), walk::Seg::Key(_)) if !value.is_object() && !value.is_null() => {
            Some(Why {
                segs: e.segs.clone(),
                value: (*value).clone(),
                kind: "an object",
            })
        }
        (Fv::Val(value), walk::Seg::Index(_)) if !value.is_array() && !value.is_null() => {
            Some(Why {
                segs: e.segs.clone(),
                value: (*value).clone(),
                kind: "a list",
            })
        }
        _ => None,
    };
    Fe {
        segs,
        item: e.item,
        v,
        listed: false,
        at,
        why,
    }
}

fn mixed_note(list: &Fe, other: &Fe, root: &str, child: bool) -> Note {
    let first = from_item_name(&list.segs, root, child);
    let second = from_item_name(&other.segs, root, child);
    let shown = fv_shown(&other.v);
    Note {
        items: vec![
            (
                list.segs.clone(),
                fv_shown(&list.v),
                list.at.clone(),
                format!("{first} is a list"),
            ),
            (
                other.segs.clone(),
                shown.clone(),
                other.at.clone(),
                format!("{second} is {}", type_word(&shown)),
            ),
        ],
    }
}

fn fl_broken(e: &Fe, cause: Cause, root: &str, child: bool) -> Broken {
    let shown = fv_shown(&e.v);
    let kind = if shown.is_object() {
        "a list"
    } else {
        "a list or an object"
    };
    let msg = match &e.why {
        Some(why) => ops::message::isnt(
            &from_item_name(&why.segs, root, child),
            &why.value,
            why.kind,
        ),
        None => ops::message::stated(&from_item_name(&e.segs, root, child), cause, &shown, kind),
    };
    Broken {
        order: e.segs.clone(),
        path: start_name(&e.segs, root, child),
        ..Broken::listed(msg, cause, shown, Some(e.at.render()))
    }
}

fn note_broken(msg: String) -> Broken {
    Broken {
        rank: 1,
        listed: false,
        ..Broken::listed(msg, Cause::Unusable, Value::Null, None)
    }
}

fn fl_walk<'a>(
    base: &Located<'a>,
    segs: &[walk::Seg],
    root: &str,
    child: bool,
) -> Option<(Vec<Entry<'a>>, Vec<Broken>)> {
    let n = segs.len();
    let mut entries = vec![Fe {
        segs: Vec::new(),
        item: 0,
        v: Fv::Val(base.value),
        listed: false,
        at: base.location.clone(),
        why: None,
    }];
    let mut broken: Vec<Broken> = Vec::new();
    let mut notes: Vec<Note> = Vec::new();
    let mut any = false;
    for i in 0..=n {
        let seg = segs.get(i);
        let reads = !matches!(seg, Some(walk::Seg::Index(_)));
        let lists = reads && entries.iter().any(|e| fv_list(&e.v));
        any |= lists;
        if lists
            && let (Some(first), Some(other)) = (
                entries.iter().find(|e| fv_list(&e.v)),
                entries.iter().find(|e| !fv_list(&e.v) && !fv_gone(&e.v)),
            )
        {
            notes.push(mixed_note(first, other, root, child));
        }
        let mut expanded = Vec::new();
        for e in entries {
            if lists && let Fv::Val(Value::Array(items)) = e.v {
                for (j, item) in items.iter().enumerate() {
                    let mut here = e.segs.clone();
                    here.push(walk::Seg::Index(j as u64));
                    let at = here.len();
                    expanded.push(Fe {
                        segs: here,
                        item: at,
                        v: Fv::Val(item),
                        listed: true,
                        at: e.at.index(j as u64),
                        why: None,
                    });
                }
            } else if lists && fv_gone(&e.v) {
                broken.push(fl_broken(&e, fv_cause(&e.v), root, child));
            } else {
                expanded.push(e);
            }
        }
        let Some(seg) = seg else {
            entries = expanded;
            break;
        };
        let mut next = Vec::new();
        for x in expanded {
            let item_read = matches!(seg, walk::Seg::Key(_))
                && x.listed
                && matches!(x.v, Fv::Val(v) if !v.is_object() && !v.is_null());
            if item_read {
                let cause = if fv_list(&x.v) {
                    Cause::NotAnObject
                } else {
                    Cause::Unusable
                };
                let mut said = x.clone();
                said.why = Some(Why {
                    segs: x.segs.clone(),
                    value: fv_shown(&x.v),
                    kind: "an object",
                });
                broken.push(fl_broken(&said, cause, root, child));
            } else {
                next.push(fl_read(&x, seg));
            }
        }
        entries = next;
    }
    if !any {
        return None;
    }
    let mut kept: Vec<Fe<'a>> = Vec::new();
    for e in entries {
        match e.v {
            Fv::Val(value) if !value.is_null() || e.listed => kept.push(e),
            _ => broken.push(fl_broken(&e, fv_cause(&e.v), root, child)),
        }
    }
    if let Some(note) = types_note(
        kept.iter().filter_map(|e| match e.v {
            Fv::Val(value) => Some((e.segs.clone(), value, e.at.clone())),
            _ => None,
        }),
        root,
        child,
        false,
    ) {
        notes.push(note);
    }
    for note in notes {
        broken.extend(note.brokens(root, child));
    }
    broken.sort_by(|a, b| a.order.cmp(&b.order));
    broken.dedup_by(|a, b| {
        a.listed
            && b.listed
            && a.msg.is_empty()
            && a.order == b.order
            && a.cause == b.cause
            && a.value == b.value
            && a.location == b.location
    });
    let entries = kept
        .into_iter()
        .filter_map(|e| match e.v {
            Fv::Val(value) => Some(Entry {
                at: Located {
                    value,
                    location: e.at,
                },
                key: None,
                copies: Vec::new(),
            }),
            _ => None,
        })
        .collect();
    Some((entries, broken))
}

fn every_entries<'a>(
    env: &Env<'a>,
    empty: &'a Value,
    path: &Path,
    anc: &[Anc<'a>],
    source: &Source,
) -> Read<'a> {
    let child = matches!(source, Source::Child { .. });
    let base = if child {
        let Some(parent) = anc.last() else {
            return Read::Failed(Cause::Unusable);
        };
        if std::ptr::eq(parent.at.value, empty) {
            return Read::Failed(Cause::Absent);
        }
        if !matches!(parent.at.value, Value::Object(_) | Value::Array(_)) {
            return Read::Failed(match (flat_path(path).steps.first(), parent.at.value) {
                (Some(Step::Index(_)), Value::Null) => Cause::Absent,
                (Some(Step::Index(_)), _) => Cause::Unusable,
                _ => Cause::NotAnObject,
            });
        }
        parent.at.clone()
    } else {
        input_root(env)
    };
    let path = &flat_path(path);
    let ctx = context(env, input_root(env), anc);
    let Some(segs) = resolved_segs(&path.steps, &ctx) else {
        return Read::Failed(Cause::Unusable);
    };
    let root = root_name(child, anc);
    match fl_walk(&base, &segs, &root, child) {
        Some((entries, broken)) => Read::Entries { entries, broken },
        None => match walk_from(env, path, anc, base) {
            Read::Entries {
                entries,
                mut broken,
            } if child => {
                for each in &mut broken {
                    each.path = start_name(&each.order, &root, true);
                }
                Read::Entries { entries, broken }
            }
            other => other,
        },
    }
}

fn walk_from<'a>(env: &Env<'a>, path: &Path, anc: &[Anc<'a>], base: Located<'a>) -> Read<'a> {
    let ctx = context(env, base.clone(), anc);
    let from = Path {
        start: Start::Subject,
        steps: path.steps.clone(),
    };
    let walked = walk::walk(
        &from,
        &ctx,
        walk::Options {
            if_any: true,
            empty_adds_nothing: false,
        },
    );
    if let Some(outcome) = walked.unreadable {
        let cause = match outcome.cause() {
            Some(Cause::NotAnObject) | None => Cause::Unusable,
            Some(cause) => cause,
        };
        return Read::Entries {
            entries: Vec::new(),
            broken: vec![Broken::listed(
                String::new(),
                cause,
                match cause {
                    Cause::Unusable => base.value.clone(),
                    _ => Value::Null,
                },
                Some(base.location.render()),
            )],
        };
    }
    let last = walked.walked_last();
    let mut broken: Vec<Broken> = walked.failures.iter().map(broken_from).collect();
    let mut entries = Vec::new();
    for item in &walked.items {
        match item.end {
            Some(value) if last || value.is_object() => entries.push(Entry {
                at: Located {
                    value,
                    location: item.end_location.clone(),
                },
                key: None,
                copies: Vec::new(),
            }),
            _ => {
                let miss = if item.miss == Cause::NotAnObject {
                    let null = env
                        .input
                        .pointer(&item.end_location.render())
                        .is_some_and(Value::is_null);
                    if null { Cause::Absent } else { Cause::Unusable }
                } else {
                    item.miss
                };
                broken.push(Broken {
                    order: item.end_segs.clone(),
                    path: walked.name_of(&item.end_segs, false),
                    ..Broken::listed(
                        ops::message::stated(
                            &walked.item_name(&item.end_segs),
                            miss,
                            &item.shown(),
                            "a list or an object",
                        ),
                        item.miss,
                        item.shown(),
                        Some(item.end_location.render()),
                    )
                });
            }
        }
    }
    for each in &mut broken {
        if each.cause == Cause::NotAnObject {
            let null = each
                .location
                .as_deref()
                .and_then(|at| env.input.pointer(at))
                .is_some_and(Value::is_null);
            each.cause = if null { Cause::Absent } else { Cause::Unusable };
        }
    }
    if anc.is_empty() {
        for each in &mut broken {
            match each.order.first() {
                Some(walk::Seg::Index(_)) => {
                    each.path = crate::name::name(&Path {
                        start: Start::Input,
                        steps: each.order.iter().map(walk::Seg::to_step).collect(),
                    });
                }
                None => each.path = "$input".to_string(),
                _ => {}
            }
        }
    }
    let root = from_root(anc);
    for each in &mut broken {
        if let Some((number, tail)) = each
            .msg
            .strip_prefix("item ")
            .and_then(|rest| rest.split_once(" of the subject"))
            && (tail.is_empty() || tail.starts_with([':', ' ']))
        {
            each.msg = format!("item {number} of {root}{tail}");
        } else if let Some(rest) = each.msg.strip_prefix("the subject ") {
            each.msg = format!("{root} {rest}");
        }
    }
    broken.sort_by(|a, b| (a.rank, &a.order).cmp(&(b.rank, &b.order)));
    Read::Entries { entries, broken }
}

fn unread_ref_cause(env: &Env, source: &Source, anc: &[Anc]) -> Option<Cause> {
    let ctx = context(env, input_root(env), anc);
    let (path, each_of) = match source {
        Source::Root { path, each_of, .. } | Source::Child { path, each_of, .. } => {
            (path, each_of.as_ref())
        }
    };
    let first_bad_ref = path::step_refs(path).iter().find_map(|reference| {
        let step = Step::Ref(Box::new(reference.clone()));
        path::resolve(&step, &ctx)
            .err()
            .map(|outcome| outcome.cause().unwrap_or(Cause::Unusable))
    });
    if first_bad_ref.is_some() {
        return first_bad_ref;
    }
    let each_of = each_of?;
    if each_of.start == Start::Input
        && env.input.is_array()
        && matches!(
            each_of.steps.first(),
            Some(Step::Key(_) | Step::Field(_) | Step::Ref(_))
        )
    {
        return Some(Cause::NotAnObject);
    }
    let read = read_from(each_of, &ctx);
    match read.outcome {
        Outcome::Found => None,
        other => Some(other.cause().unwrap_or(Cause::Unusable)),
    }
}

fn from_base(env: &Env, source: &Source, anc: &[Anc]) -> Option<(String, Cause)> {
    let (Source::Root { path, .. } | Source::Child { path, .. }) = source;
    let ctx = context(env, input_root(env), anc);
    let (text, cause) = ops::key_base::from_base(path, &ctx)?;
    let mut text = text.strip_prefix("$input.").unwrap_or(&text).to_string();
    if let (Source::Child { .. }, Some(parent)) = (source, anc.last())
        && let Some(rest) = text.strip_prefix(&format!("{}.", parent.name))
    {
        text = rest.to_string();
    }
    Some((text, cause))
}

fn read_entries<'a>(
    env: &Env<'a>,
    empty: &'a Value,
    lowered: &Lowered,
    anc: &[Anc<'a>],
) -> Read<'a> {
    if let Some(cause) = unread_ref_cause(env, &lowered.source, anc) {
        let base = from_base(env, &lowered.source, anc).map(|(_, c)| c);
        return Read::Failed(Cause::worst([cause].into_iter().chain(base)).unwrap_or(cause));
    }
    match &lowered.source {
        Source::Root { member: true, .. } | Source::Child { member: true, .. } => {
            member::member_entries(env, empty, lowered, anc)
        }
        Source::Root {
            path,
            every: true,
            distinct,
            each_of: None,
            ..
        }
        | Source::Child {
            path,
            every: true,
            distinct,
            each_of: None,
            ..
        } => match every_entries(env, empty, path, anc, &lowered.source) {
            Read::Entries { entries, broken } if *distinct => Read::Entries {
                entries: merged_copies(entries),
                broken,
            },
            other => other,
        },
        Source::Root {
            path,
            each_of: Some(each_of),
            ..
        } => each_of_entries(env, empty, &lowered.source, path, each_of, anc),
        Source::Child {
            path,
            each_of: Some(each_of),
            ..
        } => each_of_entries(env, empty, &lowered.source, path, each_of, anc),
        Source::Root { path, .. } | Source::Child { path, .. } => {
            if matches!(&lowered.source, Source::Child { .. })
                && matches!(path.steps.first(), Some(Step::Index(_)))
                && anc
                    .last()
                    .is_some_and(|parent| std::ptr::eq(parent.at.value, empty))
            {
                return Read::Failed(Cause::Absent);
            }
            if let Some((at, _)) = plain_met(env, &lowered.source, anc) {
                let child = matches!(&lowered.source, Source::Child { .. });
                return Read::Failed(if child && at == 0 {
                    Cause::NotAnObject
                } else {
                    Cause::Unusable
                });
            }
            let ctx = context(env, input_root(env), anc);
            let read = read_from(path, &ctx);
            let scalar_ok =
                !path.steps.is_empty() || matches!(&lowered.source, Source::Child { .. });
            match read.outcome {
                Outcome::Found => match plain_entries(&read, scalar_ok) {
                    Ok(entries) => {
                        let broken = plain_types(&read, path, &ctx, anc);
                        Read::Entries { entries, broken }
                    }
                    Err(cause) => Read::Failed(cause),
                },
                other => Read::Failed(other.cause().unwrap_or(Cause::Unusable)),
            }
        }
    }
}

fn from_name(path: &Path, source: &Source, anc: &[Anc], ctx: &Ctx, resolved: bool) -> String {
    let mut name = if resolved {
        ops::message::resolved_name(path, ctx)
    } else {
        crate::name::name(path)
    };
    if let Some(bare) = name.strip_prefix("$input.") {
        name = bare.to_string();
    }
    if let (Source::Child { .. }, Some(parent)) = (source, anc.last())
        && let Some(rest) = name.strip_prefix(&format!("{}.", parent.name))
    {
        name = rest.to_string();
    }
    name = name.replace(" of $input.", " of ");
    if let (Source::Child { .. }, Some(parent)) = (source, anc.last()) {
        name = name.replace(&format!(" of {}.", parent.name), " of ");
    }
    if name.is_empty() {
        from_root(anc)
    } else {
        name
    }
}

fn from_root(anc: &[Anc]) -> String {
    anc.last()
        .map_or_else(|| "$input".to_string(), |parent| parent.name.clone())
}

fn ref_fits(value: &Value, kind: &str) -> bool {
    match kind {
        "text" => value.is_string(),
        _ => matches!(value, Value::Array(items) if items.iter().all(Value::is_string)),
    }
}

type RefState<'a> = (String, Outcome, Option<Value>, &'a str, Option<String>);

fn ref_message(env: &Env, lowered: &Lowered, anc: &[Anc], cause: Cause) -> Option<String> {
    let (Source::Root { path, each_of, .. } | Source::Child { path, each_of, .. }) =
        &lowered.source;
    let ctx = context(env, input_root(env), anc);
    let mut refs: Vec<Path> = path::step_refs(path);
    refs.sort_by_key(crate::name::name);
    refs.dedup();
    let mut listed: Vec<(Path, &str)> = refs.into_iter().map(|r| (r, "text")).collect();
    if let Some(keys) = each_of {
        listed.push((keys.clone(), "a list of text"));
    }
    let states: Vec<RefState> = listed
        .iter()
        .map(|(reference, kind)| {
            let read = read_from(reference, &ctx);
            let blocked = path::start_of(&reference.start, &ctx)
                .is_ok_and(|(start, _, _)| start.is_object())
                .then(|| ops::message::blocked_of(reference, &ctx).into_iter().next())
                .flatten();
            (
                crate::name::name(reference),
                read.outcome,
                read.value.cloned(),
                *kind,
                blocked,
            )
        })
        .collect();
    let says = |(name, outcome, value, kind, blocked): &RefState, want: Option<Cause>| match (
        *outcome, value,
    ) {
        (Outcome::Unusable, _) if want.is_none_or(|c| c == Cause::Unusable) => blocked.clone(),
        (Outcome::Absent, _) if want.is_none_or(|c| c == Cause::Absent) => {
            Some(format!("{name} is missing"))
        }
        (Outcome::Null, _) if want.is_none_or(|c| c == Cause::Null) => {
            Some(format!("{name} is null"))
        }
        (Outcome::Found, Some(value))
            if want.is_none_or(|c| c == Cause::Unusable) && !ref_fits(value, kind) =>
        {
            Some(ops::message::isnt(name, value, kind))
        }
        _ => None,
    };
    let unread_params = ctx.params.filter(|p| !p.is_object() && !p.is_null());
    if let Some(params) = unread_params
        && listed.iter().any(|(r, _)| r.start == Start::Params)
    {
        let mut said: Vec<String> = Vec::new();
        for ((reference, _), state) in listed.iter().zip(&states) {
            let (name, outcome, value, kind, _) = state;
            let text = if reference.start != Start::Params {
                says(state, None)
            } else if let (Outcome::Found, Some(found)) = (outcome, value)
                && !ref_fits(found, kind)
            {
                Some(ops::message::isnt(name, found, kind))
            } else {
                Some(
                    ops::message::params_break(reference, params, &ctx)
                        .unwrap_or_else(|| ops::message::isnt("$params", params, "an object")),
                )
            };
            if let Some(text) = text
                && !said.contains(&text)
            {
                said.push(text);
            }
        }
        return (!said.is_empty()).then(|| ops::message::joined(said));
    }
    let mut said: Vec<String> = states
        .iter()
        .filter_map(|state| says(state, Some(cause)))
        .collect();
    if said.is_empty() {
        said = states
            .iter()
            .filter_map(|state| says(state, None))
            .collect();
    }
    (!said.is_empty()).then(|| ops::message::joined(said))
}

fn target_message(
    env: &Env,
    empty: &Value,
    source: &Source,
    anc: &[Anc],
    cause: Cause,
) -> Option<String> {
    let (Source::Root { path, .. } | Source::Child { path, .. }) = source;
    let child = matches!(source, Source::Child { .. });
    let doc: &Value = if child {
        anc.last()?.at.value
    } else {
        env.input
    };
    let root = from_root(anc);
    if child {
        if std::ptr::eq(doc, empty) {
            return Some(format!("{root} is missing"));
        }
        match doc {
            Value::Null => return Some(format!("{root} is null")),
            Value::Object(_) | Value::Array(_) => {}
            _ => {
                let kind = if cause == Cause::NotAnObject {
                    "an object"
                } else {
                    "a list or an object"
                };
                return Some(ops::message::isnt(&root, doc, kind));
            }
        }
    }
    let ctx = context(env, input_root(env), anc);
    match (doc, path.steps.first()) {
        (Value::Array(items), Some(Step::Index(at)))
            if usize::try_from(*at).is_ok_and(|at| at >= items.len()) =>
        {
            return Some(format!("item {} of {root} is missing", at + 1));
        }
        (Value::Array(items), Some(Step::Key(key))) if cause == Cause::NotAnObject => {
            let said: Vec<String> = items
                .iter()
                .enumerate()
                .filter(|(_, item)| !item.is_object())
                .map(|(at, _)| {
                    format!(
                        "item {} of {root}: {}",
                        at + 1,
                        ops::message::isnt(
                            &crate::name::key_text(key),
                            &Value::Null,
                            "a list or an object"
                        )
                    )
                })
                .collect();
            if !said.is_empty() {
                return Some(ops::message::joined(said));
            }
        }
        (Value::Object(_), _) if cause == Cause::Unusable => {
            if let Some(k) = path
                .steps
                .iter()
                .position(|step| matches!(step, Step::Index(_)))
            {
                let Some(Step::Index(at)) = path.steps.get(k) else {
                    return None;
                };
                let prefix = Path {
                    start: path.start.clone(),
                    steps: path.steps[..k].to_vec(),
                };
                let read = read_from(&prefix, &ctx);
                if read.outcome == Outcome::Found && read.value.is_some_and(Value::is_object) {
                    let shown = if k == 0 {
                        root.clone()
                    } else {
                        from_name(&prefix, source, anc, &ctx, true)
                    };
                    return Some(ops::message::isnt(
                        &format!("item {} of {shown}", at + 1),
                        &Value::Null,
                        "a list or an object",
                    ));
                }
            }
        }
        _ => {}
    }
    let read = read_from(path, &ctx);
    let name = from_name(path, source, anc, &ctx, !read.step_unreadable);
    match cause {
        Cause::Absent | Cause::Null => {
            let want = if cause == Cause::Absent {
                Outcome::Absent
            } else {
                Outcome::Null
            };
            let keys = ops::message::key_states_of(path, &ctx, want).join(", and ");
            if !keys.is_empty() {
                return Some(keys);
            }
            let word = if cause == Cause::Absent {
                "missing"
            } else {
                "null"
            };
            Some(format!("{name} is {word}"))
        }
        Cause::Unusable => {
            let faults = ops::message::key_faults_of(path, &ctx);
            if !faults.is_empty() {
                return Some(faults.join(", and "));
            }
            let value = read.value?;
            let kind = match value {
                Value::Array(_) => return None,
                Value::Object(_) => "a list",
                _ => "a list or an object",
            };
            Some(ops::message::isnt(&name, value, kind))
        }
        Cause::NotAnObject => {
            let parent = anc.last()?.at.value;
            if parent.is_array() || parent.is_object() {
                return None;
            }
            Some(ops::message::isnt(&root, parent, "an object"))
        }
        _ => None,
    }
}

fn walk_message(env: &Env, empty: &Value, lowered: &Lowered, anc: &[Anc]) -> Option<String> {
    let (Source::Root { path, .. } | Source::Child { path, .. }) = &lowered.source;
    match &lowered.source {
        Source::Root { every: true, .. }
        | Source::Child { every: true, .. }
        | Source::Root {
            each_of: Some(_), ..
        }
        | Source::Child {
            each_of: Some(_), ..
        } => return None,
        _ => {}
    }
    let base = match (&lowered.source, anc.last()) {
        (Source::Child { .. }, Some(parent)) => {
            if std::ptr::eq(parent.at.value, empty)
                || !matches!(parent.at.value, Value::Object(_) | Value::Array(_))
            {
                return None;
            }
            parent.at.clone()
        }
        (Source::Child { .. }, None) => return None,
        _ => input_root(env),
    };
    let Read::Entries { broken, .. } = walk_from(env, path, anc, base) else {
        return None;
    };
    let mut said: Vec<&Broken> = broken.iter().filter(|b| !b.msg.is_empty()).collect();
    said.sort_by(|a, b| (a.rank, &a.order).cmp(&(b.rank, &b.order)));
    if said.is_empty() {
        return None;
    }
    Some(ops::message::joined(
        said.iter().map(|b| b.msg.clone()).collect(),
    ))
}

fn from_message(
    env: &Env,
    empty: &Value,
    lowered: &Lowered,
    anc: &[Anc],
    cause: Cause,
) -> Option<String> {
    ref_message(env, lowered, anc, cause)
        .or_else(|| plain_met(env, &lowered.source, anc).map(|(_, said)| said))
        .or_else(|| keyed_message(env, &lowered.source, anc))
        .or_else(|| walk_message(env, empty, lowered, anc))
        .or_else(|| target_message(env, empty, &lowered.source, anc, cause))
}

fn object_target_message(env: &Env, lowered: &Lowered, anc: &[Anc]) -> Option<String> {
    let (Source::Root { path, .. } | Source::Child { path, .. }) = &lowered.source;
    let ctx = context(env, input_root(env), anc);
    let read = read_from(path, &ctx);
    object_target_said(&lowered.source, read.outcome, read.value, || {
        from_name(path, &lowered.source, anc, &ctx, true)
    })
}

fn object_target_said(
    source: &Source,
    outcome: Outcome,
    value: Option<&Value>,
    name: impl FnOnce() -> String,
) -> Option<String> {
    if source.is_keyed() {
        return None;
    }
    match (outcome, value) {
        (Outcome::Found, Some(value @ Value::Object(_))) => {
            Some(ops::message::isnt(&name(), value, "a list"))
        }
        _ => None,
    }
}

fn order_rank(value: &Value) -> u8 {
    match value {
        Value::Null => 0,
        Value::Bool(_) => 1,
        Value::Number(_) => 2,
        Value::String(_) => 3,
        Value::Array(_) => 4,
        Value::Object(_) => 5,
    }
}

pub(crate) fn order(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Number(x), Value::Number(y)) => value::compare_numbers(x, y).unwrap_or_else(|| {
            value::is_readable(y)
                .cmp(&value::is_readable(x))
                .then_with(|| x.to_string().cmp(&y.to_string()))
        }),
        (Value::String(x), Value::String(y)) => x.cmp(y),
        (Value::Array(x), Value::Array(y)) => {
            for (p, q) in x.iter().zip(y) {
                let found = order(p, q);
                if found != Ordering::Equal {
                    return found;
                }
            }
            x.len().cmp(&y.len())
        }
        (Value::Object(x), Value::Object(y)) => {
            let mut left: Vec<(&String, &Value)> = x.iter().collect();
            let mut right: Vec<(&String, &Value)> = y.iter().collect();
            left.sort_by(|p, q| p.0.cmp(q.0));
            right.sort_by(|p, q| p.0.cmp(q.0));
            for (p, q) in left.iter().zip(&right) {
                let found = p.0.cmp(q.0).then_with(|| order(p.1, q.1));
                if found != Ordering::Equal {
                    return found;
                }
            }
            left.len().cmp(&right.len())
        }
        _ => order_rank(a).cmp(&order_rank(b)),
    }
}

pub(crate) fn merge_inputs(mut inputs: Vec<Input>) -> Vec<Input> {
    inputs.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| order(&a.value, &b.value))
            .then_with(|| {
                let left = a.part.as_ref().map(|p| (&p.name, &p.id));
                let right = b.part.as_ref().map(|p| (&p.name, &p.id));
                match (left, right) {
                    (None, None) => Ordering::Equal,
                    (None, Some(_)) => Ordering::Less,
                    (Some(_), None) => Ordering::Greater,
                    (Some(p), Some(q)) => p.0.cmp(q.0).then_with(|| order(p.1, q.1)),
                }
            })
            .then_with(|| a.locations.cmp(&b.locations))
    });
    let mut merged = Vec::new();
    for input in inputs {
        ops::push_read(&mut merged, input);
    }
    merged
}

fn merged_inputs(inputs: Vec<Input>) -> Vec<Value> {
    let mut entries: Vec<Value> = merge_inputs(inputs).iter().map(Input::to_json).collect();
    entries.dedup();
    entries
}

fn inputs_in_order(inputs: Vec<Input>) -> Vec<Value> {
    let mut kept: Vec<Value> = Vec::new();
    for input in inputs {
        let entry = input.to_json();
        ops::push_new(&mut kept, entry);
    }
    kept
}

struct Applied {
    matched: bool,
    cause: Cause,
    inputs: Vec<Value>,
    failed_assertions: Option<Value>,
    failed_items: Option<Value>,
    message: Option<String>,
    parts: Vec<(usize, Part)>,
}

fn answers_presence(filter: &Filter, verdict: &Verdict) -> bool {
    matches!(&filter.check, Check::Present(present) if !present.missing)
        && verdict.cause == Cause::Value
}

fn apply(filters: &[Filter], ctx: &Ctx, unreadable: bool) -> Applied {
    let mut failed_items = None;
    let mut rich: Vec<Value> = Vec::new();
    let mut pieces: Option<Vec<ops::clause::Clause>> = None;
    let mut said: Vec<Said> = Vec::new();
    let mut texts: Vec<Said> = Vec::new();
    let verdicts: Vec<(&Filter, Verdict)> = filters
        .iter()
        .map(|filter| {
            let (ran, mut own) = walked_roots_run(&filter.check, ctx);
            let mut verdict = ran.verdict;
            failed_items = ran.failed_items.map(Value::Array);
            rich = ran.rich;
            pieces = ran.parts;
            if unreadable {
                let keeps_own = verdict.cause.is_failure()
                    && matches!(&filter.check, Check::Walk(w) if walk::walks_nothing(w, ctx))
                    && ops::message::params_that_arent_an_object(&filter.check, ctx).is_none();
                verdict.cause = Cause::Unusable;
                failed_items = failed_items.take().map(|_| Value::Array(Vec::new()));
                if !keeps_own {
                    own = None;
                }
            }
            if verdict.passed() {
                texts.push(Vec::new());
            } else {
                let own = own.unwrap_or_else(|| {
                    if matches!(verdict.cause, Cause::Absent | Cause::Null) {
                        let mut unlabelled = ctx.clone();
                        unlabelled.label = None;
                        ops::message::said(&filter.check, &unlabelled, &verdict)
                    } else {
                        ops::message::said(&filter.check, ctx, &verdict)
                    }
                });
                let own = if said_text(&own) == ops::message::FALLBACK {
                    said_as_text(format!("{} is false", filter.text))
                } else if unreadable {
                    own
                } else {
                    ops::key_base::rewrite(
                        &filter.check,
                        ctx,
                        &mut verdict.cause,
                        &mut verdict.inputs,
                        own.clone(),
                    )
                    .unwrap_or(own)
                };
                said.push(own.clone());
                texts.push(own);
            }
            (filter, verdict)
        })
        .collect();
    let failing: Vec<Cause> = verdicts
        .iter()
        .filter(|(_, v)| !v.passed())
        .map(|(_, v)| v.cause)
        .collect();
    let matched = failing.is_empty();
    let cause = if matched {
        Cause::Satisfied
    } else if verdicts.iter().any(|(f, v)| answers_presence(f, v))
        || failing.iter().all(|c| *c == Cause::Value)
    {
        Cause::Value
    } else {
        Cause::worst(failing.iter().copied()).unwrap_or(Cause::Value)
    };
    let failed_assertions = (filters.len() > 1).then(|| {
        Value::Array(
            verdicts
                .iter()
                .filter(|(_, v)| !v.passed())
                .map(|(f, v)| json!({"assertion": f.text, "cause": v.cause.name()}))
                .collect(),
        )
    });
    let read: Vec<Input> = verdicts
        .iter()
        .flat_map(|(_, v)| v.inputs.iter().cloned())
        .collect();
    let mut once: Vec<Said> = Vec::new();
    for own in said {
        ops::push_new(&mut once, own);
    }
    let message = if matched {
        None
    } else if once.is_empty() {
        Some(format!("{} doesn't match", ctx.subject_label()))
    } else {
        Some(said_text(&once.concat()))
    };
    let checks: Vec<&Check> = filters.iter().map(|f| &f.check).collect();
    let inputs = if matched {
        merged_inputs(read)
    } else {
        outcomes(&read, true, &checks, ctx)
    };
    let failed_items = if filters.len() == 1 {
        failed_items
    } else {
        None
    };
    let parts: Vec<(usize, Part)> = if matched {
        Vec::new()
    } else if filters.len() > 1 {
        verdicts
            .iter()
            .zip(&texts)
            .enumerate()
            .filter(|(_, ((_, v), _))| !v.passed())
            .map(|(k, ((f, v), text))| {
                (
                    k,
                    sentence_part(
                        &f.check,
                        &f.text,
                        v.cause,
                        outcomes(&v.inputs, false, &[&f.check], ctx),
                        text,
                        ctx,
                        false,
                    ),
                )
            })
            .collect()
    } else {
        let (filter, verdict) = &verdicts[0];
        let text = message.clone().unwrap_or_default();
        let part = match (&filter.check, &failed_items) {
            (Check::Walk(walk), Some(Value::Array(failed))) => walk_part(
                &filter.text,
                verdict.cause,
                &inputs,
                &texts[0],
                failed,
                &rich,
                pieces.as_deref(),
                walk,
                ctx,
                false,
            ),
            (Check::Tally(tally), _) if tally.counts() && !verdict.passed() => {
                tally_part(&filter.text, verdict.cause, &inputs, &texts[0], tally, ctx)
            }
            _ => Part {
                name: filter.text.clone(),
                cause: verdict.cause,
                inputs: inputs.clone(),
                failures: Vec::new(),
                message: text,
            },
        };
        vec![(0, part)]
    };
    let mut inputs = inputs;
    let mut parts = parts;
    if !matched {
        let unfit = unfit_names(&checks, ctx);
        if !unfit.is_empty() {
            mark_unfit(&mut inputs, &unfit);
            for (_, part) in &mut parts {
                mark_unfit(&mut part.inputs, &unfit);
            }
        }
    }
    Applied {
        matched,
        message,
        cause,
        inputs,
        failed_assertions,
        failed_items,
        parts,
    }
}

fn id_of(
    lowered: &Lowered,
    entry: &Entry,
    ctx: &Ctx,
    position: Option<Vec<Value>>,
) -> (Value, Option<String>) {
    let at = Some(entry.at.location.render());
    if let Some(key) = &entry.key {
        return (json!(key), at);
    }
    match &lowered.id {
        Some(Id::Location) => return (json!(entry.at.location.render()), at),
        Some(Id::Position) => {
            let id = match position {
                Some(mut parts) if parts.len() == 1 => parts.remove(0),
                Some(parts) => Value::Array(parts),
                None => Value::Null,
            };
            return (id, at);
        }
        Some(Id::Value) => {
            let id = match entry.at.value {
                Value::String(_) | Value::Number(_) | Value::Bool(_) => entry.at.value.clone(),
                _ => Value::Null,
            };
            return (id, at);
        }
        _ => {}
    }
    match &lowered.id {
        None | Some(Id::Location | Id::Position | Id::Value) => (Value::Null, at),
        Some(Id::Path(_)) if !entry.at.value.is_object() => (Value::Null, at),
        Some(Id::Path(steps)) => {
            let read = read_from(
                &Path {
                    start: Start::Subject,
                    steps: steps.clone(),
                },
                ctx,
            );
            let location = read.location.as_ref().map(Location::render);
            match (read.outcome, read.value) {
                (Outcome::Found, Some(found)) => (found.clone(), location),
                _ => (Value::Null, location),
            }
        }
    }
}

struct Judged<'a> {
    entry: Entry<'a>,
    id: Value,
    id_location: Option<String>,
    applied: Option<Applied>,
}

impl Judged<'_> {
    fn in_scope(&self) -> bool {
        self.applied.as_ref().is_none_or(|applied| applied.matched)
    }
}

fn judge<'a>(
    env: &Env<'a>,
    lowered: &Lowered,
    entries: Vec<Entry<'a>>,
    anc: &[Anc<'a>],
) -> Vec<Judged<'a>> {
    entries
        .into_iter()
        .map(|entry| {
            let mut ctx = context(env, entry.at.clone(), anc);
            let position = (lowered.id == Some(Id::Position))
                .then(|| entry_position(env, lowered, &entry, anc))
                .flatten();
            let (id, id_location) = id_of(lowered, &entry, &ctx, position);
            ctx.label = Some(env.subject.to_string());
            let applied = (!lowered.filters.is_empty())
                .then(|| apply(&lowered.filters, &ctx, !env.unreadable.is_empty()));
            Judged {
                entry,
                id,
                id_location,
                applied,
            }
        })
        .collect()
}

fn same_id(a: &Value, b: &Value) -> bool {
    match value::equal(a, b) {
        Some(same) => same,
        None => order(a, b) == Ordering::Equal,
    }
}

fn repeated_ids(judged: &[Judged]) -> (Vec<Value>, Vec<String>) {
    let mut sorted: Vec<(usize, &Judged)> = judged
        .iter()
        .enumerate()
        .filter(|(_, j)| !j.id.is_null())
        .collect();
    sorted.sort_by(|a, b| order(&a.1.id, &b.1.id));
    let mut groups: Vec<Vec<(usize, &Judged)>> = Vec::new();
    for item in sorted {
        match groups.last_mut() {
            Some(group) if same_id(&group[0].1.id, &item.1.id) => group.push(item),
            _ => groups.push(vec![item]),
        }
    }
    let several = judged.len() > 1;
    let mut repeated: Vec<Vec<(usize, &Judged)>> = groups
        .into_iter()
        .filter(|g| g.len() > 1 || (several && !value::all_readable(&g[0].1.id)))
        .collect();
    repeated.sort_by(|a, b| {
        json_text(&a[0].1.id)
            .cmp(&json_text(&b[0].1.id))
            .then_with(|| order(&a[0].1.id, &b[0].1.id))
    });
    let mut ids = Vec::new();
    let mut locations = Vec::new();
    for group in &mut repeated {
        ids.push(group[0].1.id.clone());
        group.sort_by_key(|(index, _)| *index);
        for (_, item) in group.iter() {
            if let Some(at) = &item.id_location {
                let copies: Vec<String> = item.entry.copies.iter().map(Location::render).collect();
                locations.extend(value::copied_locations(
                    std::slice::from_ref(at),
                    &item.entry.at.location.render(),
                    &copies,
                ));
            }
        }
    }
    (ids, locations)
}

fn position_of(base: &Located, at: &Location, line: &[walk::Seg]) -> Vec<Value> {
    let mut next = 0;
    let mut parts = Vec::new();
    for seg in segs_below(base, at) {
        let written = match (&seg, line.get(next)) {
            (walk::Seg::Index(_), Some(walk::Seg::Index(_))) => true,
            (walk::Seg::Index(_), _) => false,
            (_, written) => written.is_some(),
        };
        if written {
            next += 1;
            continue;
        }
        parts.push(match seg {
            walk::Seg::Index(i) => json!(i + 1),
            walk::Seg::Key(key) | walk::Seg::Member(key) => json!(key),
        });
    }
    parts
}

fn entry_position(env: &Env, lowered: &Lowered, entry: &Entry, anc: &[Anc]) -> Option<Vec<Value>> {
    let (Source::Root { path, .. } | Source::Child { path, .. }) = &lowered.source;
    let base = match (&lowered.source, anc.last()) {
        (Source::Child { .. }, Some(parent)) => parent.at.clone(),
        (Source::Child { .. }, None) => return None,
        _ => input_root(env),
    };
    let line = resolved_segs(&flat_path(path).steps, &context(env, input_root(env), anc))?;
    Some(position_of(&base, &entry.at.location, &line))
}

fn segs_below(base: &Located, at: &Location) -> Vec<walk::Seg> {
    let rest = at
        .pointer
        .strip_prefix(base.location.pointer.as_str())
        .unwrap_or_default();
    let mut value = Some(base.value);
    let mut segs = Vec::new();
    for token in rest.split('/').skip(1) {
        let key = token.replace("~1", "/").replace("~0", "~");
        let seg = match (value, key.parse::<u64>()) {
            (Some(Value::Array(_)), Ok(at)) => walk::Seg::Index(at),
            _ => walk::Seg::Key(key),
        };
        value = match (&seg, value) {
            (walk::Seg::Index(at), Some(Value::Array(items))) => items.get(*at as usize),
            (walk::Seg::Key(key), Some(Value::Object(map))) => map.get(key),
            _ => None,
        };
        segs.push(seg);
    }
    segs
}

fn item_chain(segs: &[walk::Seg], root: &str) -> Vec<String> {
    let mut chain: Vec<String> = Vec::new();
    let mut keys: Vec<walk::Seg> = Vec::new();
    for seg in segs {
        let walk::Seg::Index(at) = seg else {
            keys.push(seg.clone());
            continue;
        };
        let list = match (keys.is_empty(), chain.is_empty()) {
            (false, _) => steps_name(&keys),
            (true, true) => root.to_string(),
            (true, false) => "it".to_string(),
        };
        chain.push(format!("item {} of {list}", at + 1));
        keys.clear();
    }
    chain
}

fn rooted_name(segs: &[walk::Seg], tail: &[Step], root: &str, child: bool) -> String {
    let mut steps: Vec<Step> = segs.iter().map(walk::Seg::to_step).collect();
    steps.extend(tail.iter().cloned());
    let start = match (segs.first(), child) {
        (Some(walk::Seg::Index(_)), true) => Start::Alias(root.to_string()),
        (Some(walk::Seg::Index(_)) | None, false) => Start::Input,
        _ => Start::Subject,
    };
    crate::name::name(&Path { start, steps })
}

fn present_text(start: Start, steps: Vec<Step>, ctx: &Ctx) -> String {
    let present = Check::Present(ops::present::Present {
        path: Path { start, steps },
        missing: false,
    });
    ops::message::message(&present, ctx, &ops::run(&present, ctx))
}

fn located_below<'a>(base: &Located<'a>, segs: &[walk::Seg]) -> Located<'a> {
    let mut at = base.clone();
    for seg in segs {
        let value = match (seg, at.value) {
            (walk::Seg::Index(i), Value::Array(items)) => items.get(*i as usize),
            (walk::Seg::Key(key) | walk::Seg::Member(key), Value::Object(map)) => map.get(key),
            _ => None,
        };
        at = Located {
            value: value.unwrap_or(&Value::Null),
            location: match seg {
                walk::Seg::Index(i) => at.location.index(*i),
                walk::Seg::Key(key) | walk::Seg::Member(key) => at.location.key(key),
            },
        };
    }
    at
}

fn without_tokens(pointer: &str, n: usize) -> String {
    let mut out = pointer;
    for _ in 0..n {
        out = out.rfind('/').map_or(out, |at| &out[..at]);
    }
    out.to_string()
}

const PLAIN_VALUE: &str = "text, a number or true or false";

fn subject_fault(id: Option<&Id>, own: &str, value: &Value) -> (Cause, String) {
    match (id, value) {
        (Some(Id::Value), Value::Object(_) | Value::Array(_)) => (
            Cause::Unusable,
            ops::message::stated(own, Cause::Unusable, value, PLAIN_VALUE),
        ),
        _ => (Cause::Null, format!("{own} is null")),
    }
}

fn id_fault(env: &Env, lowered: &Lowered, judged: &Judged, anc: &[Anc]) -> Option<IdFault> {
    if !judged.id.is_null() || judged.entry.key.is_some() {
        return None;
    }
    let child = matches!(lowered.source, Source::Child { .. });
    let base = match (child, anc.last()) {
        (true, Some(parent)) => parent.at.clone(),
        _ => input_root(env),
    };
    let root = root_name(child, anc);
    let at = &judged.entry.at;
    let segs = segs_below(&base, &at.location);
    let last_index = segs
        .iter()
        .rposition(|seg| matches!(seg, walk::Seg::Index(_)));
    let listed = last_index.is_some();
    let (item_segs, keys) = segs.split_at(last_index.map_or(segs.len(), |k| k + 1));
    let key_steps: Vec<Step> = keys.iter().map(walk::Seg::to_step).collect();
    let item = located_below(&base, item_segs);
    let item_ctx = context(env, item.clone(), anc);
    let chain = item_chain(item_segs, &root);
    let start = if segs.is_empty() && !child {
        Start::Input
    } else {
        Start::Subject
    };
    let by_value = lowered.id == Some(Id::Value);
    let by_path = matches!(lowered.id, Some(Id::Path(_)));
    let (cause, path, stop, clause) =
        if (at.value.is_object() && !by_value) || (by_path && !at.value.is_null()) {
            let steps = match &lowered.id {
                Some(Id::Path(steps)) => steps.clone(),
                _ => Vec::new(),
            };
            let ctx = context(env, at.clone(), anc);
            let read = read_from(
                &Path {
                    start: Start::Subject,
                    steps: steps.clone(),
                },
                &ctx,
            );
            let cause = match read.outcome.cause() {
                Some(Cause::Absent)
                    if ops::message::stops_at_a_null(
                        &Path {
                            start: Start::Subject,
                            steps: steps.clone(),
                        },
                        &ctx,
                    ) =>
                {
                    Cause::Null
                }
                Some(cause) => cause,
                None => Cause::Null,
            };
            let stop = read
                .location
                .as_ref()
                .map_or_else(|| at.location.render(), Location::render);
            let clause = if listed {
                let mut said = chain.clone();
                let mut whole = key_steps.clone();
                whole.extend(steps.iter().cloned());
                let text = present_text(Start::Subject, whole, &item_ctx);
                match said.pop() {
                    Some(own) if key_steps.is_empty() && !at.value.is_object() => {
                        said.push(ops::message::prefixed(&own, &text))
                    }
                    Some(own) => {
                        said.push(own);
                        said.push(text)
                    }
                    None => said.push(text),
                }
                said.join(": ")
            } else {
                let mut whole: Vec<Step> = segs.iter().map(walk::Seg::to_step).collect();
                whole.extend(steps.iter().cloned());
                present_text(start, whole, &context(env, base.clone(), anc))
            };
            (
                cause,
                rooted_name(&segs, &steps, &root, child),
                stop,
                clause,
            )
        } else {
            let name = rooted_name(&segs, &[], &root, child);
            let mut said: Vec<String> = chain.clone();
            let mut cause = Cause::Null;
            if key_steps.is_empty() {
                let own = said.pop().unwrap_or_else(|| name.clone());
                let (found, text) = subject_fault(lowered.id.as_ref(), &own, at.value);
                cause = found;
                said.push(text);
            } else if by_value && !at.value.is_null() {
                let (found, text) = subject_fault(lowered.id.as_ref(), &steps_name(keys), at.value);
                cause = found;
                said.push(text);
            } else {
                said.push(present_text(Start::Subject, key_steps.clone(), &item_ctx));
            }
            (cause, name, at.location.render(), said.join(": "))
        };
    let item_name = if listed {
        rooted_name(item_segs, &[], &root, child)
    } else {
        path.clone()
    };
    let copies: Vec<String> = judged
        .entry
        .at_each()
        .iter()
        .map(|each| without_tokens(&each.location.render(), keys.len()))
        .collect();
    Some(IdFault {
        record: json!({
            "item": item_name,
            "path": path,
            "cause": cause.name(),
            "value": if by_value { at.value.clone() } else { Value::Null },
            "locations": [stop],
            "ergo/text": clause,
            "ergo/item": {"value": item.value, "locations": copies},
        }),
        cause,
        listed,
    })
}

fn id_faults(env: &Env, lowered: &Lowered, judged: &[Judged], anc: &[Anc]) -> Vec<IdFault> {
    judged
        .iter()
        .filter_map(|j| id_fault(env, lowered, j, anc))
        .collect()
}

fn applies_row(env: &Env, judged: &Judged, applied: &Applied, anc: &[Anc]) -> Row {
    let mut row = row_of(
        env.requirement_name,
        env.requirement,
        "$applies",
        applied.cause,
        applied.inputs.clone(),
    );
    row.subject_id = judged.id.clone();
    row.failed_assertions = applied.failed_assertions.clone();
    row.failed_items = applied.failed_items.clone();
    row.message = applied.message.clone();
    if !applied.matched {
        let filters: Vec<&Filter> = env
            .reading
            .lowered(env.subject)
            .map(|lowered| lowered.filters.iter().collect())
            .unwrap_or_default();
        let place = |k: usize| {
            let owner = filters.get(k).map_or(env.subject, |f| f.owner.as_str());
            let base = parts::joined("$policy:", &["subjects", owner, "from"]);
            let own: Vec<usize> = (0..filters.len())
                .filter(|j| filters[*j].owner == owner)
                .collect();
            match own.iter().position(|j| *j == k) {
                Some(at) if own.len() > 1 => format!("{base}#{}", at + 1),
                _ => base,
            }
        };
        row.failures = Some(parts::to_json(
            &applied
                .parts
                .iter()
                .map(|(k, part)| Failure::Assertion {
                    part: part.clone(),
                    locations: vec![place(*k)],
                })
                .collect::<Vec<_>>(),
        ));
    }
    with_in(row, anc)
}

fn min_row(env: &Env, count: u64, locations: &[String], read: Option<Cause>) -> Row {
    let read = if env.unreadable.is_empty() {
        read
    } else {
        Some(Cause::Unusable)
    };
    min_subjects_row(
        env.requirement_name,
        env.requirement,
        count,
        locations,
        read,
        env.unreadable.clone(),
    )
}

fn evaluate_level(env: &Env, lowered: &Lowered, anc: &[Anc], empty: &Value) -> Evaluation {
    let (entries, broken) = match read_entries(env, empty, lowered, anc) {
        Read::Entries { entries, broken } => (entries, broken),
        Read::Failed(cause) => {
            let mut level = failed_level(env, anc, cause, true);
            let reads = from_reads(env, &lowered.source, anc);
            for row in &mut level.min_subjects {
                row.inputs.extend(reads.iter().cloned());
            }
            if let Some(mut said) = from_message(env, empty, lowered, anc, cause) {
                if let Some((text, _)) = from_base(env, &lowered.source, anc)
                    && !said.split("; ").any(|p| p == text)
                {
                    said = format!("{said}; {text}");
                }
                for row in &mut level.min_subjects {
                    row.message = Some(said.clone());
                }
            }
            if is_every(&lowered.source) {
                for row in &mut level.min_subjects {
                    row.failed_items = Some(Value::Array(Vec::new()));
                }
            }
            return level;
        }
    };
    let judged = judge(env, lowered, entries, anc);
    let (repeated, id_locations) = repeated_ids(&judged);
    let in_scope: Vec<&Judged> = judged.iter().filter(|j| j.in_scope()).collect();
    let locations: Vec<String> = in_scope
        .iter()
        .flat_map(|j| {
            std::iter::once(j.entry.at.location.render())
                .chain(j.entry.copies.iter().map(Location::render))
        })
        .collect();
    let every = is_every(&lowered.source);
    let read = Cause::worst(broken.iter().map(|b| b.cause));
    let mut min = min_row(env, in_scope.len() as u64, &locations, read);
    let mut explained = false;
    if !every && env.unreadable.is_empty() && read.is_some() && min.cause != Cause::Satisfied {
        let said: Vec<String> = clauses_once(broken.iter().filter(|b| !b.msg.is_empty()));
        if !said.is_empty() {
            min.message = Some(ops::message::joined(said));
            explained = true;
        }
    }
    if !every
        && env.unreadable.is_empty()
        && min.cause != Cause::Satisfied
        && !explained
        && let Some(said) = object_target_message(env, lowered, anc)
    {
        min.message = Some(said);
    }
    if !every
        && env.unreadable.is_empty()
        && min.cause != Cause::Satisfied
        && broken.iter().any(|b| b.listed && b.rank == 1)
    {
        min.failed_items = Some(Value::Array(
            broken
                .iter()
                .filter(|b| b.listed && b.rank == 1)
                .map(Broken::to_json)
                .collect(),
        ));
    }
    if every {
        let listed = if env.unreadable.is_empty() {
            broken
                .iter()
                .filter(|b| b.listed)
                .map(Broken::to_json)
                .collect()
        } else {
            Vec::new()
        };
        min.failed_items = Some(Value::Array(listed));
        if env.unreadable.is_empty() && min.cause != Cause::Satisfied {
            let mut sorted: Vec<&Broken> = broken.iter().filter(|b| !b.msg.is_empty()).collect();
            sorted.sort_by(|a, b| (a.rank, &a.order).cmp(&(b.rank, &b.order)));
            if !sorted.is_empty() {
                min.message = Some(clauses_once(sorted.into_iter()).join("; "));
            }
        }
    }
    let unique = with_id_faults(
        unique_ids_row(
            env.requirement_name,
            env.requirement,
            repeated,
            &id_locations,
        ),
        &id_faults(env, lowered, &judged, anc),
        env.input,
    );
    let applies = judged
        .iter()
        .filter_map(|j| {
            j.applied.as_ref().map(|a| {
                let first = applies_row(env, j, a, anc);
                let mut others = Vec::new();
                for at in j.entry.at_each().into_iter().skip(1) {
                    let mut ctx = context(env, at, anc);
                    ctx.label = Some(env.subject.to_string());
                    let applied = apply(&lowered.filters, &ctx, !env.unreadable.is_empty());
                    others.push(applies_row(env, j, &applied, anc));
                }
                merged_rows(first, &others.iter().collect::<Vec<_>>())
            })
        })
        .collect();
    let subject_rows = in_scope
        .iter()
        .map(|j| {
            let runs: Vec<Vec<Row>> = j
                .entry
                .at_each()
                .into_iter()
                .map(|at| check_rows(env, j, at, anc))
                .collect();
            let mut runs = runs.into_iter();
            let first = runs.next().unwrap_or_default();
            let rest: Vec<Vec<Row>> = runs.collect();
            let rest: Vec<&Vec<Row>> = rest.iter().collect();
            merge_runs(first, &rest)
        })
        .filter(|rows| !rows.is_empty())
        .collect();
    Evaluation {
        total: judged.len() as u64,
        matching: in_scope.len() as u64,
        min_subjects: vec![with_in(min, anc)],
        unique_ids: vec![with_in(unique, anc)],
        unique_ancestor_ids: Vec::new(),
        applies,
        subject_rows,
    }
}

fn read_from<'a>(path: &Path, ctx: &Ctx<'a>) -> path::Read<'a> {
    let mut read = path::read(path, ctx);
    if path.start == Start::Input && read.outcome == Outcome::NotAnObject {
        read.outcome = Outcome::Unusable;
    }
    if read.outcome == Outcome::Null && read.value.is_none() && !read.step_unreadable {
        read.outcome = Outcome::Absent;
    }
    read
}

fn check_rows<'a>(
    env: &Env<'a>,
    judged: &Judged<'a>,
    at: Located<'a>,
    anc: &[Anc<'a>],
) -> Vec<Row> {
    let mut ctx = context(env, at, anc);
    ctx.label = Some(env.subject.to_string());
    ctx.item_by_item = !anc.is_empty();
    env.checks
        .iter()
        .filter(|(name, _)| !name.starts_with('$'))
        .filter_map(|(name, read)| {
            read.plan.as_ref().map(|plan| {
                let (mut row, ran) = check_row(env, name, plan, &ctx, judged, anc);
                if row.message.as_deref() == Some(ops::message::FALLBACK) {
                    let named = (row.cause == Cause::Unusable)
                        .then(|| {
                            plan.items.iter().find_map(|item| {
                                ops::message::params_that_arent_an_object(&item.check, &ctx)
                            })
                        })
                        .flatten();
                    row.message =
                        Some(named.unwrap_or_else(|| format!("{} is false", read.expression)));
                }
                with_failures(env, name, &read.expression, plan, &mut row, &ran, &ctx);
                row
            })
        })
        .collect()
}

fn walked_roots_run(check: &Check, ctx: &Ctx) -> (ops::Ran, Option<Said>) {
    let ran = ops::run_full(check, ctx);
    let own = ops::message::ran_said(&ran);
    if !ran.verdict.passed() {
        return (ran, own);
    }
    ops::reading_walked_roots(|| {
        let mut again = ops::run_full(check, ctx);
        if again.verdict.passed() {
            return (ran, own);
        }
        let said = match ops::message::ran_said(&again) {
            Some(said) => said,
            None => ops::message::row_said(check, ctx, &again.verdict),
        };
        again.message = Some(said_text(&said));
        (again, Some(said))
    })
}

struct RanItems {
    rich: Vec<Value>,
    pieces: Option<Vec<ops::clause::Clause>>,
    line_clauses: Vec<ops::clause::Clause>,
    checks: Vec<Check>,
    verdicts: Vec<Verdict>,
    said: Vec<Option<Said>>,
    item_by_item: bool,
}

fn outcomes(inputs: &[Input], merged: bool, checks: &[&Check], ctx: &Ctx) -> Vec<Value> {
    let merged_inputs;
    let inputs = if merged {
        merged_inputs = merge_inputs(inputs.to_vec());
        &merged_inputs
    } else {
        inputs
    };
    let mut kept: Vec<Value> = Vec::new();
    for input in inputs {
        ops::push_new(
            &mut kept,
            parts::with_outcome(input, crate::checks::input_unfit(checks, input, ctx)),
        );
    }
    kept
}

fn key_ref_entries(paths: &[&Path], ctx: &Ctx, inputs: &[Value]) -> Vec<Value> {
    let mut found: Vec<Value> = Vec::new();
    for path in paths {
        for reference in path::step_refs(path) {
            let read = ops::read_path(&reference, ctx);
            let Some(mut input) = read.inputs.into_iter().next() else {
                continue;
            };
            if input.state == Outcome::Found && !input.value.is_string() {
                input.state = Outcome::Unusable;
            }
            if !matches!(
                input.state,
                Outcome::Absent | Outcome::Null | Outcome::Unusable
            ) || inputs
                .iter()
                .any(|i| i.get("name").and_then(Value::as_str) == Some(&input.name))
            {
                continue;
            }
            ops::push_new(&mut found, parts::with_outcome(&input, false));
        }
    }
    found.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    found
}

/// The `$params` and `$input` paths among `paths` that can't be read, or that
/// `check` can't use, as entries of an assertion's `inputs`.
pub(crate) fn root_inputs(paths: &[&Path], check: &Check, ctx: &Ctx) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for path in paths {
        if !matches!(path.start, Start::Params | Start::Input)
            || path
                .steps
                .iter()
                .any(|s| matches!(s, Step::Ref(_) | Step::Field(_)))
        {
            continue;
        }
        let Some(input) = ops::read_path(path, ctx).inputs.into_iter().next() else {
            continue;
        };
        let mut entry = parts::with_outcome(&input, false);
        match input.state {
            Outcome::Found if crate::checks::ref_unfit(&[check], path, &input.value, ctx) => {
                entry["outcome"] = json!("unusable");
            }
            Outcome::Found => continue,
            Outcome::NotAnObject if path.start == Start::Params => {
                entry["outcome"] = json!("unusable");
            }
            _ => {}
        }
        ops::push_new(&mut out, entry);
    }
    out
}

fn walk_base(walk: &ops::walk::Walk, ctx: &Ctx, said: &mut Vec<Clause>) -> Vec<Failure> {
    let Some((text, cause, input)) =
        ops::key_base::for_list(&walk.path, walk.if_any, ctx).and_then(|k| k.base)
    else {
        return Vec::new();
    };
    said.retain(|s| line_of(s) != text);
    vec![Failure::List(Part {
        name: input.name.clone(),
        cause,
        inputs: vec![parts::with_outcome(&input, false)],
        failures: Vec::new(),
        message: text,
    })]
}

fn push_params_refs(check: &Check, ctx: &Ctx, inputs: &[Value], keys: &mut Vec<Value>) {
    for reference in check.refs() {
        if reference.start != Start::Params {
            continue;
        }
        let name = crate::name::name(&reference);
        if inputs
            .iter()
            .chain(keys.iter())
            .any(|i| i.get("name").and_then(Value::as_str) == Some(name.as_str()))
        {
            continue;
        }
        let Some(input) = ops::read_path(&reference, ctx).inputs.into_iter().next() else {
            continue;
        };
        let mut entry = parts::with_outcome(&input, false);
        if input.state == Outcome::Found
            && crate::checks::ref_unfit(&[check], &reference, &input.value, ctx)
        {
            entry["outcome"] = json!("unusable");
        }
        keys.push(entry);
    }
}

#[allow(clippy::too_many_arguments)]
fn walk_part(
    name: &str,
    cause: Cause,
    inputs: &[Value],
    said: &[Vec<Piece>],
    failed: &[Value],
    rich: &[Value],
    pieces: Option<&[ops::clause::Clause]>,
    walk: &ops::walk::Walk,
    ctx: &Ctx,
    roots: bool,
) -> Part {
    let check = Check::Walk(Box::new(walk.clone()));
    let own = ops::walk::walked_names(walk, ctx);
    let keyed = !crate::path::step_refs(&walk.path).is_empty();
    let mut keys = key_ref_entries(&ops::key_base::every_path(&check), ctx, inputs);
    push_params_refs(&check, ctx, inputs, &mut keys);
    let root_paths = if roots {
        walk.check.paths()
    } else {
        Vec::new()
    };
    for entry in root_inputs(&root_paths, &check, ctx) {
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !inputs
            .iter()
            .chain(&keys)
            .any(|i| i.get("name").and_then(Value::as_str) == Some(name))
        {
            keys.push(entry);
        }
    }
    let all_said = |p: &[String]| {
        !rich.is_empty()
            && rich.len() == failed.len()
            && rich.iter().all(|r| {
                r.get("ergo/text")
                    .and_then(Value::as_str)
                    .is_some_and(|t| p.iter().any(|piece| piece == t))
            })
    };
    let lists: Vec<String> = failed
        .iter()
        .map(|f| parts::list_base(f.get("item").and_then(Value::as_str).unwrap_or("")))
        .chain(ops::walk::first_list_name(walk, ctx))
        .collect();
    let units = said_units(said);
    let is_more = |c: &Clause| matches!(c.kind, clause::Kind::More(_));
    let mut said: Vec<Clause> = Vec::new();
    let entries = match pieces.filter(|p| p.len() != failed.len() && !all_said(&clause::lines(p))) {
        Some(pieces) => {
            let capped = units.iter().any(is_more);
            for unit in if capped { pieces } else { &units } {
                push_line(&mut said, unit.clone());
            }
            Vec::new()
        }
        None => {
            let failed: Vec<Value> = failed
                .iter()
                .map(|plain| {
                    rich.iter()
                        .find(|r| parts::same_failed(r, plain))
                        .cloned()
                        .unwrap_or_else(|| plain.clone())
                })
                .collect();
            let walked = parts::walk_entries(&failed, &parts::record_clauses(&failed));
            for unit in units {
                if !is_more(&unit) && !walked.texts.contains(&line_of(&unit)) {
                    push_line(&mut said, unit);
                }
            }
            for root in walked.roots {
                push_line(&mut said, root);
            }
            parts::nest_with(walked.entries, ctx.input, ctx.params)
        }
    };
    let mut failures = walk_base(walk, ctx, &mut said);
    failures.extend(entries);
    Part {
        name: name.to_string(),
        cause,
        inputs: inputs
            .iter()
            .filter(|i| {
                let n = i.get("name").and_then(Value::as_str).unwrap_or("");
                !walked_list_input(n, &lists, walk, ctx)
                    && walk.field.as_ref().is_none_or(|field| field.name != n)
                    && ((failures.is_empty() && !keyed) || !own.iter().any(|o| o == n))
            })
            .cloned()
            .chain(keys)
            .collect(),
        failures,
        message: clause::text(&said),
    }
}

fn walked_list_input(name: &str, lists: &[String], walk: &ops::walk::Walk, ctx: &Ctx) -> bool {
    parts::item_input(name, lists)
        || (matches!(walk.path.steps.last(), Some(Step::Members))
            && walk::walked_names(walk, ctx)
                .first()
                .is_some_and(|n| n == name))
}

fn line_of(said: &Clause) -> String {
    clause::text(std::slice::from_ref(said))
}

fn push_line(said: &mut Vec<Clause>, clause: Clause) {
    let line = line_of(&clause);
    if !said.iter().any(|s| line_of(s) == line) {
        said.push(clause);
    }
}

fn said_units(said: &[Vec<Piece>]) -> Vec<Clause> {
    said.iter()
        .flat_map(|group| match group.as_slice() {
            [Piece::Counted(clauses)] => clause::shown(clauses),
            _ => vec![Clause::said(Cause::Value, ops::message::pieces_text(group))],
        })
        .filter(|said| !line_of(said).is_empty())
        .collect()
}

pub(crate) fn sentence_part(
    check: &Check,
    name: &str,
    cause: Cause,
    inputs: Vec<Value>,
    said: &[Vec<Piece>],
    ctx: &Ctx,
    roots: bool,
) -> Part {
    match check {
        Check::Walk(walk) if cause != Cause::Satisfied => {
            let run = ops::walk::run(walk, ctx);
            walk_part(
                name,
                cause,
                &inputs,
                said,
                &run.failed_items,
                &run.rich,
                None,
                walk,
                ctx,
                roots,
            )
        }
        Check::Tally(tally) if tally.counts() && cause != Cause::Satisfied => {
            tally_part(name, cause, &inputs, said, tally, ctx)
        }
        _ => Part {
            name: name.to_string(),
            cause,
            inputs,
            failures: Vec::new(),
            message: said_text(said),
        },
    }
}

pub(crate) fn tally_part(
    name: &str,
    cause: Cause,
    inputs: &[Value],
    said: &[Vec<Piece>],
    tally: &ops::tally::Tally,
    ctx: &Ctx,
) -> Part {
    let check = Check::Tally(tally.clone());
    let lists = tally.counted_lists(ctx);
    let names: Vec<&str> = lists.iter().map(|(name, _)| name.as_str()).collect();
    let mut own: Vec<Value> = inputs
        .iter()
        .filter(|i| {
            !i.get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| names.contains(&n))
        })
        .cloned()
        .collect();
    let extra = ops::key_base::entry_inputs(&check, ctx, cause, &own);
    own.extend(extra);
    if matches!(cause, Cause::Absent | Cause::Null)
        && inputs.iter().any(|i| {
            i.get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| n.starts_with("count of ") || n.starts_with("sum of "))
        })
    {
        let more = key_ref_entries(&tally.counted_paths(), ctx, &own);
        own.extend(more);
    }
    let failed: Vec<Value> = lists.into_iter().flat_map(|(_, rich)| rich).collect();
    let walked = parts::walk_entries(&failed, &parts::record_clauses(&failed));
    let mut seen: Vec<String> = walked.texts.clone();
    let mut own_said: Said = said
        .iter()
        .map(|group| unrecorded(group, &walked.texts, &mut seen))
        .collect();
    for root in &walked.roots {
        if !seen.contains(&root.text) {
            seen.push(root.text.clone());
            own_said.push(vec![Piece::Said(root.text.clone())]);
        }
    }
    Part {
        name: name.to_string(),
        cause,
        inputs: own,
        failures: parts::nest_with(walked.entries, ctx.input, ctx.params),
        message: said_text(&own_said),
    }
}

fn unrecorded(pieces: &[Piece], recorded: &[String], seen: &mut Vec<String>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for piece in pieces {
        let text = match piece {
            Piece::Said(text) if seen.contains(text) => String::new(),
            Piece::Said(text) => {
                seen.push(text.clone());
                text.clone()
            }
            Piece::Counted(clauses) => {
                let items: Vec<&str> = clauses
                    .iter()
                    .filter(|said| {
                        said.kind == clause::Kind::Item
                            && recorded.contains(&clause::text(std::slice::from_ref(said)))
                    })
                    .map(|said| said.name.as_str())
                    .collect();
                let mut kept: Vec<Clause> = Vec::new();
                for said in clause::shown(clauses) {
                    let own = match said.kind {
                        clause::Kind::More(_) => false,
                        clause::Kind::Item => !items.contains(&said.name.as_str()),
                        clause::Kind::Root | clause::Kind::List => !seen.contains(&said.text),
                    };
                    if own {
                        seen.push(said.text.clone());
                        kept.push(said);
                    }
                }
                clause::text(&kept)
            }
        };
        if !text.is_empty() {
            out.push(Piece::Said(text));
        }
    }
    out
}

fn unfit_names(checks: &[&Check], ctx: &Ctx) -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = Vec::new();
    for check in checks {
        let mut refs = check.refs();
        let mut paths = ops::key_base::every_path(check);
        if let Check::For(line) = check {
            for sentence in &line.sentences {
                paths.extend(ops::key_base::every_path(&sentence.check));
            }
            for whose in line.items.iter().flat_map(|item| item.whose.iter()) {
                paths.extend(ops::key_base::every_path(whose));
            }
        }
        for path in paths {
            if matches!(path.start, Start::Params | Start::Input) && !refs.contains(path) {
                refs.push(path.clone());
            }
        }
        for reference in refs {
            let read = path::read(&reference, ctx);
            if let (Outcome::Found, Some(value)) = (read.outcome, read.value)
                && crate::checks::ref_unfit(&[check], &reference, value, ctx)
            {
                ops::push_new(&mut out, (crate::name::name(&reference), value.clone()));
            }
        }
    }
    out
}

fn mark_unfit(inputs: &mut [Value], unfit: &[(String, Value)]) {
    for input in inputs {
        let name = input
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let value = input.get("value").cloned().unwrap_or(Value::Null);
        if input.get("outcome").and_then(Value::as_str) == Some("usable")
            && unfit.iter().any(|(n, v)| n == name && *v == value)
        {
            input["outcome"] = json!("unusable");
        }
    }
}

fn mark_unfit_entries(entries: &mut [Value], unfit: &[(String, Value)]) {
    for entry in entries {
        if let Some(Value::Array(inputs)) = entry.get_mut("inputs") {
            mark_unfit(inputs, unfit);
        }
        if let Some(Value::Array(kids)) = entry.get_mut("failures") {
            mark_unfit_entries(kids, unfit);
        }
    }
}

fn with_failures(
    env: &Env,
    name: &str,
    expression: &str,
    plan: &Plan,
    row: &mut Row,
    ran: &RanItems,
    ctx: &Ctx,
) {
    if row.passed() {
        return;
    }
    let by_item;
    let ctx = if ran.item_by_item && !ctx.item_by_item {
        by_item = ctx.item_by_item();
        &by_item
    } else {
        ctx
    };
    let message = row.message.clone().unwrap_or_default();
    let read: Vec<Input> = ran
        .verdicts
        .iter()
        .flat_map(|v| v.inputs.iter().cloned())
        .collect();
    let all: Vec<&Check> = ran.checks.iter().collect();
    row.inputs = outcomes(&read, plan.all_of, &all, ctx);
    if matches!(ran.checks.first(), Some(Check::For(_))) {
        let worked: Vec<&str> = read
            .iter()
            .filter(|i| i.worked && !i.value.is_null())
            .map(|i| i.name.as_str())
            .collect();
        for input in &mut row.inputs {
            if input.get("outcome").is_none()
                && input
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|n| worked.contains(&n))
            {
                input["outcome"] = json!("usable");
            }
        }
    }
    let written = env
        .requirement
        .checks
        .get(name)
        .map(|c| c.written.clone())
        .unwrap_or(Value::Null);
    let at = |option: Option<&str>, count: usize| {
        parts::assertion_locations(env.requirement_name, name, &written, option, count)
    };
    let failures: Option<Vec<Failure>> = if plan.all_of {
        let places = at(None, plan.items.len());
        Some(
            plan.items
                .iter()
                .enumerate()
                .zip(ran.checks.iter().zip(&ran.verdicts).zip(&ran.said))
                .filter(|(_, ((_, v), _))| !v.passed())
                .map(|((k, item), ((check, v), own))| {
                    let said = own
                        .clone()
                        .unwrap_or_else(|| ops::message::row_said(check, ctx, v));
                    let mut inputs = outcomes(&v.inputs, false, &[check], ctx);
                    let extra = ops::key_base::entry_inputs(check, ctx, v.cause, &inputs);
                    inputs.extend(extra);
                    Failure::Assertion {
                        part: sentence_part(check, &item.text, v.cause, inputs, &said, ctx, true),
                        locations: places.get(k).cloned().into_iter().collect(),
                    }
                })
                .collect(),
        )
    } else {
        match ran.checks.first() {
            Some(Check::AnyOf(any)) => Some(
                ops::any_of::option_runs(any, ctx)
                    .into_iter()
                    .filter(|option| option.cause != Cause::Satisfied)
                    .map(|option| {
                        let places = at(Some(&option.name), option.count);
                        Failure::Option {
                            part: Part {
                                name: option.name.clone(),
                                cause: option.cause,
                                inputs: Vec::new(),
                                failures: option
                                    .lines
                                    .iter()
                                    .map(|line| Failure::Assertion {
                                        part: {
                                            let mut inputs =
                                                outcomes(&line.inputs, false, &[&line.check], ctx);
                                            if matches!(line.check, Check::Walk(_)) {
                                                let mut refs = Vec::new();
                                                push_params_refs(
                                                    &line.check,
                                                    ctx,
                                                    &inputs,
                                                    &mut refs,
                                                );
                                                inputs.extend(refs);
                                            }
                                            sentence_part(
                                                &line.check,
                                                &line.text,
                                                line.cause,
                                                inputs,
                                                &line.said,
                                                ctx,
                                                true,
                                            )
                                        },
                                        locations: places
                                            .get(line.at)
                                            .cloned()
                                            .into_iter()
                                            .collect(),
                                    })
                                    .collect(),
                                message: String::new(),
                            },
                            locations: vec![parts::joined(
                                "$policy:",
                                &[
                                    "requirements",
                                    env.requirement_name,
                                    "checks",
                                    name,
                                    "any_of",
                                    &option.name,
                                ],
                            )],
                        }
                    })
                    .collect(),
            ),
            Some(check @ Check::Walk(walk)) => {
                let failed: Vec<Value> = row
                    .failed_items
                    .as_ref()
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let said = match (ran.said.first(), ran.verdicts.first()) {
                    (Some(Some(said)), _) => said.clone(),
                    (_, Some(verdict)) => ops::message::row_said(check, ctx, verdict),
                    _ => Vec::new(),
                };
                let said = if said_text(&said) == message {
                    said
                } else {
                    said_as_text(message.clone())
                };
                Some(vec![Failure::Assertion {
                    part: walk_part(
                        expression,
                        row.cause,
                        &row.inputs,
                        &said,
                        &failed,
                        &ran.rich,
                        ran.pieces.as_deref(),
                        walk,
                        ctx,
                        true,
                    ),
                    locations: at(None, 1),
                }])
            }
            Some(Check::For(line)) => {
                let failed: Vec<Value> = row
                    .failed_items
                    .as_ref()
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                Some(crate::for_parts::for_failures(
                    line,
                    &crate::for_parts::LineRow {
                        cause: row.cause,
                        inputs: &row.inputs,
                        message: &message,
                        clauses: &ran.line_clauses,
                    },
                    &failed,
                    &at(None, line.sentences.len()),
                    ctx,
                ))
            }
            Some(check @ Check::Tally(tally)) if tally.counts() => {
                let said = match (ran.said.first(), ran.verdicts.first()) {
                    (Some(Some(said)), _) => said.clone(),
                    (_, Some(verdict)) => ops::message::row_said(check, ctx, verdict),
                    _ => Vec::new(),
                };
                Some(vec![Failure::Assertion {
                    part: tally_part(expression, row.cause, &row.inputs, &said, tally, ctx),
                    locations: at(None, 1),
                }])
            }
            Some(check) => Some(vec![Failure::Assertion {
                part: Part {
                    name: expression.to_string(),
                    cause: row.cause,
                    inputs: {
                        let mut inputs = row.inputs.clone();
                        let extra = ops::key_base::entry_inputs(check, ctx, row.cause, &inputs);
                        inputs.extend(extra);
                        if let Check::Tally(tally) = check
                            && matches!(row.cause, Cause::Absent | Cause::Null)
                            && row.inputs.iter().any(|i| {
                                i.get("name").and_then(Value::as_str).is_some_and(|n| {
                                    n.starts_with("count of ") || n.starts_with("sum of ")
                                })
                            })
                        {
                            let more = key_ref_entries(&tally.counted_paths(), ctx, &inputs);
                            inputs.extend(more);
                        }
                        inputs
                    },
                    failures: Vec::new(),
                    message: message.clone(),
                },
                locations: at(None, 1),
            }]),
            None => None,
        }
    };
    row.failures = failures.map(|f| parts::to_json(&f));
    let unfit = unfit_names(&all, ctx);
    if !unfit.is_empty() {
        mark_unfit(&mut row.inputs, &unfit);
        if let Some(Value::Array(entries)) = &mut row.failures {
            mark_unfit_entries(entries, &unfit);
        }
    }
}

fn check_row(
    env: &Env,
    name: &str,
    plan: &Plan,
    ctx: &Ctx,
    judged: &Judged,
    anc: &[Anc],
) -> (Row, RanItems) {
    let by_item;
    let ctx = if !ctx.item_by_item && plan.items.iter().any(|item| item.check.reads_by_item()) {
        by_item = ctx.item_by_item();
        &by_item
    } else {
        ctx
    };
    let mut failed_items = None;
    let mut rich: Vec<Value> = Vec::new();
    let mut pieces: Option<Vec<ops::clause::Clause>> = None;
    let mut line_clauses: Vec<ops::clause::Clause> = Vec::new();
    let mut said: Vec<Option<Said>> = Vec::new();
    let checks: Vec<Check> = plan
        .items
        .iter()
        .map(|item| match (&ctx.label, ctx.subject.value.is_array()) {
            (Some(label), true) => ops::list_start::read(&item.check, label),
            _ => item.check.clone(),
        })
        .collect();
    let verdicts: Vec<Verdict> = checks
        .iter()
        .map(|check| {
            let (ran, mut own) = walked_roots_run(check, ctx);
            failed_items = ran.failed_items.map(Value::Array);
            rich = ran.rich;
            pieces = ran.parts;
            line_clauses = ran.line_clauses.unwrap_or_default();
            let mut verdict = ran.verdict;
            if env.unreadable.is_empty() && !verdict.passed() {
                let said = own
                    .clone()
                    .unwrap_or_else(|| ops::message::row_said(check, ctx, &verdict));
                if let Some(rewritten) = ops::key_base::rewrite(
                    check,
                    ctx,
                    &mut verdict.cause,
                    &mut verdict.inputs,
                    said,
                ) {
                    own = Some(rewritten);
                }
            }
            if !env.unreadable.is_empty() && verdict.cause != Cause::Ambiguous {
                verdict.cause = Cause::Unusable;
                if ops::message::params_that_arent_an_object(check, ctx).is_some() {
                    failed_items = failed_items.take().map(|_| Value::Array(Vec::new()));
                    own = None;
                }
            }
            said.push(own);
            verdict
        })
        .collect();
    let cause = Cause::worst(verdicts.iter().map(|v| v.cause)).unwrap_or(Cause::Satisfied);
    let read: Vec<Input> = verdicts
        .iter()
        .flat_map(|v| v.inputs.iter().cloned())
        .collect();
    let inputs = if plan.all_of {
        merged_inputs(read)
    } else {
        inputs_in_order(read)
    };
    let mut row = row_of(env.requirement_name, env.requirement, name, cause, inputs);
    row.subject_id = judged.id.clone();
    if cause != Cause::Satisfied {
        let mut seen: Vec<ops::clause::Clause> = Vec::new();
        let once: Vec<Said> = checks
            .iter()
            .zip(&verdicts)
            .zip(&said)
            .filter(|((_, v), _)| !v.passed())
            .map(|((check, v), own)| match own {
                Some(said) => said.clone(),
                None => ops::message::row_said(check, ctx, v),
            })
            .map(|said| ops::message::unsaid_clauses(&said, &mut seen))
            .filter(|said| !said_text(said).is_empty())
            .collect();
        row.message = Some(said_text(&once.concat()));
    }
    if plan.items.len() == 1 {
        row.failed_items = failed_items;
    }
    if plan.all_of {
        row.failed_assertions = Some(Value::Array(
            plan.items
                .iter()
                .zip(&verdicts)
                .filter(|(_, v)| !v.passed())
                .map(|(item, v)| json!({"assertion": item.text, "cause": v.cause.name()}))
                .collect(),
        ));
    }
    (
        with_in(row, anc),
        RanItems {
            rich,
            pieces,
            line_clauses,
            checks,
            verdicts,
            said,
            item_by_item: ctx.item_by_item,
        },
    )
}

fn every_subject(env: &Env) -> bool {
    env.reading
        .lowered(env.subject)
        .is_some_and(|lowered| is_every(&lowered.source))
}

fn is_every(source: &Source) -> bool {
    matches!(
        source,
        Source::Root { every: true, .. } | Source::Child { every: true, .. }
    )
}

fn failed_level(env: &Env, anc: &[Anc], cause: Cause, with_unique: bool) -> Evaluation {
    let mut min = min_row(env, 0, &[], Some(cause));
    if every_subject(env) {
        min.failed_items = Some(Value::Array(Vec::new()));
    }
    let unique = unique_ids_row(env.requirement_name, env.requirement, Vec::new(), &[]);
    Evaluation {
        total: 0,
        matching: 0,
        min_subjects: vec![with_in(min, anc)],
        unique_ids: if with_unique {
            vec![with_in(unique, anc)]
        } else {
            Vec::new()
        },
        unique_ancestor_ids: Vec::new(),
        applies: Vec::new(),
        subject_rows: Vec::new(),
    }
}

fn ancestor_level(
    env: &Env,
    ancestor: &str,
    repeated: Vec<Value>,
    locations: &[String],
    anc: &[Anc],
) -> Evaluation {
    let row = unique_ancestor_ids_row(
        env.requirement_name,
        env.requirement,
        ancestor,
        repeated,
        locations,
    );
    Evaluation {
        unique_ancestor_ids: vec![with_in(row, anc)],
        ..Evaluation::default()
    }
}

fn descend<'a>(
    env: &Env<'a>,
    chain: &[String],
    anc: &mut Vec<Anc<'a>>,
    empty: &'a Value,
) -> Vec<Evaluation> {
    let Some(parent) = chain.first() else {
        return match env.reading.lowered(env.subject) {
            Some(lowered) => vec![evaluate_level(env, lowered, anc, empty)],
            None => Vec::new(),
        };
    };
    let unread = |cause: Cause, anc: &[Anc]| {
        vec![
            ancestor_level(env, parent, Vec::new(), &[], anc),
            failed_level(env, anc, cause, anc.is_empty()),
        ]
    };
    if !env.unreadable.is_empty() {
        return unread(Cause::Unusable, anc);
    }
    let Some(lowered) = env.reading.lowered(parent) else {
        return unread(Cause::Unusable, anc);
    };
    let (entries, broken) = match read_entries(env, empty, lowered, anc) {
        Read::Entries { entries, broken } => (entries, broken),
        Read::Failed(cause) => return unread(cause, anc),
    };
    let keyed_child = matches!(
        &lowered.source,
        Source::Child {
            each_of: Some(_),
            ..
        }
    );
    if !keyed_child
        && let Some(cause) = Cause::worst(broken.iter().filter(|b| b.rank == 0).map(|b| b.cause))
    {
        return unread(cause, anc);
    }
    let judged_all = judge(env, lowered, entries, anc);
    let (repeated, id_locations) = repeated_ids(&judged_all);
    let mut first = ancestor_level(env, parent, repeated, &id_locations, anc);
    let faults = id_faults(env, lowered, &judged_all, anc);
    first.unique_ancestor_ids = first
        .unique_ancestor_ids
        .into_iter()
        .map(|row| with_id_faults(row, &faults, env.input))
        .collect();
    let mut out = vec![first];
    for judged in judged_all {
        let mut here = Anc {
            name: parent.clone(),
            id: judged.id.clone(),
            at: judged.entry.at.clone(),
        };
        let cause = match &judged.applied {
            None => Cause::Satisfied,
            Some(applied) => applied.cause,
        };
        if cause == Cause::Satisfied {
            let mut runs = Vec::new();
            for at in judged.entry.at_each() {
                anc.push(Anc { at, ..here.clone() });
                runs.push(descend(env, &chain[1..], anc, empty));
                anc.pop();
            }
            out.extend(merged_evaluations(runs));
        } else if cause != Cause::Value {
            here.name = parent.clone();
            anc.push(here);
            out.push(failed_level(env, anc, cause, false));
            anc.pop();
        }
    }
    out
}

fn merge(evaluations: Vec<Evaluation>) -> Evaluation {
    let mut merged = Evaluation::default();
    for evaluation in evaluations {
        merged.total += evaluation.total;
        merged.matching += evaluation.matching;
        merged.min_subjects.extend(evaluation.min_subjects);
        merged.unique_ids.extend(evaluation.unique_ids);
        merged
            .unique_ancestor_ids
            .extend(evaluation.unique_ancestor_ids);
        merged.applies.extend(evaluation.applies);
        merged.subject_rows.extend(evaluation.subject_rows);
    }
    merged
}

pub(crate) fn chain_of(reading: &Reading, subject: &str) -> Vec<String> {
    let mut chain = Vec::new();
    let mut at = subject.to_string();
    while let Some(parent) = reading.parent_of(&at) {
        if chain.contains(&parent) {
            break;
        }
        chain.push(parent.clone());
        at = parent;
    }
    chain.reverse();
    chain
}

pub fn find_subjects(
    reading: &Reading,
    _policy: &Policy,
    requirement_name: &str,
    requirement: &Requirement,
    input: &Value,
    params: &Value,
) -> Evaluation {
    let SubjectName::Named(subject) = &requirement.subject else {
        return no_subjects(requirement_name, requirement, params);
    };
    if reading.unsupported(subject) {
        return nothing_readable(requirement_name, requirement, params);
    }
    if reading.lowered(subject).is_none() {
        return no_subjects(requirement_name, requirement, params);
    }
    let env = Env {
        reading,
        requirement_name,
        requirement,
        subject,
        checks: read_checks(reading, requirement),
        input,
        params: (!params.is_null()).then_some(params),
        unreadable: unreadable_params(params),
    };
    let empty = &path::ABSENT;
    let chain = chain_of(reading, subject);
    let mut anc = Vec::new();
    let evaluations = descend(&env, &chain, &mut anc, empty);
    if evaluations.iter().all(|e| e.min_subjects.is_empty()) {
        let mut found = none_found(&env);
        found.unique_ancestor_ids = evaluations
            .into_iter()
            .flat_map(|e| e.unique_ancestor_ids)
            .collect();
        return found;
    }
    merge(evaluations)
}

/// An item a subject is read from, in scope or not, with the id and the `in` its rows carry.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Placed {
    pub subject: String,
    pub id: Value,
    pub within: Option<Map<String, Value>>,
    pub location: String,
    pub base: String,
    pub keyed: bool,
}

pub(crate) fn placed(policy: &Value, input: &Value, params: &Value) -> Vec<Placed> {
    let read = Policy::read(policy);
    placed_in(&Reading::of(&read), input, params)
}

pub(crate) fn placed_in(reading: &Reading, input: &Value, params: &Value) -> Vec<Placed> {
    let mut out = Vec::new();
    for subject in reading.infos.keys() {
        if reading.unsupported(subject) {
            continue;
        }
        let requirement = Requirement {
            description: String::new(),
            meta: Value::Null,
            not_an_object: false,
            subject: SubjectName::Named(subject.clone()),
            require: Value::Null,
            min_subjects: Value::Null,
            min_subjects_count: 0,
            checks: BTreeMap::new(),
            checks_count: 0,
            problems: BTreeMap::new(),
        };
        let env = Env {
            reading,
            requirement_name: "",
            requirement: &requirement,
            subject,
            checks: BTreeMap::new(),
            input,
            params: (!params.is_null()).then_some(params),
            unreadable: unreadable_params(params),
        };
        let mut chain = chain_of(reading, subject);
        chain.push(subject.clone());
        placed_below(&env, &chain, &mut Vec::new(), &mut out);
    }
    out
}

fn placed_below<'a>(
    env: &Env<'a>,
    chain: &[String],
    anc: &mut Vec<Anc<'a>>,
    out: &mut Vec<Placed>,
) {
    let Some((name, rest)) = chain.split_first() else {
        return;
    };
    let Some(lowered) = env.reading.lowered(name) else {
        return;
    };
    let Read::Entries { entries, .. } = read_entries(env, &path::ABSENT, lowered, anc) else {
        return;
    };
    for judged in judge(env, lowered, entries, anc) {
        for at in judged.entry.at_each() {
            if rest.is_empty() {
                out.push(Placed {
                    subject: name.clone(),
                    id: judged.id.clone(),
                    within: in_map(anc),
                    location: at.location.render(),
                    base: anc
                        .last()
                        .map_or_else(String::new, |parent| parent.at.location.render()),
                    keyed: judged.entry.key.is_some(),
                });
            } else if judged
                .applied
                .as_ref()
                .is_none_or(|applied| applied.cause == Cause::Satisfied)
            {
                anc.push(Anc {
                    name: name.clone(),
                    id: judged.id.clone(),
                    at,
                });
                placed_below(env, rest, anc, out);
                anc.pop();
            }
        }
    }
}

fn nothing_readable(name: &str, requirement: &Requirement, params: &Value) -> Evaluation {
    let mut evaluation = no_subjects(name, requirement, params);
    for row in &mut evaluation.min_subjects {
        row.cause = Cause::Unusable;
    }
    evaluation
}

fn none_found(env: &Env) -> Evaluation {
    let mut min = min_row(env, 0, &[], None);
    if every_subject(env) {
        min.failed_items = Some(Value::Array(Vec::new()));
    }
    let unique = unique_ids_row(env.requirement_name, env.requirement, Vec::new(), &[]);
    Evaluation {
        total: 0,
        matching: 0,
        min_subjects: vec![min],
        unique_ids: vec![unique],
        unique_ancestor_ids: Vec::new(),
        applies: Vec::new(),
        subject_rows: Vec::new(),
    }
}

mod member;

#[cfg(test)]
mod tests;
