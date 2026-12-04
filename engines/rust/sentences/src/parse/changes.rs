use super::*;

pub(crate) const SOME_IN_WHEN: &str = "in a when line, write one of instead of some";
pub(crate) const WHOSE_IN_WHEN: &str =
    "a when line takes no whose: to change only some items, write another input";
pub(crate) const THAT_IN_WHEN: &str =
    "a when line takes no that: to change only some items, write another input";
pub(crate) const DISTINCT_IN_WHEN: &str = "a when line takes no distinct";
pub(crate) const SORTED_IN_WHEN: &str = "a when line takes no sorted by";
pub(crate) const IF_ANY_IN_WHEN: &str = "a when line takes no if any";
pub(crate) const GETS_CHOICES: &str =
    "gets takes no every or one of: to add to lists inside lists, put them on the for line";
pub(crate) const REVERSE_CHOICES: &str = "goes in reverse order takes no every or one of: to reverse lists inside lists, put them on the for line";
pub(crate) const APPEARS_CHOICES: &str = "appears as takes no every or one of: to add a field to objects inside lists, put them on the for line";

pub(crate) const SOME_IN_FOR: &str = "in an example's for line, write one of instead of some";
pub(crate) const WHOSE_IN_FOR: &str =
    "an example's for line takes no whose: to change only some items, write another input";
pub(crate) const THAT_IN_FOR: &str =
    "an example's for line takes no that: to change only some items, write another input";
pub(crate) const DISTINCT_IN_FOR: &str = "an example's for line takes no distinct";
pub(crate) const SORTED_IN_FOR: &str = "an example's for line takes no sorted by";
pub(crate) const IF_ANY_IN_FOR: &str = "an example's for line takes no if any";
pub(crate) const EXAMPLE_ITEM_START: &str =
    r#"an item starts with "every", "one of" or a position, like "last of""#;

pub(crate) type Words = Vec<&'static str>;

fn takes_no_choices(line: &WhenLine) -> Option<&'static str> {
    match line {
        WhenLine::Gets { .. } => Some(GETS_CHOICES),
        WhenLine::GoesInReverseOrder { .. } => Some(REVERSE_CHOICES),
        WhenLine::AppearsAs { .. } => Some(APPEARS_CHOICES),
        WhenLine::Becomes { .. } | WhenLine::GoesMissing { .. } => None,
    }
}

fn refused_whose(whose: &Chain<Condition>, that: &'static str, word: &'static str) -> Words {
    match chain_items(whose).first() {
        Some(first) if first.that => vec![that],
        Some(_) => vec![word],
        None => Vec::new(),
    }
}

impl Parser {
    pub(crate) fn choices(&self, i: usize) -> Option<(Choices, usize)> {
        if let Some(j) = self.lead(i, "every") {
            return Some((Choices::Every, j));
        }
        self.lead(i, "one of").map(|j| (Choices::OneOf, j))
    }

    fn when_value(&self, i: usize) -> Reads<WhenValue> {
        let mut out: Reads<WhenValue> = self
            .value(i)
            .into_iter()
            .map(|(value, j)| (WhenValue::Value(value), j))
            .collect();
        out.extend(
            self.path(i, Side::Right)
                .into_iter()
                .map(|(path, j)| (WhenValue::Path(path), j)),
        );
        if let Some(j) = self.lead(i, "the value") {
            match self.bare_key(j) {
                Some((name, end)) => out.push((WhenValue::Named(name), end)),
                None => self.expect(j, "a name"),
            }
        }
        out
    }

    fn change(
        &self,
        i: usize,
        choices: Option<Choices>,
        member: bool,
        path: &Path,
    ) -> Reads<WhenLine> {
        let mut out = Vec::new();
        let Some(k) = self.ws(i) else {
            return out;
        };
        if let Some(j) = self.lead(k, "becomes") {
            for (value, end) in self.when_value(j) {
                let line = WhenLine::Becomes {
                    choices,
                    member,
                    path: path.clone(),
                    value,
                };
                out.push((line, end));
            }
        }
        if let Some(end) = self.words(k, "goes missing") {
            let line = WhenLine::GoesMissing {
                choices,
                member,
                path: path.clone(),
            };
            out.push((line, end));
        }
        if let Some(j) = self.lead(k, "gets") {
            for (value, end) in self.when_value(j) {
                let line = WhenLine::Gets {
                    path: path.clone(),
                    value,
                };
                out.push((line, end));
            }
        }
        if let Some(end) = self.words(k, "goes in reverse order") {
            let line = WhenLine::GoesInReverseOrder { path: path.clone() };
            out.push((line, end));
        }
        if let Some(j) = self.lead(k, "appears as") {
            for (value, end) in self.when_value(j) {
                let line = WhenLine::AppearsAs {
                    path: path.clone(),
                    value,
                };
                out.push((line, end));
            }
        }
        out
    }

    pub(crate) fn read_when(&self) -> Option<WhenLine> {
        let mut reads = Vec::new();
        if let Some((choices, k)) = self.choices(0) {
            let mut starts = Vec::new();
            if let Some(m) = self.lead(k, "member of") {
                starts.push((true, m));
            }
            starts.push((false, k));
            for (member, at) in starts {
                for (path, end) in self.path(at, Side::Left) {
                    reads.extend(
                        self.change(end, Some(choices), member, &path)
                            .into_iter()
                            .filter(|(line, _)| takes_no_choices(line).is_none()),
                    );
                }
            }
        }
        for (path, end) in self.path(0, Side::Left) {
            reads.extend(self.change(end, None, false, &path));
        }
        self.whole(reads)
    }

