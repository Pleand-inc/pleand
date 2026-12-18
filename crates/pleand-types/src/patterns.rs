use pleand_names::{BuiltIn, BuiltInVariant, Meaning};
use pleand_syntax::{Match, Pattern, PatternKind};

use crate::cases::{Cases, Constructor, Enumeration, ANY};
use crate::checker::Checker;
use crate::declared::{joined, Body};
use crate::fault::Problem;
use crate::solve::Clash;
use crate::types::{Shape, Ty, BOOL, INT, ON_DRIFT, TEXT, UNKNOWN};

const VARIANTS_OF_AN_OPTION: [(&str, usize); 2] = [("Some", 1), ("None", 0)];
const VARIANTS_OF_ON_DRIFT: [(&str, usize); 3] = [("Fail", 0), ("Revert", 0), ("Ignore", 0)];

fn owned(variants: &[(&str, usize)]) -> Vec<(String, usize)> {
    variants
        .iter()
        .map(|(name, parts)| ((*name).to_owned(), *parts))
        .collect()
}

impl Checker {
    pub(crate) fn variant(&mut self, meaning: &Meaning) -> Option<(Ty, Vec<Ty>)> {
        let Meaning::Variant {
            file,
            enumeration,
            name,
        } = meaning
        else {
            return None;
        };
        let place = self.declared_type(file, enumeration)?;
        let Body::Enum(variants) = &self.declared.get(place)?.body else {
            return None;
        };
        let (_, parts) = variants.iter().find(|(variant, _)| variant == name)?;
        let parts = parts.clone();
        Some((self.types.of(Shape::Declared(place)), parts))
    }

    pub(crate) fn match_of(&mut self, choice: &Match, taken: Option<Ty>) -> Ty {
        let ty = self.expression(&choice.value, None);
        let mut has_a_fault = false;
        for case in &choice.cases {
            has_a_fault |= !self.pattern(&case.pattern, ty);
        }
        let resolved = self.types.resolved(ty);
        if !has_a_fault && !self.types.is_unknown(resolved) {
            self.cases(choice);
        }
        let side = taken.unwrap_or_else(|| self.types.open());
        let mut differs = false;
        for case in &choice.cases {
            differs |= self.expression(&case.value, Some(side)) == UNKNOWN;
        }
        if differs {
            UNKNOWN
        } else {
            side
        }
    }

    fn pattern(&mut self, pattern: &Pattern, ty: Ty) -> bool {
        match &pattern.kind {
            PatternKind::Any => true,
            PatternKind::Name(_) => {
                self.locals.insert(pattern.span.start, ty);
                true
            }
            PatternKind::Int(_) => self.pattern_of(pattern, [ty, INT]),
            PatternKind::Text(_) => self.pattern_of(pattern, [ty, TEXT]),
            PatternKind::Bool(_) => self.pattern_of(pattern, [ty, BOOL]),
            PatternKind::Variant { .. } => self.pattern_of_a_variant(pattern, ty),
            PatternKind::Tuple(patterns) => {
                let parts: Vec<Ty> = patterns.iter().map(|_| self.types.open()).collect();
                let tuple = self.types.of(Shape::Tuple(parts.clone()));
                let fits = self.pattern_of(pattern, [ty, tuple]);
                self.patterns(patterns, &parts) && fits
            }
            PatternKind::List { patterns, rest } => {
                let part = self.types.open();
                let list = self.types.list(part);
                let fits = self.pattern_of(pattern, [ty, list]);
                if let Some(rest) = rest {
                    self.locals.insert(rest.span.start, list);
                }
                self.patterns(patterns, &vec![part; patterns.len()]) && fits
            }
        }
    }

    fn patterns(&mut self, patterns: &[Pattern], types: &[Ty]) -> bool {
        let mut fits = true;
        for (place, pattern) in patterns.iter().enumerate() {
            let ty = types.get(place).copied().unwrap_or(UNKNOWN);
            fits &= self.pattern(pattern, ty);
        }
        fits
    }

    fn pattern_of(&mut self, pattern: &Pattern, types: [Ty; 2]) -> bool {
        let [value, of_the_pattern] = types;
        if self.types.head(value) == UNKNOWN {
            self.types.close(of_the_pattern);
            return false;
        }
        let Err(clash) = self.types.make_one(value, of_the_pattern) else {
            return true;
        };
        let problem = match clash {
            Clash::HoldsItself => Problem::HoldsItself,
            Clash::Types => {
                let [value, pattern] = self.written(types);
                Problem::PatternMisfit { value, pattern }
            }
        };
        for ty in types {
            self.types.close(ty);
        }
        self.fault(problem, pattern.span);
        false
    }

    fn pattern_of_a_variant(&mut self, pattern: &Pattern, ty: Ty) -> bool {
        let PatternKind::Variant { path, patterns } = &pattern.kind else {
            return false;
        };
        let meaning = self.meaning(path.span.start);
        let Some((enumeration, parts)) = meaning.and_then(|meaning| self.parts_of(&meaning)) else {
            self.patterns(patterns, &[]);
            return false;
        };
        let fits = self.pattern_of(pattern, [ty, enumeration]);
        if fits && parts.len() != patterns.len() {
            let problem = Problem::CountOfPatterns {
                variant: joined(path),
                holds: parts.len(),
                given: patterns.len(),
            };
            self.fault(problem, pattern.span);
            self.patterns(patterns, &[]);
            return false;
        }
        if !fits {
            self.patterns(patterns, &[]);
            return false;
        }
        self.patterns(patterns, &parts)
    }

