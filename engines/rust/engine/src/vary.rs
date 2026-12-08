//! Experimental: runs each example's input again with changes that must not matter, like a list in another order, and says where the report changes.

use crate::examples::Example;
use crate::outcome::Region;
use crate::variations::{Edit, PathStep, Variation};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Which lists and objects `ergo test --vary` changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vary {
    /// `none`: no change is run.
    None,
    /// `read`, the default: only the lists and objects the reports show were read.
    #[default]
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
    whole: bool,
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

fn held_whole(input: &Value, location: &str, value: &Value) -> bool {
    match input.pointer(location) {
        Some(at) if at.is_array() || at.is_object() => {
            value == at || value.as_array().is_some_and(|values| values.contains(at))
        }
        _ => false,
    }
}

fn gather(value: &Value, seen: &mut Seen, input: &Value) {
    match value {
        Value::Object(fields) => {
            for (key, inner) in fields {
                if let ("locations", Value::Array(locations)) = (key.as_str(), inner) {
                    for location in locations.iter().filter_map(Value::as_str) {
                        let Some(tokens) = tokens(location) else {
                            continue;
                        };
                        let node = tokens.into_iter().fold(&mut *seen, |node, token| {
                            node.inner.entry(token).or_default()
                        });
                        node.exact = true;
                        node.whole |= held_whole(input, location, &value["value"]);
                    }
                }
                gather(inner, seen, input);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| gather(item, seen, input)),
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

    fn walk(
        &self,
        value: &Value,
        place: &mut Vec<PathStep>,
        seen: &[&Seen],
        out: &mut Vec<Change>,
    ) {
        if !self.on_the_way(place) {
            return;
        }
        if !self.all && seen.iter().any(|seen| seen.whole) {
            let whole = Picking {
                all: true,
                within: self.within,
                skip: self.skip,
            };
            return whole.walk(value, place, seen, out);
        }
        let inner = |key: &str| -> Vec<&Seen> {
            seen.iter().filter_map(|seen| seen.inner.get(key)).collect()
        };
        match value {
            Value::Array(items) => {
                let n = items.len();
                let located = |seen: &Seen| {
                    (0..n)
                        .filter(|index| seen.inner.contains_key(&index.to_string()))
                        .count()
                };
                let order = self.all
                    || seen.iter().any(|seen| {
                        let located = located(seen);
                        seen.exact || (located > 0 && located < n)
                    });
                let add = (self.all || seen.iter().any(|seen| seen.exact || located(seen) == n))
                    && !self.skip.contains(place);
                out.extend(changes_at(value, place, order, add));
                for (index, item) in items.iter().enumerate() {
                    place.push(PathStep::Index(index));
                    self.walk(item, place, &inner(&index.to_string()), out);
                    place.pop();
                }
            }
            Value::Object(fields) => {
                let add = (self.all
                    || seen.iter().any(|seen| {
                        seen.exact || fields.keys().all(|key| seen.inner.contains_key(key))
                    }))
                    && !self.skip.contains(place);
                out.extend(changes_at(value, place, false, add));
                for (key, field) in fields {
                    place.push(PathStep::Key(key.clone()));
                    self.walk(field, place, &inner(key), out);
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
    let seen: Vec<Seen> = rows(report)
        .iter()
        .map(|row| {
            let mut seen = Seen::default();
            gather(row, &mut seen, input);
            seen
        })
        .collect();
    let picking = Picking {
        all: vary == Vary::All,
        within,
        skip,
    };
    let mut out = Vec::new();
    let seen: Vec<&Seen> = seen.iter().collect();
    picking.walk(input, &mut Vec::new(), &seen, &mut out);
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
pub fn inputs(examples: &[Example], vary: Vary) -> Vec<Example> {
    written(examples, vary)
        .into_iter()
        .map(|example| Example {
            name: example.name.clone(),
            input: example.input.clone(),
            params: example.params.clone(),
            outcome: Value::Null,
            input_name: None,
            variations: None,
        })
        .collect()
}

pub(crate) fn written_count(examples: &[Example], vary: Vary) -> usize {
    written(examples, vary).len()
}

fn written(examples: &[Example], vary: Vary) -> Vec<&Example> {
    let mut out: Vec<&Example> = Vec::new();
    if vary == Vary::None {
        return out;
    }
    for example in examples {
        if !out
            .iter()
            .any(|one| one.input == example.input && one.params == example.params)
        {
            out.push(example);
        }
    }
    out
}

pub(crate) struct Base<'a> {
    on: String,
    then: &'static str,
    input: &'a Value,
    params: &'a Value,
    report: &'a Value,
    within: Option<Vec<Vec<PathStep>>>,
    from: Option<(&'a Example, &'a Variation)>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Sort {
    Order,
    Item,
    Field,
}

impl Kind {
    fn sort(&self) -> Sort {
        match self {
            Kind::Rotated(_) | Kind::Reversed => Sort::Order,
            Kind::LastCopiedAtEnd | Kind::FirstCopiedAtStart => Sort::Item,
            Kind::FieldCopied { .. } => Sort::Field,
        }
    }
}

fn made_by(edit: &Edit) -> Option<(Sort, &[PathStep])> {
    match edit {
        Edit::GoesInReverseOrder { path } => Some((Sort::Order, path)),
        Edit::Gets { path, .. } => Some((Sort::Item, path)),
        Edit::AppearsAs { path, .. } => path.split_last().map(|(_, object)| (Sort::Field, object)),
        _ => None,
    }
}

struct Ack {
    made: Vec<(Sort, Vec<PathStep>)>,
    region: Region,
}

type LinesOf<'a> = BTreeMap<&'a str, crate::examples::Changes>;

fn lines_among(lines: &LinesOf, example: &Example, other: &Example) -> Option<bool> {
    let (Some(Some((for_line, when))), Some(Some((other_for, other_when)))) = (
        lines.get(example.name.as_str()),
        lines.get(other.name.as_str()),
    ) else {
        return None;
    };
    if for_line != other_for {
        return None;
    }
    if other_when == when {
        return Some(false);
    }
    (other_when.len() == when.len() + 1
        && (0..other_when.len()).any(|left_out| {
            other_when
                .iter()
                .enumerate()
                .filter(|(at, _)| *at != left_out)
                .map(|(_, line)| line)
                .eq(when.iter())
        }))
    .then_some(true)
}

fn acknowledging(
    policy: &Value,
    keying: &Keying,
    lines: &LinesOf,
    examples: &[Example],
    base: &Base,
) -> Vec<Ack> {
    let mut out = Vec::new();
    for other in examples {
        let Some(Ok(variations)) = &other.variations else {
            continue;
        };
        let edits = variations.iter().flat_map(|one| &one.edits);
        let made: Vec<(Sort, Vec<PathStep>)> = match base.from {
            None if other.input == *base.input && other.params == *base.params => edits
                .filter_map(made_by)
                .map(|(sort, place)| (sort, place.to_vec()))
                .collect(),
            Some((example, variation)) if std::ptr::eq(other, example) => variation
                .edits
                .iter()
                .filter_map(made_by)
                .map(|(sort, place)| {
                    let place = crate::variations::now(&variation.input, &variation.edits, place);
                    (sort, place)
                })
                .collect(),
            Some((example, variation))
                if other.input == example.input
                    && other.params == example.params
                    && lines_among(lines, example, other).is_some() =>
            {
                let one_more = lines_among(lines, example, other) == Some(true);
                edits
                    .filter(|edit| !one_more || !variation.edits.contains(edit))
                    .filter_map(made_by)
                    .map(|(sort, place)| {
                        let place =
                            crate::variations::now(&variation.input, &variation.edits, place);
                        (sort, place)
                    })
                    .collect()
            }
            _ => continue,
        };
        let region =
            crate::examples::checking_in(&other.outcome, base.report, policy, &keying.shape, None)
                .region;
        out.push(Ack { made, region });
    }
    out
}

fn acknowledged(acks: &[Ack], change: &Change, row: &Value) -> bool {
    let requirement = row["requirement"].as_str().unwrap_or_default();
    let check = row["check"].as_str().unwrap_or_default();
    acks.iter().any(|ack| {
        ack.region.covers(requirement, check)
            && ack
                .made
                .iter()
                .any(|(sort, place)| *sort == change.kind.sort() && *place == change.place)
    })
}

fn named_input<'a>(policy: &'a Value, example: &str) -> Option<&'a str> {
    policy["tests"]["examples"]
        .as_array()?
        .iter()
        .find(|one| one["name"] == example)?["input"]
        .as_str()
}

fn bases<'a>(
    policy: &'a Value,
    examples: &'a [Example],
    vary: Vary,
    first: &'a [Value],
) -> Vec<Base<'a>> {
    let ran = crate::examples::run_count(examples);
    let mut out = Vec::new();
    for (example, report) in written(examples, vary)
        .into_iter()
        .zip(&first[ran.min(first.len())..])
    {
        let on = match named_input(policy, &example.name) {
            Some(name) => format!("input {name}"),
            None => format!("the input of example {}", example.name),
        };
        out.push(Base {
            on,
            then: ",",
            input: &example.input,
            params: &example.params,
            report,
            within: None,
            from: None,
        });
    }
    let mut reports = first.iter();
    for example in examples {
        match &example.variations {
            None => {
                reports.next();
            }
            Some(Err(_)) => {}
            Some(Ok(variations)) => {
                for variation in variations {
                    let Some(report) = reports.next() else {
                        return out;
                    };
                    let within = (vary == Vary::Read).then(|| {
                        variation
                            .edits
                            .iter()
                            .map(|edit| {
                                crate::variations::now(
                                    &variation.input,
                                    &variation.edits,
                                    edit.place(),
                                )
                            })
                            .collect()
                    });
                    out.push(Base {
                        on: format!(
                            "the variation of example {} where {}",
                            example.name,
                            variation.changed()
                        ),
                        then: ";",
                        input: &variation.input,
                        params: &example.params,
                        report,
                        within,
                        from: Some((example, variation)),
                    });
                }
            }
        }
    }
    out
}

fn steps_in(input: &Value, location: &str) -> Option<Vec<PathStep>> {
    let mut at = input;
    let mut steps = Vec::new();
    for token in tokens(location)? {
        let step = match at {
            Value::Array(items) => {
                let index = index_of(&token)?;
                at = items.get(index)?;
                PathStep::Index(index)
            }
            Value::Object(fields) => {
                at = fields.get(&token)?;
                PathStep::Key(token)
            }
            _ => return None,
        };
        steps.push(step);
    }
    Some(steps)
}

fn members_by_field(policy: &Value) -> BTreeSet<String> {
    use crate::reading::{Id, Source};
    let read = crate::policy::Policy::read(policy);
    let reading = crate::reading::Reading::of(&read);
    reading
        .infos
        .keys()
        .filter(|name| {
            reading.lowered(name).is_some_and(|lowered| {
                matches!(lowered.id, Some(Id::Path(_) | Id::Value))
                    && matches!(
                        lowered.source,
                        Source::Root { member: true, .. } | Source::Child { member: true, .. }
                    )
            })
        })
        .cloned()
        .collect()
}

fn subject_lists(policy: &Value, base: &Base) -> BTreeSet<Vec<PathStep>> {
    let by_place = crate::ids_by_place(policy);
    let by_field = members_by_field(policy);
    crate::subjects::placed(policy, base.input, base.params)
        .into_iter()
        .filter(|one| !by_place.contains(&one.subject))
        .flat_map(|one| {
            let steps = steps_in(base.input, &one.location).unwrap_or_default();
            let from = steps_in(base.input, &one.base).map_or(0, |steps| steps.len());
            let members = by_field
                .contains(&one.subject)
                .then(|| steps.len().checked_sub(1))
                .flatten()
                .filter(|at| matches!(steps[*at], PathStep::Key(_)));
            (from..steps.len())
                .filter(|at| matches!(steps[*at], PathStep::Index(_)))
                .chain(members)
                .map(|at| steps[..at].to_vec())
                .collect::<Vec<_>>()
        })
        .collect()
}

fn plan<'a>(
    policy: &'a Value,
    examples: &'a [Example],
    vary: Vary,
    first: &'a [Value],
) -> Vec<(Base<'a>, Vec<Change>)> {
    if vary == Vary::None || crate::examples::failed(policy, examples, first) > 0 {
        return Vec::new();
    }
    planned(policy, examples, vary, first)
}

pub(crate) fn planned<'a>(
    policy: &'a Value,
    examples: &'a [Example],
    vary: Vary,
    first: &'a [Value],
) -> Vec<(Base<'a>, Vec<Change>)> {
    if vary == Vary::None {
        return Vec::new();
    }
    bases(policy, examples, vary, first)
        .into_iter()
        .map(|base| {
            let skip = subject_lists(policy, &base);
            let changes = picked(base.input, base.report, vary, base.within.as_deref(), &skip);
            (base, changes)
        })
        .collect()
}

/// The change each run of [runs] makes, in the same order.
pub fn changes(policy: &Value, examples: &[Example], vary: Vary, first: &[Value]) -> Vec<Change> {
    plan(policy, examples, vary, first)
        .into_iter()
        .flat_map(|(_, changes)| changes)
        .collect()
}

/// What a report is built for in the second round, from `first`, the reports of the first round: those of [crate::examples::runs] followed by those of [inputs]. Each run is an input changed once. Nothing with [Vary::None], or while an example fails.
pub fn runs(policy: &Value, examples: &[Example], vary: Vary, first: &[Value]) -> Vec<Example> {
    plan(policy, examples, vary, first)
        .iter()
        .flat_map(|(base, changes)| changes.iter().map(move |change| run_of(base, change)))
        .collect()
}

/// The findings, from `reports`: those of the first round, then those of [runs]. Empty with [Vary::None], or while an example fails.
pub fn findings(
    policy: &Value,
    examples: &[Example],
    vary: Vary,
    reports: &[Value],
) -> Vec<Finding> {
    let ran = crate::examples::run_count(examples) + written_count(examples, vary);
    let first = &reports[..ran.min(reports.len())];
    let plan = Plan::of(policy, examples, vary, first);
    findings_from(&reduced_all(&plan, &reports[first.len()..]))
}

/// What one change of `vary` moved, made from that change's report alone: the text of each row it moved, after those an example acknowledges are left out. [findings_from] gives the findings of every change from these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeFindings {
    base: usize,
    change: String,
    texts: Vec<String>,
}

impl ChangeFindings {
    /// The place, in the bases of its [Plan], of the report its change was made to.
    pub fn base(&self) -> usize {
        self.base
    }

    /// The change made, as [Change::said] says it.
    pub fn change(&self) -> &str {
        &self.change
    }

    /// The text of each row the change moved.
    pub fn texts(&self) -> &[String] {
        &self.texts
    }
}

struct Planned<'a> {
    base: Base<'a>,
    keys: Vec<String>,
    acks: Vec<Ack>,
}

