//! The command-line tool behind the `ergo` binary: reads a policy, an input and params from JSON or YAML files and prints the report or the violations.

pub mod args;
pub mod banner;
pub mod files;
pub mod get;
pub mod opa;
pub mod output;
mod parallel;
pub mod pretty;
pub mod version;
pub mod watch;

use args::{Command, Engine, Format, Parsed, StdinFormat};
use ergo_policy_engine::examples;
use ergo_policy_engine::outcome;
use ergo_policy_engine::pretty::{Show, Style, escape_but, render};
use ergo_policy_engine::vary;
use std::ffi::{OsStr, OsString};
use std::io::IsTerminal;

/// Why a run failed. The message is one line and names the problem and the file.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// The command line is wrong.
    Usage(String),
    /// A file can't be read or parsed, or a policy's examples are written wrong.
    File(String),
    /// The output asked for can't show something in the report yet.
    Unsupported(String),
    /// With `--fail`, the policy is written wrong and the output asked for can't show the report.
    WrittenWrong(String),
    /// `--engine rego` can't read `ergo.rego` or run `opa`, `opa` failed or printed something that isn't a report, or `ergo.rego` doesn't support the policy's `ergo_spec`.
    Engine(String),
}

/// The environment variables `ergo` reads. An empty one counts as not set.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Environment {
    /// `ERGO_REGO`: the path of `ergo.rego` for `--engine rego` when `--ergo-rego` isn't given.
    pub ergo_rego: Option<String>,
    /// `ERGO_OPA`: the `opa` command to run, in place of the `opa` on the PATH.
    pub opa: Option<OsString>,
}

impl Environment {
    /// Reads `ERGO_REGO` and `ERGO_OPA` from the process's environment.
    pub fn read() -> Environment {
        let read = |name| std::env::var_os(name).filter(|v| !v.is_empty());
        Environment {
            ergo_rego: read("ERGO_REGO").map(|v| v.to_string_lossy().into_owned()),
            opa: read("ERGO_OPA"),
        }
    }
}

/// What the process knows about where its output goes.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Terminal {
    /// Whether stdout is a terminal.
    pub stdout: bool,
    /// Whether `NO_COLOR` is set and not empty.
    pub no_color: bool,
    /// The first of `LC_ALL`, `LC_CTYPE` and `LANG` that is set and not empty.
    pub locale: Option<String>,
    /// Whether `COLORTERM` is `truecolor` or `24bit`.
    pub truecolor: bool,
}

impl Terminal {
    /// Reads whether stdout is a terminal, and `NO_COLOR`, `LC_ALL`, `LC_CTYPE` and `LANG`, from the process.
    pub fn read() -> Terminal {
        use std::io::IsTerminal;
        let get = |name: &str| std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
        Terminal {
            stdout: std::io::stdout().is_terminal(),
            no_color: get("NO_COLOR").is_some_and(|v| !v.is_empty()),
            locale: pretty::locale(get),
            truecolor: get("COLORTERM").is_some_and(|v| v == "truecolor" || v == "24bit"),
        }
    }

    fn style(&self, color: pretty::Color, show: Show) -> Style {
        Style {
            color: pretty::color_on(color, self.stdout, self.no_color),
            glyphs: pretty::utf8(self.locale.as_deref()),
            show,
        }
    }
}

impl Failure {
    /// The text to print on stderr.
    pub fn message(&self) -> &str {
        match self {
            Failure::Usage(m)
            | Failure::File(m)
            | Failure::Unsupported(m)
            | Failure::WrittenWrong(m)
            | Failure::Engine(m) => m,
        }
    }

    /// The exit code: 3 when, with `--fail`, the policy is written wrong, and 2 for a wrong command line, a bad file and output that can't be written alike.
    pub fn code(&self) -> i32 {
        match self {
            Failure::WrittenWrong(_) => 3,
            _ => 2,
        }
    }
}

/// The usage text.
pub const USAGE: &str =
    "∴ ergo: what follows from the evidence

