/// The `check` rule: one or more assertions joined by `and`.
///
/// ```text
/// a is 1 and b exists
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Check {
    /// The assertions, in the order written.
    pub assertions: Vec<Assertion>,
}

/// The `assertion` rule: one statement a check makes.
///
/// ```text
/// x is 1
/// every xs whose y is 1 exists
/// count of xs is 2
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Assertion {
    /// A path followed by a phrase, like `x is 1`.
    Plain {
        /// The path being checked.
        path: Path,
        /// What is said about it.
        phrase: Phrase,
    },
    /// A walk over a list, like `every xs whose y is 1 exists`.
    Quantified {
        /// `every` or `some`.
        quantifier: Quantifier,
        /// The list walked.
        path: Path,
        /// The `distinct` and `if any` words.
        #[cfg_attr(feature = "serde", serde(flatten))]
        options: ListOptions,
        /// The `whose` conditions that pick items.
        whose: Vec<Condition>,
        /// The field read on each item the `whose` keeps, when it is written in front of the list with `of`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        field: Option<FieldOf>,
        /// What must hold for the items.
        phrase: Phrase,
    },
    /// A value worked out from a list, like `count of xs is 2`.
    Derived {
        /// The terms that make up the left side.
        terms: Vec<Term>,
        /// The field read on each item the `whose` of its one term keeps, when it is written in front of the list with `of`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        field: Option<FieldOf>,
        /// What is said about the result.
        phrase: Phrase,
    },
}

/// The `field-of` rule: the field read on each item a `whose` keeps, written in front of the list with `of`.
///
/// ```text
/// status of
/// status that is not "skipped" of
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FieldOf {
    /// The field, read on each kept item.
    pub path: Path,
    /// The `that` conditions written between the field and `of`, which keep the field's values.
    pub that: Vec<Condition>,
}

/// The `quantifier` rule: how many items must match.
///
/// ```text
/// every
/// some
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Quantifier {
    /// `every`.
    Every,
    /// `some`.
    Some,
}

/// The `condition` rule: a left side and a phrase, written after `whose`, or after `that` when it speaks of the item itself.
///
/// ```text
/// y is 1
/// that starts with "b"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Condition {
    /// What the condition looks at. For a condition written with `that`, the item itself.
    pub left: Left,
    /// What is said about it.
    pub phrase: Phrase,
    /// True when the condition is written `that <phrase>` and not `whose <left> <phrase>`.
    pub that: bool,
}

/// The left side of a condition.
///
/// ```text
/// y
/// count of ys
/// days elapsed from a to b
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Left {
    /// A path.
    Path(Path),
    /// A `count` or `sum`.
    Derived(Derived),
    /// A time between two paths.
    Elapsed(Elapsed),
}

/// The `term` rule: one part of a left side or an operand.
///
/// ```text
/// y
/// 1
/// count of ys
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Term {
    /// A path.
    Path(Path),
    /// A number, with its digits as written.
    Number(String),
    /// A `count` or `sum`.
    Derived(Derived),
    /// A time between two paths.
    Elapsed(Elapsed),
}

/// The `derived` and `derived-left` rules: a `count` or `sum` of a list.
///
/// ```text
/// sum of ys
/// count of ys whose z is 1
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Derived {
    /// `count` or `sum`.
    pub kind: DerivedKind,
    /// The list.
    pub path: Path,
    /// True when `distinct` is written before the path, so that values exactly the same count once.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub distinct: bool,
    /// True when `member of` is written before the path, so that each member of the object at its end is an item.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub member: bool,
    /// The `whose` conditions that pick items.
    pub whose: Vec<Condition>,
}

/// The `derived` rule's choice of word.
///
/// ```text
/// count
/// sum
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DerivedKind {
    /// `count`.
    Count,
    /// `sum`.
    Sum,
}

/// The `elapsed` rule: the time between two paths.
///
/// ```text
/// hours elapsed from started to ended
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Elapsed {
    /// The unit of time.
    pub unit: Unit,
    /// The path for the start.
    pub from: Path,
    /// The path for the end.
    pub to: Path,
}