/// Every change of `vary`, with what each is compared with: the reports of the first round, the rows of each and what the examples acknowledge.
pub struct Plan<'a> {
    keying: Option<Keying>,
    bases: Vec<Planned<'a>>,
    changes: Vec<(usize, Change)>,
}

impl<'a> Plan<'a> {
    /// The plan for `first`, the reports of the first round, as in [runs]. No change with [Vary::None], or while an example fails.
    pub fn of(
        policy: &'a Value,
        examples: &'a [Example],
        vary: Vary,
        first: &'a [Value],
    ) -> Plan<'a> {
        Plan::with(policy, examples, plan(policy, examples, vary, first))
    }

    pub(crate) fn with(
        policy: &Value,
        examples: &[Example],
        planned: Vec<(Base<'a>, Vec<Change>)>,
    ) -> Plan<'a> {
        if planned.is_empty() {
            return Plan {
                keying: None,
                bases: Vec::new(),
                changes: Vec::new(),
            };
        }
        let keying = Keying::of(policy);
        let lines: LinesOf = examples
            .iter()
            .map(|one| (one.name.as_str(), crate::examples::lines(policy, &one.name)))
            .collect();
        let mut bases = Vec::new();
        let mut changes = Vec::new();
        for (at, (base, mine)) in planned.into_iter().enumerate() {
            let acks = acknowledging(policy, &keying, &lines, examples, &base);
            let was = Ran {
                input: base.input,
                report: base.report,
            };
            let keys = keys(&was, &keying, base.params, &|at: &str| at.to_string());
            bases.push(Planned { base, keys, acks });
            changes.extend(mine.into_iter().map(|change| (at, change)));
        }
        Plan {
            keying: Some(keying),
            bases,
            changes,
        }
    }

    /// What a report is built for, in the order of the changes: the same as [runs]. Each is [Plan::run], so a caller that builds and reduces one report at a time can ask for one run at a time instead.
    pub fn runs(&self) -> Vec<Example> {
        (0..self.len()).filter_map(|at| self.run(at)).collect()
    }

    /// How many changes the plan has: the length of [Plan::runs].
    pub fn len(&self) -> usize {
        self.changes.len()
    }

    /// Whether the plan has no change.
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// Change `at`, in the order of [Plan::runs]. `None` when there is no change `at`.
    pub fn change(&self, at: usize) -> Option<&Change> {
        self.changes.get(at).map(|(_, change)| change)
    }

    /// The run of change `at`, as [Plan::runs] gives it, built alone. `None` when there is no change `at`.
    pub fn run(&self, at: usize) -> Option<Example> {
        let (index, change) = self.changes.get(at)?;
        Some(run_of(&self.bases[*index].base, change))
    }

    /// Reduces `report`, built on `input`, the input of [Plan::run] `at`, to what its change moved, without building that input again. `None` when there is no change `at`.
    pub fn findings_on(&self, at: usize, input: &Value, report: &Value) -> Option<ChangeFindings> {
        let (index, change) = self.changes.get(at)?;
        let keying = self.keying.as_ref()?;
        let Planned { base, keys, acks } = &self.bases[*index];
        let was = Ran {
            input: base.input,
            report: base.report,
        };
        let now = Ran { input, report };
        let texts = found(&was, keys, &now, change, keying, base.params)
            .into_iter()
            .filter(|one| !acknowledged(acks, change, one.row()))
            .map(|one| format!("on {}{} {}", base.on, base.then, said(&one, &keying.shape)))
            .collect();
        Some(ChangeFindings {
            base: *index,
            change: change.said(),
            texts,
        })
    }

    /// Builds the input of change `at` once, its report with `build`, and reduces that report to what the change moved, keeping neither. `None` when there is no change `at`.
    pub fn findings_by(
        &self,
        at: usize,
        build: impl Fn(&Example) -> Value,
    ) -> Option<ChangeFindings> {
        let run = self.run(at)?;
        self.findings_on(at, &run.input, &build(&run))
    }

    /// Reduces `report`, built for run `at` of [Plan::runs], to what its change moved. `None` when there is no run `at`. It builds the input of run `at` again: a caller that holds it gives it to [Plan::findings_on] instead.
    pub fn findings_of(&self, at: usize, report: &Value) -> Option<ChangeFindings> {
        let run = self.run(at)?;
        self.findings_on(at, &run.input, report)
    }

    /// Takes back the findings of change `at`, as [ChangeFindings::base], [ChangeFindings::change] and [ChangeFindings::texts] gave them, for a caller that kept them apart from the plan. Fails, like `the findings of change 12 don't match the plan`, when there is no change `at` or its base or change differs.
    pub fn finding(
        &self,
        at: usize,
        base: usize,
        change: &str,
        texts: Vec<String>,
    ) -> Result<ChangeFindings, String> {
        match self.changes.get(at) {
            Some((index, made)) if *index == base && made.said() == change => Ok(ChangeFindings {
                base,
                change: change.to_string(),
                texts,
            }),
            _ => Err(format!("the findings of change {at} don't match the plan")),
        }
    }
}

