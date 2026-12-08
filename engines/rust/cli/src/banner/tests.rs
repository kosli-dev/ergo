use super::*;

fn terminal(stdout: bool, locale: &str, truecolor: bool) -> Terminal {
    Terminal {
        stdout,
        locale: Some(locale.to_string()),
        truecolor,
        ..Terminal::default()
    }
}

const TRUE_MARK: &str = "\x1b[38;2;247;247;240m[\x1b[0m\x1b[38;2;9;15;25;48;2;222;254;109m∴\x1b[0m\x1b[38;2;247;247;240m]\x1b[0m";
const PALETTE_MARK: &str =
    "\x1b[38;5;15m[\x1b[0m\x1b[38;5;0;48;5;191m∴\x1b[0m\x1b[38;5;15m]\x1b[0m";

#[test]
fn with_true_colour_the_mark_has_the_brand_colours_in_24_bits() {
    assert_eq!(mark(Depth::TrueColor).as_deref(), Some(TRUE_MARK));
}

#[test]
fn with_256_colours_the_mark_has_white_brackets_and_black_dots_on_the_nearest_lime() {
    assert_eq!(mark(Depth::Palette).as_deref(), Some(PALETTE_MARK));
}

#[test]
fn the_lime_of_the_256_colours_is_the_nearest_one_to_the_brand_lime() {
    let levels = [0u32, 95, 135, 175, 215, 255];
    let distance = |(r, g, b): (u32, u32, u32)| {
        let (lr, lg, lb) = (222i64, 254i64, 109i64);
        (i64::from(r) - lr).pow(2) + (i64::from(g) - lg).pow(2) + (i64::from(b) - lb).pow(2)
    };
    let cube = (16..232u32).map(|n| {
        let n = n - 16;
        let level = |at: u32| levels[at as usize];
        (
            n + 16,
            distance((level(n / 36), level(n / 6 % 6), level(n % 6))),
        )
    });
    let greys = (232..256u32).map(|n| {
        let grey = 8 + 10 * (n - 232);
        (n, distance((grey, grey, grey)))
    });
    let nearest = cube.chain(greys).min_by_key(|(_, d)| *d).unwrap().0;
    assert_eq!(nearest, 191);
}

#[test]
fn without_colour_there_is_no_mark() {
    assert_eq!(mark(Depth::Plain), None);
    assert_eq!(version_line("0.8.0", None, Depth::Plain), "ergo 0.8.0\n");
}

#[test]
fn the_version_line_puts_the_mark_before_ergo_and_keeps_the_rest() {
    assert_eq!(
        version_line("0.8.0", Some("abc"), Depth::TrueColor),
        format!("{TRUE_MARK} ergo 0.8.0 (commit abc)\n")
    );
    assert_eq!(
        version_line("0.8.0", None, Depth::Palette),
        format!("{PALETTE_MARK} ergo 0.8.0\n")
    );
}

#[test]
fn the_help_puts_the_mark_in_place_of_the_therefore_sign_of_its_first_line_only() {
    let usage = "∴ ergo: what follows\n\n(✓ ✗ – ∴) are written\n";
    assert_eq!(
        help(usage, Depth::TrueColor),
        format!("{TRUE_MARK} ergo: what follows\n\n(✓ ✗ – ∴) are written\n")
    );
    assert_eq!(help(usage, Depth::Plain), usage);
}

#[test]
fn a_terminal_with_true_colour_gets_24_bits_and_any_other_gets_256_colours() {
    assert_eq!(
        depth(Color::Auto, &terminal(true, "en_US.UTF-8", true)),
        Depth::TrueColor
    );
    assert_eq!(
        depth(Color::Auto, &terminal(true, "en_US.UTF-8", false)),
        Depth::Palette
    );
}

#[test]
fn colour_never_no_color_a_pipe_and_a_locale_without_the_sign_all_give_the_plain_banner() {
    let utf8 = terminal(true, "en_US.UTF-8", true);
    assert_eq!(depth(Color::Never, &utf8), Depth::Plain);
    let quiet = Terminal {
        no_color: true,
        ..utf8
    };
    assert_eq!(depth(Color::Auto, &quiet), Depth::Plain);
    assert_eq!(
        depth(Color::Auto, &terminal(false, "en_US.UTF-8", true)),
        Depth::Plain
    );
    assert_eq!(
        depth(Color::Always, &terminal(true, "C", true)),
        Depth::Plain
    );
    assert_eq!(
        depth(Color::Always, &terminal(false, "en_US.UTF-8", false)),
        Depth::Palette
    );
}
