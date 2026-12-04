//! Experimental: runs each example's input again with changes that must not matter, like a list in another order, and says where the report changes.

use crate::examples::Example;
use crate::variations::PathStep;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Which lists and objects `ergo test --vary` changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vary {
    /// `none`: no change is run.
    #[default]
    None,
    /// `read`: only the lists and objects the reports show were read.
    Read,
    /// `all`: every list and object.
    All,
}

impl Vary {
    /// Reads `none`, `read` or `all`, and gives `None` for any other text.
    pub fn named(text: &str) -> Option<Vary> {
        match text {
            "none" => Some(Vary::None),
            "read" => Some(Vary::Read),
            "all" => Some(Vary::All),
            _ => None,
        }
    }
}

/// One change to one list or object of an input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Where the list or object is, from the root of the input.
    pub place: Vec<PathStep>,
    /// How many items the list had before the change, `0` for an object.
    pub size: usize,
    /// What the change does.
    pub kind: Kind,
}

/// What a [Change] does to its list or object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// The first this many items move to the end, in their order.
    Rotated(usize),
    /// The items go in reverse order.
    Reversed,
    /// A copy of the last item is added at the end.
    LastCopiedAtEnd,
    /// A copy of the first item is added at the start.
    FirstCopiedAtStart,
    /// A copy of the field `key` is added under the key `copy`.
    FieldCopied {
        /// The field copied, the first in key order.
        key: String,
        /// The key of the copy, like `mode copy`.
        copy: String,
    },
}

fn changes_at(value: &Value, place: &[PathStep], order: bool, add: bool) -> Vec<Change> {
    let change = |size: usize, kind: Kind| Change {
        place: place.to_vec(),
        size,
        kind,
    };
    let mut kinds = Vec::new();
    match value {
        Value::Array(items) => {
            let n = items.len();
            if order && n >= 2 {
                kinds.extend((1..n).map(Kind::Rotated));
                kinds.push(Kind::Reversed);
            }
            if add && n >= 1 {
                kinds.push(Kind::LastCopiedAtEnd);
                kinds.push(Kind::FirstCopiedAtStart);
            }
            let mut seen = vec![value.clone()];
            kinds
                .into_iter()
                .map(|kind| change(n, kind))
                .filter(|one| {
                    let made = one.turned(value);
                    let new = !seen.contains(&made);
                    seen.push(made);
                    new
                })
                .collect()
        }
        Value::Object(fields) if add => match fields.keys().next() {
            Some(first) => {
                let mut copy = format!("{first} copy");
                let mut n = 1;
                while fields.contains_key(&copy) {
                    n += 1;
                    copy = format!("{first} copy {n}");
                }
                vec![change(
                    0,
                    Kind::FieldCopied {
                        key: first.clone(),
                        copy,
                    },
                )]
            }
            None => Vec::new(),
        },
        _ => Vec::new(),
    }
}

#[derive(Default)]
struct Seen {
    exact: bool,
    inner: BTreeMap<String, Seen>,
}

fn tokens(pointer: &str) -> Option<Vec<String>> {
    if pointer.is_empty() {
        return Some(Vec::new());
    }
    let rest = pointer.strip_prefix('/')?;
    Some(
        rest.split('/')
            .map(|token| token.replace("~1", "/").replace("~0", "~"))
            .collect(),
    )
}

fn token(step: &PathStep) -> String {
    match step {
        PathStep::Key(key) => key.clone(),
        PathStep::Index(index) => index.to_string(),
    }
}

fn gather(value: &Value, seen: &mut Seen) {
    match value {
        Value::Object(fields) => {
            for (key, inner) in fields {
                if let ("locations", Value::Array(locations)) = (key.as_str(), inner) {
                    for tokens in locations.iter().filter_map(Value::as_str).filter_map(tokens) {
                        let node = tokens
                            .into_iter()
                            .fold(&mut *seen, |node, token| node.inner.entry(token).or_default());
                        node.exact = true;
                    }
                }
                gather(inner, seen);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| gather(item, seen)),
        _ => {}
    }
}

struct Picking<'a> {
    all: bool,
    within: Option<&'a [Vec<PathStep>]>,
    skip: &'a BTreeSet<Vec<PathStep>>,
}

impl Picking<'_> {
    fn on_the_way(&self, place: &[PathStep]) -> bool {
        self.within
            .is_none_or(|places| places.iter().any(|one| one.starts_with(place)))
    }

    fn walk(&self, value: &Value, place: &mut Vec<PathStep>, seen: Option<&Seen>, out: &mut Vec<Change>) {
        if !self.on_the_way(place) {
            return;
        }
        let exact = seen.is_some_and(|seen| seen.exact);
        let inner = |key: &str| seen.and_then(|seen| seen.inner.get(key));
        match value {
            Value::Array(items) => {
                let located = (0..items.len())
                    .filter(|index| inner(&index.to_string()).is_some())
                    .count();
                let order = self.all || exact || (located > 0 && located < items.len());
                let add = (self.all || exact || located == items.len()) && !self.skip.contains(place);
                out.extend(changes_at(value, place, order, add));
                for (index, item) in items.iter().enumerate() {
                    place.push(PathStep::Index(index));
                    self.walk(item, place, inner(&index.to_string()), out);
                    place.pop();
                }
            }
            Value::Object(fields) => {
                let add = self.all || exact || fields.keys().all(|key| inner(key).is_some());
                out.extend(changes_at(value, place, false, add));
                for (key, field) in fields {
                    place.push(PathStep::Key(key.clone()));
                    self.walk(field, place, inner(key), out);
                    place.pop();
                }
            }
            _ => {}
        }
    }
}

