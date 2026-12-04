use crate::name::{is_word, key_text};
use crate::ops::message::{one_line, print};
use crate::value::equal;
use ergo_policy_sentences::{
    Choices, ExampleForItem, ExampleForLine, Path, Position, Reference, Start, Step,
    Value as Written, WhenLine, WhenValue,
};
use serde_json::{Map, Value};
use std::fmt;

/// One input that an example's `when` line makes from the input as written.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Variation {
    /// The changed input.
    pub input: Value,
    /// Each change the variation makes to the input as written, in the order they are made.
    pub edits: Vec<Edit>,
}

impl Variation {
    /// What changed, as each place and its new value, built from [Variation::edits], like `deployments[0].approvers is now ["ann", "bob"]`. A `gets` change shows the list after the value was added: every item when it has 5 or fewer, and otherwise the added item between its neighbours, with the items before and after them as a count, like `[2 items, "dan", "ann", "eve", "fay"]`, or as the item itself when there is only one.
    pub fn changed(&self) -> String {
        let said: Vec<String> = self
            .edits
            .iter()
            .map(|edit| {
                let now = match edit {
                    Edit::Becomes { value, .. } => print(value),
                    Edit::GoesMissing { .. } => "missing".to_string(),
                    Edit::GoesInReverseOrder { .. } => "in reverse order".to_string(),
                    Edit::AppearsAs { value, .. } => format!("added as {}", print(value)),
                    Edit::Gets {
                        path, index, value, ..
                    } => {
                        let index = index - gone(&self.edits, path, *index);
                        match found(&self.input, &now(&self.input, &self.edits, path)) {
                            Some(Value::Array(items)) if reversed(&self.edits, path) => {
                                window(&Value::Array(items.iter().rev().cloned().collect()), index)
                            }
                            Some(list) => window(list, index),
                            None => {
                                return format!("{} gets {}", name(path, false), print(value));
                            }
                        }
                    }
                };
                format!("{} is now {now}", name(edit.place(), false))
            })
            .collect();
        said.join(", and ")
    }
}

fn gone(edits: &[Edit], list: &[PathStep], index: usize) -> usize {
    edits
        .iter()
        .filter(|edit| match edit {
            Edit::GoesMissing { path } => {
                path.len() == list.len() + 1
                    && path.starts_with(list)
                    && matches!(path[list.len()], PathStep::Index(at) if at < index)
            }
            _ => false,
        })
        .count()
}

fn reversed(edits: &[Edit], list: &[PathStep]) -> bool {
    edits
        .iter()
        .any(|edit| matches!(edit, Edit::GoesInReverseOrder { path } if path[..] == *list))
}

pub(crate) fn now(input: &Value, edits: &[Edit], place: &[PathStep]) -> Vec<PathStep> {
    let mut out = Vec::new();
    for (at, step) in place.iter().enumerate() {
        let list = &place[..at];
        let step = match step {
            PathStep::Index(index) => {
                let mut index = index - gone(edits, list, *index);
                for edit in edits {
                    if let Edit::Gets {
                        path, index: added, ..
                    } = edit
                        && path[..] == *list
                        && added - gone(edits, list, *added) <= index
                    {
                        index += 1;
                    }
                }
                let flipped = match reversed(edits, list) {
                    true => found(input, &out)
                        .and_then(Value::as_array)
                        .and_then(|items| items.len().checked_sub(index + 1)),
                    false => Some(index),
                };
                flipped.map_or_else(|| step.clone(), PathStep::Index)
            }
            key => key.clone(),
        };
        out.push(step);
    }
    out
}

const WHOLE: usize = 5;

fn window(list: &Value, index: usize) -> String {
    let Some(items) = list.as_array().filter(|items| index < items.len()) else {
        return print(list);
    };
    if items.len() <= WHOLE {
        let all: Vec<String> = items.iter().map(print).collect();
        return format!("[{}]", all.join(", "));
    }
    let first = index.saturating_sub(1);
    let last = (index + 1).min(items.len() - 1);
    let mut shown = Vec::new();
    match first {
        0 => {}
        1 => shown.push(print(&items[0])),
        hidden => shown.push(format!("{hidden} items")),
    }
    shown.extend(items[first..=last].iter().map(print));
    match items.len() - 1 - last {
        0 => {}
        1 => shown.push(print(&items[last + 1])),
        hidden => shown.push(format!("{hidden} more")),
    }
    format!("[{}]", shown.join(", "))
}

/// One step of a path in the input.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PathStep {
    /// A key of an object.
    Key(String),
    /// An index of a list, counted from 0.
    Index(usize),
}

