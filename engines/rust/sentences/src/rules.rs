use crate::numbers::{
    Decimal, above_list_position, out_of_range, too_long, unusable_number, valid_pattern,
    written_time,
};
use crate::print::{increment, json_string, number_text, one_line, print_path};
use crate::tree::*;
use crate::words::is_word;
use std::cmp::Ordering;
use std::collections::BTreeSet;

const UNKNOWN_NAME: &str = "unknown name ";

/// Lists what is written wrong in a check that was read.
///
/// The messages are in `ergo.rego`'s words and sorted. It only reads the tree and the names in `aliases`. Rules that need the policy's names, like an alias named like a subject, are left to the engine. The list is empty when nothing is wrong.
///
/// ```
/// use ergo_policy_sentences::{check_problems, parse_check};
///
/// let check = parse_check("x is not null").unwrap();
/// assert_eq!(check_problems(&check, &[]), [r#""is not null" is written "exists""#]);
/// ```
pub fn check_problems(check: &Check, aliases: &[&str]) -> Vec<String> {
    let mut found = check_base(check, &[]);
    if found.iter().all(|m| m.starts_with(UNKNOWN_NAME)) {
        found.extend(check_self(check, aliases));
    }
    found.into_iter().collect()
}

/// Lists the `whose` conditions of a `from` line that compare a field with itself, when the line has no other problem.
///
/// ```
/// use ergo_policy_sentences::{from_self_problems, parse_from};
///
/// let line = parse_from("things whose x is x").unwrap();
/// assert_eq!(from_self_problems(&line, &[]), ["whose: x is compared with itself"]);
/// ```
pub fn from_self_problems(line: &FromLine, aliases: &[&str]) -> Vec<String> {
    if !from_base(line).is_empty() {
        return Vec::new();
    }
    let mut out = BTreeSet::new();
    for condition in &line.whose {
        let FromCondition::Condition(condition) = condition else {
            continue;
        };
        if condition.that {
            continue;
        }
        let Left::Path(path) = &condition.left else {
            continue;
        };
        if let Some(term) = self_term(&condition.phrase)
            && same_path(path, term, aliases, true)
        {
            out.insert(format!(
                "whose: {} is compared with itself",
                print_path(term, Side::Left, aliases)
            ));
        }
    }
    out.into_iter().collect()
}

/// Lists only the problems of a check that come from a field compared with itself.
///
/// It gives what [`check_problems`] gives when the check has no other problem, and an empty list otherwise.
///
/// ```
/// use ergo_policy_sentences::{check_self_problems, parse_check};
///
/// let check = parse_check("x equals x").unwrap();
/// assert_eq!(check_self_problems(&check, &[]), ["x is compared with itself"]);
/// ```
pub fn check_self_problems(check: &Check, aliases: &[&str]) -> Vec<String> {
    if check_base(check, &[]).is_empty() {
        check_self(check, aliases).into_iter().collect()
    } else {
        Vec::new()
    }
}

/// Lists what is written wrong in a `for` line that was read.
///
/// The messages are in `ergo.rego`'s words and sorted. It only reads the tree and the names in `aliases`. Rules that need the policy's names, like an alias named like a subject, are left to the engine. The list is empty when nothing is wrong.
pub fn for_problems(line: &ForLine, aliases: &[&str]) -> Vec<String> {
    let mut found = for_base(line, &[]);
    if found.iter().all(|m| m.starts_with(UNKNOWN_NAME)) {
        found.extend(for_self(line, aliases));
    }
    found.into_iter().collect()
}

/// Lists what is written wrong in a `from` line that was read.
///
/// The messages are in `ergo.rego`'s words and sorted. Rules that need the policy's names are left to the engine. The list is empty when nothing is wrong.
pub fn from_problems(line: &FromLine) -> Vec<String> {
    from_base(line).into_iter().collect()
}

/// Lists what is written wrong in an example's `when` line that was read.
///
/// The messages are the ones a check gives for the same rule, like `unknown name $foo` or `number out of range: 1e400`, and the ones only a `when` line gives, like `a when line changes the input, never $params`, sorted. The list is empty when nothing is wrong.
///
/// ```
/// use ergo_policy_sentences::{parse_when, when_problems};
///
/// let line = parse_when("$foo becomes 1").unwrap();
/// assert_eq!(when_problems(&line), ["unknown name $foo"]);
/// ```
pub fn when_problems(line: &WhenLine) -> Vec<String> {
    when_base(line).into_iter().collect()
}

const WALK_TOO_LONG: &str = "every and one of over more than ten steps aren't supported yet";
const MOST_WALK_STEPS: usize = 10;
const WHEN_PARAMS: &str = "a when line changes the input, never $params";
const EXAMPLE_FOR_PARAMS: &str = "an example's for line reads the input, never $params";
pub(crate) const WHEN_POSITION: &str =
    "in a when line, a position takes the place of every and one of";
const EXAMPLE_FOR_POSITION: &str =
    "in an example's for line, a position takes the place of every and one of";
const WHEN_WHOLE_INPUT: &str = "a when line changes a part of the input, not the whole of it";
const EXAMPLE_FOR_WHOLE_INPUT: &str =
    "an example's for line takes a list inside the input, not the whole of it";