fn run_of(base: &Base, change: &Change) -> Example {
    Example {
        name: base.on.clone(),
        input: change.made(base.input),
        params: base.params.clone(),
        outcome: Value::Null,
        input_name: None,
        variations: None,
    }
}

/// The findings of every change, from what [Plan::findings_of] gave for each, in the order of the runs.
pub fn findings_from(reduced: &[ChangeFindings]) -> Vec<Finding> {
    reduced
        .chunk_by(|one, other| one.base == other.base)
        .flat_map(|group| {
            let mut mine: Vec<Finding> = Vec::new();
            for one in group {
                for text in &one.texts {
                    match mine.iter_mut().find(|finding| finding.text == *text) {
                        Some(finding) if finding.changes.contains(&one.change) => {}
                        Some(finding) => finding.changes.push(one.change.clone()),
                        None => mine.push(Finding {
                            text: text.clone(),
                            changes: vec![one.change.clone()],
                        }),
                    }
                }
            }
            mine
        })
        .collect()
}

pub(crate) fn reduced_all(plan: &Plan, second: &[Value]) -> Vec<ChangeFindings> {
    (0..plan.changes.len())
        .filter_map(|at| plan.findings_of(at, second.get(at).unwrap_or(&Value::Null)))
        .collect()
}

fn verb(row: &Value) -> &'static str {
    if row["passed"] == true {
        "passes"
    } else {
        "fails"
    }
}