/// One change a variation makes to the input as written. Each `path` starts at the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// `becomes`: the value at `path` is replaced by `value`.
    Becomes {
        /// Where the value is.
        path: Vec<PathStep>,
        /// The new value.
        value: Value,
    },
    /// `goes missing`: the value at `path` is removed, a field from its object or an item from its list.
    GoesMissing {
        /// Where the value was.
        path: Vec<PathStep>,
    },
    /// `gets`: `value` is added to the list at `path`, as a new item at `index`.
    Gets {
        /// Where the list is.
        path: Vec<PathStep>,
        /// The index of the new item in the list after it is added, counted from 0.
        index: usize,
        /// The value added.
        value: Value,
    },
    /// `goes in reverse order`: the items of the list at `path` are put in reverse order.
    GoesInReverseOrder {
        /// Where the list is.
        path: Vec<PathStep>,
    },
    /// `appears as`: the field at `path`, which isn't in the input as written, is added with `value`.
    AppearsAs {
        /// Where the field is added.
        path: Vec<PathStep>,
        /// The value of the field.
        value: Value,
    },
}

pub const MOST: u32 = 100;

const NOTHING: &str = "the change changes nothing: every variation is the input as written";

const UNCOMPARED: &str =
    "the change may change nothing: a variation holds a number Ergo can't compare exactly";

#[derive(Debug, Clone)]
struct Spot<'a> {
    value: &'a Value,
    place: Vec<PathStep>,
    params: bool,
}

impl<'a> Spot<'a> {
    fn name(&self) -> String {
        name(&self.place, self.params)
    }

    fn child(&self, seg: PathStep, value: &'a Value) -> Spot<'a> {
        let mut place = self.place.clone();
        place.push(seg);
        Spot {
            value,
            place,
            params: self.params,
        }
    }

    fn not(&self, what: &str) -> String {
        if self.value.is_null() {
            format!("{} is null", self.name())
        } else {
            format!(
                "{} is {}, which isn't {what}",
                self.name(),
                print(self.value)
            )
        }
    }

    fn step(&self, seg: &PathStep) -> Result<Spot<'a>, String> {
        let next = match (seg, self.value) {
            (PathStep::Key(key), Value::Object(map)) => map.get(key),
            (PathStep::Key(_), _) => return Err(self.not("an object")),
            (PathStep::Index(index), Value::Array(items)) => items.get(*index),
            (PathStep::Index(_), _) => return Err(self.not("a list")),
        };
        match next {
            Some(value) => Ok(self.child(seg.clone(), value)),
            None => {
                let mut place = self.place.clone();
                place.push(seg.clone());
                Err(format!("{} is missing", name(&place, self.params)))
            }
        }
    }
}

pub(crate) fn name(place: &[PathStep], params: bool) -> String {
    let mut text = match (params, place.first()) {
        (true, _) => "$params".to_string(),
        (false, Some(PathStep::Key(_))) => String::new(),
        (false, _) => "$input".to_string(),
    };
    for seg in place {
        match seg {
            PathStep::Key(key) if text.is_empty() && is_word(key) => {
                text.push_str(&format!(".{key}"))
            }
            PathStep::Key(key) if text.is_empty() => text.push_str(&one_line(&key_text(key))),
            PathStep::Key(key) => text.push_str(&format!(".{}", one_line(&key_text(key)))),
            PathStep::Index(index) => text.push_str(&format!("[{index}]")),
        }
    }
    text
}

#[derive(Clone)]
struct Env<'a> {
    input: &'a Value,
    params: &'a Value,
    values: &'a Map<String, Value>,
    aliases: Vec<(&'a str, Spot<'a>)>,
}

