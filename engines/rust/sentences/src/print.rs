use crate::numbers::above_list_position;
use crate::tree::*;
use crate::words::{is_bare_key, is_word};

/// Prints a path as a canonical sentence.
///
/// `side` says whether the path is left of a phrase or right of it. `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
///
/// ```
/// use ergo_policy_sentences::{Side, parse_path, print_path};
///
/// let path = parse_path("  x.y[1]  ").unwrap();
/// assert_eq!(print_path(&path, Side::Left, &[]), "item 2 of x.y");
/// ```
pub fn print_path(path: &Path, side: Side, aliases: &[&str]) -> String {
    path_text(path, side, aliases, false)
}

/// Prints a path the way it was written, so a list position in brackets at its end stays in brackets instead of becoming `item 2 of`.
///
/// ```
/// use ergo_policy_sentences::{Side, parse_path, print_path_as_written};
///
/// let path = parse_path("x.y[1]").unwrap();
/// assert_eq!(print_path_as_written(&path, Side::Left, &[]), "x.y[1]");
/// ```
pub fn print_path_as_written(path: &Path, side: Side, aliases: &[&str]) -> String {
    path_text_with(path, side, aliases, false, false)
}

/// Prints a term as a canonical sentence.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
pub fn print_term(term: &Term, aliases: &[&str]) -> String {
    term_text(term, aliases, false)
}

/// Prints a term that stands on the left of a phrase.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
///
/// `parents` holds the names of a child subject's parents. On the left of a `whose`, a key named like a parent reads the item's own field, so it prints with a dot.
pub fn print_left_term(term: &Term, aliases: &[&str], parents: &[&str]) -> String {
    match term {
        Term::Derived(derived) => {
            let word = match derived.kind {
                DerivedKind::Count => "count of",
                DerivedKind::Sum => "sum of",
            };
            format!(
                "{word} {}{}{}",
                walk_words(derived.distinct, derived.member),
                left_of_whose(&derived.path, aliases, parents, true),
                whose_text(&derived.whose, aliases)
            )
        }
        other => term_text(other, aliases, true),
    }
}

/// Prints a `whose` condition as a canonical sentence.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
pub fn print_condition(condition: &Condition, aliases: &[&str]) -> String {
    condition_text(condition, aliases)
}

fn left_of_whose(path: &Path, aliases: &[&str], parents: &[&str], own: bool) -> String {
    match &path.start {
        Start::Field { key, .. } | Start::Quoted(key) if parents.contains(&key.as_str()) => {
            let mut dotted = path.clone();
            dotted.start = Start::Field {
                key: key.clone(),
                dot: true,
            };
            path_text(&dotted, Side::Left, aliases, false)
        }
        _ => path_text(path, Side::Left, aliases, own),
    }
}

/// Prints one `whose` condition of a `from` line as a canonical sentence.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
///
/// `parents` holds the names of a child subject's parents. On the left of a `whose`, a key named like a parent reads the item's own field, so it prints with a dot. Pass `&[]` for a subject with no parents.
pub fn print_from_condition(
    condition: &FromCondition,
    aliases: &[&str],
    parents: &[&str],
) -> String {
    from_condition_text(condition, aliases, parents, true, false)
}

fn from_condition_text(
    condition: &FromCondition,
    aliases: &[&str],
    parents: &[&str],
    dot_derived: bool,
    own: bool,
) -> String {
    match condition {
        FromCondition::Condition(condition) if condition.that => {
            phrase_text(&condition.phrase, aliases)
        }
        FromCondition::Condition(condition) => {
            let left = match &condition.left {
                Left::Path(path) => left_of_whose(path, aliases, parents, own),
                Left::Derived(derived) if dot_derived => {
                    print_left_term(&Term::Derived(derived.clone()), aliases, parents)
                }
                Left::Derived(derived) => derived_text(derived, aliases, own),
                Left::Elapsed(elapsed) => elapsed_text(elapsed, aliases, own),
            };
            format!("{left} {}", phrase_text(&condition.phrase, aliases))
        }
        FromCondition::Quantified {
            quantifier,
            path,
            options,
            phrase,
        } => format!(
            "{} {}{}{} {}",
            quantifier_text(*quantifier),
            walk_words(options.distinct, options.member),
            left_of_whose(path, aliases, parents, false),
            if_any_text(options.if_any),
            phrase_text(phrase, aliases)
        ),
    }
}

