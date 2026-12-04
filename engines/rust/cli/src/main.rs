use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.is_empty() {
        eprint!(
            "{}",
            ergo_policy_cli::usage(&ergo_policy_cli::Terminal::read())
        );
        return ExitCode::from(2);
    }
    let environment = ergo_policy_cli::Environment::read();
    let terminal = ergo_policy_cli::Terminal::read();
    if let Some(options) = ergo_policy_cli::watching(&arguments) {
        let files = ergo_policy_cli::watch::files(&options, &environment);
        let mut wait = ergo_policy_cli::watch::until_changed(&files);
        let result = ergo_policy_cli::watch_with(
            options,
            &environment,
            &terminal,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
            &mut wait,
        );
        return ExitCode::from(if result.is_ok() { 0 } else { 2 });
    }
    let (text, code) = match ergo_policy_cli::run_with(&arguments, &environment, &terminal) {
        Ok(ergo_policy_cli::Outcome::Print(text)) => (text, 0),
        Ok(ergo_policy_cli::Outcome::PrintAndFail(text, code)) => (text, code),
        Err(failure) => {
            eprint!("{}", ergo_policy_cli::error_line(failure.message()));
            return ExitCode::from(failure.code() as u8);
        }
    };
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::from(code),
        Err(_) => ExitCode::from(2),
    }
}
