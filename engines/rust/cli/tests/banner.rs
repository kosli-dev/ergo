use ergo_policy_cli::banner::{Depth, mark};
use ergo_policy_cli::{Environment, Outcome, Terminal, run_with};

fn printed(arguments: &[&str], terminal: &Terminal) -> String {
    let arguments: Vec<String> = arguments.iter().map(|one| one.to_string()).collect();
    match run_with(&arguments, &Environment::default(), terminal) {
        Ok(Outcome::Print(text)) => text,
        other => panic!("{other:?}"),
    }
}

fn on_a_terminal(truecolor: bool) -> Terminal {
    Terminal {
        stdout: true,
        locale: Some("en_US.UTF-8".to_string()),
        truecolor,
        ..Terminal::default()
    }
}

fn version() -> String {
    format!("ergo {}", env!("CARGO_PKG_VERSION"))
}

#[test]
fn version_on_a_terminal_starts_with_the_mark_and_has_the_text_it_had_after_it() {
    let text = printed(&["--version"], &on_a_terminal(true));
    let mark = mark(Depth::TrueColor).unwrap();
    assert!(
        text.starts_with(&format!("{mark} {}", version())),
        "{text:?}"
    );
    let plain = printed(&["--version"], &Terminal::default());
    assert!(
        text.ends_with(plain.strip_prefix("ergo ").unwrap()),
        "{text:?}"
    );
}

#[test]
fn version_on_a_terminal_without_true_colour_uses_the_256_colours() {
    let text = printed(&["--version"], &on_a_terminal(false));
    assert!(text.starts_with(&mark(Depth::Palette).unwrap()), "{text:?}");
}

#[test]
fn help_on_a_terminal_has_the_mark_in_place_of_the_therefore_sign_of_its_first_line() {
    let text = printed(&["--help"], &on_a_terminal(true));
    let mark = mark(Depth::TrueColor).unwrap();
    assert!(
        text.starts_with(&format!("{mark} ergo: what follows from the evidence\n")),
        "{text:?}"
    );
    assert!(text.contains("(✓ ✗ – ∴) are written"), "{text:?}");
}

#[test]
fn colour_never_and_no_color_and_a_pipe_leave_the_banner_plain() {
    let plain = printed(&["--version"], &Terminal::default());
    assert!(plain.starts_with(&version()), "{plain:?}");
    assert_eq!(
        printed(&["--version", "--color", "never"], &on_a_terminal(true)),
        plain
    );
    assert_eq!(
        printed(&["--version", "--color=never"], &on_a_terminal(true)),
        plain
    );
    let quiet = Terminal {
        no_color: true,
        ..on_a_terminal(true)
    };
    assert_eq!(printed(&["--version"], &quiet), plain);
    assert!(printed(&["--help"], &quiet).starts_with("∴ ergo: what follows from the evidence\n"));
}

#[test]
fn colour_always_gives_the_mark_on_a_pipe_but_not_in_a_locale_without_the_sign() {
    let piped = Terminal {
        locale: Some("en_US.UTF-8".to_string()),
        ..Terminal::default()
    };
    let text = printed(&["--version", "--color", "always"], &piped);
    assert!(text.starts_with(&mark(Depth::Palette).unwrap()), "{text:?}");
    let ascii = Terminal {
        locale: Some("C".to_string()),
        ..Terminal::default()
    };
    let text = printed(&["--version", "--color", "always"], &ascii);
    assert!(text.starts_with(&version()), "{text:?}");
}
