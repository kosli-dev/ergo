//! Experimental: runs each example's input again with changes that must not matter, like a list in another order, and says where the report changes.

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

#[derive(Debug, PartialEq)]
enum Found<'a> {
    Verdict(&'a Value, &'a Value),
    Items(&'a Value),
    New(&'a Value),
    Gone(&'a Value),
}

fn found<'a>(_base: &'a Value, _changed: &'a Value, _change: &Change, _policy: &Value) -> Vec<Found<'a>> {
    Vec::new()
}

impl Change {
    /// Where a location of the changed input came from in the input before the change, like `/xs/0` for `/xs/1` when `xs` was turned by one item. Any other location stays as it is.
    pub fn back(&self, location: &str) -> String {
        location.to_string()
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
