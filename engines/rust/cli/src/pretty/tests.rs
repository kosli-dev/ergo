use super::*;

#[test]
fn colour_is_on_for_a_terminal_unless_no_color_is_set_and_the_flag_overrides_both() {
    let cases = [
        (Color::Auto, true, false, true),
        (Color::Auto, false, false, false),
        (Color::Auto, true, true, false),
        (Color::Always, false, false, true),
        (Color::Always, false, true, true),
        (Color::Never, true, false, false),
    ];
    for (choice, terminal, no_color, want) in cases {
        assert_eq!(
            color_on(choice, terminal, no_color),
            want,
            "{choice:?} {terminal} {no_color}"
        );
    }
}

#[test]
fn glyphs_need_a_utf8_locale() {
    let cases = [
        (Some("en_US.UTF-8"), true),
        (Some("en_US.utf8"), true),
        (Some("C.UTF-8"), true),
        (Some("C"), false),
        (Some("POSIX"), false),
        (Some(""), false),
        (None, false),
    ];
    for (locale, want) in cases {
        assert_eq!(utf8(locale), want, "{locale:?}");
    }
}

#[test]
fn the_first_locale_variable_that_is_set_decides() {
    let get = |set: &'static [(&'static str, &'static str)]| {
        move |name: &str| {
            set.iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.to_string())
        }
    };
    let said = |set| locale(get(set));
    assert_eq!(
        said(&[("LC_ALL", "C"), ("LANG", "en_US.UTF-8")]),
        Some("C".to_string())
    );
    assert_eq!(
        said(&[("LC_ALL", ""), ("LC_CTYPE", "en_US.UTF-8"), ("LANG", "C")]),
        Some("en_US.UTF-8".to_string())
    );
    assert_eq!(
        said(&[("LANG", "de_DE.UTF-8")]),
        Some("de_DE.UTF-8".to_string())
    );
    assert_eq!(said(&[]), None);
}