/// Prints a `from` line as a canonical sentence.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
///
/// `parents` holds the names of a child subject's parents. On the left of a `whose`, a key named like a parent reads the item's own field, so it prints with a dot. Pass `&[]` for a subject with no parents.
///
/// ```
/// use ergo_policy_sentences::{parse_from, print_from};
///
/// let line = parse_from("every  items whose x is 1").unwrap();
/// assert_eq!(print_from(&line, &[], &[]), "every items whose x is 1");
///
/// let line = parse_from("b.kids whose b.x equals v").unwrap();
/// assert_eq!(print_from(&line, &["b"], &["b"]), "b.kids whose .b.x equals v");
/// ```
pub fn print_from(line: &FromLine, aliases: &[&str], parents: &[&str]) -> String {
    let mut out = String::new();
    if line.every {
        out.push_str("every ");
    }
    out.push_str(distinct_text(line.distinct));
    if line.member {
        out.push_str("member of ");
    }
    out.push_str(&path_text(&line.path, Side::Left, aliases, false));
    if let Some(each) = &line.named_by_each_of {
        out.push_str(" named by each of ");
        out.push_str(&path_text(each, Side::Right, aliases, false));
    }
    if !line.whose.is_empty() {
        out.push(' ');
        let parts: Vec<String> = line
            .whose
            .iter()
            .map(|c| {
                let body = from_condition_text(c, aliases, parents, false, false);
                match c {
                    FromCondition::Condition(condition) => with_word(condition, body),
                    FromCondition::Quantified { .. } => format!("whose {body}"),
                }
            })
            .collect();
        out.push_str(&parts.join(" and "));
    }
    out
}

fn walk_words(distinct: bool, member: bool) -> String {
    format!(
        "{}{}",
        distinct_text(distinct),
        if member { "member of " } else { "" }
    )
}

fn distinct_text(distinct: bool) -> &'static str {
    if distinct { "distinct " } else { "" }
}

fn quantifier_text(quantifier: Quantifier) -> &'static str {
    match quantifier {
        Quantifier::Every => "every",
        Quantifier::Some => "some",
    }
}

fn if_any_text(if_any: bool) -> &'static str {
    if if_any { ", if any," } else { "" }
}

pub(crate) fn key_text(key: &str) -> String {
    if is_bare_key(key) {
        key.to_string()
    } else {
        json_string(key)
    }
}

pub(crate) fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

pub(crate) fn one_line(text: &str) -> String {
    text.replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
        .replace('\u{85}', "\\u0085")
}

fn string_text(text: &str) -> String {
    let single = text.contains('\\')
        && !text.contains('\'')
        && !text.contains("\\\\")
        && !text.ends_with('\\')
        && !text.chars().any(|ch| (ch as u32) < 0x20);
    if single {
        format!("'{text}'")
    } else {
        json_string(text)
    }
}

fn zeros(count: i64) -> String {
    "0".repeat(usize::try_from(count).unwrap_or(0))
}

pub(crate) fn number_text(text: &str) -> String {
    let (negative, rest) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (mantissa, exponent) = match rest.find(['e', 'E']) {
        Some(k) => (&rest[..k], &rest[k + 1..]),
        None => (rest, ""),
    };
    let (whole_digits, fraction_digits) = match mantissa.find('.') {
        Some(k) => (&mantissa[..k], &mantissa[k + 1..]),
        None => (mantissa, ""),
    };
    let exponent: i64 = if exponent.is_empty() {
        0
    } else {
        match exponent.trim_start_matches('+').parse() {
            Ok(value) if (-1_000_000..=1_000_000).contains(&value) => value,
            _ => return text.to_string(),
        }
    };
    let digits = format!("{whole_digits}{fraction_digits}");
    let point = whole_digits.len() as i64 + exponent;
    let left = (1 - point).max(0);
    let padded = format!(
        "{}{}{}",
        zeros(left),
        digits,
        zeros(point - digits.len() as i64)
    );
    let split = (point + left) as usize;
    let whole = padded[..split].trim_start_matches('0');
    let fraction = padded[split..].trim_end_matches('0');
    let body = match (whole.is_empty(), fraction.is_empty()) {
        (true, true) => "0".to_string(),
        (false, true) => whole.to_string(),
        (true, false) => format!("0.{fraction}"),
        (false, false) => format!("{whole}.{fraction}"),
    };
    if negative && body != "0" {
        format!("-{body}")
    } else {
        body
    }
}

