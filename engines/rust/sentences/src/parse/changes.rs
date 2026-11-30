use super::*;

pub(crate) const SOME_IN_WHEN: &str = "in a when line, write one of instead of some";
pub(crate) const WHOSE_IN_WHEN: &str =
    "a when line takes no whose: to change only some items, write another input";
pub(crate) const THAT_IN_WHEN: &str =
    "a when line takes no that: to change only some items, write another input";
pub(crate) const DISTINCT_IN_WHEN: &str = "a when line takes no distinct";
pub(crate) const IF_ANY_IN_WHEN: &str = "a when line takes no if any";
pub(crate) const GETS_CHOICES: &str =
    "gets takes no every or one of: to add to lists inside lists, put them on the for line";

pub(crate) type Words = Vec<&'static str>;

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
        out
    }

    fn change(&self, i: usize, choices: Option<Choices>, member: bool, path: &Path) -> Reads<WhenLine> {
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
                            .filter(|(line, _)| !matches!(line, WhenLine::Gets { .. })),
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
                    for (if_any, n) in self.if_any_opt(w) {
                        for (line, end) in self.change(n, choices, member, &path) {
                            let mut refused = words.clone();
                            if distinct {
                                refused.push(DISTINCT_IN_WHEN);
                            }
                            refused.extend(refused_whose(&whose, THAT_IN_WHEN, WHOSE_IN_WHEN));
                            if if_any {
                                refused.push(IF_ANY_IN_WHEN);
                            }
                            if choices.is_some() && matches!(line, WhenLine::Gets { .. }) {
                                refused.push(GETS_CHOICES);
                            }
                            reads.push(((line, refused), end));
                        }
                    }
                }
            }
        }
        self.whole(reads)
    }

    pub(crate) fn lone_when_path(&self) -> Option<Path> {
        let mut starts = vec![0];
        for word in ["every", "one of", "some"] {
            if let Some(j) = self.lead(0, word) {
                starts.push(j);
            }
        }
        starts.into_iter().find_map(|i| self.whole(self.path(i, Side::Left)))
    }
}