    fn parts_of(&mut self, meaning: &Meaning) -> Option<(Ty, Vec<Ty>)> {
        match meaning {
            Meaning::BuiltIn(BuiltIn::Variant(BuiltInVariant::Some)) => {
                let part = self.types.open();
                Some((self.types.option(part), vec![part]))
            }
            Meaning::BuiltIn(BuiltIn::Variant(BuiltInVariant::None)) => {
                let part = self.types.open();
                Some((self.types.option(part), Vec::new()))
            }
            Meaning::BuiltIn(BuiltIn::Variant(
                BuiltInVariant::Fail | BuiltInVariant::Revert | BuiltInVariant::Ignore,
            )) => Some((ON_DRIFT, Vec::new())),
            Meaning::Variant { .. } => self.variant(meaning),
            Meaning::BuiltIn(BuiltIn::Type(_) | BuiltIn::Function(_))
            | Meaning::Item { .. }
            | Meaning::TypeOfAProvider { .. }
            | Meaning::Parameter { .. }
            | Meaning::Line { .. }
            | Meaning::NameOfAPattern { .. } => None,
        }
    }

    fn cases(&mut self, choice: &Match) {
        let mut cases = Cases::new();
        for case in &choice.cases {
            let node = self.node(&mut cases, &case.pattern);
            cases.add(node);
        }
        let Some(outcome) = cases.outcome() else {
            self.fault(Problem::TooManyCases, choice.value.span);
            return;
        };
        if let Some(missing) = outcome.missing {
            self.fault(Problem::Missing(missing), choice.value.span);
        }
        for (case, is_reached) in choice.cases.iter().zip(outcome.reached) {
            if !is_reached {
                self.fault(Problem::NotReached, case.pattern.span);
            }
        }
    }

    fn node(&self, cases: &mut Cases, pattern: &Pattern) -> usize {
        let constructor = match &pattern.kind {
            PatternKind::Any | PatternKind::Name(_) => return ANY,
            PatternKind::Int(number) => Constructor::Int(*number),
            PatternKind::Text(text) => Constructor::Text(text.clone()),
            PatternKind::Bool(is_true) => Constructor::Bool(*is_true),
            PatternKind::Tuple(_) => Constructor::Tuple,
            PatternKind::List { patterns, rest } => {
                let parts = self.nodes(cases, patterns);
                return cases.list(parts, rest.is_some());
            }
            PatternKind::Variant { path, .. } => {
                match self.variant_of_a_pattern(cases, path.span.start) {
                    Some(constructor) => constructor,
                    None => return ANY,
                }
            }
        };
        let parts = match &pattern.kind {
            PatternKind::Tuple(patterns) | PatternKind::Variant { patterns, .. } => {
                self.nodes(cases, patterns)
            }
            PatternKind::Any
            | PatternKind::Name(_)
            | PatternKind::Int(_)
            | PatternKind::Text(_)
            | PatternKind::Bool(_)
            | PatternKind::List { .. } => Vec::new(),
        };
        cases.of(constructor, parts)
    }

    fn nodes(&self, cases: &mut Cases, patterns: &[Pattern]) -> Vec<usize> {
        patterns
            .iter()
            .map(|pattern| self.node(cases, pattern))
            .collect()
    }

    fn variant_of_a_pattern(&self, cases: &mut Cases, at: usize) -> Option<Constructor> {
        let (enumeration, name) = match self.meaning(at)? {
            Meaning::BuiltIn(BuiltIn::Variant(variant)) => match variant {
                BuiltInVariant::Some | BuiltInVariant::None => {
                    (Enumeration::Option, variant.name().to_owned())
                }
                BuiltInVariant::Fail | BuiltInVariant::Revert | BuiltInVariant::Ignore => {
                    (Enumeration::OnDrift, variant.name().to_owned())
                }
            },
            Meaning::Variant {
                file,
                enumeration,
                name,
            } => (
                Enumeration::Declared(self.declared_type(&file, &enumeration)?),
                name,
            ),
            Meaning::BuiltIn(BuiltIn::Type(_) | BuiltIn::Function(_))
            | Meaning::Item { .. }
            | Meaning::TypeOfAProvider { .. }
            | Meaning::Parameter { .. }
            | Meaning::Line { .. }
            | Meaning::NameOfAPattern { .. } => return None,
        };
        cases.learn(enumeration, || self.variants_of(enumeration));
        cases.variant(enumeration, &name)
    }

    fn variants_of(&self, enumeration: Enumeration) -> Vec<(String, usize)> {
        match enumeration {
            Enumeration::Option => owned(&VARIANTS_OF_AN_OPTION),
            Enumeration::OnDrift => owned(&VARIANTS_OF_ON_DRIFT),
            Enumeration::Declared(place) => {
                match self.declared.get(place).map(|declared| &declared.body) {
                    Some(Body::Enum(variants)) => variants
                        .iter()
                        .map(|(name, parts)| (name.clone(), parts.len()))
                        .collect(),
                    Some(Body::Struct(_) | Body::Provided { .. }) | None => Vec::new(),
                }
            }
        }
    }
}