impl<'a> Env<'a> {
    fn root(&self) -> Spot<'a> {
        Spot {
            value: self.input,
            place: Vec::new(),
            params: false,
        }
    }

    fn alias(&self, word: &str) -> Option<Spot<'a>> {
        self.aliases
            .iter()
            .rev()
            .find(|(alias, _)| *alias == word)
            .map(|(_, spot)| spot.clone())
    }

    fn bound(&self, alias: &'a str, spot: Spot<'a>) -> Env<'a> {
        let mut env = self.clone();
        env.aliases.push((alias, spot));
        env
    }

    fn start(&self, path: &Path) -> Result<(Spot<'a>, Vec<PathStep>), String> {
        let field = |key: &String| (self.root(), vec![PathStep::Key(key.clone())]);
        let (spot, mut segs) = match &path.start {
            Start::Field { key, dot: false } => match self.alias(key) {
                Some(spot) => (spot, Vec::new()),
                None => field(key),
            },
            Start::Field { key, .. } | Start::Quoted(key) => field(key),
            Start::Input => (self.root(), Vec::new()),
            Start::Params => (
                Spot {
                    value: self.params,
                    place: Vec::new(),
                    params: true,
                },
                Vec::new(),
            ),
            Start::That | Start::Unknown(_) => return Err("the path can't be read".to_string()),
        };
        for step in &path.steps {
            segs.push(match step {
                Step::Key(key) | Step::BracketKey(key) => PathStep::Key(key.clone()),
                Step::Index(digits) => PathStep::Index(digits.parse().unwrap_or(usize::MAX)),
                Step::NamedBy(reference) | Step::Brackets(reference) => {
                    PathStep::Key(self.key(reference)?)
                }
            });
        }
        Ok((spot, segs))
    }

    fn key(&self, reference: &Reference) -> Result<String, String> {
        let spot = match reference {
            Reference::Params(key) => Spot {
                value: self.params,
                place: Vec::new(),
                params: true,
            }
            .step(&PathStep::Key(key.clone()))?,
            Reference::Input(key) => self.root().step(&PathStep::Key(key.clone()))?,
            Reference::Name(word) => match self.alias(word) {
                Some(spot) => spot,
                None => self.root().step(&PathStep::Key(word.clone()))?,
            },
            Reference::Unknown { .. } => return Err("the path can't be read".to_string()),
        };
        match spot.value {
            Value::String(key) => Ok(key.clone()),
            _ => Err(spot.not("text")),
        }
    }

    fn plain(&self, path: &Path) -> Result<Spot<'a>, String> {
        let (mut spot, segs) = self.start(path)?;
        for seg in &segs {
            spot = spot.step(seg)?;
        }
        match &path.position {
            None => Ok(spot),
            Some(position) => {
                let Value::Array(items) = spot.value else {
                    return Err(spot.not("a list"));
                };
                picked(position, &spot.name(), items.len())
                    .map(|index| spot.child(PathStep::Index(index), &items[index]))
            }
        }
    }

    fn list(&self, path: &Path) -> Result<Spot<'a>, String> {
        let list = self.plain(path)?;
        match list.value {
            Value::Array(_) => Ok(list),
            _ => Err(list.not("a list")),
        }
    }

    fn absent(&self, path: &Path) -> Result<Vec<PathStep>, String> {
        let (mut spot, segs) = self.start(path)?;
        if path.position.is_some() {
            for seg in &segs {
                spot = spot.step(seg)?;
            }
            return Err(match spot.value {
                Value::Array(_) => spot.not("an object"),
                _ => spot.not("a list"),
            });
        }
        let Some((last, rest)) = segs.split_last() else {
            return Err(format!("{} is already there", spot.name()));
        };
        for seg in rest {
            spot = spot.step(seg)?;
        }
        match (last, spot.value) {
            (PathStep::Key(key), Value::Object(map)) if map.contains_key(key) => Err(format!(
                "{} is already there",
                spot.child(last.clone(), &map[key]).name()
            )),
            (PathStep::Key(_), Value::Object(_)) => Ok([spot.place, vec![last.clone()]].concat()),
            (PathStep::Key(_), _) | (PathStep::Index(_), Value::Array(_)) => {
                Err(spot.not("an object"))
            }
            (PathStep::Index(_), _) => Err(spot.not("a list")),
        }
    }

    fn walk(&self, path: &Path, member: bool, empty: bool) -> Result<Vec<Spot<'a>>, String> {
        let (spot, segs) = self.start(path)?;
        let mut reached = vec![spot];
        let mut walked = false;
        for seg in &segs {
            if matches!(seg, PathStep::Key(_)) && reached.iter().any(|spot| spot.value.is_array()) {
                reached = items(&reached, empty)?;
                walked = true;
            }
            reached = reached
                .iter()
                .map(|spot| spot.step(seg))
                .collect::<Result<_, _>>()?;
        }
        if member {
            return members(&reached, empty);
        }
        if reached.iter().any(|spot| spot.value.is_array()) {
            return items(&reached, empty);
        }
        match (walked, reached.first()) {
            (false, Some(spot)) => Err(spot.not("a list")),
            _ => Ok(reached),
        }
    }

    fn found(&self, value: &WhenValue) -> Result<Option<&'a Value>, String> {
        match value {
            WhenValue::Value(_) => Ok(None),
            WhenValue::Named(name) => self
                .values
                .get(name)
                .map(Some)
                .ok_or_else(|| format!("no value named {name} in tests.values")),
            WhenValue::Path(path) => match self.plain(path)? {
                spot if spot.value.is_null() => Err(spot.not("a value")),
                spot => Ok(Some(spot.value)),
            },
        }
    }

    fn value(&self, value: &WhenValue) -> Result<Value, String> {
        Ok(match (self.found(value)?, value) {
            (Some(found), _) => found.clone(),
            (None, WhenValue::Value(Written::String(text))) => Value::String(text.clone()),
            (None, WhenValue::Value(Written::Number(text))) => crate::number::number(text),
            (None, WhenValue::Value(Written::True)) => Value::Bool(true),
            (None, WhenValue::Value(Written::False)) => Value::Bool(false),
            (None, _) => Value::Null,
        })
    }
}

