use super::clause::{self, Clause};
use super::compare::{self, Cmp, Compare};
use super::message::{Piece, Said};
use super::time::{self, NANOS_PER_SECOND, SECONDS_PER_DAY, Time};
use super::walk::{self, Options};
use super::{Check, Input, Part, SidePath, Verdict, push_new, read_path, verdict};
use crate::cause::Cause;
use crate::lower::{Scope, UNSUPPORTED_SUFFIX};
use crate::name;
use crate::path::{self, Ctx, OUTER, Path};
use crate::value;
use ergo_policy_sentences as s;
use serde_json::{Number, Value};
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Seconds,
    Minutes,
    Hours,
    Days,
    Weeks,
}

impl Unit {
    fn seconds(self) -> i128 {
        match self {
            Unit::Seconds => 1,
            Unit::Minutes => 60,
            Unit::Hours => 3600,
            Unit::Days => 86_400,
            Unit::Weeks => 604_800,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Elapsed {
    pub text: String,
    pub unit: Unit,
    pub from: Path,
    pub to: Path,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    Path(Path),
    Number(Number),
    Elapsed(Elapsed),
    Counted(Counted),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Count,
    Sum,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Counted {
    pub text: String,
    pub kind: Kind,
    pub path: Path,
    pub distinct: bool,
    pub whose: Vec<Check>,
    pub keep: Option<Keep>,
    pub uncompared: bool,
}

impl Counted {
    fn waits(&self, item: &walk::WalkItem) -> bool {
        self.uncompared && item.end.is_some()
    }

    /// The `for` alias a `count of` or `sum of` reads for each kept item,
    /// when the field in front of its list is named like that alias.
    pub fn read_alias(&self) -> Option<&Path> {
        self.keep.as_ref()?.alias.as_ref()
    }

    /// Whether a `sum of` adds up the values its list ends at, and not a
    /// `for` alias.
    pub fn adds_its_list(&self) -> bool {
        self.kind == Kind::Sum && self.read_alias().is_none()
    }

    /// The list a `for` line's row shows for this `count of` or `sum of`:
    /// the list in front of `whose` when a field of its kept items is
    /// counted and the `whose` reads one of the `hidden` aliases, and its
    /// path otherwise.
    pub fn listed_path(&self, hidden: &[&str]) -> &Path {
        match &self.keep {
            Some(keep)
                if keep
                    .whose
                    .iter()
                    .any(|check| check_reads_hidden(check, hidden)) =>
            {
                &keep.list
            }
            _ => &self.path,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Keep {
    pub name: String,
    pub list: Path,
    pub whose: Vec<Check>,
    pub alias: Option<Path>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Derived {
    pub text: String,
    pub terms: Vec<Term>,
}

impl Derived {
    /// The side where each `count of` or `sum of` a field whose `that`
    /// reads something that isn't there yet, as `reads` says, reads only the
    /// field of its kept items: an item whose field can't be read fails it,
    /// and the others are neither counted nor compared.
    #[must_use]
    pub fn only_the_field(&self, reads: impl Fn(&Check) -> bool) -> Derived {
        Derived {
            terms: self
                .terms
                .iter()
                .map(|term| match term {
                    Term::Counted(counted)
                        if counted.keep.is_some() && counted.whose.iter().any(&reads) =>
                    {
                        Term::Counted(Counted {
                            whose: Vec::new(),
                            uncompared: true,
                            ..counted.clone()
                        })
                    }
                    other => other.clone(),
                })
                .collect(),
            ..self.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Side {
    Plain(compare::Side),
    Derived(Derived),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Test {
    Compare {
        cmp: Cmp,
        within: Option<Number>,
    },
    Between {
        min: Number,
        max: Number,
        outside: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tally {
    pub left: Side,
    pub right: Option<Side>,
    pub test: Test,
}

struct Worked<T> {
    result: Result<T, Cause>,
    entries: Vec<Input>,
    located: Vec<String>,
}

fn once<'a>(locations: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for location in locations {
        if !out.contains(location) {
            out.push(location.clone());
        }
    }
    out
}

pub(super) fn side_paths(side: &Side) -> Vec<&Path> {
    match side {
        Side::Plain(plain) => plain.paths(),
        Side::Derived(derived) => {
            let mut paths = Vec::new();
            for term in &derived.terms {
                match term {
                    Term::Path(path) => paths.push(path),
                    Term::Number(_) => {}
                    Term::Elapsed(elapsed) => {
                        paths.push(&elapsed.from);
                        paths.push(&elapsed.to);
                    }
                    Term::Counted(counted) => paths.push(&counted.path),
                }
            }
            paths
        }
    }
}

fn side_candidates(side: &Side) -> Vec<SidePath<'_>> {
    let one = |path, needs_list| SidePath { path, needs_list };
    match side {
        Side::Plain(plain) => plain
            .paths()
            .into_iter()
            .map(|path| one(path, false))
            .collect(),
        Side::Derived(derived) => {
            let mut paths = Vec::new();
            for term in &derived.terms {
                match term {
                    Term::Path(path) => paths.push(one(path, false)),
                    Term::Number(_) => {}
                    Term::Elapsed(elapsed) => {
                        paths.push(one(&elapsed.from, false));
                        paths.push(one(&elapsed.to, false));
                    }
                    Term::Counted(counted) => paths.push(one(&counted.path, true)),
                }
            }
            paths
        }
    }
}

fn reads_hidden_path(path: &Path, hidden: &[&str]) -> bool {
    starts_at(path, hidden) || path.steps.iter().any(|step| match step {
        path::Step::Ref(reference) => {
            matches!(&reference.start, path::Start::Alias(name) if hidden.contains(&name.as_str()))
        }
        _ => false,
    })
}

fn check_reads_hidden(check: &Check, hidden: &[&str]) -> bool {
    check
        .paths()
        .into_iter()
        .any(|path| reads_hidden_path(path, hidden))
        || super::lists::right_paths(check)
            .into_iter()
            .any(|path| reads_hidden_path(path, hidden))
        || match check {
            Check::Tally(tally) => std::iter::once(&tally.left)
                .chain(tally.right.as_ref())
                .any(|side| match side {
                    Side::Derived(derived) => reads_derived(derived, hidden),
                    Side::Plain(_) => false,
                }),
            _ => false,
        }
}

fn reads_derived(derived: &Derived, hidden: &[&str]) -> bool {
    derived.terms.iter().any(|term| match term {
        Term::Path(path) => reads_hidden_path(path, hidden),
        Term::Elapsed(elapsed) => {
            reads_hidden_path(&elapsed.from, hidden) || reads_hidden_path(&elapsed.to, hidden)
        }
        Term::Counted(counted) => {
            reads_hidden_path(&counted.path, hidden)
                || counted
                    .keep
                    .as_ref()
                    .and_then(|keep| keep.alias.as_ref())
                    .is_some_and(|alias| reads_hidden_path(alias, hidden))
                || all_whose(counted)
                    .into_iter()
                    .any(|check| check_reads_hidden(check, hidden))
        }
        Term::Number(_) => false,
    })
}

const MOST_SECONDS: i64 = 9_000_000_000;
const MICROS: i128 = 1_000_000;

impl Tally {
    /// The lists a `count of` or `sum of` walks, by the name the row's
    /// inputs give them, with what each says about its list and items.
    pub fn counted_lists(&self, ctx: &Ctx) -> Vec<(String, Vec<Value>)> {
        let outer = outer_ctx(ctx);
        let mut out = Vec::new();
        for side in std::iter::once(&self.left).chain(self.right.as_ref()) {
            if let Side::Derived(derived) = side {
                for term in &derived.terms {
                    if let Term::Counted(counted) = term
                        && !walk::path_needs_an_object_subject(&counted.path, ctx)
                    {
                        let (walked, _, listed) = counted_walk(counted, &outer);
                        let rich = counted_said(counted, ctx).1;
                        match (&counted.keep, listed) {
                            (Some(keep), Some(listed)) => {
                                out.push((keep.name.clone(), rich));
                                out.push((listed.walked.name, Vec::new()));
                            }
                            _ => out.push((walked.name, rich)),
                        }
                    }
                }
            }
        }
        out
    }

    /// What a `count of` or `sum of` says about its lists and their items,
    /// one clause for each root, list and item it can't read.
    pub fn counted_clauses(&self, ctx: &Ctx) -> Vec<Clause> {
        self.counted_terms()
            .into_iter()
            .flat_map(|counted| counted_said(counted, ctx).0)
            .collect()
    }

    /// The text of each `count of` or `sum of` term, like
    /// `count of xs whose k is 1`, as the row's inputs name it.
    pub fn counted_texts(&self) -> Vec<String> {
        self.counted_terms()
            .into_iter()
            .map(|counted| counted.text.clone())
            .collect()
    }

    fn counted_terms(&self) -> Vec<&Counted> {
        std::iter::once(&self.left)
            .chain(self.right.as_ref())
            .filter_map(|side| match side {
                Side::Derived(derived) => Some(&derived.terms),
                Side::Plain(_) => None,
            })
            .flatten()
            .filter_map(|term| match term {
                Term::Counted(counted) => Some(counted),
                _ => None,
            })
            .collect()
    }

    pub fn counted_paths(&self) -> Vec<&Path> {
        let mut paths = Vec::new();
        for side in std::iter::once(&self.left).chain(self.right.as_ref()) {
            if let Side::Derived(derived) = side {
                for term in &derived.terms {
                    if let Term::Counted(counted) = term {
                        paths.push(&counted.path);
                    }
                }
            }
        }
        paths
    }

    /// The list a `for` line's row shows for each `count of` or `sum of`
    /// of this check, as [`Counted::listed_path`] says.
    pub fn listed_paths(&self, hidden: &[&str]) -> Vec<&Path> {
        let mut paths = Vec::new();
        for side in std::iter::once(&self.left).chain(self.right.as_ref()) {
            if let Side::Derived(derived) = side {
                for term in &derived.terms {
                    if let Term::Counted(counted) = term {
                        paths.push(counted.listed_path(hidden));
                    }
                }
            }
        }
        paths
    }

    pub fn unaliased_entries(&self, ctx: &Ctx, hidden: &[&str]) -> Vec<Input> {
        let reads_hidden = |derived: &Derived| reads_derived(derived, hidden);
        let mut entries = Vec::new();
        for side in std::iter::once(&self.left).chain(self.right.as_ref()) {
            let Side::Derived(derived) = side else {
                continue;
            };
            if !reads_hidden(derived) {
                entries.extend(work_derived(derived, ctx).entries.into_iter().take(1));
                continue;
            }
            let unread = derived.only_the_field(|that| check_reads_hidden(that, hidden));
            if !reads_hidden(&unread) {
                let worked = work_derived(&unread, ctx);
                if worked.result.is_err() {
                    entries.extend(worked.entries.into_iter().take(1).map(|entry| Input {
                        locations: Vec::new(),
                        ..entry
                    }));
                }
            }
        }
        entries
    }

    pub fn paths_outside(&self, hidden: &[&str]) -> Vec<&Path> {
        let mut paths = Vec::new();
        for side in std::iter::once(&self.left).chain(self.right.as_ref()) {
            match side {
                Side::Derived(derived) if reads_derived(derived, hidden) => {
                    for term in &derived.terms {
                        if let Term::Counted(counted) = term {
                            paths.push(counted.listed_path(hidden));
                        }
                    }
                }
                other => paths.extend(side_paths(other)),
            }
        }
        paths
    }

    pub fn sides(&self) -> Vec<Vec<SidePath<'_>>> {
        std::iter::once(&self.left)
            .chain(self.right.as_ref())
            .map(side_candidates)
            .collect()
    }

    pub fn paths(&self) -> Vec<&Path> {
        let mut paths = Vec::new();
        for side in std::iter::once(&self.left).chain(self.right.as_ref()) {
            paths.extend(side_paths(side));
        }
        paths
    }

    pub fn refs(&self) -> Vec<Path> {
        let mut refs = Vec::new();
        for path in self.paths() {
            refs.extend(path::step_refs(path));
        }
        refs.extend(self.counted_whose().flat_map(Check::refs));
        refs
    }

    pub fn counted_whose(&self) -> impl Iterator<Item = &Check> {
        std::iter::once(&self.left)
            .chain(self.right.as_ref())
            .filter_map(|side| match side {
                Side::Derived(derived) => Some(&derived.terms),
                _ => None,
            })
            .flatten()
            .filter_map(|term| match term {
                Term::Counted(counted) => Some(&counted.whose),
                _ => None,
            })
            .flatten()
    }

    pub fn walking_refs(&self) -> Vec<Path> {
        let mut refs = Vec::new();
        for side in std::iter::once(&self.left).chain(self.right.as_ref()) {
            if let Side::Derived(derived) = side {
                for term in &derived.terms {
                    if let Term::Counted(counted) = term {
                        for check in &counted.whose {
                            refs.extend(check.walking_refs());
                        }
                    }
                }
            }
        }
        refs
    }
}

pub fn run(check: &Tally, ctx: &Ctx) -> Verdict {
    let numbers = numbers_verdict(check, ctx);
    Verdict {
        cause: Cause::worst(std::iter::once(numbers.cause).chain(root_causes(check, ctx)))
            .unwrap_or(numbers.cause),
        inputs: numbers.inputs,
    }
}

fn numbers_verdict(check: &Tally, ctx: &Ctx) -> Verdict {
    let left = work_side(&check.left, ctx);
    let right = check.right.as_ref().map(|side| work_side(side, ctx));
    let mut entries = left.entries;
    let mut causes = Vec::new();
    if let Err(cause) = &left.result {
        causes.push(*cause);
    }
    let mut right_value = None;
    if let Some(right) = right {
        entries.extend(right.entries);
        match right.result {
            Ok(v) => right_value = Some(v),
            Err(cause) => causes.push(cause),
        }
    }
    let cause = match (Cause::worst(causes), left.result) {
        (Some(cause), _) => cause,
        (None, Ok(left)) => decide(&check.test, &left, right_value, ctx),
        (None, Err(_)) => Cause::Unusable,
    };
    Verdict {
        cause,
        inputs: merged(entries),
    }
}

fn root_causes(check: &Tally, ctx: &Ctx) -> Vec<Cause> {
    whose_roots(check, ctx, |counted| counted.read_alias().is_none())
        .into_iter()
        .map(|root| root.cause)
        .collect()
}

fn whose_roots(check: &Tally, ctx: &Ctx, read: impl Fn(&Counted) -> bool) -> Vec<Clause> {
    let outer = outer_ctx(ctx);
    check
        .counted_terms()
        .into_iter()
        .filter(|counted| read(counted))
        .flat_map(|counted| {
            let whose: Vec<&Check> = counted.whose.iter().collect();
            super::message::root_clauses(&whose, &outer)
        })
        .collect()
}

pub fn unusable_whose_roots(check: &Tally, ctx: &Ctx) -> Vec<String> {
    whose_roots(check, ctx, |_| true)
        .into_iter()
        .filter(|root| root.cause == Cause::Unusable)
        .map(|root| root.name)
        .collect()
}

fn decide(test: &Test, left: &Value, right: Option<Value>, ctx: &Ctx) -> Cause {
    match (test, right) {
        (Test::Compare { cmp, within }, Some(right)) => {
            let compare = Compare {
                left: compare::Side::Value(left.clone()),
                right: compare::Side::Value(right),
                cmp: *cmp,
                within: within.clone(),
                ignoring: None,
            };
            compare::run(&compare, ctx).cause
        }
        (Test::Between { min, max, outside }, None) => match left {
            Value::Number(n) => value::between(min, n, max)
                .map_or(Cause::Unusable, |inside| verdict(inside != *outside)),
            _ => Cause::Unusable,
        },
        _ => Cause::Unusable,
    }
}

fn merged(entries: Vec<Input>) -> Vec<Input> {
    let mut out: Vec<Input> = Vec::new();
    for entry in entries {
        super::push_read(&mut out, entry);
    }
    out
}

fn work_side(side: &Side, ctx: &Ctx) -> Worked<Value> {
    match side {
        Side::Plain(side) => {
            let read = compare::read_side(side, ctx);
            let result = match (read.outcome.cause(), read.value) {
                (Some(cause), _) => Err(cause),
                (None, Some(v)) => Ok(v),
                (None, None) => Err(Cause::Unusable),
            };
            Worked {
                result,
                entries: read.inputs,
                located: Vec::new(),
            }
        }
        Side::Derived(derived) => {
            let worked = work_derived(derived, ctx);
            Worked {
                result: worked.result.map(Value::Number),
                entries: worked.entries,
                located: worked.located,
            }
        }
    }
}

fn number_entry(text: &str, result: &Result<Number, Cause>, locations: Vec<String>) -> Input {
    Input {
        name: text.to_string(),
        value: match result {
            Ok(n) => Value::Number(n.clone()),
            Err(_) => Value::Null,
        },
        locations,
        part: None,
        state: crate::path::Outcome::Found,
        null_at: None,
        worked: true,
    }
}

fn work_derived(derived: &Derived, ctx: &Ctx) -> Worked<Number> {
    let mut worked: Vec<Worked<Number>> = derived
        .terms
        .iter()
        .map(|term| work_term(term, ctx))
        .collect();
    if worked.len() == 1 {
        return worked.remove(0);
    }
    let cause = Cause::worst(
        worked
            .iter()
            .filter_map(|w| w.result.as_ref().err().copied()),
    );
    let result = match cause {
        Some(cause) => Err(cause),
        None => {
            let numbers: Vec<Number> = worked
                .iter()
                .filter_map(|w| w.result.as_ref().ok().cloned())
                .collect();
            add(&numbers).ok_or(Cause::Unusable)
        }
    };
    let located = once(worked.iter().flat_map(|w| &w.located));
    let below: Vec<Input> = worked.into_iter().flat_map(|w| w.entries).collect();
    let mut sum = number_entry(&derived.text, &result, located.clone());
    let mut tags: Vec<&super::Part> = Vec::new();
    for tag in below.iter().filter_map(|entry| entry.part.as_ref()) {
        push_new(&mut tags, tag);
    }
    if let [only] = tags.as_slice() {
        sum.part = Some((*only).clone());
    }
    let mut entries = vec![sum];
    entries.extend(below);
    Worked {
        result,
        entries,
        located,
    }
}

fn work_term(term: &Term, ctx: &Ctx) -> Worked<Number> {
    match term {
        Term::Number(n) => Worked {
            result: Ok(n.clone()),
            entries: Vec::new(),
            located: Vec::new(),
        },
        Term::Path(path) => {
            let read = read_path(path, ctx);
            let result = match (read.outcome.cause(), read.value) {
                (Some(cause), _) => Err(cause),
                (None, Some(Value::Number(n))) => Ok(n),
                (None, _) => Err(Cause::Unusable),
            };
            Worked {
                located: once(read.inputs.iter().take(1).flat_map(|e| &e.locations)),
                result,
                entries: read.inputs,
            }
        }
        Term::Elapsed(elapsed) => work_elapsed(elapsed, ctx),
        Term::Counted(counted) => work_counted(counted, ctx),
    }
}

fn starts_at(path: &Path, hidden: &[&str]) -> bool {
    matches!(&path.start, path::Start::Alias(name) if hidden.contains(&name.as_str()))
}

fn outer_ctx<'a>(ctx: &Ctx<'a>) -> Ctx<'a> {
    let mut outer = ctx.clone();
    if !outer.aliases.contains_key(OUTER) {
        outer.aliases.insert(OUTER.to_string(), ctx.subject.clone());
    }
    outer
}

fn empty_kept(keep: &Keep) -> Input {
    Input {
        name: keep.name.clone(),
        value: Value::Array(Vec::new()),
        locations: Vec::new(),
        part: None,
        state: crate::path::Outcome::Found,
        null_at: None,
        worked: false,
    }
}

fn counted_entries(
    counted: &Counted,
    result: &Result<Number, Cause>,
    list: Input,
    listed: Option<Input>,
    outside: Vec<Input>,
    ctx: &Ctx,
) -> (Vec<Input>, Vec<String>) {
    let located = once(
        list.locations
            .iter()
            .chain(outside.iter().flat_map(|e| &e.locations)),
    );
    let mut entries = vec![Input {
        name: counted.text.clone(),
        value: match result {
            Ok(n) => Value::Number(n.clone()),
            Err(_) => Value::Null,
        },
        locations: once(&list.locations),
        part: list.part.clone(),
        state: crate::path::Outcome::Found,
        null_at: None,
        worked: true,
    }];
    entries.push(list);
    entries.extend(listed);
    entries.extend(super::field_inputs(&counted.path, ctx));
    entries.extend(outside);
    (entries, located)
}

type Found = Vec<(Clause, Vec<walk::Seg>, Option<Value>)>;

struct Listed<'a> {
    walked: walk::Walked<'a>,
    found: Found,
    causes: Vec<Cause>,
    undecided: bool,
}

fn counted_walk<'a>(
    counted: &Counted,
    outer: &Ctx<'a>,
) -> (walk::Walked<'a>, Path, Option<Listed<'a>>) {
    let options = Options {
        if_any: false,
        empty_adds_nothing: true,
    };
    let Some(keep) = &counted.keep else {
        return (
            walk::walk(&counted.path, outer, options),
            counted.path.clone(),
            None,
        );
    };
    let listed = walk::walk(&keep.list, outer, options);
    let level = listed.walked.iter().next_back().copied();
    let (Some(level), None) = (level, listed.unreadable) else {
        return (
            listed.clone(),
            keep.list.clone(),
            Some(Listed {
                walked: listed,
                found: Vec::new(),
                causes: Vec::new(),
                undecided: false,
            }),
        );
    };
    let whose: Vec<&Check> = keep.whose.iter().collect();
    let roots = super::message::root_clauses(&whose, outer);
    let emptied: Vec<&Check> = whose
        .iter()
        .copied()
        .filter(|check| walk::empty_root(check, outer))
        .collect();
    let mut any_undecided = !emptied.is_empty();
    let mut causes: Vec<Cause> = roots.iter().map(|root| root.cause).collect();
    let mut found: Found = Vec::new();
    let mut kept = std::collections::BTreeSet::new();
    let mut at = outer.clone();
    for item in &listed.items {
        at.subject = item.item.clone();
        at.label = None;
        let focus = walk::focus_ctx(item, outer);
        let name = listed.item_name(&item.item_segs);
        let verdicts: Vec<(&Check, Cause, bool)> = keep
            .whose
            .iter()
            .map(|check| {
                let (verdict, lost) = walk::focus_verdict(check, item, &at, &focus);
                (check, verdict.cause, lost)
            })
            .collect();
        let guarded = verdicts
            .iter()
            .any(|(check, cause, _)| walk::leaves_out(check, *cause));
        let mut undecided = false;
        for (check, cause, lost) in verdicts.iter().filter(|_| !guarded) {
            if !cause.is_failure() && !emptied.iter().any(|empty| std::ptr::eq(*empty, *check)) {
                continue;
            }
            undecided = true;
            match walk::item_own(check, item, &listed, outer) {
                Some(said) => {
                    causes.push(said.cause);
                    let read = if *lost {
                        ItemRead::End(Value::Null)
                    } else {
                        ItemRead::Field(check)
                    };
                    let record = own_item(&said, &name)
                        .then(|| {
                            item_record(&listed, item, &focus, read, said.cause, &said_text(&said))
                        })
                        .flatten();
                    found.push((said, item.item_segs.clone(), record));
                }
                None if roots.is_empty() => causes.push(*cause),
                None => {}
            }
        }
        any_undecided |= undecided;
        if !undecided && verdicts.iter().all(|(_, cause, _)| *cause != Cause::Value) {
            kept.insert(item.item_segs.clone());
        }
    }
    if any_undecided {
        causes.extend(
            super::message::walked_root_clauses(&whose, outer)
                .iter()
                .map(|root| root.cause),
        );
    } else {
        causes.extend(
            with_text_lists(Vec::new(), &whose, outer)
                .iter()
                .map(|root| root.cause),
        );
    }
    (
        walk::walk_kept(&counted.path, outer, options, Some((level, &kept))),
        counted.path.clone(),
        Some(Listed {
            walked: listed,
            found,
            causes,
            undecided: any_undecided,
        }),
    )
}

pub(crate) fn all_whose(counted: &Counted) -> Vec<&Check> {
    counted
        .keep
        .iter()
        .flat_map(|keep| keep.whose.iter())
        .chain(counted.whose.iter())
        .collect()
}

pub(crate) fn list_whose(counted: &Counted) -> Vec<&Check> {
    match &counted.keep {
        Some(keep) => keep.whose.iter().collect(),
        None => counted.whose.iter().collect(),
    }
}

fn read_whose<'c>(counted: &'c Counted, walked: &walk::Walked) -> (Vec<&'c Check>, Vec<&'c Check>) {
    if counted.read_alias().is_some() && walked.items.is_empty() {
        (item_whose(counted), Vec::new())
    } else {
        (all_whose(counted), counted.whose.iter().collect())
    }
}

pub(crate) fn item_whose(counted: &Counted) -> Vec<&Check> {
    match counted.read_alias() {
        Some(_) => counted
            .keep
            .iter()
            .flat_map(|keep| keep.whose.iter())
            .collect(),
        None => all_whose(counted),
    }
}

fn kept_list(counted: &Counted, listed: &Listed, outer: &Ctx) -> Option<Input> {
    let keep = counted.keep.as_ref()?;
    Some(walked_list(&listed.walked, &keep.list, outer))
}

fn work_counted(counted: &Counted, ctx: &Ctx) -> Worked<Number> {
    let outer = outer_ctx(ctx);
    if walk::path_needs_an_object_subject(&counted.path, ctx) {
        let result = Err(Cause::NotAnObject);
        let list = Input {
            name: name::name(
                counted
                    .keep
                    .as_ref()
                    .map_or(&counted.path, |keep| &keep.list),
            ),
            value: Value::Array(Vec::new()),
            locations: Vec::new(),
            part: None,
            state: crate::path::Outcome::NotAnObject,
            null_at: None,
            worked: false,
        };
        let whose = all_whose(counted);
        let mut outside = walk::outside_inputs_of(&whose, &outer);
        outside.sort_by(|a, b| a.name.cmp(&b.name));
        let (list, listed) = match &counted.keep {
            Some(keep) => (empty_kept(keep), Some(list)),
            None => (list, None),
        };
        let (entries, located) = counted_entries(counted, &result, list, listed, outside, ctx);
        return Worked {
            entries,
            located,
            result,
        };
    }
    let (walked, _, listed) = counted_walk(counted, &outer);
    let (every_whose, whose) = read_whose(counted, &walked);
    let mut outside = walk::outside_inputs_of(&every_whose, &outer);
    outside.sort_by(|a, b| a.name.cmp(&b.name));
    let roots = super::message::root_clauses(&whose, &outer);
    if let Some(outcome) = walked.unreadable {
        let own = outcome.cause().unwrap_or(Cause::Unusable);
        let every_root = super::message::root_clauses(&every_whose, &outer);
        let result = Err(Cause::worst(
            every_root
                .iter()
                .map(|root| root.cause)
                .chain(
                    listed
                        .iter()
                        .flat_map(|listed| listed.causes.iter().copied()),
                )
                .chain([own]),
        )
        .unwrap_or(own));
        let list = Input {
            name: walked.name.clone(),
            value: Value::Array(Vec::new()),
            locations: Vec::new(),
            part: None,
            state: match outcome {
                crate::path::Outcome::Unusable => crate::path::Outcome::Found,
                other => other,
            },
            null_at: None,
            worked: false,
        };
        let (list, listed) = match (&counted.keep, &listed) {
            (Some(keep), Some(found)) if found.walked.unreadable.is_some() => {
                (empty_kept(keep), Some(list))
            }
            (Some(keep), Some(found)) => (empty_kept(keep), kept_list(counted, found, &outer)),
            _ => (list, None),
        };
        let (entries, located) = counted_entries(counted, &result, list, listed, outside, ctx);
        return Worked {
            entries,
            located,
            result,
        };
    }
    let mut causes: Vec<Cause> = walked.failures.iter().map(|f| f.cause).collect();
    causes.extend(roots.iter().map(|root| root.cause));
    causes.extend(
        listed
            .iter()
            .flat_map(|listed| listed.causes.iter().copied()),
    );
    let mut kept_values: Vec<(Value, Option<String>)> = Vec::new();
    let mut numbers: Vec<Value> = Vec::new();
    let mut at = outer.clone();
    let emptied: Vec<&Check> = whose
        .iter()
        .copied()
        .filter(|check| walk::empty_root(check, &outer))
        .collect();
    let mut any_undecided = !emptied.is_empty();
    let alias = alias_read(counted, &outer);
    let alias_at = alias
        .as_ref()
        .and_then(|(_, read)| read.location.as_ref().map(path::Location::render));
    for item in &walked.items {
        at.subject = item.item.clone();
        at.label = None;
        let focus = walk::focus_ctx(item, &outer);
        let verdicts: Vec<(&Check, Cause)> = counted
            .whose
            .iter()
            .map(|check| (check, walk::focus_verdict(check, item, &at, &focus).0.cause))
            .collect();
        let guarded = verdicts
            .iter()
            .any(|(check, cause)| walk::leaves_out(check, *cause));
        let mut undecided = false;
        for (check, cause) in &verdicts {
            if guarded {
                break;
            }
            if cause.is_failure() || emptied.iter().any(|empty| std::ptr::eq(*empty, *check)) {
                undecided = true;
                match walk::item_own(check, item, &walked, &outer) {
                    Some(said) => causes.push(said.cause),
                    None if roots.is_empty() => causes.push(*cause),
                    None => {}
                }
            }
        }
        any_undecided |= undecided;
        if undecided
            || verdicts.iter().any(|(_, cause)| *cause == Cause::Value)
            || counted.waits(item)
        {
            continue;
        }
        match &alias {
            Some((_, read)) => {
                let value = read.value.cloned().unwrap_or(Value::Null);
                kept_values.push((value.clone(), alias_at.clone()));
                match alias_cause(counted.kind, read) {
                    None => numbers.push(value),
                    Some(cause) => causes.push(cause),
                }
            }
            None => {
                kept_values.push((item.shown(), Some(item.end_location.render())));
                match item.end {
                    Some(end) => numbers.push(end.clone()),
                    None => causes.push(item_miss(item, &at)),
                }
            }
        }
    }
    if any_undecided {
        causes.extend(
            super::message::walked_root_clauses(&whose, &outer)
                .iter()
                .chain(&roots)
                .map(|root| root.cause),
        );
    } else {
        causes.extend(
            with_text_lists(Vec::new(), &whose, &outer)
                .iter()
                .map(|root| root.cause),
        );
    }
    if counted.distinct {
        let mut seen = std::collections::BTreeSet::new();
        numbers.retain(|value| seen.insert(crate::value::copy_key(value)));
    }
    let total = match counted.kind {
        Kind::Count => Ok(Number::from(numbers.len() as u64)),
        Kind::Sum => summed(&numbers),
    };
    causes.extend(total.as_ref().err());
    let result = match Cause::worst(causes) {
        Some(cause) => Err(cause),
        None => total,
    };
    let (list, listed) = match (&counted.keep, &listed) {
        (Some(keep), Some(found)) => (
            Input {
                name: keep.name.clone(),
                value: Value::Array(kept_values.iter().map(|(value, _)| value.clone()).collect()),
                locations: kept_values.into_iter().filter_map(|(_, at)| at).collect(),
                part: path::part_tag(&keep.list, &outer).map(|(name, id)| Part { name, id }),
                state: crate::path::Outcome::Found,
                null_at: None,
                worked: false,
            },
            kept_list(counted, found, &outer),
        ),
        _ => (walked_list(&walked, &counted.path, &outer), None),
    };
    let (entries, located) = counted_entries(counted, &result, list, listed, outside, ctx);
    Worked {
        entries,
        located,
        result,
    }
}

fn alias_read<'c, 'a>(counted: &'c Counted, outer: &Ctx<'a>) -> Option<(&'c Path, path::Read<'a>)> {
    counted
        .read_alias()
        .map(|alias| (alias, path::read(alias, outer)))
}

fn alias_cause(kind: Kind, read: &path::Read) -> Option<Cause> {
    match (kind, read.outcome.cause(), read.value) {
        (Kind::Count, Some(Cause::Null), Some(_)) | (Kind::Count, None, _) => None,
        (_, Some(cause), _) => Some(cause),
        (Kind::Sum, None, Some(Value::Number(_))) => None,
        (Kind::Sum, None, _) => Some(Cause::Unusable),
    }
}

fn alias_clause(kind: Kind, alias: &Path, read: &path::Read) -> Option<Clause> {
    let cause = alias_cause(kind, read)?;
    let value = read.value.unwrap_or(&Value::Null);
    Some(Clause::said(
        cause,
        super::message::stated(&name::name(alias), cause, value, "a number"),
    ))
}

fn item_miss(item: &walk::WalkItem, at: &Ctx) -> Cause {
    if item.miss == Cause::Absent && walk::lost_verdict(item, at).cause == Cause::Null {
        Cause::Null
    } else {
        item.miss
    }
}

fn walked_list(walked: &walk::Walked, path: &Path, outer: &Ctx) -> Input {
    Input {
        name: walked.name.clone(),
        value: Value::Array(walked.items.iter().map(walk::WalkItem::shown).collect()),
        locations: walked
            .items
            .iter()
            .map(|item| item.end_location.render())
            .collect(),
        part: path::part_tag(path, outer).map(|(name, id)| Part { name, id }),
        state: walked
            .unreadable
            .or_else(|| walk::stopped_state(walked, path, outer))
            .unwrap_or_else(|| {
                walked
                    .failures
                    .iter()
                    .find(|f| !f.path.contains('['))
                    .map(|f| match f.cause {
                        Cause::Absent => crate::path::Outcome::Absent,
                        Cause::Null => crate::path::Outcome::Null,
                        Cause::NotAnObject => crate::path::Outcome::NotAnObject,
                        _ => crate::path::Outcome::Found,
                    })
                    .unwrap_or(crate::path::Outcome::Found)
            }),
        null_at: None,
        worked: false,
    }
}

pub(super) fn counted_list(path: &Path, ctx: &Ctx) -> Input {
    let outer = outer_ctx(ctx);
    let walked = walk::walk(
        path,
        &outer,
        Options {
            if_any: false,
            empty_adds_nothing: true,
        },
    );
    walked_list(&walked, path, &outer)
}

fn summed(values: &[Value]) -> Result<Number, Cause> {
    let mut numbers = Vec::new();
    let mut causes = Vec::new();
    for value in values {
        match value {
            Value::Number(n) => numbers.push(n.clone()),
            Value::Null => causes.push(Cause::Null),
            _ => causes.push(Cause::Unusable),
        }
    }
    match Cause::worst(causes) {
        Some(cause) => Err(cause),
        None => add(&numbers).ok_or(Cause::Unusable),
    }
}

fn work_elapsed(elapsed: &Elapsed, ctx: &Ctx) -> Worked<Number> {
    let from = read_path(&elapsed.from, ctx);
    let to = read_path(&elapsed.to, ctx);
    let unread = Cause::worst(
        [from.outcome, to.outcome]
            .into_iter()
            .filter_map(|o| o.cause()),
    );
    let result = match unread {
        Some(cause) => Err(cause),
        None => match (&from.value, &to.value) {
            (Some(a), Some(b)) => elapsed_between(elapsed.unit, a, b),
            _ => Err(Cause::Unusable),
        },
    };
    let located = once(
        [&from.inputs, &to.inputs]
            .into_iter()
            .flat_map(|inputs| inputs.iter().take(1))
            .flat_map(|e| &e.locations),
    );
    let below: Vec<Input> = from.inputs.into_iter().chain(to.inputs).collect();
    let mut entries = vec![number_entry(&elapsed.text, &result, located.clone())];
    entries.extend(below);
    Worked {
        result,
        entries,
        located,
    }
}

fn elapsed_between(unit: Unit, from: &Value, to: &Value) -> Result<Number, Cause> {
    let (Some(a), Some(b)) = (time::read_time(from), time::read_time(to)) else {
        return Err(Cause::Unusable);
    };
    let nanos = match (&a, &b) {
        (Time::Instant(x), Time::Instant(y)) => y - x,
        (Time::Date(x), Time::Date(y)) => {
            (*y as i128 - *x as i128) * SECONDS_PER_DAY as i128 * NANOS_PER_SECOND
        }
        (Time::Number(x), Time::Number(y)) => {
            let (x, y) = (seconds_in_micros(x)?, seconds_in_micros(y)?);
            (y - x) * 1000
        }
        _ => return Err(Cause::Unusable),
    };
    if nanos < 0 {
        return Err(Cause::Value);
    }
    let step = unit.seconds() * 1000;
    micro_units_text(nanos / step)
}

fn micro_units_text(micro_units: i128) -> Result<Number, Cause> {
    let whole = micro_units / MICROS;
    let fraction = micro_units % MICROS;
    let text = if fraction == 0 {
        whole.to_string()
    } else {
        let digits = format!("{fraction:06}");
        format!("{whole}.{}", digits.trim_end_matches('0'))
    };
    text.parse::<Number>().map_err(|_| Cause::Unusable)
}

fn seconds_in_micros(n: &Number) -> Result<i128, Cause> {
    let limit = |v: i64| Number::from(v);
    let below = value::compare_numbers(n, &limit(-MOST_SECONDS)).ok_or(Cause::Unusable)?;
    let above = value::compare_numbers(n, &limit(MOST_SECONDS)).ok_or(Cause::Unusable)?;
    if below == Ordering::Less || above == Ordering::Greater {
        return Err(Cause::Unusable);
    }
    let parts = Parts::of(&n.to_string()).ok_or(Cause::Unusable)?;
    let shift = parts.exponent + 6;
    let magnitude: i128 = if parts.digits.is_empty() {
        0
    } else if shift >= 0 {
        if parts.digits.len() as i64 + shift > 30 {
            return Err(Cause::Unusable);
        }
        let scaled = format!("{}{}", parts.digits, "0".repeat(shift as usize));
        scaled.parse().map_err(|_| Cause::Unusable)?
    } else {
        let cut = (-shift) as usize;
        if cut > parts.digits.len() {
            0
        } else {
            let (head, tail) = parts.digits.split_at(parts.digits.len() - cut);
            let head: i128 = if head.is_empty() {
                0
            } else {
                head.parse().map_err(|_| Cause::Unusable)?
            };
            if tail.as_bytes().first().is_some_and(|d| *d >= b'5') {
                head + 1
            } else {
                head
            }
        }
    };
    Ok(if parts.negative {
        -magnitude
    } else {
        magnitude
    })
}

struct Parts {
    negative: bool,
    digits: String,
    exponent: i64,
}

impl Parts {
    fn of(text: &str) -> Option<Parts> {
        let (negative, rest) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (mantissa, written) = match rest.split_once(['e', 'E']) {
            Some((m, e)) => (m, e.trim_start_matches('+').parse::<i64>().ok()?),
            None => (rest, 0),
        };
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let all = format!("{whole}{fraction}");
        if all.is_empty() || !all.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let trimmed = all.trim_start_matches('0');
        let stripped = trimmed.trim_end_matches('0');
        if stripped.is_empty() {
            return Some(Parts {
                negative: false,
                digits: String::new(),
                exponent: 0,
            });
        }
        let exponent = written
            .checked_sub(fraction.len() as i64)?
            .checked_add((trimmed.len() - stripped.len()) as i64)?;
        Some(Parts {
            negative,
            digits: stripped.to_string(),
            exponent,
        })
    }
}

const WHOLE_LIMIT: i64 = 15;

fn add(numbers: &[Number]) -> Option<Number> {
    let parts: Vec<Parts> = numbers
        .iter()
        .map(|n| Parts::of(&n.to_string()))
        .collect::<Option<_>>()?;
    let places = parts
        .iter()
        .filter(|p| !p.digits.is_empty())
        .map(|p| p.exponent.checked_neg().unwrap_or(i64::MAX).max(0))
        .max()
        .unwrap_or(0);
    if places > WHOLE_LIMIT {
        return None;
    }
    let mut total: i128 = 0;
    for part in parts.iter().filter(|p| !p.digits.is_empty()) {
        let width = (part.digits.len() as i64)
            .saturating_add(part.exponent)
            .saturating_add(places);
        if width > WHOLE_LIMIT {
            return None;
        }
        let scaled: i128 = format!(
            "{}{}",
            part.digits,
            "0".repeat((part.exponent + places) as usize)
        )
        .parse()
        .ok()?;
        total += if part.negative { -scaled } else { scaled };
    }
    if total.unsigned_abs() >= 10_u128.pow(WHOLE_LIMIT as u32) {
        return None;
    }
    decimal_text(total, places).parse::<Number>().ok()
}

fn decimal_text(total: i128, places: i64) -> String {
    if total == 0 {
        return "0".to_string();
    }
    let sign = if total < 0 { "-" } else { "" };
    let magnitude = total.unsigned_abs().to_string();
    let places = places as usize;
    let padded = format!("{magnitude:0>width$}", width = places + 1);
    let (whole, fraction) = padded.split_at(padded.len() - places);
    let fraction = fraction.trim_end_matches('0');
    if fraction.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    }
}

fn term_text(term: &s::Term, names: &[&str], left: Option<&[&str]>) -> String {
    if let Some(parents) = left {
        return s::print_left_term(term, names, parents);
    }
    s::print_term(term, names)
}

fn lower_term(
    term: &s::Term,
    scope: &Scope,
    names: &[&str],
    field: Option<&s::FieldOf>,
) -> Result<Option<Term>, Vec<String>> {
    let parent_names = scope.left_print_names();
    let parent_refs: Vec<&str> = parent_names.iter().map(String::as_str).collect();
    let scope_left = scope.prints_left().then_some(parent_refs.as_slice());
    match term {
        s::Term::Path(path) => scope.term_path(path).map(|p| Some(Term::Path(p))),
        s::Term::Number(text) => match scope.value(&s::Value::Number(text.clone()))? {
            Value::Number(n) => Ok(Some(Term::Number(n))),
            _ => Ok(None),
        },
        s::Term::Elapsed(elapsed) => {
            let from = scope.path(&elapsed.from);
            let to = scope.path(&elapsed.to);
            match (from, to) {
                (Ok(from), Ok(to)) => Ok(Some(Term::Elapsed(Elapsed {
                    text: term_text(term, names, scope_left),
                    unit: match elapsed.unit {
                        s::Unit::Seconds => Unit::Seconds,
                        s::Unit::Minutes => Unit::Minutes,
                        s::Unit::Hours => Unit::Hours,
                        s::Unit::Days => Unit::Days,
                        s::Unit::Weeks => Unit::Weeks,
                    },
                    from,
                    to,
                }))),
                (from, to) => Err(from.err().into_iter().chain(to.err()).flatten().collect()),
            }
        }
        s::Term::Derived(derived) => lower_counted(term, derived, scope, names, field),
    }
}

fn lower_counted(
    term: &s::Term,
    derived: &s::Derived,
    scope: &Scope,
    names: &[&str],
    field: Option<&s::FieldOf>,
) -> Result<Option<Term>, Vec<String>> {
    let parent_names = scope.left_print_names();
    let parent_refs: Vec<&str> = parent_names.iter().map(String::as_str).collect();
    let scope_left = scope.prints_left().then_some(parent_refs.as_slice());
    let mut problems = Vec::new();
    let path = match scope.counted_path(&derived.path) {
        Ok(path) => {
            problems.extend(crate::lower::walk_too_long_before(&path, field));
            Some(crate::lower::with_members(path, derived.member))
        }
        Err(found) => {
            problems.extend(found);
            None
        }
    };
    let item = scope.in_tally_item();
    let lower_whose = |conditions: &[s::Condition], problems: &mut Vec<String>| {
        let mut lowered = Vec::new();
        for condition in conditions {
            match crate::lower::lower_tally_condition(condition, &item) {
                Ok(check) => lowered.push(check),
                Err(found) => problems.extend(found),
            }
        }
        lowered
    };
    let mut whose = lower_whose(&derived.whose, &mut problems);
    let kind = match derived.kind {
        s::DerivedKind::Count => Kind::Count,
        s::DerivedKind::Sum => Kind::Sum,
    };
    let mut text = term_text(term, names, scope_left);
    let mut keep = None;
    let mut path = path;
    if let Some(field) = field {
        let written = crate::lower::field_path(field);
        let outside = scope.left_path(&written);
        if let Err(found) = &outside {
            problems.extend(found.iter().cloned());
        }
        let dotted = matches!(field.path.start, s::Start::Field { dot: true, .. });
        let aliased = crate::lower::names_a_for_alias(field, scope);
        let alias = outside.ok().filter(|_| aliased);
        let read = match item.left_path(&written) {
            _ if aliased => Some(Vec::new()),
            Ok(read) if read.start == path::Start::Subject => Some(read.steps),
            Ok(read) if dotted && read.start == path::Start::Own => Some(read.steps),
            Ok(_) => {
                problems.push(format!(
                    "{}{}",
                    s::print_kept(field, &derived.path, &derived.whose, names),
                    crate::lower::UNSUPPORTED_SUFFIX
                ));
                None
            }
            Err(found) => {
                problems.extend(found);
                None
            }
        };
        let that = lower_whose(&field.that, &mut problems);
        let that = match &alias {
            Some(alias) => that.iter().map(|check| on_alias(check, alias)).collect(),
            None => that,
        };
        let name = s::print_kept(field, &derived.path, &derived.whose, names);
        text = format!(
            "{} of {}{name}",
            match kind {
                Kind::Count => "count",
                Kind::Sum => "sum",
            },
            if derived.distinct { "distinct " } else { "" }
        );
        if let (Some(list), Some(read)) = (path.take(), read) {
            let mut kept = list.clone();
            kept.steps.extend(read);
            path = Some(kept);
            keep = Some(Keep {
                name,
                list,
                whose: std::mem::take(&mut whose),
                alias,
            });
            whose = that;
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(path.map(|path| {
        Term::Counted(Counted {
            text,
            kind,
            path,
            distinct: derived.distinct,
            whose,
            keep,
            uncompared: false,
        })
    }))
}

fn on_alias(check: &Check, alias: &Path) -> Check {
    match check.left_path() {
        Some(left) if left.start == path::Start::Subject => check.with_left(Path {
            start: alias.start.clone(),
            steps: alias.steps.iter().chain(&left.steps).cloned().collect(),
        }),
        _ => check.clone(),
    }
}

fn lower_side(
    terms: &[s::Term],
    scope: &Scope,
    names: &[&str],
    field: Option<&s::FieldOf>,
) -> Result<Option<Side>, Vec<String>> {
    let parent_names = scope.left_print_names();
    let parent_refs: Vec<&str> = parent_names.iter().map(String::as_str).collect();
    let scope_left = scope.prints_left().then_some(parent_refs.as_slice());
    let mut lowered = Vec::new();
    let mut problems = Vec::new();
    let mut not_yet = false;
    for term in terms {
        match lower_term(term, scope, names, field) {
            Ok(Some(term)) => lowered.push(term),
            Ok(None) => not_yet = true,
            Err(found) => problems.extend(found),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    if not_yet {
        return Ok(None);
    }
    Ok(Some(match lowered.as_slice() {
        [Term::Path(path)] => Side::Plain(compare::Side::Path(path.clone())),
        [Term::Number(n)] => Side::Plain(compare::Side::Value(Value::Number(n.clone()))),
        [Term::Counted(counted)] if counted.keep.is_some() => Side::Derived(Derived {
            text: counted.text.clone(),
            terms: lowered,
        }),
        _ => Side::Derived(Derived {
            text: terms
                .iter()
                .map(|t| term_text(t, names, scope_left))
                .collect::<Vec<_>>()
                .join(" plus "),
            terms: lowered,
        }),
    }))
}

fn mine(terms: &[s::Term]) -> bool {
    terms.len() > 1 || terms.iter().any(|t| !matches!(t, s::Term::Path(_)))
}

fn plain_right(
    operand: &s::Operand,
    scope: &Scope,
    names: &[&str],
) -> Result<Option<Side>, Vec<String>> {
    match operand {
        s::Operand::Value(v) => Ok(Some(Side::Plain(compare::Side::Value(scope.value(v)?)))),
        s::Operand::Field(terms) => lower_side(terms, scope, names, None),
        s::Operand::Joined(_) => Ok(None),
    }
}

fn number(text: &str, scope: &Scope) -> Result<Number, Vec<String>> {
    match scope.value(&s::Value::Number(text.to_string()))? {
        Value::Number(n) => Ok(n),
        _ => Err(vec![format!("{text} isn't a number")]),
    }
}

type Tested = (Test, Option<Side>);

fn lower_test(
    phrase: &s::Phrase,
    scope: &Scope,
    names: &[&str],
) -> Option<Result<Tested, Vec<String>>> {
    let compared = |cmp: Cmp, within: Option<Number>, operand: &s::Operand| {
        plain_right(operand, scope, names)
            .transpose()
            .map(|right| right.map(|right| (Test::Compare { cmp, within }, Some(right))))
    };
    match phrase {
        s::Phrase::Is {
            not,
            operand,
            within,
        } => {
            let within = match within {
                Some(text) => match number(text, scope) {
                    Ok(n) => Some(n),
                    Err(found) => return Some(Err(found)),
                },
                None => None,
            };
            compared(if *not { Cmp::Ne } else { Cmp::Eq }, within, operand)
        }
        s::Phrase::Order { order, operand } => compared(
            match order {
                s::Order::AtLeast => Cmp::Gte,
                s::Order::AtMost => Cmp::Lte,
                s::Order::MoreThan => Cmp::Gt,
                s::Order::LessThan => Cmp::Lt,
            },
            None,
            operand,
        ),
        s::Phrase::Between { not, min, max } => Some(
            number(min, scope)
                .and_then(|min| number(max, scope).map(|max| (min, max)))
                .map(|(min, max)| {
                    (
                        Test::Between {
                            min,
                            max,
                            outside: *not,
                        },
                        None,
                    )
                }),
        ),
        _ => None,
    }
}

pub fn lower_assertion(
    assertion: &s::Assertion,
    scope: &Scope,
) -> Option<Result<Check, Vec<String>>> {
    let aliases = scope.aliases();
    let names: Vec<&str> = aliases.iter().map(String::as_str).collect();
    let (left, phrase, field): (Vec<s::Term>, &s::Phrase, Option<&s::FieldOf>) = match assertion {
        s::Assertion::Derived {
            terms,
            phrase,
            field,
        } => (terms.clone(), phrase, field.as_ref()),
        s::Assertion::Plain {
            path,
            phrase:
                phrase @ (s::Phrase::Is {
                    operand: s::Operand::Field(terms),
                    ..
                }
                | s::Phrase::Order {
                    operand: s::Operand::Field(terms),
                    ..
                }),
        } if mine(terms) => (vec![s::Term::Path(path.clone())], phrase, None),
        _ => return None,
    };
    Some(
        lower_terms(&left, phrase, scope, field).and_then(|lowered| match lowered {
            Some(tally) => Ok(Check::Tally(tally)),
            None => Err(vec![format!(
                "{}{UNSUPPORTED_SUFFIX}",
                s::print_assertion(assertion, &names)
            )]),
        }),
    )
}

fn lower_terms(
    left: &[s::Term],
    phrase: &s::Phrase,
    scope: &Scope,
    field: Option<&s::FieldOf>,
) -> Result<Option<Tally>, Vec<String>> {
    let aliases = scope.aliases();
    let names: Vec<&str> = aliases.iter().map(String::as_str).collect();
    let left = lower_side(left, &scope.as_left(), &names, field)?;
    let Some((test, right)) = lower_test(phrase, scope, &names).transpose()? else {
        return Ok(None);
    };
    Ok(left.map(|left| Tally { left, right, test }))
}

pub fn lower_condition(
    left: &s::Left,
    phrase: &s::Phrase,
    scope: &Scope,
) -> Option<Result<Option<Check>, Vec<String>>> {
    let term = match left {
        s::Left::Derived(derived) => s::Term::Derived(derived.clone()),
        s::Left::Elapsed(elapsed) => s::Term::Elapsed(elapsed.clone()),
        s::Left::Path(path) => match phrase {
            s::Phrase::Is {
                operand: s::Operand::Field(terms),
                ..
            }
            | s::Phrase::Order {
                operand: s::Operand::Field(terms),
                ..
            } if mine(terms) => s::Term::Path(path.clone()),
            _ => return None,
        },
    };
    Some(lower_terms(&[term], phrase, scope, None).map(|lowered| lowered.map(Check::Tally)))
}

pub fn derived_value(derived: &Derived, ctx: &Ctx) -> Result<Number, Cause> {
    work_derived(derived, ctx).result
}

pub fn derived_operands(derived: &Derived) -> (Vec<&Path>, Vec<&Path>, Vec<(&Path, &Path)>) {
    let mut plain = Vec::new();
    let mut counted = Vec::new();
    let mut elapsed = Vec::new();
    for term in &derived.terms {
        match term {
            Term::Path(path) => plain.push(path),
            Term::Elapsed(e) => elapsed.push((&e.from, &e.to)),
            Term::Counted(c) => counted.push(&c.path),
            Term::Number(_) => {}
        }
    }
    (plain, counted, elapsed)
}

pub(super) fn counted_faults(tally: &Tally, path: &Path, ctx: &Ctx) -> Vec<(Cause, String)> {
    counted_fault_clauses(tally, path, ctx)
        .into_iter()
        .map(|(cause, said)| (cause, clause::text(&clause::shown(&said))))
        .collect()
}

pub(super) fn counted_fault_clauses(
    tally: &Tally,
    path: &Path,
    ctx: &Ctx,
) -> Vec<(Cause, Vec<Clause>)> {
    let mut faults = Vec::new();
    for side in tally_sides(tally) {
        let Side::Derived(derived) = side else {
            continue;
        };
        for term in &derived.terms {
            if let Term::Counted(counted) = term
                && counted.path == *path
                && let Err(cause) = work_counted(counted, ctx).result
            {
                let said = counted_said(counted, ctx).0;
                if !said.is_empty() {
                    faults.push((cause, said));
                }
            }
        }
    }
    faults
}

/// What a `count of` or `sum of` row says. When the check's own pieces say
/// no count, every list and item its counts can't read follows them, in list
/// order.
pub fn with_all_items(check: &Tally, ctx: &Ctx, cause: Cause, mut said: Said) -> Said {
    let counted = |piece: &Piece| matches!(piece, Piece::Counted(_));
    if !check.counts() || !cause.is_failure() || said.iter().flatten().any(counted) {
        return said;
    }
    let items: Vec<Clause> = check
        .counted_clauses(ctx)
        .into_iter()
        .filter(|clause| clause.kind != clause::Kind::Root)
        .collect();
    if items.is_empty() {
        return said;
    }
    let from_params = check
        .counted_paths()
        .iter()
        .any(|path| path.start == path::Start::Params && path.steps.is_empty());
    if let Some(params) =
        super::message::params_that_arent_an_object(&Check::Tally(check.clone()), ctx)
        && from_params
        && !said
            .iter()
            .flatten()
            .any(|piece| *piece == Piece::Said(params.clone()))
    {
        said.insert(0, vec![Piece::Said(params)]);
    }
    said.push(vec![Piece::Counted(items)]);
    said
}

/// What a `count of` or `sum of` row says: the check's own pieces, with the
/// roots its whose reads first when a walked root can't be read, or else
/// with every item it can't read. A piece said beside several items is a
/// group of its own, so it is joined to them with `; `.
pub fn row_said(check: &Tally, ctx: &Ctx, cause: Cause, said: Said) -> Said {
    let rooted = with_walked_roots(check, ctx, said.clone());
    let said = if super::message::said_text(&rooted) == super::message::said_text(&said) {
        with_all_items(check, ctx, cause, said)
    } else {
        rooted
    };
    said.into_iter().flat_map(apart_from_items).collect()
}

fn apart_from_items(group: Vec<Piece>) -> Said {
    let several = |piece: &Piece| match piece {
        Piece::Counted(clauses) => clause::piece_count(&clause::shown(clauses)) > 1,
        Piece::Said(_) => false,
    };
    if group.iter().any(several) {
        group.into_iter().map(|piece| vec![piece]).collect()
    } else {
        vec![group]
    }
}

fn with_walked_roots(check: &Tally, ctx: &Ctx, said: Said) -> Said {
    let outer = outer_ctx(ctx);
    let whose: Vec<&Check> = tally_sides(check)
        .into_iter()
        .filter_map(|side| match side {
            Side::Derived(derived) => Some(derived),
            _ => None,
        })
        .flat_map(|derived| derived.terms.iter())
        .filter_map(|term| match term {
            Term::Counted(counted) => {
                let walked = walk::walk(
                    &counted.path,
                    &outer,
                    Options {
                        if_any: false,
                        empty_adds_nothing: true,
                    },
                );
                (walked.unreadable.is_none() && walked.failures.is_empty())
                    .then(|| counted.whose.iter())
            }
            _ => None,
        })
        .flatten()
        .collect();
    if !super::message::walks_a_root(&whose, &outer) {
        return said;
    }
    let roots = super::message::ordered_roots(&whose, &outer, &whose);
    let mut out: Said = roots
        .iter()
        .map(|root| vec![Piece::Said(root.clone())])
        .collect();
    for group in said {
        let kept: Vec<Piece> = group
            .into_iter()
            .filter_map(|piece| match piece {
                Piece::Said(text) if roots.contains(&text) => None,
                Piece::Counted(clauses) => Some(Piece::Counted(
                    clauses
                        .into_iter()
                        .filter(|c| c.kind != clause::Kind::Root || !roots.contains(&c.text))
                        .collect(),
                )),
                other => Some(other),
            })
            .filter(|piece| !piece.text().is_empty())
            .collect();
        if !kept.is_empty() {
            out.push(kept);
        }
    }
    out
}

pub fn tally_sides(check: &Tally) -> Vec<&Side> {
    std::iter::once(&check.left)
        .chain(check.right.as_ref())
        .collect()
}

pub fn derived_clauses(derived: &Derived, ctx: &Ctx) -> Vec<Vec<Clause>> {
    derived
        .terms
        .iter()
        .filter_map(|term| match term {
            Term::Counted(counted) => counted_clauses(counted, ctx),
            _ => None,
        })
        .collect()
}

impl Tally {
    /// The check where each `count of` or `sum of` a field whose `that`
    /// reads something that isn't there yet, as `reads` says, reads only the
    /// field of its kept items, as [`Derived::only_the_field`] says.
    #[must_use]
    pub fn only_the_field(&self, reads: impl Fn(&Check) -> bool) -> Tally {
        let side = |side: &Side| match side {
            Side::Plain(_) => side.clone(),
            Side::Derived(derived) => Side::Derived(derived.only_the_field(&reads)),
        };
        Tally {
            left: side(&self.left),
            right: self.right.as_ref().map(side),
            ..self.clone()
        }
    }

    /// Returns true when it reads a `count of` or a `sum of`, like
    /// `count of rs whose v is "a" is 1`.
    #[must_use]
    pub fn counts(&self) -> bool {
        std::iter::once(&self.left)
            .chain(self.right.as_ref())
            .any(|side| match side {
                Side::Derived(derived) => derived
                    .terms
                    .iter()
                    .any(|term| matches!(term, Term::Counted(_))),
                Side::Plain(_) => false,
            })
    }
}

/// The check with each `$params` or `$input` root it compares against
/// replaced by a value of the kind it needs, so that what an item reads can
/// be checked on its own when a root can't be read.
#[cfg(test)]
pub fn without_roots(check: &Check) -> Option<Check> {
    let root = |side: &compare::Side| matches!(side, compare::Side::Path(p) if matches!(p.start, path::Start::Params | path::Start::Input));
    let fill = |side: &compare::Side, value: &Value| {
        if root(side) {
            compare::Side::Value(value.clone())
        } else {
            side.clone()
        }
    };
    match check {
        Check::Compare(c) if root(&c.left) != root(&c.right) => {
            let value = match c.cmp {
                Cmp::Gt | Cmp::Gte | Cmp::Lt | Cmp::Lte => Value::from(0),
                Cmp::Eq | Cmp::Ne if c.ignoring.is_none() => return None,
                _ => Value::from(""),
            };
            Some(Check::Compare(Compare {
                left: fill(&c.left, &value),
                right: fill(&c.right, &value),
                cmp: c.cmp,
                within: c.within.clone(),
                ignoring: c.ignoring,
            }))
        }
        Check::CompareTime(c) if root(&c.left) != root(&c.right) => {
            let value = Value::from("2000-01-01T00:00:00Z");
            Some(Check::CompareTime(time::CompareTime {
                left: fill(&c.left, &value),
                right: fill(&c.right, &value),
                order: c.order,
            }))
        }
        _ => None,
    }
}

pub fn counted_clauses(counted: &Counted, ctx: &Ctx) -> Option<Vec<Clause>> {
    let said = counted_said(counted, ctx).0;
    (!said.is_empty()).then_some(said)
}

pub(super) fn told(item: &str, cause: Cause, said: &str) -> Clause {
    match said.strip_prefix("the subject ") {
        Some(rest) => Clause::item(item, cause, format!("{item} {rest}"), Vec::new()),
        None => Clause::item(
            item,
            cause,
            String::new(),
            vec![Clause::said(cause, said.to_string())],
        ),
    }
}

fn walk_clause(walked: &walk::Walked, failure: &walk::Failure) -> Clause {
    let under = failure
        .order
        .iter()
        .rposition(|seg| matches!(seg, walk::Seg::Index(_)));
    if crate::parts::is_item(&failure.item) {
        Clause::item(
            &failure.item,
            failure.cause,
            failure.msg.clone(),
            Vec::new(),
        )
    } else if let Some(at) = under {
        Clause::item(
            &walked.item_name(&failure.order[..=at]),
            failure.cause,
            failure.msg.clone(),
            Vec::new(),
        )
    } else {
        Clause::list(&failure.item, failure.cause, failure.msg.clone())
    }
}

fn said_text(said: &Clause) -> String {
    clause::text(std::slice::from_ref(said))
}

fn own_item(said: &Clause, name: &str) -> bool {
    said.kind == clause::Kind::Item
        && (said.name == name
            || said.name.starts_with(&format!("{name}:"))
            || said.name.starts_with(&format!("{name} ")))
}

fn rich_item(
    name: &str,
    path: String,
    cause: Cause,
    value: Value,
    location: Option<String>,
    item: Option<(&Value, String)>,
    text: &str,
) -> Value {
    let mut entry = serde_json::json!({
        "path": path,
        "item": name,
        "cause": cause.name(),
        "value": value,
        "locations": location.into_iter().collect::<Vec<_>>(),
        "ergo/text": text,
    });
    if let Some((value, at)) = item {
        entry["ergo/item"] = serde_json::json!({"value": value, "locations": [at]});
    }
    entry
}

enum ItemRead<'c> {
    End(Value),
    Field(&'c Check),
}

fn item_record<'c>(
    walked: &walk::Walked,
    item: &walk::WalkItem,
    focus: &Ctx<'c>,
    read: ItemRead<'c>,
    cause: Cause,
    text: &str,
) -> Option<Value> {
    let (path, value, location) = match read {
        ItemRead::End(value) => (
            walked.name_of(&item.end_segs, item.unaliased),
            value,
            Some(item.end_location.render()),
        ),
        ItemRead::Field(check) => {
            let own = |path: &Path| !walk::reads_outside(path) && path.start != path::Start::Params;
            let (path, read) = walk::named_side_of(check, focus, own).or_else(|| match check {
                Check::In(within) => match &within.values {
                    super::lists::Right::Field(list) if own(list) => {
                        Some((list, path::read(list, focus)))
                    }
                    _ => None,
                },
                _ => None,
            })?;
            let mut steps: Vec<path::Step> = walk::focus_segs(item, check)
                .iter()
                .map(walk::Seg::to_step)
                .collect();
            steps.extend(path.steps.iter().cloned());
            (
                walked.name_of_steps(steps, item.unaliased),
                read.value.cloned().unwrap_or(Value::Null),
                read.location.map(|l| l.render()),
            )
        }
    };
    Some(rich_item(
        &walked.name_of(&item.item_segs, item.unaliased),
        path,
        cause,
        value,
        location,
        Some((item.item.value, item.item.location.render())),
        text,
    ))
}

/// What a `count of` or `sum of` says about its list, and the list or items
/// it says it about, in the form a walk's failed items take.
pub fn counted_said(counted: &Counted, ctx: &Ctx) -> (Vec<Clause>, Vec<Value>) {
    let mut out: Vec<Clause> = Vec::new();
    let mut rich: Vec<Value> = Vec::new();
    {
        let outer = outer_ctx(ctx);
        if walk::path_needs_an_object_subject(&counted.path, ctx) {
            return (out, rich);
        }
        let (walked, read_path, listed) = counted_walk(counted, &outer);
        let (every_whose, _) = read_whose(counted, &walked);
        let roots = super::message::root_clauses(&every_whose, &outer);
        if let Some(outcome) = walked.unreadable {
            match outcome.cause() {
                Some(Cause::Absent) => {
                    let text = format!("{} is missing", walked.name);
                    out.push(Clause::list(&walked.name, Cause::Absent, text));
                }
                Some(Cause::Null) => {
                    let text = format!("{} is null", walked.name);
                    out.push(Clause::list(&walked.name, Cause::Null, text));
                }
                Some(Cause::Unusable) => {
                    let blocked = if walk::through_a_list(&read_path, &outer) {
                        Vec::new()
                    } else {
                        let found = super::message::blocked_of(&read_path, &outer);
                        if found.is_empty() {
                            super::message::blocked_before_key(&read_path, &outer)
                        } else {
                            found
                        }
                    };
                    if !blocked.is_empty() {
                        out.extend(
                            blocked
                                .into_iter()
                                .map(|text| Clause::list(&walked.name, Cause::Unusable, text)),
                        );
                    } else {
                        let read = path::read(&read_path, &outer);
                        if let (path::Outcome::Found, Some(value)) = (read.outcome, read.value)
                            && !value.is_array()
                            && !value.is_object()
                        {
                            let text =
                                super::message::isnt(&walked.name, value, "a list or an object");
                            out.push(Clause::list(&walked.name, Cause::Unusable, text));
                        }
                    }
                }
                _ => {}
            }
            if !out.is_empty() {
                let read = path::read(&read_path, &outer);
                rich.push(rich_item(
                    &walked.name,
                    walked.name.clone(),
                    outcome.cause().unwrap_or(Cause::Unusable),
                    read.value.cloned().unwrap_or(Value::Null),
                    read.location.map(|l| l.render()),
                    None,
                    &clause::text(&clause::shown(&out)),
                ));
            }
            out.splice(0..0, roots);
            return (out, rich);
        }
        if let (path::Start::Params, Some(params)) = (&counted.path.start, outer.params)
            && params.is_array()
            && !matches!(counted.path.steps.first(), Some(path::Step::Index(_)))
        {
            let text = super::message::isnt("$params", params, "an object");
            out.push(Clause::list("$params", Cause::Unusable, text));
            out.splice(0..0, roots);
            return (out, rich);
        }
        let mut found: Found = walked
            .failures
            .iter()
            .map(|f| {
                (
                    walk_clause(&walked, f),
                    f.order.clone(),
                    Some(f.to_rich_json()),
                )
            })
            .collect();
        let whose: Vec<&Check> = counted.whose.iter().collect();
        let mut at = outer.clone();
        let emptied: Vec<&Check> = whose
            .iter()
            .copied()
            .filter(|check| walk::empty_root(check, &outer))
            .collect();
        let mut any_undecided = !emptied.is_empty();
        if let Some(listed) = listed {
            found.extend(listed.found);
            any_undecided |= listed.undecided;
        }
        let alias = alias_read(counted, &outer);
        let mut alias_kept = false;
        for item in &walked.items {
            at.subject = item.item.clone();
            at.label = None;
            let focus = walk::focus_ctx(item, &outer);
            let name = walked.item_name(&item.item_segs);
            let mut undecided = false;
            let guarded = counted.whose.iter().any(|check| {
                walk::leaves_out(check, walk::focus_verdict(check, item, &at, &focus).0.cause)
            });
            for check in counted.whose.iter().filter(|_| !guarded) {
                let (verdict, lost) = walk::focus_verdict(check, item, &at, &focus);
                if !verdict.cause.is_failure()
                    && !emptied.iter().any(|empty| std::ptr::eq(*empty, check))
                {
                    continue;
                }
                undecided = true;
                any_undecided = true;
                let Some(said) = walk::item_own(check, item, &walked, &outer) else {
                    continue;
                };
                let read = if lost {
                    ItemRead::End(Value::Null)
                } else {
                    ItemRead::Field(check)
                };
                let record = own_item(&said, &name)
                    .then(|| {
                        item_record(&walked, item, &focus, read, said.cause, &said_text(&said))
                    })
                    .flatten();
                found.push((said, item.item_segs.clone(), record));
            }
            let kept = counted
                .whose
                .iter()
                .all(|check| walk::focus_verdict(check, item, &at, &focus).0.cause != Cause::Value);
            if undecided || !kept || counted.waits(item) {
                continue;
            }
            if alias.is_some() {
                alias_kept = true;
                continue;
            }
            let rest = crate::name::name(&item.rest_path());
            let said = if item.miss == Cause::NotAnObject {
                Some((
                    Cause::NotAnObject,
                    Clause::item(
                        &name,
                        Cause::NotAnObject,
                        super::message::isnt(&name, item.item.value, "an object"),
                        Vec::new(),
                    ),
                    Value::Null,
                ))
            } else {
                let miss = item_miss(item, &at);
                match item.end {
                    None if matches!(miss, Cause::Unusable | Cause::Null) => Some((
                        miss,
                        told(
                            &name,
                            miss,
                            &super::message::message(
                                &walk::focus_check(item),
                                &at,
                                &walk::lost_verdict(item, &at),
                            ),
                        ),
                        Value::Null,
                    )),
                    None => Some((
                        item.miss,
                        told(
                            &name,
                            item.miss,
                            &super::message::stated(&rest, item.miss, &Value::Null, "a number"),
                        ),
                        Value::Null,
                    )),
                    Some(end) if counted.kind == Kind::Sum && !end.is_number() => {
                        let c = if end.is_null() {
                            Cause::Null
                        } else {
                            Cause::Unusable
                        };
                        Some((
                            c,
                            told(&name, c, &super::message::stated(&rest, c, end, "a number")),
                            end.clone(),
                        ))
                    }
                    _ => None,
                }
            };
            if let Some((c, said, value)) = said
                && let Some(record) = item_record(
                    &walked,
                    item,
                    &focus,
                    ItemRead::End(value),
                    c,
                    &said_text(&said),
                )
            {
                found.push((said, item.item_segs.clone(), Some(record)));
            }
        }
        found.sort_by(|a, b| a.1.cmp(&b.1));
        out = if any_undecided {
            and_walked_roots(roots, &every_whose, &outer)
        } else {
            with_text_lists(roots, &every_whose, &outer)
        };
        out.extend(
            alias
                .as_ref()
                .filter(|_| alias_kept)
                .and_then(|(path, read)| alias_clause(counted.kind, path, read)),
        );
        for (said, _, record) in found {
            rich.extend(record);
            out.push(said);
        }
    }
    (out, rich)
}

fn with_text_lists(mut roots: Vec<Clause>, whose: &[&Check], outer: &Ctx) -> Vec<Clause> {
    for walked in super::message::walked_root_clauses(whose, outer) {
        if walked.last_of_cause && !roots.iter().any(|root| root.text == walked.text) {
            roots.push(walked);
        }
    }
    roots
}

fn and_walked_roots(mut roots: Vec<Clause>, whose: &[&Check], outer: &Ctx) -> Vec<Clause> {
    for walked in super::message::walked_root_clauses(whose, outer) {
        if !roots.iter().any(|root| root.text == walked.text) {
            roots.push(walked);
        }
    }
    roots
}

#[cfg(test)]
mod tests;