pub(crate) fn increment(digits: &str) -> String {
    let mut bytes: Vec<u8> = digits.bytes().collect();
    let mut k = bytes.len();
    while k > 0 {
        k -= 1;
        if bytes[k] == b'9' {
            bytes[k] = b'0';
        } else {
            bytes[k] += 1;
            return String::from_utf8(bytes).unwrap_or_default();
        }
    }
    format!("1{}", String::from_utf8(bytes).unwrap_or_default())
}

fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => string_text(text),
        Value::Number(number) => number_text(number),
        Value::True => "true".to_string(),
        Value::False => "false".to_string(),
        Value::Null => "null".to_string(),
    }
}

fn reference_text(reference: &Reference) -> String {
    match reference {
        Reference::Params(key) => format!("$params.{}", key_text(key)),
        Reference::Input(key) => format!("$input.{}", key_text(key)),
        Reference::Unknown { name, key: None } => name.clone(),
        Reference::Unknown {
            name,
            key: Some(key),
        } => format!("{name}.{}", key_text(key)),
        Reference::Name(name) => name.clone(),
    }
}

fn position_text(position: &Position) -> String {
    match position {
        Position::First => "first of ".to_string(),
        Position::Last => "last of ".to_string(),
        Position::Item { number, from_last } => {
            format!(
                "item {number}{} of ",
                if *from_last { " from last" } else { "" }
            )
        }
    }
}

fn step_text(step: &Step) -> String {
    match step {
        Step::Key(key) | Step::BracketKey(key) => format!(".{}", key_text(key)),
        Step::NamedBy(reference) | Step::Brackets(reference) => {
            format!(" named by {}", reference_text(reference))
        }
        Step::Index(number) => format!("[{number}]"),
    }
}

fn path_text(path: &Path, side: Side, aliases: &[&str], own: bool) -> String {
    path_text_with(path, side, aliases, own, true)
}

fn path_text_with(path: &Path, side: Side, aliases: &[&str], own: bool, lift: bool) -> String {
    let lifted = match (&path.position, &path.start, path.steps.last()) {
        (None, _, Some(Step::Index(number))) if lift && !above_list_position(number) => {
            Some(Position::Item {
                number: increment(number),
                from_last: false,
            })
        }
        _ => None,
    };
    let (position, steps) = match &lifted {
        Some(position) => (Some(position), &path.steps[..path.steps.len() - 1]),
        None => (path.position.as_ref(), &path.steps[..]),
    };
    let mut out = String::new();
    if let Some(position) = position {
        out.push_str(&position_text(position));
    }
    match &path.start {
        Start::That => out.push_str("that"),
        Start::Params => out.push_str("$params"),
        Start::Input => out.push_str("$input"),
        Start::Unknown(name) => out.push_str(name),
        Start::Quoted(key) if aliases.contains(&key.as_str()) => out.push_str(&json_string(key)),
        Start::Quoted(key) => {
            out.push('.');
            out.push_str(key);
        }
        Start::Field { key, dot } => {
            let dotted = is_word(key)
                || (matches!(side, Side::Right) && !is_bare_key(key))
                || (*dot && !own && aliases.contains(&key.as_str()));
            if dotted {
                out.push('.');
            }
            out.push_str(&key_text(key));
        }
    }
    for step in steps {
        out.push_str(&step_text(step));
    }
    out
}