fn items<'a>(reached: &[Spot<'a>], empty: bool) -> Result<Vec<Spot<'a>>, String> {
    let mut all = Vec::new();
    for spot in reached {
        let Value::Array(list) = spot.value else {
            return Err(spot.not("a list"));
        };
        if list.is_empty() && !empty {
            return Err(format!("{} is []", spot.name()));
        }
        all.extend(
            list.iter()
                .enumerate()
                .map(|(index, item)| spot.child(PathStep::Index(index), item)),
        );
    }
    Ok(all)
}

fn members<'a>(reached: &[Spot<'a>], empty: bool) -> Result<Vec<Spot<'a>>, String> {
    let mut all = Vec::new();
    for spot in reached {
        let Value::Object(map) = spot.value else {
            return Err(spot.not("an object"));
        };
        if map.is_empty() && !empty {
            return Err(format!("{} is {{}}", spot.name()));
        }
        let mut keys: Vec<&String> = map.keys().collect();
        keys.sort();
        all.extend(
            keys.into_iter()
                .map(|key| spot.child(PathStep::Key(key.clone()), &map[key])),
        );
    }
    Ok(all)
}

fn picked(position: &Position, list: &str, count: usize) -> Result<usize, String> {
    let (index, words) = match position {
        Position::First => ((count > 0).then_some(0), "first".to_string()),
        Position::Last => (count.checked_sub(1), "last".to_string()),
        Position::Item { number, from_last } => {
            let n = number.parse::<usize>().ok().filter(|n| *n > 0);
            if *from_last {
                (
                    n.and_then(|n| count.checked_sub(n)),
                    format!("item {number} from last"),
                )
            } else {
                (
                    n.map(|n| n - 1).filter(|index| *index < count),
                    format!("item {number}"),
                )
            }
        }
    };
    index.ok_or_else(|| format!("{words} of {list} is missing"))
}

impl Edit {
    pub(crate) fn place(&self) -> &[PathStep] {
        match self {
            Edit::Becomes { path, .. }
            | Edit::GoesMissing { path }
            | Edit::Gets { path, .. }
            | Edit::GoesInReverseOrder { path }
            | Edit::AppearsAs { path, .. } => path,
        }
    }

    fn turn(&self) -> u8 {
        match self {
            Edit::Becomes { .. } | Edit::AppearsAs { .. } => 0,
            Edit::Gets { .. } => 1,
            Edit::GoesInReverseOrder { .. } => 2,
            Edit::GoesMissing { .. } => 3,
        }
    }
}

type Choice = Vec<Edit>;

enum Node {
    Leaf(Vec<Choice>),
    All(Vec<Node>),
    Any(Vec<Node>),
}

struct Count(Vec<u32>);

const LIMB: u64 = 1_000_000_000;

impl Count {
    fn of(number: usize) -> Count {
        let mut limbs = Vec::new();
        let mut rest = number as u64;
        while rest > 0 {
            limbs.push((rest % LIMB) as u32);
            rest /= LIMB;
        }
        Count(limbs)
    }

    fn plus(&self, other: &Count) -> Count {
        Count(add(&self.0, &other.0))
    }

    fn times(&self, other: &Count) -> Count {
        Count(multiply(&self.0, &other.0))
    }

    fn power(&self, exponent: usize) -> Count {
        let mut total = Count::of(1);
        let mut base = Count(self.0.clone());
        let mut rest = exponent;
        while rest > 0 {
            if rest % 2 == 1 {
                total = total.times(&base);
            }
            rest /= 2;
            if rest > 0 {
                base = base.times(&base);
            }
        }
        total
    }

    fn over(&self, most: u32) -> bool {
        self.0.len() > 1 || self.0.first().is_some_and(|limb| *limb > most)
    }
}

const SHORT: usize = 32;

fn trimmed(mut limbs: Vec<u32>) -> Vec<u32> {
    while limbs.last() == Some(&0) {
        limbs.pop();
    }
    limbs
}

fn add(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut limbs = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0;
    for at in 0..a.len().max(b.len()) {
        let sum = carry
            + u64::from(a.get(at).copied().unwrap_or(0))
            + u64::from(b.get(at).copied().unwrap_or(0));
        limbs.push((sum % LIMB) as u32);
        carry = sum / LIMB;
    }
    if carry > 0 {
        limbs.push(carry as u32);
    }
    limbs
}

fn subtract(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut limbs = Vec::with_capacity(a.len());
    let mut borrow = 0;
    for (at, limb) in a.iter().enumerate() {
        let taken = u64::from(b.get(at).copied().unwrap_or(0)) + borrow;
        let mut limb = u64::from(*limb);
        borrow = u64::from(limb < taken);
        if borrow == 1 {
            limb += LIMB;
        }
        limbs.push((limb - taken) as u32);
    }
    trimmed(limbs)
}