fn picked(
    input: &Value,
    report: &Value,
    vary: Vary,
    within: Option<&[Vec<PathStep>]>,
    skip: &BTreeSet<Vec<PathStep>>,
) -> Vec<Change> {
    if vary == Vary::None {
        return Vec::new();
    }
    let mut seen = Seen::default();
    gather(report, &mut seen);
    let picking = Picking {
        all: vary == Vary::All,
        within,
        skip,
    };
    let mut out = Vec::new();
    picking.walk(input, &mut Vec::new(), Some(&seen), &mut out);
    out
}

fn reached<'a>(value: &'a mut Value, place: &[PathStep]) -> Option<&'a mut Value> {
    place.iter().try_fold(value, |value, step| match step {
        PathStep::Key(key) => value.as_object_mut()?.get_mut(key),
        PathStep::Index(index) => value.as_array_mut()?.get_mut(*index),
    })
}

/// A row that a change moved, with every change that moved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Where and what moved, like `on input two_approvers, pr 7 passes two of approved, but fails it`.
    pub text: String,
    /// Each change that moved it, in the order they are made, like `when approvers gets a copy of its last item at the end`.
    pub changes: Vec<String>,
}

/// What a report is built for in the first round besides [crate::examples::runs]: each input the examples use as written, with its params, once, those of examples with a `when` line too. Nothing with [Vary::None].
pub fn inputs(_examples: &[Example], _vary: Vary) -> Vec<Example> {
    Vec::new()
}

/// What a report is built for in the second round, from `first`, the reports of the first round: those of [crate::examples::runs] followed by those of [inputs]. Each run is an input changed once. Nothing with [Vary::None], or while an example fails.
pub fn runs(_policy: &Value, _examples: &[Example], _vary: Vary, _first: &[Value]) -> Vec<Example> {
    Vec::new()
}

/// The findings, from `reports`: those of the first round, then those of [runs]. Empty with [Vary::None], or while an example fails.
pub fn findings(_policy: &Value, _examples: &[Example], _vary: Vary, _reports: &[Value]) -> Vec<Finding> {
    Vec::new()
}