fn derived_text(derived: &Derived, aliases: &[&str], own: bool) -> String {
    let word = match derived.kind {
        DerivedKind::Count => "count of",
        DerivedKind::Sum => "sum of",
    };
    format!(
        "{word} {}{}{}",
        walk_words(derived.distinct, derived.member),
        path_text(&derived.path, Side::Left, aliases, own),
        whose_text(&derived.whose, aliases)
    )
}

fn field_text(field: &Option<FieldOf>, aliases: &[&str]) -> String {
    match field {
        Some(field) => format!(
            "{}{} of ",
            path_text_with(&field.path, Side::Left, aliases, true, false),
            whose_text(&field.that, aliases)
        ),
        None => String::new(),
    }
}

/// Prints a field in front of a list with the list and its `whose`, like `status of tests whose kind is "unit"`.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
pub fn print_kept(field: &FieldOf, list: &Path, whose: &[Condition], aliases: &[&str]) -> String {
    format!(
        "{}{}{}",
        field_text(&Some(field.clone()), aliases),
        path_text(list, Side::Left, aliases, false),
        whose_text(whose, aliases)
    )
}

fn whose_text(whose: &[Condition], aliases: &[&str]) -> String {
    if whose.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = whose
        .iter()
        .map(|c| with_word(c, condition_text(c, aliases)))
        .collect();
    format!(" {}", parts.join(" and "))
}

fn elapsed_text(elapsed: &Elapsed, aliases: &[&str], own: bool) -> String {
    let unit = match elapsed.unit {
        Unit::Seconds => "seconds",
        Unit::Minutes => "minutes",
        Unit::Hours => "hours",
        Unit::Days => "days",
        Unit::Weeks => "weeks",
    };
    format!(
        "{unit} elapsed from {} to {}",
        path_text(&elapsed.from, Side::Left, aliases, own),
        path_text(&elapsed.to, Side::Left, aliases, own)
    )
}

fn term_text(term: &Term, aliases: &[&str], own: bool) -> String {
    match term {
        Term::Path(path) => path_text(path, Side::Right, aliases, false),
        Term::Number(number) => number_text(number),
        Term::Derived(derived) => derived_text(derived, aliases, own),
        Term::Elapsed(elapsed) => elapsed_text(elapsed, aliases, own),
    }
}

fn terms_text(terms: &[Term], aliases: &[&str]) -> String {
    let parts: Vec<String> = terms.iter().map(|t| term_text(t, aliases, false)).collect();
    parts.join(" plus ")
}

fn operand_text(operand: &Operand, aliases: &[&str]) -> String {
    match operand {
        Operand::Value(value) => value_text(value),
        Operand::Field(terms) => terms_text(terms, aliases),
        Operand::Joined(pieces) => pieces
            .iter()
            .map(|piece| operand_text(piece, aliases))
            .collect::<Vec<_>>()
            .join(" followed by "),
    }
}

fn list_text(list: &List, aliases: &[&str]) -> String {
    match list {
        List::Values(values) => {
            let parts: Vec<String> = values.iter().map(value_text).collect();
            parts.join(", ")
        }
        List::Path(path) => path_text(path, Side::Right, aliases, false),
    }
}

fn condition_text(condition: &Condition, aliases: &[&str]) -> String {
    if condition.that {
        return phrase_text(&condition.phrase, aliases);
    }
    let left = match &condition.left {
        Left::Path(path) => path_text(path, Side::Left, aliases, true),
        Left::Derived(derived) => derived_text(derived, aliases, true),
        Left::Elapsed(elapsed) => elapsed_text(elapsed, aliases, true),
    };
    format!("{left} {}", phrase_text(&condition.phrase, aliases))
}

fn with_word(condition: &Condition, body: String) -> String {
    if condition.that {
        format!("that {body}")
    } else {
        format!("whose {body}")
    }
}