fn add_at(total: &mut [u64], part: &[u32], shift: usize) {
    let mut carry = 0;
    let mut at = shift;
    for limb in part {
        let sum = total[at] + u64::from(*limb) + carry;
        total[at] = sum % LIMB;
        carry = sum / LIMB;
        at += 1;
    }
    while carry > 0 {
        let sum = total[at] + carry;
        total[at] = sum % LIMB;
        carry = sum / LIMB;
        at += 1;
    }
}

fn halves(limbs: &[u32], half: usize) -> (Vec<u32>, &[u32]) {
    let cut = half.min(limbs.len());
    (trimmed(limbs[..cut].to_vec()), &limbs[cut..])
}

fn multiply(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut total = vec![0u64; a.len() + b.len() + 1];
    if a.len().min(b.len()) < SHORT {
        for (i, x) in a.iter().enumerate() {
            let mut carry = 0;
            for (j, y) in b.iter().enumerate() {
                let sum = total[i + j] + u64::from(*x) * u64::from(*y) + carry;
                total[i + j] = sum % LIMB;
                carry = sum / LIMB;
            }
            total[i + b.len()] += carry;
        }
    } else {
        let half = a.len().max(b.len()) / 2;
        let (a_low, a_high) = halves(a, half);
        let (b_low, b_high) = halves(b, half);
        let low = multiply(&a_low, &b_low);
        let high = multiply(a_high, b_high);
        let both = multiply(&add(&a_low, a_high), &add(&b_low, b_high));
        let middle = subtract(&subtract(&both, &low), &high);
        add_at(&mut total, &low, 0);
        add_at(&mut total, &middle, half);
        add_at(&mut total, &high, 2 * half);
    }
    trimmed(total.into_iter().map(|limb| limb as u32).collect())
}

impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.split_last() {
            None => write!(f, "0"),
            Some((top, rest)) => {
                write!(f, "{top}")?;
                rest.iter()
                    .rev()
                    .try_for_each(|limb| write!(f, "{limb:09}"))
            }
        }
    }
}

impl Node {
    fn size(&self) -> usize {
        match self {
            Node::Leaf(choices) => choices.len(),
            Node::Any(nodes) => nodes.iter().map(Node::size).sum(),
            Node::All(nodes) => nodes.iter().map(Node::size).product(),
        }
    }

    fn pick(&self, mut at: usize, into: &mut Choice) {
        match self {
            Node::Leaf(choices) => into.extend(choices[at].iter().cloned()),
            Node::Any(nodes) => {
                for node in nodes {
                    let size = node.size();
                    if at < size {
                        return node.pick(at, into);
                    }
                    at -= size;
                }
            }
            Node::All(nodes) => {
                let sizes: Vec<usize> = nodes.iter().map(Node::size).collect();
                let mut rest: usize = sizes.iter().product();
                for (node, size) in nodes.iter().zip(sizes) {
                    rest /= size;
                    node.pick(at / rest, into);
                    at %= rest;
                }
            }
        }
    }

    fn choices(&self) -> Vec<Choice> {
        (0..self.size())
            .map(|at| {
                let mut choice = Vec::new();
                self.pick(at, &mut choice);
                choice
            })
            .collect()
    }
}

fn edit(set: Option<&Value>, spot: &Spot) -> Edit {
    match set {
        Some(value) => Edit::Becomes {
            path: spot.place.clone(),
            value: value.clone(),
        },
        None => Edit::GoesMissing {
            path: spot.place.clone(),
        },
    }
}

fn change(when: &WhenLine, env: &Env) -> Result<Node, String> {
    let (choices, member, path, set) = match when {
        WhenLine::Gets { path, value } => {
            let value = env.value(value)?;
            let list = env.plain(path)?;
            let Value::Array(items) = list.value else {
                return Err(list.not("a list"));
            };
            return Ok(Node::Leaf(
                (0..=items.len())
                    .map(|index| {
                        vec![Edit::Gets {
                            path: list.place.clone(),
                            index,
                            value: value.clone(),
                        }]
                    })
                    .collect(),
            ));
        }
        WhenLine::Becomes {
            choices,
            member,
            path,
            value,
        } => (choices, member, path, Some(env.value(value)?)),
        WhenLine::GoesMissing {
            choices,
            member,
            path,
        } => (choices, member, path, None),
        WhenLine::GoesInReverseOrder { path } => {
            let list = env.list(path)?;
            return Ok(Node::Leaf(vec![vec![Edit::GoesInReverseOrder {
                path: list.place,
            }]]));
        }
        WhenLine::AppearsAs { path, value } => {
            let value = env.value(value)?;
            let place = env.absent(path)?;
            return Ok(Node::Leaf(vec![vec![Edit::AppearsAs {
                path: place,
                value,
            }]]));
        }
    };
    let edit = |spot: &Spot| edit(set.as_ref(), spot);
    Ok(Node::Leaf(match choices {
        None => vec![vec![edit(&env.plain(path)?)]],
        Some(Choices::Every) => vec![env.walk(path, *member, false)?.iter().map(edit).collect()],
        Some(Choices::OneOf) => env
            .walk(path, *member, false)?
            .iter()
            .map(|spot| vec![edit(spot)])
            .collect(),
    }))
}