    pub(crate) fn read_when_loosely(&self) -> Option<(WhenLine, Words)> {
        let mut heads: Vec<(Option<Choices>, Words, usize)> = Vec::new();
        if let Some((choices, k)) = self.choices(0) {
            heads.push((Some(choices), Vec::new(), k));
        }
        if let Some(k) = self.lead(0, "some") {
            heads.push((Some(Choices::OneOf), vec![SOME_IN_WHEN], k));
        }
        heads.push((None, Vec::new(), 0));
        let mut reads = Vec::new();
        for (choices, words, k) in heads {
            for (((distinct, member), path), m) in self.member_path(k) {
                for (whose, w) in self.whose_opt(m) {
                    for (sorted_by, s) in self.sorted_opt(w) {
                        for (if_any, n) in self.if_any_opt(s) {
                            for (line, end) in self.change(n, choices, member, &path) {
                                let mut refused = words.clone();
                                if let (Some(_), Some(message)) = (choices, takes_no_choices(&line))
                                {
                                    if path.position.is_some() {
                                        refused.push(crate::rules::WHEN_POSITION);
                                    }
                                    refused.push(message);
                                }
                                if distinct {
                                    refused.push(DISTINCT_IN_WHEN);
                                }
                                refused.extend(refused_whose(&whose, THAT_IN_WHEN, WHOSE_IN_WHEN));
                                if sorted_by.is_some() {
                                    refused.push(SORTED_IN_WHEN);
                                }
                                if if_any {
                                    refused.push(IF_ANY_IN_WHEN);
                                }
                                reads.push(((line, refused), end));
                            }
                        }
                    }
                }
            }
        }
        self.whole(reads)
    }

    fn strict_example_item(&self, i: usize) -> Reads<(ExampleForItem, Words)> {
        let mut out = Vec::new();
        if let Some((choices, k)) = self.choices(i) {
            let mut starts = Vec::new();
            if let Some(m) = self.lead(k, "member of") {
                starts.push((true, m));
            }
            starts.push((false, k));
            for (member, at) in starts {
                for (path, m) in self.path(at, Side::Left) {
                    if let Some((alias, end)) = self.alias_after(m) {
                        let item = ExampleForItem::Walk {
                            choices,
                            member,
                            path,
                            alias,
                        };
                        out.push(((item, Vec::new()), end));
                    }
                }
            }
        }
        for (position, k) in self.after_position(i) {
            for (path, m) in self.plain_path(k, Side::Left) {
                if let Some((alias, end)) = self.alias_after(m) {
                    let item = ExampleForItem::Pick {
                        position: position.clone(),
                        path,
                        alias,
                    };
                    out.push(((item, Vec::new()), end));
                }
            }
        }
        out
    }

    fn loose_example_item(&self, i: usize) -> Reads<(ExampleForItem, Words)> {
        let mut heads: Vec<(Option<Choices>, Words, usize)> = Vec::new();
        if let Some((choices, k)) = self.choices(i) {
            heads.push((Some(choices), Vec::new(), k));
        }
        if let Some(k) = self.lead(i, "some") {
            heads.push((Some(Choices::OneOf), vec![SOME_IN_FOR], k));
        }
        heads.push((None, Vec::new(), i));
        let mut out = Vec::new();
        for (choices, words, k) in heads {
            for (((distinct, member), path), m) in self.member_path(k) {
                for (whose, w) in self.whose_opt(m) {
                    for (sorted_by, s) in self.sorted_opt(w) {
                        for (if_any, n) in self.if_any_opt(s) {
                            let Some((alias, end)) = self.alias_after(n) else {
                                continue;
                            };
                            let mut refused = words.clone();
                            if distinct {
                                refused.push(DISTINCT_IN_FOR);
                            }
                            refused.extend(refused_whose(&whose, THAT_IN_FOR, WHOSE_IN_FOR));
                            if sorted_by.is_some() {
                                refused.push(SORTED_IN_FOR);
                            }
                            if if_any {
                                refused.push(IF_ANY_IN_FOR);
                            }
                            let item = match choices {
                                Some(choices) => ExampleForItem::Walk {
                                    choices,
                                    member,
                                    path: path.clone(),
                                    alias,
                                },
                                None => {
                                    let mut bare = path.clone();
                                    let position = bare.position.take().unwrap_or_else(|| {
                                        refused.push(EXAMPLE_ITEM_START);
                                        Position::First
                                    });
                                    ExampleForItem::Pick {
                                        position,
                                        path: bare,
                                        alias,
                                    }
                                }
                            };
                            out.push(((item, refused), end));
                        }
                    }
                }
            }
        }
        out
    }

    pub(crate) fn read_example_for(&self, most: usize) -> Option<(ExampleForLine, Words)> {
        let reads = chain_reads(
            0,
            most,
            |at| {
                heads_at(&self.example_item_memo, at, || {
                    if self.lenient {
                        self.loose_example_item(at)
                    } else {
                        self.strict_example_item(at)
                    }
                })
            },
            |end| self.lit(end, ",").and_then(|m| self.ws(m)),
        );
        self.whole(reads).map(|chain| {
            let mut items = Vec::new();
            let mut refused = Vec::new();
            for (item, words) in chain_items(&chain) {
                items.push(item);
                refused.extend(words);
            }
            (ExampleForLine { items }, refused)
        })
    }

    pub(crate) fn lone_when_path(&self) -> Option<Path> {
        let mut starts = vec![0];
        for word in ["every", "one of", "some"] {
            if let Some(j) = self.lead(0, word) {
                starts.push(j);
            }
        }
        starts
            .into_iter()
            .find_map(|i| self.whole(self.path(i, Side::Left)))
    }
}
