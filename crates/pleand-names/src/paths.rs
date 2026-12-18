use pleand_syntax::{Name, Path};

use crate::built_in::{BuiltIn, BuiltInType};
use crate::checker::{Checker, Reach, TopKind};
use crate::fault::Problem;
use crate::meaning::Meaning;
use crate::project::{is_lower, Variants};
use crate::top::joined;

enum Form {
    Value,
    Type,
    Variant,
    VariantOfAModule,
    Other,
}

fn form_of(names: &[Name]) -> Form {
    let modules = names.iter().take_while(|name| is_lower(&name.text)).count();
    let upper = names.len() - modules;
    if names.iter().skip(modules).any(|name| is_lower(&name.text)) {
        return Form::Other;
    }
    match (modules, upper) {
        (0, 2) => Form::Variant,
        (2.., 0) => Form::Value,
        (1.., 1) => Form::Type,
        (1.., 2) => Form::VariantOfAModule,
        _ => Form::Other,
    }
}

fn is_variant(meaning: &Meaning) -> bool {
    matches!(meaning, Meaning::BuiltIn(BuiltIn::Variant(_)))
}

impl Checker {
    pub(crate) fn value_path(&mut self, path: &Path) {
        if let [name] = path.names.as_slice() {
            if is_lower(&name.text) {
                self.value_name(name);
            } else {
                self.variant_alone(name);
            }
            return;
        }
        let meaning = match form_of(&path.names) {
            Form::Value => self.module_item(&path.names),
            Form::Variant => self.enum_and_variant(&path.names),
            Form::VariantOfAModule => self.module_variant(&path.names),
            Form::Type => {
                self.fault(Problem::TypeInPlaceOfAValue(joined(&path.names)), path.span);
                None
            }
            Form::Other => self.other_form(path),
        };
        if let Some(meaning) = meaning {
            self.mean(path.span, meaning);
        }
    }

    pub(crate) fn type_path(&mut self, path: &Path) {
        if let [name] = path.names.as_slice() {
            self.type_name(name);
            return;
        }
        let meaning = match form_of(&path.names) {
            Form::Type => self.module_item(&path.names),
            Form::Value | Form::Variant | Form::VariantOfAModule => {
                self.fault(Problem::NoSuchType(joined(&path.names)), path.span);
                None
            }
            Form::Other => self.other_form(path),
        };
        if let Some(meaning) = meaning {
            self.mean(path.span, meaning);
        }
    }

    pub(crate) fn pattern_path(&mut self, path: &Path) {
        if let [name] = path.names.as_slice() {
            self.variant_alone(name);
            return;
        }
        let meaning = match form_of(&path.names) {
            Form::Variant => self.enum_and_variant(&path.names),
            Form::VariantOfAModule => self.module_variant(&path.names),
            Form::Value | Form::Type => {
                self.fault(Problem::NoVariantInAPattern(joined(&path.names)), path.span);
                None
            }
            Form::Other => self.other_form(path),
        };
        if let Some(meaning) = meaning {
            self.mean(path.span, meaning);
        }
    }

    fn other_form(&mut self, path: &Path) -> Option<Meaning> {
        self.fault(Problem::PathOfAnotherForm, path.span);
        None
    }

    fn module_item(&mut self, names: &[Name]) -> Option<Meaning> {
        let (name, module) = names.split_last()?;
        let found = self.module_of_a_path(module)?;
        self.item_of(&found, name)
    }

    fn module_variant(&mut self, names: &[Name]) -> Option<Meaning> {
        let (variant, rest) = names.split_last()?;
        let (enumeration, module) = rest.split_last()?;
        let found = self.module_of_a_path(module)?;
        let meaning = self.item_of(&found, enumeration)?;
        let variants = self.variants_or_fault(&meaning, enumeration)?;
        self.variant_in(variants, variant)
    }

    fn enum_and_variant(&mut self, names: &[Name]) -> Option<Meaning> {
        let [enumeration, variant] = names else {
            return None;
        };
        let meaning = match self.reach(&enumeration.text) {
            Reach::Found(meaning) => meaning,
            Reach::Silent => return None,
            Reach::Missing => {
                self.fault(
                    Problem::NoSuchEnum(enumeration.text.clone()),
                    enumeration.span,
                );
                return None;
            }
        };
        let variants = self.variants_or_fault(&meaning, enumeration)?;
        self.variant_in(variants, variant)
    }

    fn variants_or_fault(&mut self, meaning: &Meaning, enumeration: &Name) -> Option<Variants> {
        let variants = self.project.variants_of(meaning);
        if variants.is_none() {
            self.fault(
                Problem::NotAnEnum(enumeration.text.clone()),
                enumeration.span,
            );
        }
        variants
    }

    fn variant_in(&mut self, variants: Variants, variant: &Name) -> Option<Meaning> {
        let meaning = variants
            .variants
            .into_iter()
            .find(|(name, _)| *name == variant.text)
            .map(|(_, meaning)| meaning);
        if meaning.is_none() {
            self.fault(
                Problem::NoSuchVariant {
                    enumeration: variants.enumeration,
                    variant: variant.text.clone(),
                },
                variant.span,
            );
        }
        meaning
    }

    fn enums_in_reach(&self) -> Vec<Variants> {
        let built_in = [BuiltInType::Option, BuiltInType::OnDrift]
            .map(|ty| Meaning::BuiltIn(BuiltIn::Type(ty)));
        let top = self.top.iter().filter_map(|(name, top)| match &top.kind {
            TopKind::Own => Some(Meaning::Item {
                file: self.path.clone(),
                name: name.clone(),
            }),
            TopKind::Brought(meaning) => meaning.clone(),
        });
        built_in
            .into_iter()
            .chain(top)
            .filter_map(|meaning| self.project.variants_of(&meaning))
            .collect()
    }

    pub(crate) fn variant_alone(&mut self, name: &Name) {
        let mut having: Vec<(String, Meaning)> = self
            .enums_in_reach()
            .into_iter()
            .filter_map(|variants| {
                let enumeration = variants.enumeration;
                variants
                    .variants
                    .into_iter()
                    .find(|(variant, _)| *variant == name.text)
                    .map(|(_, meaning)| (enumeration, meaning))
            })
            .collect();
        having.sort_by(|one, other| one.0.cmp(&other.0));
        let problem = match having.as_slice() {
            [(_, meaning)] => {
                self.mean(name.span, meaning.clone());
                return;
            }
            [] => match self.reach(&name.text) {
                Reach::Silent => return,
                Reach::Found(_) => Problem::TypeInPlaceOfAVariant(name.text.clone()),
                Reach::Missing => Problem::NoEnumHasTheVariant(name.text.clone()),
            },
            [..] => Problem::VariantOfSeveralEnums {
                variant: name.text.clone(),
                enums: having
                    .into_iter()
                    .map(|(enumeration, _)| enumeration)
                    .collect(),
            },
        };
        self.fault(problem, name.span);
    }

    pub(crate) fn type_name(&mut self, name: &Name) {
        let reach = if is_lower(&name.text) {
            Reach::Missing
        } else {
            self.reach(&name.text)
        };
        match reach {
            Reach::Found(meaning) if !is_variant(&meaning) => self.mean(name.span, meaning),
            Reach::Silent => {}
            Reach::Found(_) | Reach::Missing => {
                self.fault(Problem::NoSuchType(name.text.clone()), name.span);
            }
        }
    }
}
