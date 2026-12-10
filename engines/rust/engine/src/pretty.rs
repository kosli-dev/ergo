//! Shows a report for a person at a terminal.

use serde_json::{Map, Value};

/// Which rows `--show` lists.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Show {
    /// Only the rows that failed, the default.
    Failed,
    /// Every row.
    All,
}

/// How the text is dressed: with ANSI colours or not, with glyphs or plain words, and which rows to list.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Style {
    /// Whether to write ANSI colour codes.
    pub color: bool,
    /// Whether to write `✓`, `✗`, `–` and `∴`, and not `ok`, `FAIL`, `-` and `->`.
    pub glyphs: bool,
    /// Which rows to list.
    pub show: Show,
}

/// The mark that starts a line.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Mark {
    /// Something passed or is met, in green.
    Pass,
    /// Something failed, in red.
    Fail,
    /// Something that isn't judged, like a subject out of scope, dim.
    Skip,
    /// The summary of `ergo test` when every example passed but something is left to do, in bold yellow.
    Caution,
    /// The verdict line of a compliant report, in bold green.
    Compliant,
    /// The verdict line of a report that isn't compliant, in bold red.
    NotCompliant,
}

fn unsafe_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
                | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
        )
}

/// `text` with every control character written as a visible `\u{..}` escape: C0 (including newline, return and tab), DEL and C1, and the line and paragraph separators and the bidirectional controls (U+061C, U+200E, U+200F, U+2028, U+2029, U+202A to U+202E and U+2066 to U+2069).
pub fn escape(text: &str) -> String {
    escape_but(text, |_| false)
}

/// `escape`, except that a character for which `keep` is true stays as it is.
pub fn escape_but(text: &str, keep: impl Fn(char) -> bool) -> String {
    text.chars()
        .map(|c| {
            if unsafe_char(c) && !keep(c) {
                format!("\\u{{{:x}}}", c as u32)
            } else {
                c.to_string()
            }
        })
        .collect()
}

const RESET: &str = "\x1b[0m";

fn paint(text: &str, code: &str, on: bool) -> String {
    if on {
        format!("\x1b[{code}m{text}{RESET}")
    } else {
        text.to_string()
    }
}

impl Style {
    fn glyph(&self, mark: Mark) -> &'static str {
        match (mark, self.glyphs) {
            (Mark::Pass, true) => "✓",
            (Mark::Pass, false) => "ok",
            (Mark::Fail, true) => "✗",
            (Mark::Fail, false) => "FAIL",
            (Mark::Skip, true) => "–",
            (Mark::Skip, false) => "-",
            (Mark::Caution | Mark::Compliant | Mark::NotCompliant, true) => "∴",
            (Mark::Caution | Mark::Compliant | Mark::NotCompliant, false) => "->",
        }
    }

    /// `text` after the mark, dressed in the mark's colour: the whole line for everything but a pass, which only colours its mark.
    pub fn line(&self, mark: Mark, text: &str) -> String {
        let glyph = self.glyph(mark);
        let text = &escape(text);
        let whole = |code| paint(&format!("{glyph} {text}"), code, self.color);
        match mark {
            Mark::Pass => format!("{} {text}", paint(glyph, "32", self.color)),
            Mark::Fail => whole("31"),
            Mark::Skip => whole("2"),
            Mark::Caution => whole("1;33"),
            Mark::Compliant => whole("1;32"),
            Mark::NotCompliant => whole("1;31"),
        }
    }
}

struct Row {
    requirement: String,
    check: String,
    passed: bool,
    cause: Option<String>,
    subject: String,
    message: Option<String>,
    hints: Vec<String>,
}

fn read_row(
    index: usize,
    row: &Value,
    policy: &Value,
    requirements: &Map<String, Value>,
) -> Result<Row, String> {
    let number = index + 1;
    let text = |field: &str| {
        row[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| format!("the {field} of row {number} is missing or isn't text"))
    };
    let requirement = text("requirement")?;
    if !requirements.contains_key(&requirement) {
        return Err(format!(
            "the requirement {requirement} of row {number} isn't in the report's requirements"
        ));
    }
    let check = text("check")?;
    let passed = row["passed"]
        .as_bool()
        .ok_or_else(|| format!("the passed of row {number} is missing or isn't true or false"))?;
    if row["subject"]["type"].as_str().is_none() {
        return Err(format!("the subject of row {number} has no type"));
    }
    let subject =
        crate::outcome::row_subject_words_quoted(row, &crate::Shape::of(policy), &|text| {
            format!("\"{}\"", escape(text))
        });
    let message = match &row["message"] {
        Value::Null => None,
        Value::String(message) => Some(message.clone()),
        _ => return Err(format!("the message of row {number} isn't text")),
    };
    Ok(Row {
        requirement,
        check,
        passed,
        cause: row["cause"].as_str().map(str::to_string),
        subject,
        message,
        hints: hints(policy, row),
    })
}