/// The `elapsed` rule's unit of time.
///
/// ```text
/// seconds
/// minutes
/// hours
/// days
/// weeks
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Unit {
    /// `seconds`.
    Seconds,
    /// `minutes`.
    Minutes,
    /// `hours`.
    Hours,
    /// `days`.
    Days,
    /// `weeks`.
    Weeks,
}

/// The `phrase` rule: what a check says about a value.
///
/// ```text
/// is empty
/// is one of 1, 2
/// is 1 within 2
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Phrase {
    /// `is` or `is not` a value, with an optional `within`.
    Is {
        /// True for `is not`.
        not: bool,
        /// The value compared with.
        operand: Operand,
        /// The `within` number, with its digits as written.
        within: Option<String>,
    },
    /// `is at least`, `is at most`, `is more than` or `is less than`.
    Order {
        /// Which comparison.
        order: Order,
        /// The value compared with.
        operand: Operand,
    },
    /// `is between` or `is not between` two numbers.
    Between {
        /// True for `is not between`.
        not: bool,
        /// The lower number, with its digits as written.
        min: String,
        /// The upper number, with its digits as written.
        max: String,
    },
    /// `is one of` or `is not one of` a list.
    OneOf {
        /// True for `is not one of`.
        not: bool,
        /// The list of choices.
        list: List,
    },
    /// `exists` or `does not exist`.
    Exists {
        /// True for `does not exist`.
        not: bool,
    },
    /// `is empty` or `is not empty`.
    Empty {
        /// True for `is not empty`.
        not: bool,
    },
    /// `is a non-empty string`.
    NonEmptyString,
    /// `is not a non-empty string`.
    NotNonEmptyString,
    /// `is a` followed by a type, like `is a list`.
    Type(Type),
    /// `is not a` followed by a type, like `is not a list`.
    NotType(Type),
    /// `contains` or `does not contain` a value.
    Contains {
        /// True for `does not contain`.
        not: bool,
        /// The value looked for.
        operand: Operand,
    },
    /// `contains all of` a list.
    ContainsAll(List),
    /// `contains none of` a list.
    ContainsNone(List),
    /// `contains some of` a list.
    ContainsSome(List),
    /// `does not contain all of` a list.
    NotContainsAll(List),
    /// `matches` or `does not match` one or more patterns.
    Matches {
        /// True for `does not match`.
        not: bool,
        /// The patterns.
        list: List,
    },
    /// `starts with` a value.
    StartsWith(Operand),
    /// `ends with` a value.
    EndsWith(Operand),
    /// `does not start with` a value.
    NotStartsWith(Operand),
    /// `does not end with` a value.
    NotEndsWith(Operand),
    /// `is alphabetically before`, `is alphabetically after`, `is alphabetically on or before` or `is alphabetically on or after` a value.
    Alphabetically {
        /// True for `after`, false for `before`.
        after: bool,
        /// True for `on or before` and `on or after`.
        or_equal: bool,
        /// The value compared with.
        operand: Operand,
    },
    /// A time comparison, like `is before`.
    Time {
        /// Which comparison.
        time: TimeOrder,
        /// The value compared with.
        operand: Operand,
    },
    /// A phrase followed by `ignoring` words, like `is "a" ignoring case`.
    Ignoring {
        /// The phrase the words follow.
        phrase: Box<Phrase>,
        /// Which words.
        ignoring: Ignoring,
    },
}

/// The `ignoring` rule: what a comparison of text leaves out.
///
/// ```text
/// ignoring case
/// ignoring surrounding spaces
/// ignoring case and surrounding spaces
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ignoring {
    /// `ignoring case`.
    Case,
    /// `ignoring surrounding spaces`.
    SurroundingSpaces,
    /// `ignoring case and surrounding spaces`.
    CaseAndSurroundingSpaces,
    /// `ignoring surrounding spaces and case`, which is read only to say it is written wrong.
    SurroundingSpacesAndCase,
}

