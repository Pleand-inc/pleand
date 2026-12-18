use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Ty(usize);

pub(crate) const UNKNOWN: Ty = Ty(0);
pub(crate) const TEXT: Ty = Ty(1);
pub(crate) const INT: Ty = Ty(2);
pub(crate) const DECIMAL: Ty = Ty(3);
pub(crate) const BOOL: Ty = Ty(4);
pub(crate) const SECRET: Ty = Ty(5);
pub(crate) const RECORDS: Ty = Ty(6);
pub(crate) const ON_DRIFT: Ty = Ty(7);

const SHAPES_OF_THE_CONSTANTS: [Shape; 8] = [
    Shape::Unknown,
    Shape::Text,
    Shape::Int,
    Shape::Decimal,
    Shape::Bool,
    Shape::Secret,
    Shape::Records,
    Shape::OnDrift,
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Shape {
    Unknown,
    Open(usize),
    Text,
    Int,
    Decimal,
    Bool,
    Secret,
    Records,
    OnDrift,
    List(Ty),
    Option(Ty),
    Later(Ty),
    Tuple(Vec<Ty>),
    Function { parameters: Vec<Ty>, result: Ty },
    Declared(usize),
}

impl Shape {
    pub(crate) fn parts(&self) -> Vec<Ty> {
        match self {
            Self::List(part) | Self::Option(part) | Self::Later(part) => vec![*part],
            Self::Tuple(parts) => parts.clone(),
            Self::Function { parameters, result } => {
                let mut parts = parameters.clone();
                parts.push(*result);
                parts
            }
            Self::Unknown
            | Self::Open(_)
            | Self::Text
            | Self::Int
            | Self::Decimal
            | Self::Bool
            | Self::Secret
            | Self::Records
            | Self::OnDrift
            | Self::Declared(_) => Vec::new(),
        }
    }

    fn with_parts(&self, change: impl Fn(Ty) -> Ty) -> Self {
        match self {
            Self::List(part) => Self::List(change(*part)),
            Self::Option(part) => Self::Option(change(*part)),
            Self::Later(part) => Self::Later(change(*part)),
            Self::Tuple(parts) => Self::Tuple(parts.iter().copied().map(change).collect()),
            Self::Function { parameters, result } => Self::Function {
                parameters: parameters.iter().copied().map(&change).collect(),
                result: change(*result),
            },
            Self::Unknown
            | Self::Open(_)
            | Self::Text
            | Self::Int
            | Self::Decimal
            | Self::Bool
            | Self::Secret
            | Self::Records
            | Self::OnDrift
            | Self::Declared(_) => self.clone(),
        }
    }
}

struct Entry {
    shape: Shape,
    depth: usize,
    is_open: bool,
    is_unknown: bool,
}

pub(crate) struct Types {
    entries: Vec<Entry>,
    places: HashMap<Shape, Ty>,
    pub(crate) bindings: Vec<Option<Ty>>,
}

impl Types {
    pub(crate) fn new() -> Self {
        let mut types = Self {
            entries: Vec::new(),
            places: HashMap::new(),
            bindings: Vec::new(),
        };
        for shape in SHAPES_OF_THE_CONSTANTS {
            types.of(shape);
        }
        types
    }

    pub(crate) fn of(&mut self, shape: Shape) -> Ty {
        if let Some(ty) = self.places.get(&shape) {
            return *ty;
        }
        let ty = Ty(self.entries.len());
        let parts = shape.parts();
        self.entries.push(Entry {
            depth: 1 + parts
                .iter()
                .map(|part| self.depth(*part))
                .max()
                .unwrap_or_default(),
            is_open: matches!(shape, Shape::Open(_))
                || parts.iter().any(|part| self.is_open(*part)),
            is_unknown: matches!(shape, Shape::Unknown)
                || parts.iter().any(|part| self.is_unknown(*part)),
            shape: shape.clone(),
        });
        self.places.insert(shape, ty);
        ty
    }

    pub(crate) fn list(&mut self, part: Ty) -> Ty {
        self.of(Shape::List(part))
    }

    pub(crate) fn option(&mut self, part: Ty) -> Ty {
        self.of(Shape::Option(part))
    }

    pub(crate) fn function(&mut self, parameters: &[Ty], result: Ty) -> Ty {
        self.of(Shape::Function {
            parameters: parameters.to_vec(),
            result,
        })
    }

    pub(crate) fn shape(&self, ty: Ty) -> &Shape {
        self.entries
            .get(ty.0)
            .map_or(&Shape::Unknown, |entry| &entry.shape)
    }

    pub(crate) fn depth(&self, ty: Ty) -> usize {
        self.entries.get(ty.0).map_or(1, |entry| entry.depth)
    }

    pub(crate) fn is_open(&self, ty: Ty) -> bool {
        self.entries.get(ty.0).is_some_and(|entry| entry.is_open)
    }

    pub(crate) fn is_unknown(&self, ty: Ty) -> bool {
        self.entries.get(ty.0).is_some_and(|entry| entry.is_unknown)
    }

    pub(crate) fn with_parts(&mut self, ty: Ty, change: impl Fn(Ty) -> Ty) -> Ty {
        let changed = self.shape(ty).with_parts(change);
        self.of(changed)
    }
}