fn cause_words(row: &Value, named: bool) -> String {
    match named {
        true => format!(" with cause {}", row["cause"].as_str().unwrap_or("none")),
        false => String::new(),
    }
}

fn said(found: &Found, shape: &crate::Shape) -> String {
    let check_of = |row: &Value| {
        format!(
            "{} of {}",
            row["check"].as_str().unwrap_or_default(),
            row["requirement"].as_str().unwrap_or_default()
        )
    };
    let subject = |row: &Value| {
        crate::outcome::row_subject_words_quoted(row, shape, &crate::outcome::json_quoted)
    };
    match found {
        Found::Verdict(was, now) => {
            let causes = was["passed"] != true && now["passed"] != true;
            format!(
                "{} {} {}{}, but {} it{}",
                subject(was),
                verb(was),
                check_of(was),
                cause_words(was, causes),
                verb(now),
                cause_words(now, causes)
            )
        }
        Found::Items(was) => format!(
            "{} fails {}, but on other items",
            subject(was),
            check_of(was)
        ),
        Found::New(now) => format!(
            "{} has no row for {}, but fails it",
            subject(now),
            check_of(now)
        ),
        Found::Gone(was) => format!(
            "{} {} {}, but has no row for it",
            subject(was),
            verb(was),
            check_of(was)
        ),
    }
}