fn whole_input(path: &Path) -> bool {
    path.start == Start::Input && path.steps.is_empty() && path.position.is_none()
}

pub(crate) fn when_base(line: &WhenLine) -> BTreeSet<String> {
    let mut walk = Walk::default();
    let (choices, path, value) = match line {
        WhenLine::Becomes {
            choices,
            path,
            value,
            ..
        } => (*choices, path, Some(value)),
        WhenLine::GoesMissing { choices, path, .. } => (*choices, path, None),
        WhenLine::Gets { path, value } | WhenLine::AppearsAs { path, value } => {
            (None, path, Some(value))
        }
        WhenLine::GoesInReverseOrder { path } => (None, path, None),
    };
    walk.path(path);
    if path.start == Start::Params {
        walk.out.insert(WHEN_PARAMS.to_string());
    }
    if whole_input(path) {
        walk.out.insert(WHEN_WHOLE_INPUT.to_string());
    }
    if choices.is_some() && path.position.is_some() {
        walk.out.insert(WHEN_POSITION.to_string());
    }
    if choices.is_some() && written_steps(path) > MOST_WALK_STEPS {
        walk.out.insert(WALK_TOO_LONG.to_string());
    }
    match value {
        Some(WhenValue::Value(value)) => walk.value(value),
        Some(WhenValue::Path(path)) => walk.path(path),
        Some(WhenValue::Named(name)) if bad_name(name) => {
            walk.out.insert(format!("{name} can't name a value"));
        }
        Some(WhenValue::Named(_)) | None => {}
    }
    walk.finish()
}

/// Lists what is written wrong in an example's `for` line that was read.
///
/// The messages are the ones a check's `for` line gives for the same rule, like `x is given twice`, and the ones only an example's `for` line gives, like `an example's for line reads the input, never $params`, sorted. The list is empty when nothing is wrong.
pub fn example_for_problems(line: &ExampleForLine) -> Vec<String> {
    example_for_base(line).into_iter().collect()
}

fn example_alias(item: &ExampleForItem) -> &str {
    match item {
        ExampleForItem::Walk { alias, .. } | ExampleForItem::Pick { alias, .. } => alias,
    }
}

fn example_path(item: &ExampleForItem) -> &Path {
    match item {
        ExampleForItem::Walk { path, .. } | ExampleForItem::Pick { path, .. } => path,
    }
}

pub(crate) fn example_for_base(line: &ExampleForLine) -> BTreeSet<String> {
    let mut walk = Walk::default();
    let aliases: Vec<&str> = line.items.iter().map(example_alias).collect();
    for (n, item) in line.items.iter().enumerate() {
        let alias = aliases[n];
        if aliases[..n].contains(&alias) {
            walk.out.insert(format!("{alias} is given twice"));
        }
        if bad_name(alias) {
            walk.out.insert(format!("{alias} can't be an alias"));
        }
        if let ExampleForItem::Pick {
            position: Position::Item { number, .. },
            ..
        } = item
        {
            walk.index(number);
        }
        let path = example_path(item);
        if matches!(item, ExampleForItem::Walk { .. }) && path.position.is_some() {
            walk.out.insert(EXAMPLE_FOR_POSITION.to_string());
        }
        walk.path(path);
        if path.start == Start::Params {
            walk.out.insert(EXAMPLE_FOR_PARAMS.to_string());
        }
        if matches!(item, ExampleForItem::Walk { .. }) && whole_input(path) {
            walk.out.insert(EXAMPLE_FOR_WHOLE_INPUT.to_string());
        }
        if written_steps(path) > MOST_WALK_STEPS {
            walk.out.insert(WALK_TOO_LONG.to_string());
        }
    }
    walk.finish()
}

fn reads_alias(path: &Path, alias: &str) -> bool {
    let start = matches!(&path.start, Start::Field { key, dot: false } if key == alias);
    start
        || path.steps.iter().any(|step| {
            matches!(
                step,
                Step::NamedBy(Reference::Name(name)) | Step::Brackets(Reference::Name(name))
                    if name == alias
            )
        })
}

fn when_paths(line: &WhenLine) -> Vec<&Path> {
    let (path, value) = match line {
        WhenLine::Becomes { path, value, .. }
        | WhenLine::Gets { path, value }
        | WhenLine::AppearsAs { path, value } => (path, Some(value)),
        WhenLine::GoesMissing { path, .. } | WhenLine::GoesInReverseOrder { path } => (path, None),
    };
    let mut paths = vec![path];
    if let Some(WhenValue::Path(value)) = value {
        paths.push(value);
    }
    paths
}