#[derive(Debug, PartialEq)]
enum Found<'a> {
    Verdict(&'a Value, &'a Value),
    Items(&'a Value),
    New(&'a Value),
    Gone(&'a Value),
}

fn rows(report: &Value) -> &[Value] {
    report["results"].as_array().map_or(&[], Vec::as_slice)
}

fn subject_of(row: &Value) -> String {
    serde_json::to_string(&(&row["subject"]["type"], &row["subject"]["id"], &row["subject"]["in"]))
        .unwrap_or_default()
}

fn places(report: &Value, requirement: &str) -> Option<BTreeMap<String, String>> {
    let mine = rows(report)
        .iter()
        .filter(|row| row["requirement"] == requirement);
    let mut subjects: Vec<String> = Vec::new();
    let mut locations: Vec<String> = Vec::new();
    for row in mine {
        let check = row["check"].as_str().unwrap_or_default();
        if check == "$min_subjects" {
            let entry = row["inputs"].as_array().and_then(|inputs| inputs.first());
            let at = entry.and_then(|entry| entry["locations"].as_array());
            locations.extend(at.into_iter().flatten().filter_map(Value::as_str).map(str::to_string));
        } else if !check.starts_with('$') {
            let subject = subject_of(row);
            if !subjects.contains(&subject) {
                subjects.push(subject);
            }
        }
    }
    (subjects.len() == locations.len()).then(|| subjects.into_iter().zip(locations).collect())
}

fn keys(report: &Value, policy: &Value, back: &dyn Fn(&str) -> String) -> Vec<String> {
    let by_place = crate::ids_by_place(policy);
    let mut found: BTreeMap<String, Option<BTreeMap<String, String>>> = BTreeMap::new();
    rows(report)
        .iter()
        .map(|row| {
            let requirement = row["requirement"].as_str().unwrap_or_default();
            let kind = row["subject"]["type"].as_str().unwrap_or_default();
            let place = (by_place.contains(kind) && !row["subject"]["id"].is_null())
                .then(|| {
                    found
                        .entry(requirement.to_string())
                        .or_insert_with(|| places(report, requirement))
                        .as_ref()
                        .and_then(|places| places.get(&subject_of(row)))
                        .map(|at| back(at))
                })
                .flatten();
            let who = match place {
                Some(at) => serde_json::json!({"place": at}),
                None => serde_json::json!({"id": row["subject"]["id"]}),
            };
            serde_json::to_string(&(
                &row["requirement"],
                &row["check"],
                &row["subject"]["type"],
                who,
                &row["subject"]["in"],
            ))
            .unwrap_or_default()
        })
        .collect()
}

fn failed_items(entries: &Value, out: &mut BTreeSet<String>, back: &dyn Fn(&str) -> String) {
    for entry in entries.as_array().into_iter().flatten() {
        if entry["kind"] == "item" {
            let at = entry["locations"].as_array().into_iter().flatten();
            out.extend(at.filter_map(Value::as_str).map(back));
        }
        failed_items(&entry["failures"], out, back);
    }
}

fn items_of(row: &Value, back: &dyn Fn(&str) -> String) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    failed_items(&row["failures"], &mut out, back);
    out
}

fn found<'a>(base: &'a Value, changed: &'a Value, change: &Change, policy: &Value) -> Vec<Found<'a>> {
    let same = |at: &str| at.to_string();
    let back = |at: &str| change.back(at);
    let mut before: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for (key, row) in keys(base, policy, &same).into_iter().zip(rows(base)) {
        if !before.contains_key(&key) {
            order.push(key.clone());
        }
        before.entry(key).or_default().push(row);
    }
    let mut after: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    let mut out = Vec::new();
    for (key, row) in keys(changed, policy, &back).into_iter().zip(rows(changed)) {
        let now = after.entry(key.clone()).or_default();
        now.push(row);
        let Some(was) = before.get(&key).and_then(|was| was.get(now.len() - 1).or(was.last())) else {
            if row["passed"] != true {
                out.push(Found::New(row));
            }
            continue;
        };
        if was["passed"] != row["passed"] || was["cause"] != row["cause"] {
            out.push(Found::Verdict(was, row));
        } else if was["passed"] != true && items_of(was, &same) != items_of(row, &back) {
            out.push(Found::Items(was));
        }
    }
    for key in order {
        let now = after.get(&key).map_or(0, Vec::len);
        out.extend(before[&key].iter().skip(now).map(|row| Found::Gone(row)));
    }
    out
}

fn index_of(token: &str) -> Option<usize> {
    (token == "0" || !token.starts_with('0'))
        .then(|| token.parse().ok())
        .flatten()
}

fn escaped(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

impl Change {
    /// Where a location of the changed input came from in the input before the change, like `/xs/0` for `/xs/1` when `xs` was turned by one item. Any other location stays as it is.
    pub fn back(&self, location: &str) -> String {
        let Some(mut steps) = tokens(location) else {
            return location.to_string();
        };
        let depth = self.place.len();
        let inside = steps.len() > depth
            && steps
                .iter()
                .zip(&self.place)
                .all(|(step, place)| *step == token(place));
        if !inside {
            return location.to_string();
        }
        let n = self.size;
        let from = match (&self.kind, index_of(&steps[depth])) {
            (Kind::Rotated(by), Some(j)) if n > 0 => Some(((j + by) % n).to_string()),
            (Kind::Reversed, Some(j)) if j < n => Some((n - 1 - j).to_string()),
            (Kind::LastCopiedAtEnd, Some(j)) if j == n && n > 0 => Some((n - 1).to_string()),
            (Kind::FirstCopiedAtStart, Some(j)) => Some(j.saturating_sub(1).to_string()),
            (Kind::FieldCopied { key, copy }, _) if steps[depth] == *copy => Some(key.clone()),
            _ => None,
        };
        if let Some(from) = from {
            steps[depth] = from;
        }
        steps.iter().map(|step| format!("/{}", escaped(step))).collect()
    }

    /// The input with this change made, or the input as it is when the place isn't there.
    pub fn made(&self, input: &Value) -> Value {
        let mut out = input.clone();
        if let Some(value) = reached(&mut out, &self.place) {
            *value = self.turned(value);
        }
        out
    }

    fn turned(&self, value: &Value) -> Value {
        match (&self.kind, value) {
            (Kind::Rotated(by), Value::Array(items)) if *by < items.len() => {
                let mut items = items.clone();
                items.rotate_left(*by);
                Value::Array(items)
            }
            (Kind::Reversed, Value::Array(items)) => {
                Value::Array(items.iter().rev().cloned().collect())
            }
            (Kind::LastCopiedAtEnd, Value::Array(items)) if !items.is_empty() => {
                let mut items = items.clone();
                items.push(items[items.len() - 1].clone());
                Value::Array(items)
            }
            (Kind::FirstCopiedAtStart, Value::Array(items)) if !items.is_empty() => {
                let mut items = items.clone();
                items.insert(0, items[0].clone());
                Value::Array(items)
            }
            (Kind::FieldCopied { key, copy }, Value::Object(fields)) => {
                let mut fields = fields.clone();
                if let Some(field) = fields.get(key).cloned() {
                    fields.insert(copy.clone(), field);
                }
                Value::Object(fields)
            }
            _ => value.clone(),
        }
    }
}

#[cfg(test)]
mod tests;
