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

fn picked(
    _input: &Value,
    _report: &Value,
    _vary: Vary,
    _within: Option<&[Vec<PathStep>]>,
    _skip: &BTreeSet<Vec<PathStep>>,
) -> Vec<Change> {
    Vec::new()
}

fn reached<'a>(value: &'a mut Value, place: &[PathStep]) -> Option<&'a mut Value> {
    place.iter().try_fold(value, |value, step| match step {
        PathStep::Key(key) => value.as_object_mut()?.get_mut(key),
        PathStep::Index(index) => value.as_array_mut()?.get_mut(*index),
    })
}

impl Change {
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