impl Ignoring {
    /// The words as written, like `ignoring case`.
    ///
    /// ```
    /// use ergo_policy_sentences::Ignoring;
    ///
    /// assert_eq!(Ignoring::Case.words(), "ignoring case");
    /// ```
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Ignoring::Case => "ignoring case",
            Ignoring::SurroundingSpaces => "ignoring surrounding spaces",
            Ignoring::CaseAndSurroundingSpaces => "ignoring case and surrounding spaces",
            Ignoring::SurroundingSpacesAndCase => "ignoring surrounding spaces and case",
        }
    }
}

impl Phrase {
    /// The phrase without its `ignoring` words.
    ///
    /// ```
    /// use ergo_policy_sentences::{Ignoring, Phrase};
    ///
    /// let phrase = Phrase::Ignoring {
    ///     phrase: Box::new(Phrase::Exists { not: false }),
    ///     ignoring: Ignoring::Case,
    /// };
    /// assert_eq!(phrase.bare(), &Phrase::Exists { not: false });
    /// ```
    #[must_use]
    pub fn bare(&self) -> &Phrase {
        match self {
            Phrase::Ignoring { phrase, .. } => phrase,
            other => other,
        }
    }
}

/// The `order-phrase` rule: a comparison of numbers.
///
/// ```text
/// is at least
/// is at most
/// is more than
/// is less than
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Order {
    /// `is at least`.
    AtLeast,
    /// `is at most`.
    AtMost,
    /// `is more than`.
    MoreThan,
    /// `is less than`.
    LessThan,
}

/// The `time-phrase` rule: a comparison of times.
///
/// ```text
/// is before
/// is after
/// is on or after
/// is on or before
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimeOrder {
    /// `is before`.
    Before,
    /// `is after`.
    After,
    /// `is on or after`.
    OnOrAfter,
    /// `is on or before`.
    OnOrBefore,
}

/// The `type` rule: a kind of value.
///
/// ```text
/// list
/// string
/// number
/// boolean
/// object
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Type {
    /// `list`.
    List,
    /// `string`.
    String,
    /// `number`.
    Number,
    /// `boolean`.
    Boolean,
    /// `object`.
    Object,
}

/// The `operand` rule: what a phrase compares with.
///
/// ```text
/// 1
/// y
/// y plus 1
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Operand {
    /// A written value.
    Value(Value),
    /// A field, or fields added with `plus`.
    Field(Vec<Term>),
    /// Pieces joined with `followed by`, each a written value or a field.
    Joined(Vec<Operand>),
}

/// The `list` rule: values written out, or a path to a list.
///
/// ```text
/// 1, 2
/// $params.allowed
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum List {
    /// Values written out.
    Values(Vec<Value>),
    /// A path to a list.
    Path(Path),
}

/// The `value` rule: a written value.
///
/// ```text
/// "a"
/// 'a'
/// -1.5e3
/// true
/// null
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Value {
    /// A string, decoded.
    String(String),
    /// A number, with its digits as written.
    Number(String),
    /// `true`.
    True,
    /// `false`.
    False,
    /// `null`.
    Null,
}

/// The `path`, `right-path` and `it-path` rules: where to find a value.
///
/// ```text
/// a.b[1]
/// item 2 of xs
/// .empty
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Path {
    /// The `item N of`, `first of` or `last of` part, if any.
    pub position: Option<Position>,
    /// Where the path starts.
    pub start: Start,
    /// The steps after the start.
    pub steps: Vec<Step>,
}

/// The `position` rule: which item of a list.
///
/// ```text
/// item 3
/// item 2 from last
/// first
/// last
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Position {
    /// `item N` or `item N from last`.
    Item {
        /// The number, with its digits as written.
        number: String,
        /// True for `from last`.
        from_last: bool,
    },
    /// `first`.
    First,
    /// `last`.
    Last,
}

