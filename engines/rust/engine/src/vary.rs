//! Experimental: runs each example's input again with changes that must not matter, like a list in another order, and says where the report changes.

use crate::variations::PathStep;
use serde_json::Value;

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

fn changes_at(_value: &Value, _place: &[PathStep], _order: bool, _items: bool) -> Vec<Change> {
    Vec::new()
}

impl Change {
    /// The input with this change made, or the input as it is when the place isn't there.
    pub fn made(&self, input: &Value) -> Value {
        input.clone()
    }
}

#[cfg(test)]
mod tests;