/// Names each alias of an example's `for` line that neither a later item nor any of the example's `when` lines reads, like `nothing reads the alias d`.
///
/// A path reads an alias when it starts with it, bare, or names a key with it after `named by` or in brackets. A path that starts with a dot, like `.d`, reads the field.
///
/// ```
/// use ergo_policy_sentences::{parse_example_for, parse_when, unread_aliases};
///
/// let line = parse_example_for("every deployments as d").unwrap();
/// let when = parse_when("every deployments.approvers becomes null").unwrap();
/// assert_eq!(unread_aliases(&line, &[when]), ["nothing reads the alias d"]);
/// ```
pub fn unread_aliases(line: &ExampleForLine, when: &[WhenLine]) -> Vec<String> {
    let in_when: Vec<&Path> = when.iter().flat_map(when_paths).collect();
    line.items
        .iter()
        .enumerate()
        .map(|(n, item)| (n, example_alias(item)))
        .filter(|(n, alias)| {
            let later = line.items[n + 1..]
                .iter()
                .any(|item| reads_alias(example_path(item), alias));
            !later && !in_when.iter().any(|path| reads_alias(path, alias))
        })
        .map(|(_, alias)| format!("nothing reads the alias {alias}"))
        .collect()
}

pub(crate) fn check_base(check: &Check, hidden: &[Condition]) -> BTreeSet<String> {
    let mut walk = Walk::default();
    for condition in hidden {
        walk.condition(condition);
    }
    for assertion in &check.assertions {
        walk.assertion(assertion);
    }
    walk.finish()
}

pub(crate) fn for_base(line: &ForLine, hidden: &[Condition]) -> BTreeSet<String> {
    let mut walk = Walk::default();
    for condition in hidden {
        walk.condition(condition);
    }
    let aliases: Vec<&str> = line.items.iter().map(alias_of).collect();
    for (n, item) in line.items.iter().enumerate() {
        if aliases[..n].contains(&aliases[n]) {
            walk.out.insert(format!("{} is given twice", aliases[n]));
        }
        walk.item(item, &aliases);
    }
    walk.finish()
}

pub(crate) fn path_base(path: &Path) -> BTreeSet<String> {
    let mut walk = Walk::default();
    walk.path(path);
    walk.finish()
}

pub(crate) fn from_base(line: &FromLine) -> BTreeSet<String> {
    let mut walk = Walk::default();
    walk.path(&line.path);
    if let Some(each) = &line.named_by_each_of {
        walk.path(each);
    }
    for condition in &line.whose {
        match condition {
            FromCondition::Condition(condition) => walk.condition(condition),
            FromCondition::Quantified {
                quantifier,
                path,
                options,
                phrase,
            } => {
                walk.if_any_with_some(*quantifier, options.if_any);
                walk.member_with_distinct(options.distinct, options.member);
                walk.path(path);
                walk.phrase(phrase, true);
            }
        }
    }
    walk.finish()
}

fn alias_of(item: &ForItem) -> &str {
    match item {
        ForItem::Walk { alias, .. } | ForItem::Pick { alias, .. } => alias,
    }
}

fn bad_name(name: &str) -> bool {
    is_word(name) || name == "params" || name == "input"
}

fn op_name(phrase: &Phrase) -> &'static str {
    match phrase {
        Phrase::Is { not: false, .. } => "is",
        Phrase::Is { not: true, .. } => "is not",
        Phrase::Order { order, .. } => match order {
            Order::AtLeast => "is at least",
            Order::AtMost => "is at most",
            Order::MoreThan => "is more than",
            Order::LessThan => "is less than",
        },
        Phrase::Between { not: false, .. } => "is between",
        Phrase::Between { not: true, .. } => "is not between",
        Phrase::OneOf { not: true, .. } => "is not one of",
        Phrase::OneOf { not: false, .. } => "is one of",
        Phrase::NonEmptyString => "is a non-empty string",
        Phrase::NotNonEmptyString => "is not a non-empty string",
        Phrase::Type(_) => "is a",
        Phrase::NotType(_) => "is not a",
        Phrase::Empty { not: true } => "is not empty",
        Phrase::Empty { not: false } => "is empty",
        Phrase::Exists { not: true } => "does not exist",
        Phrase::Exists { not: false } => "exists",
        Phrase::ContainsAll(_) => "contains all of",
        Phrase::ContainsNone(_) => "contains none of",
        Phrase::ContainsSome(_) => "contains some of",
        Phrase::NotContainsAll(_) => "does not contain all of",
        Phrase::Contains { not: true, .. } => "does not contain",
        Phrase::Contains { not: false, .. } => "contains",
        Phrase::Matches { not: true, .. } => "does not match",
        Phrase::Matches { not: false, .. } => "matches",
        Phrase::StartsWith(_) => "starts with",
        Phrase::EndsWith(_) => "ends with",
        Phrase::NotStartsWith(_) => "does not start with",
        Phrase::NotEndsWith(_) => "does not end with",
        Phrase::Alphabetically {
            after: false,
            or_equal: false,
            ..
        } => "is alphabetically before",
        Phrase::Alphabetically {
            after: true,
            or_equal: false,
            ..
        } => "is alphabetically after",
        Phrase::Alphabetically {
            after: false,
            or_equal: true,
            ..
        } => "is alphabetically on or before",
        Phrase::Alphabetically {
            after: true,
            or_equal: true,
            ..
        } => "is alphabetically on or after",
        Phrase::Time { time, .. } => match time {
            TimeOrder::Before => "is before",
            TimeOrder::After => "is after",
            TimeOrder::OnOrAfter => "is on or after",
            TimeOrder::OnOrBefore => "is on or before",
        },
        Phrase::Ignoring { phrase, .. } => op_name(phrase),
    }
}