/// The `start`, `plain-right` and `it` rules: the first word of a path.
///
/// ```text
/// it
/// $params
/// $input
/// $other
/// name
/// .name
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Start {
    /// The item a `that` condition reads. It has no spelling in a path.
    That,
    /// `$params`.
    Params,
    /// `$input`.
    Input,
    /// Any other `$` name, like `$foo`, kept with its `$`. It reads by the grammar and is written wrong, as an unknown name.
    Unknown(String),
    /// A word of the grammar written in quotes, like `"empty"`. It reads a parent subject called so, and otherwise the field.
    Quoted(String),
    /// A field name.
    Field {
        /// The name, decoded.
        key: String,
        /// True when written with a leading dot, like `.name`.
        dot: bool,
    },
}

/// The `step` rule: one move along a path.
///
/// ```text
/// .key
/// named by k
/// [k]
/// ["a b"]
/// [2]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Step {
    /// `.key`.
    Key(String),
    /// `named by` a reference.
    NamedBy(Reference),
    /// A reference in brackets, like `[k]`.
    Brackets(Reference),
    /// A quoted key in brackets, like `["a b"]`.
    BracketKey(String),
    /// A list index in brackets, like `[2]`, with its digits as written.
    Index(String),
}

/// The `reference` rule: a name looked up in params, in the input or among the aliases.
///
/// ```text
/// $params.k
/// $input.k
/// $other
/// $other.k
/// k
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Reference {
    /// `$params.k`.
    Params(String),
    /// `$input.k`.
    Input(String),
    /// Any other `$` name, like `$foo` or `$foo.k`. It reads by the grammar and is written wrong, as an unknown name.
    Unknown {
        /// The name, with its `$`.
        name: String,
        /// The key after a dot, decoded.
        key: Option<String>,
    },
    /// A bare name.
    Name(String),
}

/// The `for-line` rule: the items a check is run for.
///
/// ```text
/// every xs as x, last of ys as y
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ForLine {
    /// The items, in the order written.
    pub items: Vec<ForItem>,
}

/// The `for-item` rule: one item of a `for` line.
///
/// ```text
/// some xs whose a is 1 as x
/// last of ys sorted by d as y
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ForItem {
    /// `every` or `some` of a list.
    Walk {
        /// `every` or `some`.
        quantifier: Quantifier,
        /// The list walked.
        path: Path,
        /// True when `distinct` is written before the path, so that items exactly the same count once.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        distinct: bool,
        /// True when `member of` is written before the path, so that each member of the object at its end is an item.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// The `whose` conditions that pick items.
        whose: Vec<Condition>,
        /// True when `if any` is written.
        if_any: bool,
        /// The name given with `as`.
        alias: String,
    },
    /// One item at a position, like `last of ys`.
    Pick {
        /// Which item.
        position: Position,
        /// The list.
        path: Path,
        /// The `whose` conditions that pick items.
        whose: Vec<Condition>,
        /// The sort order, if written.
        sorted_by: Option<SortedBy>,
        /// The name given with `as`.
        alias: String,
    },
}

/// The `sorted-by` rule: how a list is ordered before an item is picked.
///
/// ```text
/// sorted by created alphabetically
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SortedBy {
    /// The path to sort on.
    pub path: Path,
    /// True when `alphabetically` is written.
    pub alphabetically: bool,
}

/// The `from-line` rule: where a subject's items come from.
///
/// ```text
/// every a.b named by each of $params.l whose c is 1
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FromLine {
    /// True when the line starts with `every`.
    pub every: bool,
    /// True when `distinct` is written before the path, so that items exactly the same make one subject.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub distinct: bool,
    /// True when `member of` is written before the path, so that each member of the object at its end is an item.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub member: bool,
    /// The path to the items.
    pub path: Path,
    /// The path of the names, if `named by each of` is written.
    pub named_by_each_of: Option<Path>,
    /// The `whose` conditions.
    pub whose: Vec<FromCondition>,
}