fn describe(status: &str) -> (Mark, String) {
    match status {
        "met" => (Mark::Pass, "is met".to_string()),
        "not_applicable" => (Mark::Skip, "is not applicable".to_string()),
        "not_met" => (Mark::Fail, "is not met".to_string()),
        other => (Mark::Fail, format!("has status \"{}\"", escape(other))),
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn row_line(row: &Row) -> (Mark, String) {
    match (row.check.as_str(), row.passed) {
        ("$applies", true) => (Mark::Pass, format!("{} is in scope", row.subject)),
        ("$applies", false) if out_of_scope(row) => (
            Mark::Skip,
            match &row.message {
                Some(message) => format!("{} is out of scope ({message})", row.subject),
                None => format!("{} is out of scope", row.subject),
            },
        ),
        (check, true) => (Mark::Pass, format!("{} passes {check}", row.subject)),
        (check, false) => (Mark::Fail, format!("{} fails {check}", row.subject)),
    }
}

fn out_of_scope(row: &Row) -> bool {
    row.check == "$applies" && !row.passed && row.cause.as_deref() == Some("value")
}

fn either(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

fn hint(policy: &Value, problem: &Value) -> Option<String> {
    let place = problem["place"].as_str()?;
    let column = usize::try_from(problem["column"].as_u64()?).ok()?;
    let sentence = policy.pointer(place)?.as_str()?;
    let expected: Vec<&str> = problem["expected"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    stopped(&format!("{place} "), sentence, column, &expected)
}

pub(crate) fn stopped(
    place: &str,
    line: &str,
    column: usize,
    expected: &[&str],
) -> Option<String> {
    let word: String = line
        .trim()
        .chars()
        .skip(column.checked_sub(1)?)
        .take_while(|c| *c != ' ')
        .collect();
    let at = if word.is_empty() {
        "at its end".to_string()
    } else {
        format!("at column {column} (\"{word}\")")
    };
    Some(if expected.is_empty() {
        format!("hint: {place}stops reading {at}")
    } else {
        format!(
            "hint: {place}stops reading {at}, where it expected {}",
            either(expected)
        )
    })
}

fn line_of(policy: &Value, place: &str, at: &str) -> Option<String> {
    let (lines, _) = place.rsplit_once('/')?;
    let count = policy.pointer(lines)?.as_array()?.len();
    let line = at.parse::<usize>().ok()?.checked_add(1)?;
    Some(if count >= 2 {
        format!("line {line}: ")
    } else {
        String::new()
    })
}

fn said_as(policy: &Value, requirement: &str, place: &str) -> Option<(String, String)> {
    let keys: Vec<String> = place
        .strip_prefix('/')?
        .split('/')
        .map(|key| key.replace("~1", "/").replace("~0", "~"))
        .collect();
    let key: Vec<&str> = keys.iter().map(String::as_str).collect();
    let field_name = crate::policy::field_name;
    match key.as_slice() {
        ["requirements", r, "checks", c, rest @ ..] if *r == requirement => {
            let name = field_name(&["checks", c]);
            let prefix = match rest {
                [] | ["assert"] => String::new(),
                ["assert", at] => line_of(policy, place, at)?,
                ["for"] => "for: ".to_string(),
                ["any_of", option] => format!("option {option}: "),
                ["any_of", option, at] => {
                    format!("option {option}: {}", line_of(policy, place, at)?)
                }
                _ => return None,
            };
            Some((name, prefix))
        }
        ["subjects", s, field @ ("from" | "identified_by")] => {
            Some((field_name(&["subjects", s, field]), String::new()))
        }
        ["subjects", s, "has", part, rest @ ..] => {
            let prefix = match rest {
                [] | ["from"] => "from: ",
                ["identified_by"] => "identified_by: ",
                _ => return None,
            };
            Some((
                field_name(&["subjects", s, "has", part]),
                prefix.to_string(),
            ))
        }
        _ => None,
    }
}

fn sentence_places(value: &Value, at: &str, out: &mut Vec<String>) {
    match value {
        Value::String(_) => out.push(at.to_string()),
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                sentence_places(item, &format!("{at}/{index}"), out);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                let key = key.replace('~', "~0").replace('/', "~1");
                sentence_places(item, &format!("{at}/{key}"), out);
            }
        }
        _ => {}
    }
}

fn said_alike(policy: &Value, requirement: &str, key: &(String, String)) -> usize {
    let mut places = Vec::new();
    sentence_places(policy, "", &mut places);
    places
        .iter()
        .filter(|place| said_as(policy, requirement, place).as_ref() == Some(key))
        .count()
}

fn names(row: &Value, name: &str, text: &str) -> bool {
    row["inputs"].as_array().into_iter().flatten().any(|input| {
        input["name"] == name
            && input["value"]
                .as_array()
                .is_some_and(|texts| texts.iter().any(|said| said == text))
    })
}

/// The hints for the sentences of `policy` that `row` names as `doesn't parse`, one line each, like `hint: /requirements/r/checks/c stops reading at column 18 ("non"), where it expected boolean, list or string`.
///
/// Only a `$well_formed` row that failed gets any, and only for a sentence whose name and words, like `checks.c` with `option o2: line 2: doesn't parse`, are an entry of the row's `inputs`. A sentence that `ergo-policy-sentences` can't read but the row doesn't name gets no hint, and neither do two sentences that the report would name alike. The sentences are read with `ergo-policy-sentences`, whatever engine built the report, so the column and the expected words are its own.
pub fn hints(policy: &Value, row: &Value) -> Vec<String> {
    if row["check"] != "$well_formed" || row["passed"] == true {
        return Vec::new();
    }
    let Some(requirement) = row["requirement"].as_str() else {
        return Vec::new();
    };
    let problems = crate::sentence_problems(policy);
    problems
        .as_array()
        .into_iter()
        .flatten()
        .filter(|problem| {
            let (Some(place), Some(message)) =
                (problem["place"].as_str(), problem["message"].as_str())
            else {
                return false;
            };
            message == "doesn't parse"
                && said_as(policy, requirement, place).is_some_and(|(name, prefix)| {
                    names(row, &name, &format!("{prefix}{message}"))
                        && said_alike(policy, requirement, &(name, prefix)) == 1
                })
        })
        .filter_map(|problem| hint(policy, problem))
        .collect()
}

/// Shows `report`, made for `policy`, as text, or says what it can't read.
pub fn render(report: &Value, policy: &Value, style: &Style) -> Result<String, String> {
    let compliant = report["compliant"]
        .as_bool()
        .ok_or("the report's compliant is missing or isn't true or false")?;
    let requirements = report["requirements"]
        .as_object()
        .ok_or("the report has no requirements object")?;
    let results = report["results"]
        .as_array()
        .ok_or("the report has no results list")?;
    let mut statuses = Vec::new();
    for (name, entry) in requirements {
        let status = entry["status"]
            .as_str()
            .ok_or_else(|| format!("the status of requirement {name} is missing or isn't text"))?;
        let (mark, words) = describe(status);
        statuses.push((name, mark, words));
    }
    statuses.sort_by_key(|(_, mark, _)| *mark != Mark::Fail);
    let rows = results
        .iter()
        .enumerate()
        .map(|(index, row)| read_row(index, row, policy, requirements))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = String::new();
    for (name, mark, words) in &statuses {
        out.push_str(&style.line(*mark, &format!("{name} {words}")));
        out.push('\n');
        for row in rows.iter().filter(|row| row.requirement == **name) {
            let shown = match style.show {
                Show::All => true,
                Show::Failed => *mark == Mark::Fail && !row.passed && !out_of_scope(row),
            };
            if !shown {
                continue;
            }
            let (row_mark, text) = row_line(row);
            out.push_str(&format!("    {}\n", style.line(row_mark, &text)));
            if row_mark == Mark::Fail
                && let Some(message) = &row.message
            {
                out.push_str(&format!("      because {}\n", escape(message)));
                for hint in &row.hints {
                    out.push_str(&format!("      {}\n", escape(hint)));
                }
            }
        }
    }
    let skipped = rows.iter().filter(|row| out_of_scope(row)).count();
    let passed = rows.iter().filter(|row| row.passed).count();
    let failed = rows.len() - passed - skipped;
    let gap = if out.is_empty() { "" } else { "\n" };
    out.push_str(&format!(
        "{gap}  {} row{}: {passed} passed, {failed} failed, {skipped} out of scope\n\n",
        rows.len(),
        plural(rows.len())
    ));
    let (mark, verdict) = if compliant {
        (Mark::Compliant, "compliant")
    } else {
        (Mark::NotCompliant, "not compliant")
    };
    out.push_str(&style.line(mark, verdict));
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests;