fn takes_ignoring(phrase: &Phrase) -> bool {
    matches!(
        phrase,
        Phrase::Is { within: None, .. } | Phrase::OneOf { .. }
    )
}

fn comparable(phrase: &Phrase) -> bool {
    matches!(
        phrase.bare(),
        Phrase::Is { .. } | Phrase::Order { .. } | Phrase::Between { .. }
    )
}

fn in_range_number(value: &Value) -> bool {
    matches!(value, Value::Number(n) if !unusable_number(n))
}

#[derive(Default)]
struct Walk {
    out: BTreeSet<String>,
    counted: bool,
}

impl Walk {
    fn finish(self) -> BTreeSet<String> {
        self.out
    }

    fn member_with_distinct(&mut self, distinct: bool, member: bool) {
        if distinct && member {
            self.out
                .insert("\"distinct\" can't go with \"every member of\"".to_string());
        }
    }

    fn if_any_with_some(&mut self, quantifier: Quantifier, if_any: bool) {
        if quantifier == Quantifier::Some && if_any {
            self.out
                .insert("\"if any\" can't go with \"some\"".to_string());
        }
    }

    fn index(&mut self, digits: &str) {
        if above_list_position(digits) {
            self.out
                .insert(format!("{digits} can't be a list position"));
        }
    }

    fn path(&mut self, path: &Path) {
        if let Some(Position::Item { number, .. }) = &path.position {
            self.index(number);
        }
        match &path.start {
            Start::Field { key, dot: false } if is_word(key) => {
                self.out.insert(format!(
                    "\"{key}\" is a word of the grammar: write \".{key}\""
                ));
            }
            Start::Unknown(name) => {
                self.out.insert(format!("unknown name {name}"));
            }
            _ => {}
        }
        for step in &path.steps {
            match step {
                Step::Index(digits) => self.index(digits),
                Step::NamedBy(Reference::Unknown { name, .. })
                | Step::Brackets(Reference::Unknown { name, .. }) => {
                    self.out.insert(format!("unknown name {name}"));
                }
                Step::NamedBy(Reference::Name(name)) | Step::Brackets(Reference::Name(name))
                    if bad_name(name) =>
                {
                    self.out.insert(format!("{name} can't be an alias"));
                }
                _ => {}
            }
        }
    }

    fn number(&mut self, text: &str) {
        if out_of_range(text) {
            self.out.insert(format!("number out of range: {text}"));
        } else if too_long(text) {
            self.out.insert(format!(
                "number with more than 15 significant digits: {text}"
            ));
        }
    }

    fn value(&mut self, value: &Value) {
        if let Value::Number(text) = value {
            self.number(text);
        }
    }

    fn derived(&mut self, derived: &Derived) {
        self.member_with_distinct(derived.distinct, derived.member);
        self.path(&derived.path);
        for condition in &derived.whose {
            self.condition(condition);
        }
    }

    fn elapsed(&mut self, elapsed: &Elapsed) {
        self.path(&elapsed.from);
        self.path(&elapsed.to);
    }

    fn term(&mut self, term: &Term) {
        match term {
            Term::Path(path) => self.path(path),
            Term::Number(text) => self.number(text),
            Term::Derived(derived) => self.derived(derived),
            Term::Elapsed(elapsed) => self.elapsed(elapsed),
        }
    }

    fn operand(&mut self, operand: &Operand) {
        match operand {
            Operand::Value(value) => self.value(value),
            Operand::Field(terms) => terms.iter().for_each(|t| self.term(t)),
            Operand::Joined(pieces) => pieces.iter().for_each(|p| self.operand(p)),
        }
    }

    fn joined(&mut self, operand: &Operand, within: bool) {
        let Operand::Joined(pieces) = operand else {
            return;
        };
        if within {
            self.out
                .insert("\"within\" can't take \"followed by\"".to_string());
        }
        for piece in pieces {
            match piece {
                Operand::Value(value) if !matches!(value, Value::String(_)) => {
                    self.out.insert("\"followed by\" takes text".to_string());
                }
                Operand::Field(terms) if !matches!(terms.as_slice(), [Term::Path(_)]) => {
                    self.out.insert(
                        "\"followed by\" can't take a \"count of\", a \"sum of\" or a \"plus\""
                            .to_string(),
                    );
                }
                _ => {}
            }
        }
    }

    fn list(&mut self, list: &List) {
        match list {
            List::Values(values) => values.iter().for_each(|v| self.value(v)),
            List::Path(path) => self.path(path),
        }
    }