fn phrase_text(phrase: &Phrase, aliases: &[&str]) -> String {
    let operand =
        |words: &str, operand: &Operand| format!("{words} {}", operand_text(operand, aliases));
    let list = |words: &str, list: &List| format!("{words} {}", list_text(list, aliases));
    match phrase {
        Phrase::Is {
            not,
            operand: o,
            within,
        } => {
            let field = matches!(o, Operand::Field(_));
            let words = match (*not, field) {
                (false, false) => "is",
                (false, true) => "equals",
                (true, false) => "is not",
                (true, true) => "does not equal",
            };
            match within {
                Some(within) => format!(
                    "{words} {} within {}",
                    operand_text(o, aliases),
                    number_text(within)
                ),
                None => operand(words, o),
            }
        }
        Phrase::Order { order, operand: o } => {
            let words = match order {
                Order::AtLeast => "is at least",
                Order::AtMost => "is at most",
                Order::MoreThan => "is more than",
                Order::LessThan => "is less than",
            };
            operand(words, o)
        }
        Phrase::Between { not, min, max } => format!(
            "{} {} and {}",
            if *not { "is not between" } else { "is between" },
            number_text(min),
            number_text(max)
        ),
        Phrase::OneOf { not, list: l } => {
            let path = matches!(l, List::Path(_));
            let words = match (*not, path) {
                (false, false) => "is one of",
                (false, true) => "is in",
                (true, false) => "is not one of",
                (true, true) => "is not in",
            };
            list(words, l)
        }
        Phrase::Exists { not } => if *not { "does not exist" } else { "exists" }.to_string(),
        Phrase::Empty { not } => if *not { "is not empty" } else { "is empty" }.to_string(),
        Phrase::NonEmptyString => "is a non-empty string".to_string(),
        Phrase::NotNonEmptyString => "is not a non-empty string".to_string(),
        Phrase::NotType(kind) => match kind {
            Type::List => "is not a list",
            Type::String => "is not a string",
            Type::Number => "is not a number",
            Type::Boolean => "is not a boolean",
            Type::Object => "is not an object",
        }
        .to_string(),
        Phrase::Type(kind) => match kind {
            Type::List => "is a list",
            Type::String => "is a string",
            Type::Number => "is a number",
            Type::Boolean => "is a boolean",
            Type::Object => "is an object",
        }
        .to_string(),
        Phrase::Contains { not, operand: o } => {
            operand(if *not { "does not contain" } else { "contains" }, o)
        }
        Phrase::ContainsAll(l) => list("contains all of", l),
        Phrase::ContainsNone(l) => list("contains none of", l),
        Phrase::ContainsSome(l) => list("contains some of", l),
        Phrase::NotContainsAll(l) => list("does not contain all of", l),
        Phrase::Matches { not, list: l } => {
            list(if *not { "does not match" } else { "matches" }, l)
        }
        Phrase::StartsWith(o) => operand("starts with", o),
        Phrase::EndsWith(o) => operand("ends with", o),
        Phrase::NotStartsWith(o) => operand("does not start with", o),
        Phrase::NotEndsWith(o) => operand("does not end with", o),
        Phrase::Alphabetically {
            after,
            or_equal,
            operand: o,
        } => operand(
            match (*after, *or_equal) {
                (false, false) => "is alphabetically before",
                (true, false) => "is alphabetically after",
                (false, true) => "is alphabetically on or before",
                (true, true) => "is alphabetically on or after",
            },
            o,
        ),
        Phrase::Time { time, operand: o } => {
            let words = match time {
                TimeOrder::Before => "is before",
                TimeOrder::After => "is after",
                TimeOrder::OnOrAfter => "is on or after",
                TimeOrder::OnOrBefore => "is on or before",
            };
            operand(words, o)
        }
        Phrase::Ignoring { phrase, ignoring } => {
            format!("{} {}", phrase_text(phrase, aliases), ignoring.words())
        }
    }
}

