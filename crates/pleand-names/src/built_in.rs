#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltInType {
    Text,
    Int,
    Decimal,
    Bool,
    List,
    Option,
    Secret,
    Records,
    Later,
    OnDrift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltInVariant {
    Some,
    None,
    Fail,
    Revert,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltInFunction {
    Div,
    Rem,
    Round,
    Range,
    Secret,
    Postgres,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltIn {
    Type(BuiltInType),
    Variant(BuiltInVariant),
    Function(BuiltInFunction),
}

impl BuiltInType {
    const ALL: [Self; 10] = [
        Self::Text,
        Self::Int,
        Self::Decimal,
        Self::Bool,
        Self::List,
        Self::Option,
        Self::Secret,
        Self::Records,
        Self::Later,
        Self::OnDrift,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Int => "Int",
            Self::Decimal => "Decimal",
            Self::Bool => "Bool",
            Self::List => "List",
            Self::Option => "Option",
            Self::Secret => "Secret",
            Self::Records => "Records",
            Self::Later => "Later",
            Self::OnDrift => "OnDrift",
        }
    }

    pub(crate) fn variants(self) -> Vec<BuiltInVariant> {
        BuiltInVariant::ALL
            .into_iter()
            .filter(|variant| variant.enumeration() == self)
            .collect()
    }
}

impl BuiltInVariant {
    const ALL: [Self; 5] = [
        Self::Some,
        Self::None,
        Self::Fail,
        Self::Revert,
        Self::Ignore,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Some => "Some",
            Self::None => "None",
            Self::Fail => "Fail",
            Self::Revert => "Revert",
            Self::Ignore => "Ignore",
        }
    }

    #[must_use]
    pub fn enumeration(self) -> BuiltInType {
        match self {
            Self::Some | Self::None => BuiltInType::Option,
            Self::Fail | Self::Revert | Self::Ignore => BuiltInType::OnDrift,
        }
    }
}

impl BuiltInFunction {
    const ALL: [Self; 6] = [
        Self::Div,
        Self::Rem,
        Self::Round,
        Self::Range,
        Self::Secret,
        Self::Postgres,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Div => "div",
            Self::Rem => "rem",
            Self::Round => "round",
            Self::Range => "range",
            Self::Secret => "secret",
            Self::Postgres => "postgres",
        }
    }
}

impl BuiltIn {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Type(ty) => ty.name(),
            Self::Variant(variant) => variant.name(),
            Self::Function(function) => function.name(),
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        BuiltInType::ALL
            .into_iter()
            .map(Self::Type)
            .chain(BuiltInVariant::ALL.into_iter().map(Self::Variant))
            .chain(BuiltInFunction::ALL.into_iter().map(Self::Function))
            .find(|built_in| built_in.name() == name)
    }
}