/// The `from-condition` rule: one `whose` condition of a `from` line.
///
/// ```text
/// c is 1
/// some d.e, if any, exists
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FromCondition {
    /// A plain condition.
    Condition(Condition),
    /// A condition on some or every item of a list.
    Quantified {
        /// `every` or `some`.
        quantifier: Quantifier,
        /// The list.
        path: Path,
        /// The `distinct` and `if any` words.
        #[cfg_attr(feature = "serde", serde(flatten))]
        options: ListOptions,
        /// What must hold.
        phrase: Phrase,
    },
}

/// The words that change how a list is walked: `distinct` and `member of` before the path and `if any` after it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ListOptions {
    /// True when `distinct` is written before the path, so that items exactly the same count once.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub distinct: bool,
    /// True when `member of` is written before the path, so that each member of the object at its end is an item.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub member: bool,
    /// True when `if any` is written.
    #[cfg_attr(feature = "serde", serde(default))]
    pub if_any: bool,
}

impl ListOptions {
    /// None of the words is written.
    pub const PLAIN: ListOptions = ListOptions {
        distinct: false,
        member: false,
        if_any: false,
    };
}

#[cfg(feature = "serde")]
fn is_false(value: &bool) -> bool {
    !*value
}

/// The `change-word` rule: `every` or `one of`, in an example's `when` line or `for` line.
///
/// ```text
/// every
/// one of
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Choices {
    /// `every`: every item it reaches, all at once.
    Every,
    /// `one of`: one item at a time.
    OneOf,
}

/// The `when-line` rule: how an example's input changes.
///
/// ```text
/// every d.approvers becomes d.author
/// d.approvers gets "ann"
/// d.approved_at goes missing
/// pr.commits goes in reverse order
/// d.approved_at appears as "2026-01-01"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WhenLine {
    /// `<path> becomes <value>`, with `every` or `one of` in front or on its own.
    Becomes {
        /// `every` or `one of`, if written.
        choices: Option<Choices>,
        /// True when `member of` is written before the path.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// Where the value is set.
        path: Path,
        /// The new value.
        value: WhenValue,
    },
    /// `<path> goes missing`, with `every` or `one of` in front or on its own.
    GoesMissing {
        /// `every` or `one of`, if written.
        choices: Option<Choices>,
        /// True when `member of` is written before the path.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// What is removed.
        path: Path,
    },
    /// `<list> gets <value>`.
    Gets {
        /// The list the value is added to.
        path: Path,
        /// The value added.
        value: WhenValue,
    },
    /// `<list> goes in reverse order`.
    GoesInReverseOrder {
        /// The list whose items are put in reverse order.
        path: Path,
    },
    /// `<path> appears as <value>`: a field that isn't there is added.
    AppearsAs {
        /// The field added, in an object that is there.
        path: Path,
        /// The value of the field.
        value: WhenValue,
    },
}

/// The `when-value` rule: a value as the right side of a check reads it, or a value of `tests.values` named after `the value`.
///
/// ```text
/// "ann"
/// null
/// d.author
/// the value author_approval
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WhenValue {
    /// A written value.
    Value(Value),
    /// A path, read on the input as written.
    Path(Path),
    /// `the value <name>`: the value of that name in the policy's `tests.values`.
    Named(String),
}

/// The `example-for-line` rule: the items an example's `when` line changes, each with an alias.
///
/// ```text
/// every deployments as d, one of d.reviews as r
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExampleForLine {
    /// The items, in the order written.
    pub items: Vec<ExampleForItem>,
}

/// The `example-for-item` rule: one item of an example's `for` line.
///
/// ```text
/// one of deployments as d
/// last of deployments as d
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ExampleForItem {
    /// `every` or `one of` a list.
    Walk {
        /// `every` or `one of`.
        choices: Choices,
        /// True when `member of` is written before the path.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// The list walked.
        path: Path,
        /// The name given with `as`.
        alias: String,
    },
    /// One item at a position, like `last of deployments`.
    Pick {
        /// Which item.
        position: Position,
        /// The list.
        path: Path,
        /// The name given with `as`.
        alias: String,
    },
}

/// Where a path is printed. It has no ABNF rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Side {
    /// On the left of a phrase.
    Left,
    /// On the right of a phrase.
    Right,
}