    fn phrase(&mut self, phrase: &Phrase, quantified: bool) {
        let op = op_name(phrase);
        if quantified
            && matches!(
                phrase,
                Phrase::Contains { .. }
                    | Phrase::ContainsAll(_)
                    | Phrase::ContainsNone(_)
                    | Phrase::ContainsSome(_)
                    | Phrase::NotContainsAll(_)
            )
        {
            self.out.insert(format!(
                "\"{op}\" after \"every\" or \"some\" would check each item of the last list, not the list: put the walk on a for line"
            ));
        }
        match phrase {
            Phrase::Is {
                not,
                operand,
                within,
            } => {
                if *not && matches!(operand, Operand::Value(Value::Null)) {
                    self.out
                        .insert("\"is not null\" is written \"exists\"".to_string());
                }
                if let Some(within) = within {
                    if let Operand::Value(value) = operand
                        && !in_range_number(value)
                    {
                        self.out
                            .insert("\"within\" only compares numbers".to_string());
                    }
                    if let Some(decimal) = Decimal::read(within)
                        && !decimal.unusable()
                        && decimal.is_negative()
                    {
                        self.out
                            .insert("\"within\" needs a number of 0 or more".to_string());
                    }
                    self.number(within);
                }
                self.joined(operand, within.is_some());
                self.operand(operand);
            }
            Phrase::Order { operand, .. } => {
                if matches!(operand, Operand::Joined(_)) {
                    self.out
                        .insert(format!("\"{op}\" can't take \"followed by\""));
                }
                self.joined(operand, false);
                if let Operand::Value(value) = operand
                    && !matches!(value, Value::Number(_))
                {
                    self.out.insert(format!("\"{op}\" takes a number"));
                }
                self.operand(operand);
            }
            Phrase::Time { operand, .. } => {
                if matches!(operand, Operand::Joined(_)) {
                    self.out
                        .insert(format!("\"{op}\" can't take \"followed by\""));
                }
                self.joined(operand, false);
                if let Operand::Value(value) = operand {
                    let fine = match value {
                        Value::Number(_) => true,
                        Value::String(text) => written_time(text),
                        _ => false,
                    };
                    if !fine {
                        self.out
                            .insert(format!("\"{op}\" takes a time or a number"));
                    }
                }
                self.operand(operand);
            }
            Phrase::StartsWith(operand)
            | Phrase::EndsWith(operand)
            | Phrase::NotStartsWith(operand)
            | Phrase::NotEndsWith(operand)
            | Phrase::Alphabetically { operand, .. } => {
                if let Operand::Value(value) = operand
                    && !matches!(value, Value::String(_))
                {
                    self.out.insert(format!("\"{op}\" takes text"));
                }
                self.joined(operand, false);
                self.operand(operand);
            }
            Phrase::Contains { operand, .. } => {
                self.joined(operand, false);
                self.operand(operand);
            }
            Phrase::Between { min, max, .. } => {
                self.number(min);
                self.number(max);
                if let (Some(low), Some(high)) = (Decimal::read(min), Decimal::read(max))
                    && !low.unusable()
                    && !high.unusable()
                    && low.compare(&high) == Ordering::Greater
                {
                    self.out.insert("min above max".to_string());
                }
            }
            Phrase::OneOf { list, .. }
            | Phrase::ContainsAll(list)
            | Phrase::ContainsNone(list)
            | Phrase::ContainsSome(list)
            | Phrase::NotContainsAll(list) => {
                self.list(list);
            }
            Phrase::Matches { list, .. } => {
                if let List::Values(values) = list {
                    for value in values {
                        let text = match value {
                            Value::String(text) if valid_pattern(text) => continue,
                            Value::String(text) => json_string(text),
                            Value::Number(text) if unusable_number(text) => continue,
                            Value::Number(text) => number_text(text),
                            Value::True => "true".to_string(),
                            Value::False => "false".to_string(),
                            Value::Null => "null".to_string(),
                        };
                        self.out.insert(format!("invalid pattern {text}"));
                    }
                }
                self.list(list);
            }
            Phrase::Exists { .. }
            | Phrase::Empty { .. }
            | Phrase::NonEmptyString
            | Phrase::NotNonEmptyString
            | Phrase::Type(_)
            | Phrase::NotType(_) => {}
            Phrase::Ignoring { phrase, ignoring } => {
                let counted = std::mem::take(&mut self.counted);
                self.phrase(phrase, quantified);
                self.ignoring(phrase, *ignoring, counted);
            }
        }
        self.counted = false;
    }

    fn ignoring(&mut self, phrase: &Phrase, ignoring: Ignoring, counted: bool) {
        let words = ignoring.words();
        if ignoring == Ignoring::SurroundingSpacesAndCase {
            self.out.insert(format!(
                "\"{words}\" is written \"{}\"",
                Ignoring::CaseAndSurroundingSpaces.words()
            ));
        }
        if let Phrase::OneOf {
            not,
            list: List::Path(path),
        } = phrase
            && written_steps(path) > 1
        {
            let op = if *not { "is not in" } else { "is in" };
            self.out
                .insert(format!("\"{op}\" can't take \"{words}\" yet"));
            return;
        }
        if !takes_ignoring(phrase) {
            let op = match phrase {
                Phrase::Is {
                    within: Some(_), ..
                } => "within",
                other => op_name(other),
            };
            self.out.insert(format!("\"{op}\" can't take \"{words}\""));
            return;
        }
        if counted {
            self.out.insert(format!(
                "\"{words}\" can't follow a \"count of\", a \"sum of\" or a \"plus\""
            ));
            return;
        }
        let text = |value: &Value| matches!(value, Value::String(_));
        let takes_text = match phrase {
            Phrase::Is {
                operand: Operand::Value(value),
                ..
            } => text(value),
            Phrase::OneOf {
                list: List::Values(values),
                ..
            } => values.iter().all(text),
            _ => true,
        };
        if !takes_text {
            self.out.insert(format!("\"{words}\" takes text"));
        }
        if let Phrase::Is {
            operand: Operand::Field(terms),
            ..
        } = phrase
            && !matches!(terms.as_slice(), [Term::Path(_)])
        {
            self.out.insert(format!(
                "\"{words}\" can't take a \"count of\", a \"sum of\" or a \"plus\""
            ));
        }
    }

