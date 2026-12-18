#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    Any,
    Of {
        before: String,
        after: &'static str,
        parts: usize,
        parts_are_any: bool,
        has_more: bool,
    },
}

fn plain(before: String) -> Step {
    Step::Of {
        before,
        after: "",
        parts: 0,
        parts_are_any: false,
        has_more: false,
    }
}

impl Step {
    pub(crate) fn word(word: String) -> Self {
        plain(word)
    }

    pub(crate) fn tuple(parts: usize) -> Self {
        Self::Of {
            before: "(".to_owned(),
            after: ")",
            parts,
            parts_are_any: false,
            has_more: false,
        }
    }

    pub(crate) fn variant(name: String, parts: usize) -> Self {
        if parts == 0 {
            return plain(name);
        }
        Self::Of {
            before: format!("{name}("),
            after: ")",
            parts,
            parts_are_any: false,
            has_more: false,
        }
    }

    pub(crate) fn variant_of_any(name: String, parts: usize) -> Self {
        if parts == 0 {
            return plain(name);
        }
        Self::Of {
            before: format!("{name}("),
            after: ")",
            parts,
            parts_are_any: true,
            has_more: false,
        }
    }

    pub(crate) fn list(length: usize, is_longer_and_is_named: (bool, bool)) -> Self {
        let (is_longer, is_named) = is_longer_and_is_named;
        Self::Of {
            before: "[".to_owned(),
            after: "]",
            parts: length,
            parts_are_any: !is_named,
            has_more: is_longer,
        }
    }
}

pub(crate) fn text_of(steps_from_the_last: &mut Vec<Step>) -> String {
    let Some(Step::Of {
        before,
        after,
        parts,
        parts_are_any,
        has_more,
    }) = steps_from_the_last.pop()
    else {
        return "_".to_owned();
    };
    let mut written: Vec<String> = (0..parts)
        .map(|_| {
            if parts_are_any {
                "_".to_owned()
            } else {
                text_of(steps_from_the_last)
            }
        })
        .collect();
    if has_more {
        written.push("..".to_owned());
    }
    format!("{before}{}{after}", written.join(", "))
}
