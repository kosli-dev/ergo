//! Builds an Ergo report from a policy, an input and params, all as JSON.
//!
//! The report says whether the input is compliant and why. Its shape is
//! described by `spec/report/schema.json`.
//!
//! ```
//! use ergo_policy_engine::{SPEC, report, violations};
//! use serde_json::json;
//!
//! let policy = json!({
//!     "ergo_spec": SPEC,
//!     "subjects": {"deployment": {"from": "deployments"}},
//!     "requirements": {
//!         "approved": {
//!             "subject": "deployment",
//!             "checks": {"has approvals": "approvals is at least 2"}
//!         }
//!     }
//! });
//! let input = json!({"deployments": [{"approvals": 1}]});
//!
//! let report = report(&input, &policy, &json!({}));
//! assert_eq!(report["compliant"], json!(false));
//! assert_eq!(violations(&report).as_array().unwrap().len(), 1);
//! ```

#![warn(missing_docs)]

mod cause;
mod checks;
pub mod examples;
mod for_parts;
mod lower;
mod name;
mod names;
mod number;
mod ops;
pub mod outcome;
mod parts;
mod path;
mod policy;
pub mod pretty;
mod reading;
mod report;
mod sentence_problems;
mod subjects;
mod value;
mod variations;
pub mod vary;
pub mod yaml;

use policy::{Policy, Problems};
pub use policy::{SPEC, unknown_fields};
use report::Evaluation;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn report_with(
    input: &Value,
    policy: &Value,
    params: &Value,
    extra_problems: &BTreeMap<String, Problems>,
) -> Value {
    let read = Policy::read(policy);
    let reading = reading::Reading::of(&read);
    let evaluations: BTreeMap<String, Evaluation> = read
        .requirements
        .iter()
        .map(|(name, requirement)| {
            (
                name.clone(),
                subjects::find_subjects(&reading, &read, name, requirement, input, params),
            )
        })
        .collect();
    sorted(report::assemble_with(
        &read,
        &reading,
        extra_problems,
        &evaluations,
        input,
        params,
    ))
}

fn sorted(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        Value::Number(number) => Value::Number(value::plain_number(&number)),
        other => other,
    }
}

/// Builds the report for `policy` applied to `input`.
///
/// `params` holds the values a policy reads as `$params`. Pass `Value::Null`
/// or an empty object when the policy has none. The report is a JSON object
/// that follows `spec/report/schema.json`. A policy that can't be read still
/// gives a report, and says what is wrong with it.
///
/// Every number in the report is written plain: no exponent and no trailing
/// zeros, so `1.50` is `1.5` and `1e2` is `100`. The same policy, input and
/// params always give the same report, byte for byte, whatever order the
/// policy was written in.
pub fn report(input: &Value, policy: &Value, params: &Value) -> Value {
    report_with(input, policy, params, &BTreeMap::new())
}

/// Lists each sentence of `policy` that doesn't read, with where the reading stopped.
///
/// It reads the policy's sentences as `ergo-policy-sentences` does, and isn't
/// part of the report: the report still says only `doesn't parse`. It returns
/// a JSON array with one object for each problem: `place`, the JSON pointer of
/// the sentence in the policy, `message`, `column`, where the reading stopped,
/// counted in characters of the trimmed sentence from 1 (`null` when the
/// message names none), and `expected`, the words the sentence could have
/// taken there. Only `doesn't parse` has expected words. The list is sorted by
/// place, and the same policy gives the same bytes whatever order it was
/// written in.
///
/// ```
/// use ergo_policy_engine::sentence_problems;
/// use serde_json::json;
///
/// let policy = json!({"requirements": {"r": {"checks": {
///     "c": {"assert": "approved_by is a non empty string"}
/// }}}});
/// assert_eq!(
///     sentence_problems(&policy),
///     json!([{
///         "place": "/requirements/r/checks/c/assert",
///         "message": "doesn't parse",
///         "column": 18,
///         "expected": ["boolean", "list", "non-empty", "number", "object", "string"]
///     }])
/// );
/// ```
pub fn sentence_problems(policy: &Value) -> Value {
    sentence_problems::of(policy)
}