Usage: ergo <command> --policy <file> --input <file> [--params <file>] [--compact] [--fail]
       ergo report|violations ... --policy|--input|--params - --stdin-format json|yaml
       ergo report --format outcome|pretty --policy <file> --input <file> [--params <file>] [--fail]
       ergo report --format pretty ... [--show failed|all] [--color auto|always|never]
       ergo test <policy file> [--watch] [--show failed|all] [--max-count <N|all>] [--color auto|always|never] [--engine rust|rego] [--ergo-rego <file>] [--stdin-format json|yaml] [--vary none|read|all]
       ergo report|violations ... [--engine rust|rego] [--ergo-rego <file>]

Commands:
  report       print the report as JSON
  violations   print what failed in the report as JSON
  test         experimental: run the examples in a policy
  help         print this text

ergo --version prints the version and the commit it was built from.

Files can be .json, .yaml or .yml. Without --params the params are {}.
A value of - for --policy, --input or --params (or the policy of test) reads
standard input, once, and --stdin-format json|yaml says how it is written.
The output is pretty-printed with sorted keys; --compact prints one line.

Experimental: --format outcome prints the report as outcome lines in YAML,
ready to paste into an example. test also fails when every example passed
and no example shows a check failing, or none shows it passing.

test --watch runs the examples again each time a file it read changes: the
policy and, with --engine rego, the ergo.rego file. It clears a terminal before
each run, prints an empty line between runs when piped, names the files it
watches, keeps going after a file that doesn't read, and stops with Ctrl-C. It
can't watch a policy read from standard input.

Experimental: test runs each input the examples use again, once for each
change that must not matter: a list in another order, a copy of its first or
last item, or a copy of an object's first field. --vary read, the default,
changes only the lists and objects the reports read, --vary all changes every
one, and --vary none changes nothing. A row that a change moves is a finding.
test lists each one, with the changes that moved it, only when every example
passed, and fails. An example acknowledges a finding when its when line makes
the same kind of change at the same place and its outcome covers the row.

Under a failed example with a when line, test lists the variations that
broke it, the first 3, then \"and N more\". With --show all it
lists every variation, piped too. --max-count <N|all> says how many, and only test
takes it.

--format pretty prints the failed requirements first, with their
failed rows and the report's own messages, then the requirements that are met,
a count of the rows, and a last line that says compliant or not compliant.
--show failed (the default) lists the failed rows, --show all every row. On a
terminal, test marks each line the same way. Colour is on only for a terminal,
and NO_COLOR turns it off; --color auto|always|never overrides both. Glyphs
(✓ ✗ – ∴) are written when LC_ALL, LC_CTYPE or LANG names UTF-8, and ok, FAIL,
- and -> otherwise. Piped, test prints the plain lines it always did. No flag
changes an exit code.

--engine rego builds the report with ergo.rego through opa, in place of the
Rust engine, for report, violations and test. The path of ergo.rego is
--ergo-rego, or ERGO_REGO when that flag isn't given, and it is never looked
for on its own. opa is the one on the PATH, or ERGO_OPA when it's set.

Exit codes:
  0  the output was printed: the policy is met, or --fail isn't given
  1  with --fail, a check failed; with test, an example failed, a check is
     missing or a change made a finding
  2  the command line is wrong, a file can't be read, the output couldn't be written,
     or, with test, the policy or its examples are written wrong
  3  with --fail, the policy is written wrong or has no requirements
";

/// The usage text, with `->` in place of the therefore sign unless the locale in `terminal` names UTF-8.
pub fn usage(terminal: &Terminal) -> String {
    if pretty::utf8(terminal.locale.as_deref()) {
        USAGE.to_string()
    } else {
        USAGE
            .replacen(
                "(✓ ✗ – ∴)",
                "(the check, cross, dash and therefore marks)",
                1,
            )
            .replacen('∴', "->", 1)
    }
}

/// The line `ergo` writes to stderr for a failure with `message`.
pub fn error_line(message: &str) -> String {
    format!("ergo: {}\n", escape_but(message, |c| c == '\n'))
}

/// What a run gives back.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Text for stdout, exit code 0.
    Print(String),
    /// Text for stdout, then a non-zero exit code: 1 when a check failed and 3 when the policy is written wrong or has no requirements.
    PrintAndFail(String, u8),
}

