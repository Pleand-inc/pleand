#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    pub name: String,
    pub types: Vec<TypeOfAProvider>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeOfAProvider {
    pub name: String,
    pub kind: Kind,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Thing,
    Target,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub ty: TypeOfAField,
    pub presence: Presence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeOfAField {
    Text,
    Int,
    Bool,
    Secret,
    OfTheProvider(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    Required,
    Optional,
    Assigned,
}