type Placed<'w> = (usize, &'w WhenLine);

fn level(items: &[ExampleForItem], line: &WhenLine) -> usize {
    items
        .iter()
        .rposition(|item| {
            let (_, alias) = item_parts(item);
            reads(when_path(line), alias)
                || when_value(line).is_some_and(|value| reads_value(value, alias))
        })
        .map_or(0, |at| at + 1)
}

fn placed<'w>(items: &[ExampleForItem], when: &'w [WhenLine]) -> Vec<Placed<'w>> {
    when.iter().map(|line| (level(items, line), line)).collect()
}

fn made_at<'w>(lines: &[Placed<'w>], at: usize) -> impl Iterator<Item = &'w WhenLine> {
    lines
        .iter()
        .filter(move |(level, _)| *level == at)
        .map(|(_, line)| *line)
}

fn picked_spot<'a>(position: &Position, path: &Path, env: &Env<'a>) -> Result<Spot<'a>, String> {
    let (start, segs) = env.start(path)?;
    let list = name(&[start.place, segs].concat(), start.params);
    let reached = env.walk(path, false, true)?;
    let index = picked(position, &list, reached.len())?;
    Ok(reached[index].clone())
}

fn made(mut nodes: Vec<Node>, here: &[usize], lines: &[Placed], env: &Env) -> Result<Node, String> {
    for at in here {
        nodes.push(change(lines[*at].1, env)?);
    }
    Ok(Node::All(nodes))
}

fn node<'a>(
    items: &'a [ExampleForItem],
    at: usize,
    carried: &[usize],
    lines: &[Placed],
    env: &Env<'a>,
) -> Result<Node, String> {
    let here: Vec<usize> = (0..lines.len())
        .filter(|index| carried.contains(index) || lines[*index].0 == at)
        .collect();
    match items.get(at) {
        None => made(Vec::new(), &here, lines, env),
        Some(ExampleForItem::Walk {
            choices,
            member,
            path,
            alias,
        }) => {
            let spots = env.walk(path, *member, false)?;
            let once = matches!(choices, Choices::OneOf) || spots.len() == 1;
            let (inner, outer): (&[usize], &[usize]) = match once {
                true => (&here, &[]),
                false => (&[], &here),
            };
            let inside = spots
                .into_iter()
                .map(|spot| node(items, at + 1, inner, lines, &env.bound(alias, spot)))
                .collect::<Result<_, _>>()?;
            let walked = match choices {
                Choices::Every => Node::All(inside),
                Choices::OneOf => Node::Any(inside),
            };
            made(vec![walked], outer, lines, env)
        }
        Some(ExampleForItem::Pick {
            position,
            path,
            alias,
        }) => {
            let spot = picked_spot(position, path, env)?;
            node(items, at + 1, &here, lines, &env.bound(alias, spot))
        }
    }
}

fn at<'a>(value: &'a mut Value, place: &[PathStep]) -> Option<&'a mut Value> {
    place.iter().try_fold(value, |value, seg| match seg {
        PathStep::Key(key) => value.get_mut(key),
        PathStep::Index(index) => value.get_mut(index),
    })
}

fn found<'a>(value: &'a Value, place: &[PathStep]) -> Option<&'a Value> {
    place.iter().try_fold(value, |value, seg| match seg {
        PathStep::Key(key) => value.get(key),
        PathStep::Index(index) => value.get(index),
    })
}

fn fits_inside(outer: &Edit, inner: &Edit) -> bool {
    if outer.place() == inner.place() {
        return matches!(
            (outer, inner),
            (Edit::Gets { .. }, Edit::GoesInReverseOrder { .. })
                | (Edit::GoesInReverseOrder { .. }, Edit::Gets { .. })
        );
    }
    !matches!(outer, Edit::Becomes { .. } | Edit::GoesMissing { .. })
}

fn changed_twice(choice: &Choice) -> Option<&[PathStep]> {
    let mut edits: Vec<&Edit> = choice.iter().collect();
    edits.sort_by(|a, b| a.place().cmp(b.place()));
    let mut open: Vec<&Edit> = Vec::new();
    for edit in edits {
        while open
            .last()
            .is_some_and(|outer| !edit.place().starts_with(outer.place()))
        {
            open.pop();
        }
        if let Some(outer) = open.iter().find(|outer| !fits_inside(outer, edit)) {
            return Some(outer.place());
        }
        open.push(edit);
    }
    None
}