/// The exit code `--fail` gives a report: 3 when a `$well_formed` row failed or no check ran, 0 when it's compliant, and 1 otherwise.
pub fn fail_code(report: &serde_json::Value) -> u8 {
    let written_wrong = report["results"].as_array().is_none_or(|rows| {
        rows.is_empty()
            || rows
                .iter()
                .any(|row| row["check"] == "$well_formed" && row["passed"] != true)
    });
    if written_wrong {
        3
    } else if report["compliant"] == true {
        0
    } else {
        1
    }
}

/// Runs the tool for the given arguments, without the program name, as if no environment variable were set.
pub fn run(arguments: &[String]) -> Result<Outcome, Failure> {
    run_in(arguments, &Environment::default())
}

fn resolve_ergo_rego(
    engine: Engine,
    option: Option<String>,
    environment: &Environment,
    command: &str,
) -> Result<Option<String>, Failure> {
    let path = match (engine, option, &environment.ergo_rego) {
        (Engine::Rust, _, None) => return Ok(None),
        (Engine::Rust, _, Some(_)) => {
            return Err(Failure::Usage(
                "ERGO_REGO is set, and it only goes with --engine rego".to_string(),
            ));
        }
        (Engine::Rego, Some(path), _) => path,
        (Engine::Rego, None, Some(path)) => path.clone(),
        (Engine::Rego, None, None) => return Err(Failure::Usage(get::missing(command))),
    };
    match opa::check_path(&path) {
        Ok(()) => Ok(Some(path)),
        Err(opa::PathProblem::Colon(problem)) => Err(Failure::Engine(problem)),
        Err(opa::PathProblem::Unreadable(problem)) => {
            Err(Failure::Engine(get::unreadable(&problem, command)))
        }
    }
}

fn read_stdin(what: &str) -> Result<String, Failure> {
    let stdin = std::io::stdin();
    let is_terminal = stdin.is_terminal();
    files::read_stdin_from(what, is_terminal, &mut stdin.lock())
}

fn test(
    options: args::TestOptions,
    environment: &Environment,
    terminal: &Terminal,
) -> Result<Outcome, Failure> {
    test_on(options, environment, terminal, parallel::workers())
}