/// Prints one assertion of a check as a canonical sentence.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
pub fn print_assertion(assertion: &Assertion, aliases: &[&str]) -> String {
    match assertion {
        Assertion::Plain { path, phrase } => format!(
            "{} {}",
            path_text(path, Side::Left, aliases, false),
            phrase_text(phrase, aliases)
        ),
        Assertion::Quantified {
            quantifier,
            path,
            options,
            whose,
            field,
            phrase,
        } => format!(
            "{} {}{}{}{}{} {}",
            quantifier_text(*quantifier),
            walk_words(options.distinct, options.member),
            field_text(field, aliases),
            path_text(path, Side::Left, aliases, false),
            whose_text(whose, aliases),
            if_any_text(options.if_any),
            phrase_text(phrase, aliases)
        ),
        Assertion::Derived {
            terms,
            field: field @ Some(_),
            phrase,
        } => {
            let [Term::Derived(derived)] = terms.as_slice() else {
                return format!(
                    "{} {}",
                    terms_text(terms, aliases),
                    phrase_text(phrase, aliases)
                );
            };
            let word = match derived.kind {
                DerivedKind::Count => "count of",
                DerivedKind::Sum => "sum of",
            };
            format!(
                "{word} {}{}{}{} {}",
                distinct_text(derived.distinct),
                field_text(field, aliases),
                path_text(&derived.path, Side::Left, aliases, false),
                whose_text(&derived.whose, aliases),
                phrase_text(phrase, aliases)
            )
        }
        Assertion::Derived { terms, phrase, .. } => format!(
            "{} {}",
            terms_text(terms, aliases),
            phrase_text(phrase, aliases)
        ),
    }
}

/// Prints a check as a canonical sentence: one space between words, `is` before a value and numbers in plain decimal form.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
///
/// ```
/// use ergo_policy_sentences::{parse_check, print_check};
///
/// let check = parse_check("approvals   is at least 2").unwrap();
/// assert_eq!(print_check(&check, &[]), "approvals is at least 2");
/// ```
pub fn print_check(check: &Check, aliases: &[&str]) -> String {
    let parts: Vec<String> = check
        .assertions
        .iter()
        .map(|a| print_assertion(a, aliases))
        .collect();
    parts.join(" and ")
}

fn for_item_text(item: &ForItem, names: &[&str], sorted_names: &[&str]) -> String {
    match item {
        ForItem::Walk {
            quantifier,
            path,
            distinct,
            member,
            whose,
            if_any,
            alias,
        } => format!(
            "{} {}{}{}{} as {alias}",
            quantifier_text(*quantifier),
            walk_words(*distinct, *member),
            path_text(path, Side::Left, names, false),
            whose_text(whose, names),
            if_any_text(*if_any)
        ),
        ForItem::Pick {
            position,
            path,
            whose,
            sorted_by,
            alias,
        } => {
            let mut placed = path.clone();
            placed.position = Some(position.clone());
            let sorted = match sorted_by {
                Some(sorted) => format!(
                    " sorted by {}{}",
                    path_text_with(&sorted.path, Side::Left, sorted_names, false, false),
                    if sorted.alphabetically {
                        " alphabetically"
                    } else {
                        ""
                    }
                ),
                None => String::new(),
            };
            format!(
                "{}{}{sorted} as {alias}",
                path_text(&placed, Side::Left, names, false),
                whose_text(whose, names)
            )
        }
    }
}

fn alias_of(item: &ForItem) -> &str {
    match item {
        ForItem::Walk { alias, .. } | ForItem::Pick { alias, .. } => alias,
    }
}

/// Prints one item of a `for` line as a canonical sentence.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
pub fn print_for_item(item: &ForItem, aliases: &[&str]) -> String {
    for_item_text(item, aliases, aliases)
}

/// Prints a `for` line as a canonical sentence.
///
/// `aliases` holds the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot.
///
/// ```
/// use ergo_policy_sentences::{parse_for, print_for};
///
/// let line = parse_for("every  xs as x").unwrap();
/// assert_eq!(print_for(&line, &[]), "every xs as x");
/// ```
pub fn print_for(line: &ForLine, aliases: &[&str]) -> String {
    let all: Vec<&str> = aliases
        .iter()
        .copied()
        .chain(line.items.iter().map(alias_of))
        .collect();
    let parts: Vec<String> = line
        .items
        .iter()
        .enumerate()
        .map(|(n, item)| {
            let earlier: Vec<&str> = aliases
                .iter()
                .copied()
                .chain(line.items[..n].iter().map(alias_of))
                .collect();
            for_item_text(item, &earlier, &all)
        })
        .collect();
    parts.join(", ")
}