fn variation(input: &Value, choice: &Choice) -> Result<Variation, String> {
    if let Some(place) = changed_twice(choice) {
        return Err(format!(
            "{} is changed more than once in one variation",
            name(place, false)
        ));
    }
    let lost = || "a place that changes is missing".to_string();
    let mut changed = input.clone();
    let mut made: Vec<&Edit> = choice.iter().collect();
    made.sort_by(|a, b| {
        b.place()
            .len()
            .cmp(&a.place().len())
            .then(a.turn().cmp(&b.turn()))
            .then(b.place().cmp(a.place()))
    });
    for edit in made {
        match edit {
            Edit::Becomes { path, value } => {
                *at(&mut changed, path).ok_or_else(lost)? = value.clone()
            }
            Edit::Gets { path, index, value } => {
                let index = index - gone(choice, path, *index);
                at(&mut changed, path)
                    .and_then(Value::as_array_mut)
                    .filter(|list| index <= list.len())
                    .ok_or_else(lost)?
                    .insert(index, value.clone())
            }
            Edit::GoesMissing { path } => {
                let (last, parent) = path.split_last().ok_or_else(lost)?;
                match (last, at(&mut changed, parent).ok_or_else(lost)?) {
                    (PathStep::Key(key), Value::Object(map)) => {
                        map.remove(key);
                    }
                    (PathStep::Index(index), Value::Array(list)) if *index < list.len() => {
                        list.remove(*index);
                    }
                    _ => return Err(lost()),
                }
            }
            Edit::GoesInReverseOrder { path } => at(&mut changed, path)
                .and_then(Value::as_array_mut)
                .ok_or_else(lost)?
                .reverse(),
            Edit::AppearsAs { path, value } => match path.split_last() {
                Some((PathStep::Key(key), parent)) => {
                    at(&mut changed, parent)
                        .and_then(Value::as_object_mut)
                        .ok_or_else(lost)?
                        .insert(key.clone(), value.clone());
                }
                _ => return Err(lost()),
            },
        }
    }
    let (mut edits, last): (Vec<Edit>, Vec<Edit>) = choice
        .iter()
        .cloned()
        .partition(|edit| !matches!(edit, Edit::GoesInReverseOrder { .. }));
    edits.extend(last);
    Ok(Variation {
        input: changed,
        edits,
    })
}

fn reached(
    choices: &Option<Choices>,
    member: bool,
    path: &Path,
    env: &Env,
) -> Result<Count, String> {
    Ok(match choices {
        None => env.plain(path).map(|_| Count::of(1))?,
        Some(Choices::Every) => env.walk(path, member, false).map(|_| Count::of(1))?,
        Some(Choices::OneOf) => Count::of(env.walk(path, member, false)?.len()),
    })
}

fn leaf(when: &WhenLine, env: &Env) -> Result<Count, String> {
    match when {
        WhenLine::Gets { path, value } => {
            env.found(value)?;
            let list = env.plain(path)?;
            match list.value {
                Value::Array(items) => Ok(Count::of(items.len() + 1)),
                _ => Err(list.not("a list")),
            }
        }
        WhenLine::Becomes {
            choices,
            member,
            path,
            value,
        } => {
            env.found(value)?;
            reached(choices, *member, path, env)
        }
        WhenLine::GoesMissing {
            choices,
            member,
            path,
        } => reached(choices, *member, path, env),
        WhenLine::GoesInReverseOrder { path } => env.list(path).map(|_| Count::of(1)),
        WhenLine::AppearsAs { path, value } => {
            env.found(value)?;
            env.absent(path).map(|_| Count::of(1))
        }
    }
}

fn reads(path: &Path, alias: &str) -> bool {
    matches!(&path.start, Start::Field { key, dot: false } if key == alias)
        || path.steps.iter().any(|step| {
            matches!(
                step,
                Step::NamedBy(Reference::Name(name)) | Step::Brackets(Reference::Name(name))
                    if name == alias
            )
        })
}

fn reads_value(value: &WhenValue, alias: &str) -> bool {
    matches!(value, WhenValue::Path(path) if reads(path, alias))
}

fn item_parts(item: &ExampleForItem) -> (&Path, &str) {
    match item {
        ExampleForItem::Walk { path, alias, .. } | ExampleForItem::Pick { path, alias, .. } => {
            (path, alias)
        }
    }
}

fn when_path(when: &WhenLine) -> &Path {
    match when {
        WhenLine::Gets { path, .. }
        | WhenLine::Becomes { path, .. }
        | WhenLine::GoesMissing { path, .. }
        | WhenLine::GoesInReverseOrder { path }
        | WhenLine::AppearsAs { path, .. } => path,
    }
}