fn test_on(
    options: args::TestOptions,
    environment: &Environment,
    terminal: &Terminal,
    workers: usize,
) -> Result<Outcome, Failure> {
    let ergo_rego = resolve_ergo_rego(options.engine, options.ergo_rego, environment, "test")?;
    let (policy, repeated) = match options.stdin_format.filter(|_| options.policy == "-") {
        Some(format) => {
            let text = read_stdin("policy")?;
            let repeated = match format {
                StdinFormat::Yaml => files::repeated_keys_in(&text),
                StdinFormat::Json => Vec::new(),
            };
            (files::parse_stdin("policy", &text, format)?, repeated)
        }
        None => (
            files::load("policy", &options.policy)?,
            files::repeated_keys(&options.policy),
        ),
    };
    let written_wrong = |problem| {
        Failure::File(format!(
            "the examples in {} are written wrong: {problem}",
            files::name("policy", &options.policy)
        ))
    };
    examples::repeated(&repeated).map_err(written_wrong)?;
    let examples = examples::read(&policy, ergo_rego.is_none()).map_err(written_wrong)?;
    let mut runs = examples::runs(&examples);
    runs.extend(vary::inputs(&examples, options.vary));
    let build_on = |policy: &serde_json::Value,
                    runs: &[examples::Example]|
     -> Result<Vec<serde_json::Value>, Failure> {
        let Some(ergo_rego) = &ergo_rego else {
            return parallel::map_in_order(runs, workers, |e| {
                ergo_policy_engine::report(&e.input, policy, &e.params)
            })
            .map_err(|index| {
                Failure::Engine(format!(
                    "the Rust engine panicked while building the report of run {} of {}, for example {}",
                    index + 1,
                    files::name("policy", &options.policy),
                    runs[index].name
                ))
            });
        };
        let opa = environment.opa.as_deref().unwrap_or(OsStr::new("opa"));
        let reports = opa::run(opa, ergo_rego, policy, runs).map_err(Failure::Engine)?;
        if let Some(problem) = reports.iter().find_map(opa::unsupported_spec) {
            return Err(Failure::Engine(format!(
                "the ergo.rego at {ergo_rego} refuses {}: {problem}",
                files::name("policy", &options.policy)
            )));
        }
        Ok(reports)
    };
    let build = |runs: &[examples::Example]| build_on(&policy, runs);
    let reports = build(&runs)?;
    let plan = vary::Plan::of(&policy, &examples, options.vary, &reports);
    let third = examples::part_runs(&policy, &examples, &reports);
    let groups: Vec<(&serde_json::Value, Vec<examples::Example>)> = third
        .chunk_by(|one, other| one.part == other.part)
        .map(|group| {
            let runs = group.iter().map(|one| one.run.clone()).collect();
            (&group[0].policy, runs)
        })
        .collect();
    let mut parts = Vec::new();
    let changes: Vec<vary::ChangeFindings> = match &ergo_rego {
        None => {
            for (part_policy, runs) in &groups {
                parts.extend(build_on(part_policy, runs)?);
            }
            parallel::findings_in_order(&plan, workers, |run| {
                ergo_policy_engine::report(&run.input, &policy, &run.params)
            })
            .map_err(|at| {
                Failure::Engine(format!(
                    "the Rust engine panicked while building the report of change {} of {}, for example {}",
                    at + 1,
                    files::name("policy", &options.policy),
                    plan.run(at).map(|run| run.name).unwrap_or_default()
                ))
            })?
            .into_iter()
            .flatten()
            .collect()
        }
        Some(_) if plan.is_empty() && groups.is_empty() => Vec::new(),
        Some(ergo_rego) => {
            let opa = environment.opa.as_deref().unwrap_or(OsStr::new("opa"));
            let second = plan.runs();
            let mut given: Vec<(&serde_json::Value, &[examples::Example])> = Vec::new();
            if !second.is_empty() {
                given.push((&policy, second.as_slice()));
            }
            given.extend(
                groups
                    .iter()
                    .map(|(part_policy, runs)| (*part_policy, runs.as_slice())),
            );
            let mut built = opa::run_parts(opa, ergo_rego, &given)
                .map_err(Failure::Engine)?
                .into_iter();
            let varied = if second.is_empty() {
                Vec::new()
            } else {
                built.next().unwrap_or_default()
            };
            parts = built.flatten().collect();
            if let Some(problem) = varied.iter().chain(&parts).find_map(opa::unsupported_spec) {
                return Err(Failure::Engine(format!(
                    "the ergo.rego at {ergo_rego} refuses {}: {problem}",
                    files::name("policy", &options.policy)
                )));
            }
            varied
                .iter()
                .zip(&second)
                .enumerate()
                .filter_map(|(at, (report, run))| plan.findings_on(at, &run.input, report))
                .collect()
        }
    };
    let engine = match &ergo_rego {
        None => String::new(),
        Some(_) => reports.first().map(opa::engine_line).unwrap_or_default(),
    };
    let styled = (terminal.stdout || options.color == pretty::Color::Always)
        .then(|| terminal.style(options.color, options.show));
    let found = examples::data_from(&policy, &examples, &reports, &changes, &parts);
    let (text, code) =
        examples::results_text_shown(&found, styled.as_ref(), options.show, options.max_count);
    let text = format!("{engine}{text}");
    Ok(match code {
        0 => Outcome::Print(text),
        code => Outcome::PrintAndFail(text, code),
    })
}

/// The options of `ergo test --watch` when `arguments` ask for it, and `None` for any other command line, including a wrong one. [run_with] ignores `--watch` and runs the examples once, so a caller that wants the watch asks here first and then calls [watch_with].
pub fn watching(arguments: &[String]) -> Option<args::TestOptions> {
    match args::parse(arguments) {
        Ok(Parsed::Test(options)) if options.watch => Some(options),
        _ => None,
    }
}

/// Runs the examples of `options`, prints each run to `out` and its failures to `err`, and runs them again each time `wait` returns `true`. It reads the policy again on every run, so a save is read as it is.
pub fn watch_with(
    options: args::TestOptions,
    environment: &Environment,
    terminal: &Terminal,
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
    wait: &mut dyn FnMut() -> bool,
) -> std::io::Result<()> {
    let files = watch::files(&options, environment);
    let mut run = || match test(options.clone(), environment, terminal)? {
        Outcome::Print(text) | Outcome::PrintAndFail(text, _) => Ok(text),
    };
    watch::forever(&files, terminal.stdout, &mut run, out, err, wait)
}

