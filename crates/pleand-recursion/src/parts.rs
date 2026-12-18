use pleand_names::Meaning;
use pleand_syntax::{Expr, ExprKind, Pattern, PatternKind};

use crate::checker::Checker;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Stands {
    pub(crate) parameter: usize,
    pub(crate) for_a_part: bool,
}

impl Stands {
    pub(crate) fn part(self) -> Self {
        Self {
            parameter: self.parameter,
            for_a_part: true,
        }
    }
}

pub(crate) fn parameter_of_the_values(
    function_over_a_list: &str,
    arguments: &[Expr],
) -> Option<usize> {
    let place = match function_over_a_list {
        "map" | "filter" | "flat_map" => 0,
        "fold" => 1,
        _ => return None,
    };
    let ExprKind::Closure { parameters, .. } = &arguments.get(place)?.kind else {
        return None;
    };
    Some(parameters.get(place)?.span.start)
}

impl Checker {
    pub(crate) fn stands_for(&self, value: &Expr) -> Option<Stands> {
        match &value.kind {
            ExprKind::Path(path) => match self.meaning(path.span.start)? {
                Meaning::Parameter { at }
                | Meaning::Line { at }
                | Meaning::NameOfAPattern { at } => self.stands.get(at).copied(),
                Meaning::BuiltIn(_)
                | Meaning::Item { .. }
                | Meaning::TypeOfAProvider { .. }
                | Meaning::Variant { .. } => None,
            },
            ExprKind::Field { value, .. } => self.stands_for(value).map(Stands::part),
            ExprKind::Int(_)
            | ExprKind::Decimal(_)
            | ExprKind::Bool(_)
            | ExprKind::Text(_)
            | ExprKind::Record(_)
            | ExprKind::List(_)
            | ExprKind::Tuple(_)
            | ExprKind::Call { .. }
            | ExprKind::Method { .. }
            | ExprKind::Unary { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Closure { .. }
            | ExprKind::If(_)
            | ExprKind::Match(_)
            | ExprKind::Block(_) => None,
        }
    }

    pub(crate) fn pattern_over(&mut self, pattern: &Pattern, value: &Expr) {
        if let (PatternKind::Tuple(patterns), ExprKind::Tuple(values)) =
            (&pattern.kind, &value.kind)
        {
            for (pattern, value) in patterns.iter().zip(values) {
                self.pattern_over(pattern, value);
            }
        } else if let Some(stands) = self.stands_for(value) {
            self.pattern(pattern, stands);
        }
    }

    fn pattern(&mut self, pattern: &Pattern, stands: Stands) {
        match &pattern.kind {
            PatternKind::Name(_) => {
                self.stands.insert(pattern.span.start, stands);
            }
            PatternKind::Variant { patterns, .. } | PatternKind::Tuple(patterns) => {
                self.patterns(patterns, stands.part());
            }
            PatternKind::List { patterns, rest } => {
                self.patterns(patterns, stands.part());
                if let Some(rest) = rest {
                    let rest_stands = if patterns.is_empty() {
                        stands
                    } else {
                        stands.part()
                    };
                    self.stands.insert(rest.span.start, rest_stands);
                }
            }
            PatternKind::Any
            | PatternKind::Int(_)
            | PatternKind::Text(_)
            | PatternKind::Bool(_) => {}
        }
    }

    fn patterns(&mut self, patterns: &[Pattern], stands: Stands) {
        for pattern in patterns {
            self.pattern(pattern, stands);
        }
    }
}