#[derive(Debug, PartialEq)]
enum Found<'a> {
    Verdict(&'a Value, &'a Value),
    Items(&'a Value),
    New(&'a Value),
    Gone(&'a Value),
}

impl<'a> Found<'a> {
    fn row(&self) -> &'a Value {
        match self {
            Found::Verdict(row, _) | Found::Items(row) | Found::New(row) | Found::Gone(row) => row,
        }
    }
}

fn rows(report: &Value) -> &[Value] {
    report["results"].as_array().map_or(&[], Vec::as_slice)
}

fn place_key(subject: &str, id: &Value, within: &Value) -> String {
    serde_json::to_string(&(subject, id, within)).unwrap_or_default()
}

pub(crate) struct Keying {
    reading: crate::reading::Reading,
    shape: crate::Shape,
    by_place: BTreeSet<String>,
    chains: BTreeMap<String, Vec<String>>,
}

impl Keying {
    pub(crate) fn of(policy: &Value) -> Keying {
        let read = crate::policy::Policy::read(policy);
        let reading = crate::reading::Reading::of(&read);
        let by_place = crate::places_in(&reading);
        let chains = reading
            .infos
            .keys()
            .map(|name| (name.clone(), crate::subjects::chain_of(&reading, name)))
            .collect();
        Keying {
            shape: crate::Shape::read(policy, &reading),
            reading,
            by_place,
            chains,
        }
    }
}

fn keys(ran: &Ran, keying: &Keying, params: &Value, back: &dyn Fn(&str) -> String) -> Vec<String> {
    let mut by_place = keying.by_place.clone();
    let chains = &keying.chains;
    let mut at: BTreeMap<String, String> = BTreeMap::new();
    for one in crate::subjects::placed_in(&keying.reading, ran.input, params) {
        let within = serde_json::to_value(&one.within).unwrap_or_default();
        if one.keyed {
            by_place.insert(one.subject.clone());
        }
        at.entry(place_key(&one.subject, &one.id, &within))
            .or_insert(one.location);
    }
    let place = |subject: &str, id: &Value, within: &Value| {
        at.get(&place_key(subject, id, within)).map(|at| back(at))
    };
    rows(ran.report)
        .iter()
        .map(|row| {
            let kind = row["subject"]["type"].as_str().unwrap_or_default();
            let id = &row["subject"]["id"];
            let within = &row["subject"]["in"];
            let mine = (by_place.contains(kind) && !id.is_null())
                .then(|| place(kind, id, within))
                .flatten();
            let (who, under) = match mine {
                Some(at) => (json!({"place": at}), Value::Null),
                None => {
                    let chain = chains.get(kind).map_or(&[][..], Vec::as_slice);
                    let parent = within
                        .as_object()
                        .filter(|_| chain.iter().any(|one| by_place.contains(one)))
                        .zip(chain.last())
                        .and_then(|(map, parent)| {
                            let mut rest = map.clone();
                            let id = rest.remove(parent)?;
                            let rest = match rest.is_empty() {
                                true => Value::Null,
                                false => Value::Object(rest),
                            };
                            place(parent, &id, &rest)
                        });
                    (
                        json!({"id": id}),
                        parent.map_or_else(|| within.clone(), |at| json!({"place": at})),
                    )
                }
            };
            serde_json::to_string(&(&row["requirement"], &row["check"], kind, who, under))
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

struct Ran<'a> {
    input: &'a Value,
    report: &'a Value,
}

fn found<'a>(
    was: &Ran<'a>,
    was_keys: &[String],
    now: &Ran<'a>,
    change: &Change,
    keying: &Keying,
    params: &Value,
) -> Vec<Found<'a>> {
    let (base, changed) = (was.report, now.report);
    let same = |at: &str| at.to_string();
    let back = |at: &str| change.back(at);
    let mut before: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for (key, row) in was_keys.iter().cloned().zip(rows(base)) {
        if !before.contains_key(&key) {
            order.push(key.clone());
        }
        before.entry(key).or_default().push(row);
    }
    let mut after: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    let mut later: Vec<String> = Vec::new();
    for (key, row) in keys(now, keying, params, &back)
        .into_iter()
        .zip(rows(changed))
    {
        if !after.contains_key(&key) {
            later.push(key.clone());
        }
        after.entry(key).or_default().push(row);
    }
    let sign = |row: &Value, back: &dyn Fn(&str) -> String| {
        (
            row["passed"].to_string(),
            row["cause"].to_string(),
            items_of(row, back),
        )
    };
    let mut left: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    let mut out = Vec::new();
    for key in later {
        let was_rows = before.get(&key).map_or(&[][..], Vec::as_slice);
        let mut unmatched: Vec<&Value> = was_rows.to_vec();
        let mut moved: Vec<&Value> = Vec::new();
        for row in &after[&key] {
            let mine = sign(row, &back);
            match unmatched.iter().position(|was| sign(was, &same) == mine) {
                Some(at) => {
                    unmatched.remove(at);
                }
                None => moved.push(row),
            }
        }
        let mut pairs = unmatched.clone().into_iter();
        for row in moved {
            let Some(was) = pairs.next().or(was_rows.last().copied()) else {
                if row["passed"] != true {
                    out.push(Found::New(row));
                }
                continue;
            };
            unmatched.retain(|one| !std::ptr::eq(*one, was));
            if was["passed"] != row["passed"] || was["cause"] != row["cause"] {
                out.push(Found::Verdict(was, row));
            } else if was["passed"] != true && items_of(was, &same) != items_of(row, &back) {
                out.push(Found::Items(was));
            }
        }
        left.insert(key, unmatched);
    }
    for key in order {
        let gone = left.get(&key).map_or(&before[&key][..], Vec::as_slice);
        out.extend(gone.iter().map(|row| Found::Gone(row)));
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
    /// What the change does, with the place named as a path from the input, like `when deployments goes in reverse order` or `when the first 2 items of deployments move to the end`.
    pub fn said(&self) -> String {
        let place = crate::variations::name(&self.place, false);
        match &self.kind {
            Kind::Rotated(1) => format!("when the first item of {place} moves to the end"),
            Kind::Rotated(by) => format!("when the first {by} items of {place} move to the end"),
            Kind::Reversed => format!("when {place} goes in reverse order"),
            Kind::LastCopiedAtEnd => {
                format!("when {place} gets a copy of its last item at the end")
            }
            Kind::FirstCopiedAtStart => {
                format!("when {place} gets a copy of its first item at the start")
            }
            Kind::FieldCopied { key, copy } => {
                let at = |field: &str| {
                    let mut steps = self.place.clone();
                    steps.push(PathStep::Key(field.to_string()));
                    crate::variations::name(&steps, false)
                };
                format!("when {} appears as a copy of {}", at(copy), at(key))
            }
        }
    }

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
        steps
            .iter()
            .map(|step| format!("/{}", escaped(step)))
            .collect()
    }

    /// Where the copy this change adds sits in the changed input, like `/xs/2` when the last of two items of `xs` is copied at the end, and `None` for a change that copies no item.
    pub fn copy(&self) -> Option<String> {
        let at = match self.kind {
            Kind::LastCopiedAtEnd => self.size,
            Kind::FirstCopiedAtStart => 0,
            _ => return None,
        };
        let mut steps = self.place.clone();
        steps.push(PathStep::Index(at));
        Some(
            steps
                .iter()
                .map(|step| format!("/{}", escaped(&token(step))))
                .collect(),
        )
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