/// The subjects whose ids a row of `subject` carries under `in`, parent first.
///
/// Only the policy's `subjects` are read. With `file` read from
/// `every commit.files` and `commit` from `every "pull request".commits`, the
/// ancestors of `file` are `["commit", "pull request"]`. A subject that narrows
/// another has that subject's ancestors. A subject read from the input, or one
/// the policy doesn't have, has none.
pub fn ancestors(policy: &Value, subject: &str) -> Vec<String> {
    let read = Policy::read(policy);
    let reading = reading::Reading::of(&read);
    let mut chain = subjects::chain_of(&reading, subject);
    chain.reverse();
    chain
}

pub(crate) fn ids_by_place(policy: &Value) -> BTreeSet<String> {
    let read = Policy::read(policy);
    places_in(&reading::Reading::of(&read))
}

pub(crate) fn places_in(reading: &reading::Reading) -> BTreeSet<String> {
    reading
        .infos
        .keys()
        .filter(|name| {
            reading.lowered(name).is_some_and(|lowered| {
                matches!(
                    lowered.id,
                    Some(reading::Id::Position | reading::Id::Location)
                )
            })
        })
        .cloned()
        .collect()
}

#[cfg(test)]
thread_local! {
    pub(crate) static CALLS: std::cell::RefCell<BTreeMap<&'static str, usize>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
}

#[cfg(test)]
pub(crate) fn called(name: &'static str) {
    CALLS.with(|calls| *calls.borrow_mut().entry(name).or_default() += 1);
}

pub(crate) struct Shape {
    pub(crate) positions: BTreeSet<String>,
    chains: BTreeMap<String, Vec<String>>,
    subjects: Vec<String>,
    requirements: BTreeMap<String, (String, Vec<String>)>,
}

impl Shape {
    pub(crate) fn of(policy: &Value) -> Shape {
        Shape::read(policy, &reading::Reading::of(&Policy::read(policy)))
    }

    pub(crate) fn read(policy: &Value, reading: &reading::Reading) -> Shape {
        let positions = positions_in(reading);
        let chains = reading
            .infos
            .keys()
            .map(|name| {
                let mut chain = subjects::chain_of(reading, name);
                chain.reverse();
                (name.clone(), chain)
            })
            .collect();
        let owned = |names: Vec<&str>| names.into_iter().map(str::to_string).collect();
        let subjects = owned(outcome::names(&policy["subjects"]));
        let requirements = policy["requirements"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, requirement)| {
                let own = requirement["subject"].as_str().unwrap_or_default();
                let checks = owned(outcome::names(&requirement["checks"]));
                (name.clone(), (own.to_string(), checks))
            })
            .collect();
        Shape {
            positions,
            chains,
            subjects,
            requirements,
        }
    }

    pub(crate) fn subjects(&self) -> Vec<&str> {
        self.subjects.iter().map(String::as_str).collect()
    }

    pub(crate) fn own(&self, requirement: &str) -> &str {
        self.requirements
            .get(requirement)
            .map_or("", |(own, _)| own.as_str())
    }

    pub(crate) fn checks(&self, requirement: &str) -> Vec<&str> {
        self.requirements
            .get(requirement)
            .map(|(_, checks)| checks.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    pub(crate) fn ancestors(&self, subject: &str) -> Vec<String> {
        self.chains.get(subject).cloned().unwrap_or_default()
    }
}

/// The subjects of `policy` whose id comes from `its position`, their own or
/// the one of the subject they narrow.
pub fn ids_by_position(policy: &Value) -> BTreeSet<String> {
    let read = Policy::read(policy);
    positions_in(&reading::Reading::of(&read))
}

fn positions_in(reading: &reading::Reading) -> BTreeSet<String> {
    reading
        .infos
        .keys()
        .filter(|name| {
            reading
                .lowered(name)
                .is_some_and(|lowered| lowered.id == Some(reading::Id::Position))
        })
        .cloned()
        .collect()
}

/// Lists what failed in a report made by [`report`].
///
/// It returns a JSON array with one entry for each failed check. The array is
/// empty when the report is compliant. Numbers are written plain, as in the
/// report, and the same report always gives the same bytes.
pub fn violations(report: &Value) -> Value {
    sorted(report::violations(report))
}

#[cfg(test)]
mod tests;