fn when_value(when: &WhenLine) -> Option<&WhenValue> {
    match when {
        WhenLine::Gets { value, .. }
        | WhenLine::Becomes { value, .. }
        | WhenLine::AppearsAs { value, .. } => Some(value),
        WhenLine::GoesMissing { .. } | WhenLine::GoesInReverseOrder { .. } => None,
    }
}

fn alike(alias: &str, rest: &[ExampleForItem], inside: &[&WhenLine]) -> bool {
    let later = rest.iter().map(item_parts);
    !later.clone().any(|(path, _)| reads(path, alias))
        && inside.iter().all(|line| {
            !reads(when_path(line), alias)
                && when_value(line).is_none_or(|value| {
                    !reads_value(value, alias)
                        || !later.clone().any(|(_, inner)| reads_value(value, inner))
                })
        })
}

fn walked_size<'a>(
    items: &'a [ExampleForItem],
    at: usize,
    lines: &[Placed],
    env: &Env<'a>,
) -> Result<Count, String> {
    match &items[at] {
        ExampleForItem::Walk {
            choices,
            member,
            path,
            alias,
        } => {
            let spots = env.walk(path, *member, false)?;
            let inside: Vec<&WhenLine> = lines
                .iter()
                .filter(|(level, _)| *level > at)
                .map(|(_, line)| *line)
                .collect();
            if let (Some((first, others)), true) =
                (spots.split_first(), alike(alias, &items[at + 1..], &inside))
            {
                let once = size(items, at + 1, lines, &env.bound(alias, first.clone()))?;
                for spot in others {
                    for value in inside
                        .iter()
                        .filter_map(|line| when_value(line))
                        .filter(|value| reads_value(value, alias))
                    {
                        env.bound(alias, spot.clone()).found(value)?;
                    }
                }
                return Ok(match choices {
                    Choices::Every => once.power(spots.len()),
                    Choices::OneOf => once.times(&Count::of(spots.len())),
                });
            }
            spots.into_iter().try_fold(
                Count::of(usize::from(matches!(choices, Choices::Every))),
                |total, spot| {
                    let each = size(items, at + 1, lines, &env.bound(alias, spot))?;
                    Ok(match choices {
                        Choices::Every => total.times(&each),
                        Choices::OneOf => total.plus(&each),
                    })
                },
            )
        }
        ExampleForItem::Pick {
            position,
            path,
            alias,
        } => {
            let spot = picked_spot(position, path, env)?;
            size(items, at + 1, lines, &env.bound(alias, spot))
        }
    }
}

fn size<'a>(
    items: &'a [ExampleForItem],
    at: usize,
    lines: &[Placed],
    env: &Env<'a>,
) -> Result<Count, String> {
    let walked = match at < items.len() {
        true => walked_size(items, at, lines, env)?,
        false => Count::of(1),
    };
    made_at(lines, at).try_fold(walked, |total, line| Ok(total.times(&leaf(line, env)?)))
}

fn count(for_line: Option<&ExampleForLine>, when: &[WhenLine], env: &Env) -> Result<Count, String> {
    let items = for_line
        .map(|line| line.items.as_slice())
        .unwrap_or_default();
    size(items, 0, &placed(items, when), env)
}

pub fn make(
    for_line: Option<&ExampleForLine>,
    when: &[WhenLine],
    input: &Value,
    params: &Value,
    values: &Map<String, Value>,
) -> Result<Vec<Variation>, String> {
    let fit = |problem: String| format!("the change doesn't fit the input: {problem}");
    let env = Env {
        input,
        params,
        values,
        aliases: Vec::new(),
    };
    let count = count(for_line, when, &env).map_err(fit)?;
    if count.over(MOST) {
        return Err(format!(
            "this when makes {count} variations; at most {MOST}"
        ));
    }
    let items = for_line
        .map(|line| line.items.as_slice())
        .unwrap_or_default();
    let node = node(items, 0, &[], &placed(items, when), &env).map_err(fit)?;
    let made: Vec<Variation> = node
        .choices()
        .iter()
        .map(|choice| variation(input, choice))
        .collect::<Result<_, _>>()
        .map_err(fit)?;
    let compared: Vec<Option<bool>> = made
        .iter()
        .map(|variation| match &variation.input == input {
            true => Some(true),
            false => equal(&variation.input, input),
        })
        .collect();
    if compared.iter().all(|same| *same == Some(true)) {
        return Err(NOTHING.to_string());
    }
    if compared.iter().all(|same| *same != Some(false)) {
        return Err(UNCOMPARED.to_string());
    }
    Ok(made)
}

#[cfg(test)]
mod tests;
