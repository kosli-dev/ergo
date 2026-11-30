//! Experimental: what `--color` says, and how the locale and the terminal decide the colour and the glyphs.

/// What `--color` says.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Color {
    /// Colour when stdout is a terminal and `NO_COLOR` isn't set, the default.
    Auto,
    /// Always colour.
    Always,
    /// Never colour.
    Never,
}

/// Whether to write colour codes: `--color always` and `--color never` decide, and `auto` colours a terminal when `no_color` is false.
pub fn color_on(choice: Color, terminal: bool, no_color: bool) -> bool {
    match choice {
        Color::Always => true,
        Color::Never => false,
        Color::Auto => terminal && !no_color,
    }
}

/// The locale a program runs in: the first of `LC_ALL`, `LC_CTYPE` and `LANG` that `get` gives a non-empty value for.
pub fn locale(get: impl Fn(&str) -> Option<String>) -> Option<String> {
    ["LC_ALL", "LC_CTYPE", "LANG"]
        .into_iter()
        .find_map(|name| get(name).filter(|value| !value.is_empty()))
}

/// Whether `locale` names UTF-8, so glyphs can be written.
pub fn utf8(locale: Option<&str>) -> bool {
    locale.is_some_and(|locale| {
        let locale = locale.to_ascii_lowercase();
        locale.contains("utf-8") || locale.contains("utf8")
    })
}

#[cfg(test)]
mod tests;