    fn after_terms(&mut self, terms: &[Term], phrase: &Phrase) {
        self.counted = true;
        if let Phrase::Is {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::Contains {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::StartsWith(Operand::Joined(_))
        | Phrase::EndsWith(Operand::Joined(_))
        | Phrase::NotStartsWith(Operand::Joined(_))
        | Phrase::NotEndsWith(Operand::Joined(_))
        | Phrase::Alphabetically {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::Order {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::Time {
            operand: Operand::Joined(_),
            ..
        } = phrase.bare()
        {
            self.out.insert(
                "\"followed by\" can't follow a \"count of\", a \"sum of\" or a \"plus\""
                    .to_string(),
            );
        }
        if !comparable(phrase) {
            self.out.insert(format!(
                "\"{}\" can't follow a \"count of\", a \"sum of\" or a \"plus\"",
                op_name(phrase)
            ));
        }
        if let [Term::Number(text)] = terms
            && !unusable_number(text)
        {
            self.out
                .insert("a number can't start a sentence".to_string());
        }
    }

    fn condition(&mut self, condition: &Condition) {
        if condition.that {
            self.phrase(&condition.phrase, false);
            return;
        }
        match &condition.left {
            Left::Path(path) => self.path(path),
            Left::Derived(derived) => {
                self.derived(derived);
                self.after_terms(&[], &condition.phrase);
            }
            Left::Elapsed(elapsed) => {
                self.elapsed(elapsed);
                self.after_terms(&[], &condition.phrase);
            }
        }
        self.phrase(&condition.phrase, false);
    }

    fn field_of(&mut self, field: &Option<FieldOf>) {
        let Some(field) = field else { return };
        if field.path.position.is_some() {
            self.out.insert(PICK_PLACE.to_string());
        }
        self.path(&field.path);
        for condition in &field.that {
            self.condition(condition);
        }
        if field
            .that
            .iter()
            .any(|condition| holds_of(&condition.phrase))
        {
            self.out.insert(THAT_OF.to_string());
        }
    }

    fn assertion(&mut self, assertion: &Assertion) {
        match assertion {
            Assertion::Plain { path, phrase } => {
                self.path(path);
                self.phrase(phrase, false);
            }
            Assertion::Quantified {
                quantifier,
                path,
                options,
                whose,
                phrase,
                field,
            } => {
                self.if_any_with_some(*quantifier, options.if_any);
                self.member_with_distinct(options.distinct, options.member);
                self.field_of(field);
                self.path(path);
                for condition in whose {
                    self.condition(condition);
                }
                self.phrase(phrase, true);
            }
            Assertion::Derived {
                terms,
                phrase,
                field,
            } => {
                self.field_of(field);
                for term in terms {
                    match term {
                        Term::Derived(derived) => self.derived(derived),
                        other => self.term(other),
                    }
                }
                self.after_terms(terms, phrase);
                self.phrase(phrase, false);
            }
        }
    }

    fn item(&mut self, item: &ForItem, aliases: &[&str]) {
        let alias = alias_of(item);
        if bad_name(alias) {
            self.out.insert(format!("{alias} can't be an alias"));
        }
        match item {
            ForItem::Walk {
                quantifier,
                path,
                whose,
                if_any,
                distinct,
                member,
                ..
            } => {
                self.if_any_with_some(*quantifier, *if_any);
                self.member_with_distinct(*distinct, *member);
                self.path(path);
                for condition in whose {
                    self.condition(condition);
                }
            }
            ForItem::Pick {
                position,
                path,
                whose,
                sorted_by,
                ..
            } => {
                if let Position::Item { number, .. } = position {
                    self.index(number);
                }
                self.path(path);
                for condition in whose {
                    self.condition(condition);
                }
                if let Some(sorted) = sorted_by {
                    self.path(&sorted.path);
                    if sorted.path.position.is_some()
                        || matches!(
                            sorted.path.start,
                            Start::Params | Start::Input | Start::Unknown(_)
                        )
                    {
                        self.out
                            .insert("\"sorted by\" reads a field of each item".to_string());
                    } else {
                        let name = match &sorted.path.start {
                            Start::Field { key, dot: false } => Some(key.as_str()),
                            _ => None,
                        };
                        if let Some(name) = name
                            && aliases.contains(&name)
                        {
                            self.out.insert(format!(
                                "\"sorted by\" reads a field of the item, not {name}: write \".{name}\""
                            ));
                        }
                    }
                }
            }
        }
    }
}

#[derive(PartialEq)]
enum Kind {
    That,
    Params,
    Input,
    Unknown(String),
    Field(String),
}

fn normal_step(step: &Step) -> Step {
    match step {
        Step::BracketKey(key) => Step::Key(key.clone()),
        Step::Brackets(reference) => Step::NamedBy(reference.clone()),
        other => other.clone(),
    }
}

fn lifted(path: &Path) -> (Option<Position>, Vec<Step>) {
    match (&path.position, &path.start, path.steps.last()) {
        (None, _, Some(Step::Index(number))) => (
            Some(Position::Item {
                number: increment(number),
                from_last: false,
            }),
            path.steps[..path.steps.len() - 1]
                .iter()
                .map(normal_step)
                .collect(),
        ),
        _ => (
            path.position.clone(),
            path.steps.iter().map(normal_step).collect(),
        ),
    }
}

fn kind_of(path: &Path) -> Kind {
    match &path.start {
        Start::That => Kind::That,
        Start::Params => Kind::Params,
        Start::Input => Kind::Input,
        Start::Unknown(name) => Kind::Unknown(name.clone()),
        Start::Field { key, .. } | Start::Quoted(key) => Kind::Field(key.clone()),
    }
}

fn dot_of(path: &Path) -> bool {
    matches!(path.start, Start::Field { dot: true, .. })
}

fn first_key(path: &Path) -> Option<&str> {
    match &path.start {
        Start::Field { key, .. } | Start::Quoted(key) => Some(key),
        _ => None,
    }
}

fn same_path(left: &Path, right: &Path, aliases: &[&str], left_own: bool) -> bool {
    if kind_of(left) != kind_of(right) || lifted(left) != lifted(right) {
        return false;
    }
    match first_key(left) {
        Some(key) if aliases.contains(&key) => {
            if left_own {
                dot_of(right)
            } else {
                dot_of(left) == dot_of(right)
            }
        }
        _ => true,
    }
}

fn self_term(phrase: &Phrase) -> Option<&Path> {
    let operand = match phrase.bare() {
        Phrase::Is { operand, .. }
        | Phrase::Order { operand, .. }
        | Phrase::Time { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand)
        | Phrase::Alphabetically { operand, .. } => operand,
        _ => return None,
    };
    match operand {
        Operand::Field(terms) => match terms.as_slice() {
            [Term::Path(path)] => Some(path),
            _ => None,
        },
        _ => None,
    }
}

/// Stands for the subject's name in a problem, and the engine writes the name in its place.
pub const SUBJECT_MARK: char = '\u{1}';

fn marked_example(path: &str) -> String {
    let quoted = one_line(&json_string(&format!(".{path}")));
    format!("\"{SUBJECT_MARK}{}", quoted.trim_start_matches('"'))
}

fn phrase_operand_terms(phrase: &Phrase) -> &[Term] {
    match phrase.bare() {
        Phrase::Is { operand, .. }
        | Phrase::Order { operand, .. }
        | Phrase::Time { operand, .. }
        | Phrase::Contains { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand)
        | Phrase::Alphabetically { operand, .. } => match operand {
            Operand::Field(terms) => terms,
            _ => &[],
        },
        _ => &[],
    }
}

fn phrase_list_path(phrase: &Phrase) -> Option<&Path> {
    match phrase.bare() {
        Phrase::OneOf { list, .. }
        | Phrase::Matches { list, .. }
        | Phrase::ContainsAll(list)
        | Phrase::ContainsNone(list)
        | Phrase::ContainsSome(list)
        | Phrase::NotContainsAll(list) => match list {
            List::Path(path) => Some(path),
            List::Values(_) => None,
        },
        _ => None,
    }
}

pub(crate) const PICK_PLACE: &str =
    r#"a pick goes on a for line, like "for: first of items whose ok is true as x""#;

pub(crate) const THAT_OF: &str = "a \"that\" in front of the list can't have \"of\" on its right side: put the list on a for line";

fn term_holds_of(term: &Term) -> bool {
    match term {
        Term::Path(path) => path.position.is_some(),
        Term::Derived(_) => true,
        Term::Elapsed(elapsed) => elapsed.from.position.is_some() || elapsed.to.position.is_some(),
        Term::Number(_) => false,
    }
}

fn operand_holds_of(operand: &Operand) -> bool {
    match operand {
        Operand::Value(_) => false,
        Operand::Field(terms) => terms.iter().any(term_holds_of),
        Operand::Joined(pieces) => pieces.iter().any(operand_holds_of),
    }
}

pub(crate) fn holds_of(phrase: &Phrase) -> bool {
    let operand = match phrase.bare() {
        Phrase::Is { operand, .. }
        | Phrase::Order { operand, .. }
        | Phrase::Time { operand, .. }
        | Phrase::Contains { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand)
        | Phrase::Alphabetically { operand, .. } => operand_holds_of(operand),
        _ => false,
    };
    operand || phrase_list_path(phrase).is_some_and(|path| path.position.is_some())
}

fn term_paths(term: &Term) -> Vec<&Path> {
    match term {
        Term::Derived(derived) => vec![&derived.path],
        Term::Elapsed(elapsed) => vec![&elapsed.from, &elapsed.to],
        _ => Vec::new(),
    }
}

fn rooted_start(path: &Path) -> bool {
    matches!(
        path.start,
        Start::Params | Start::Input | Start::Unknown(_) | Start::That
    )
}

fn focus_names(condition: &Condition, aliases: &[&str]) -> Vec<String> {
    let text = |path: &Path| print_path(path, Side::Left, &[]);
    let mut names = Vec::new();
    match &condition.left {
        Left::Path(path) if !condition.that && !rooted_start(path) => names.push(text(path)),
        Left::Derived(derived) if !rooted_start(&derived.path) => names.push(text(&derived.path)),
        Left::Elapsed(elapsed) => {
            for path in [&elapsed.from, &elapsed.to] {
                if !rooted_start(path) {
                    names.push(text(path));
                }
            }
        }
        _ => {}
    }
    let terms = phrase_operand_terms(&condition.phrase);
    let mut right: Vec<&Path> = terms
        .iter()
        .filter_map(|term| match term {
            Term::Path(path) => Some(path),
            _ => None,
        })
        .collect();
    right.extend(terms.iter().flat_map(term_paths));
    right.extend(phrase_list_path(&condition.phrase));
    for path in &right {
        let named = first_key(path).is_some_and(|key| aliases.contains(&key)) && !dot_of(path);
        if !rooted_start(path) && !named {
            names.push(text(path));
        }
    }
    let mut every_path: Vec<&Path> = match &condition.left {
        Left::Path(path) => vec![path],
        Left::Derived(derived) => vec![&derived.path],
        Left::Elapsed(elapsed) => vec![&elapsed.from, &elapsed.to],
    };
    every_path.extend(right);
    for path in every_path {
        for step in &path.steps {
            if let Step::NamedBy(Reference::Name(key)) | Step::Brackets(Reference::Name(key)) = step
                && !aliases.contains(&key.as_str())
            {
                names.push(key.clone());
            }
        }
    }
    names
}

fn sum_whose(whose: &[Condition], aliases: &[&str]) -> Vec<String> {
    let first = |that: bool| {
        whose
            .iter()
            .filter(|condition| condition.that == that)
            .flat_map(|condition| focus_names(condition, aliases))
            .next()
    };
    let mut out = Vec::new();
    if let Some(name) = first(false) {
        out.push(format!(
            "whose {name}: \"sum of\" adds up numbers, which have no fields: to keep numbers by their value, write \"that\" instead of \"whose\""
        ));
    }
    if let Some(name) = first(true) {
        out.push(format!(
            "that {name}: \"sum of\" adds up numbers, which have no fields, so {name} can't be read from one: to read the subject's {name}, write {}",
            marked_example(&name)
        ));
    }
    out
}

fn whose_self(whose: &[Condition], aliases: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for condition in whose {
        if condition.that {
            continue;
        }
        let Left::Path(path) = &condition.left else {
            continue;
        };
        let Some(term) = self_term(&condition.phrase) else {
            continue;
        };
        if same_path(path, term, aliases, true) {
            let text = print_path(path, Side::Left, &[]);
            out.insert(format!(
                "{text} is compared with itself, because in a \"whose\" it's read from the item: to read the subject's {text}, write {}",
                marked_example(&text)
            ));
        }
    }
    out
}

fn check_self(check: &Check, aliases: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for assertion in &check.assertions {
        match assertion {
            Assertion::Plain { path, phrase } => {
                if let Some(term) = self_term(phrase)
                    && same_path(path, term, aliases, false)
                {
                    out.insert(format!(
                        "{} is compared with itself",
                        print_path(path, Side::Left, aliases)
                    ));
                }
            }
            Assertion::Quantified { whose, .. } => {
                out.extend(whose_self(whose, aliases));
            }
            Assertion::Derived { terms, field, .. } => {
                if let Some(Term::Derived(derived)) = terms.last() {
                    out.extend(whose_self(&derived.whose, aliases));
                    if derived.kind == DerivedKind::Sum {
                        let kept = field.as_ref().map_or(&derived.whose, |field| &field.that);
                        out.extend(sum_whose(kept, aliases));
                    }
                }
            }
        }
    }
    out
}

fn for_self(line: &ForLine, aliases: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (n, item) in line.items.iter().enumerate() {
        let names: Vec<&str> = aliases
            .iter()
            .copied()
            .chain(line.items[..n].iter().map(alias_of))
            .collect();
        let whose = match item {
            ForItem::Walk { whose, .. } | ForItem::Pick { whose, .. } => whose,
        };
        out.extend(whose_self(whose, &names));
    }
    out
}

fn written_steps(path: &Path) -> usize {
    let start = match path.start {
        Start::Field { .. } | Start::Quoted(_) => 1,
        Start::That | Start::Params | Start::Input | Start::Unknown(_) => 0,
    };
    start + path.steps.len() + usize::from(path.position.is_some())
}