/// Runs the tool for the given arguments, without the program name, with the environment variables in `environment`, and as if stdout were not a terminal, with no `NO_COLOR` and no locale.
pub fn run_in(arguments: &[String], environment: &Environment) -> Result<Outcome, Failure> {
    run_with(arguments, environment, &Terminal::default())
}

/// Runs the tool as `run_in` does, for the stdout, `NO_COLOR` and locale that `terminal` says.
pub fn run_with(
    arguments: &[String],
    environment: &Environment,
    terminal: &Terminal,
) -> Result<Outcome, Failure> {
    let options = match args::parse(arguments)? {
        Parsed::Help => {
            let depth = banner::depth(args::color_choice(arguments), terminal);
            return Ok(Outcome::Print(banner::help(&usage(terminal), depth)));
        }
        Parsed::Version => {
            let depth = banner::depth(args::color_choice(arguments), terminal);
            return Ok(Outcome::Print(banner::version_line(
                env!("CARGO_PKG_VERSION"),
                option_env!("ERGO_BUILD_COMMIT"),
                depth,
            )));
        }
        Parsed::Run(options) => options,
        Parsed::Test(options) => return test(options, environment, terminal),
    };
    let format = options.stdin_format;
    let file_or_later = |what: &str, path: &str| match path {
        "-" => Ok(None),
        path => files::load(what, path).map(Some),
    };
    let policy = file_or_later("policy", &options.policy)?;
    let input = file_or_later("input", &options.input)?;
    let params = match &options.params {
        Some(path) => file_or_later("params", path)?,
        None => Some(serde_json::json!({})),
    };
    let command_name = match options.command {
        Command::Report => "report",
        Command::Violations => "violations",
    };
    let ergo_rego =
        resolve_ergo_rego(options.engine, options.ergo_rego, environment, command_name)?;
    let from_stdin = |what: &str, value: Option<serde_json::Value>| match (value, format) {
        (Some(value), _) => Ok(value),
        (None, Some(format)) => files::parse_stdin(what, &read_stdin(what)?, format),
        (None, None) => Err(Failure::Usage(
            "--stdin-format json or yaml is needed when a value is -".to_string(),
        )),
    };
    let policy = from_stdin("policy", policy)?;
    let input = from_stdin("input", input)?;
    let params = from_stdin("params", params)?;
    let (report, rego_violations) = match ergo_rego {
        None => (ergo_policy_engine::report(&input, &policy, &params), None),
        Some(ergo_rego) => {
            let opa = environment.opa.as_deref().unwrap_or(OsStr::new("opa"));
            let violations = options.command == Command::Violations;
            let (report, found) =
                opa::report_of(opa, &ergo_rego, &policy, &input, &params, violations)
                    .map_err(Failure::Engine)?;
            if let Some(problem) = opa::unsupported_spec(&report) {
                return Err(Failure::Engine(format!(
                    "the ergo.rego at {ergo_rego} refuses {}: {problem}",
                    files::name("policy", &options.policy)
                )));
            }
            (report, found)
        }
    };
    let code = if options.fail { fail_code(&report) } else { 0 };
    let text = match (options.command, options.format) {
        (_, Format::Outcome) => outcome::yaml(&outcome::of(&report, &policy).map_err(
            |problem| match code {
                3 => Failure::WrittenWrong(format!(
                    "{} is written wrong, so the report can't be shown as an outcome: {problem}",
                    files::name("policy", &options.policy)
                )),
                _ => Failure::Unsupported(problem),
            },
        )?),
        (_, Format::Pretty) => {
            let style = terminal.style(options.color, options.show);
            render(&report, &policy, &style).map_err(|problem| {
                let from = if options.policy == "-" {
                    "standard input"
                } else {
                    &options.policy
                };
                Failure::Unsupported(format!(
                    "--format pretty can't show the report from {from}: {problem}"
                ))
            })?
        }
        (Command::Report, Format::Json) => output::render(&report, options.compact),
        (Command::Violations, Format::Json) => {
            let violations =
                rego_violations.unwrap_or_else(|| ergo_policy_engine::violations(&report));
            output::render(&violations, options.compact)
        }
    };
    Ok(match code {
        0 => Outcome::Print(text),
        code => Outcome::PrintAndFail(text, code),
    })
}
