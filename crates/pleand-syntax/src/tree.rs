#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub items: Vec<Item>,
    pub(crate) starts_of_lines: Vec<usize>,
}

impl File {
    #[must_use]
    pub fn line_of(&self, offset: usize) -> usize {
        self.starts_of_lines
            .partition_point(|start| *start <= offset)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Use(Use),
    Let(Let),
    Function(Function),
    Struct(Struct),
    Enum(Enum),
    Manage(Manage),
    Environment(Environment),
}

impl Item {
    #[must_use]
    pub fn span(&self) -> Span {
        match self {
            Self::Use(item) => item.span,
            Self::Let(item) => item.span,
            Self::Function(item) => item.span,
            Self::Struct(item) => item.span,
            Self::Enum(item) => item.span,
            Self::Manage(item) => item.span,
            Self::Environment(item) => item.span,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub names: Vec<Name>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Use {
    pub module: Path,
    pub names: Vec<Name>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Let {
    pub name: Name,
    pub ty: Option<Type>,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: Name,
    pub parameters: Vec<Parameter>,
    pub result: Type,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: Name,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
    pub name: Name,
    pub fields: Vec<Field>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: Name,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enum {
    pub name: Name,
    pub variants: Vec<Variant>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    pub name: Name,
    pub types: Vec<Type>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manage {
    pub target: Name,
    pub entries: Vec<Entry>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: EntryKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    Alone(Name),
    Named(NamedValue),
    Spread(Expr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    pub name: Name,
    pub entries: Vec<NamedValue>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedValue {
    pub name: Name,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    pub kind: TypeKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Named {
        path: Path,
        arguments: Vec<Type>,
    },
    Tuple(Vec<Type>),
    Function {
        parameters: Vec<Type>,
        result: Box<Type>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    Int(i64),
    Decimal(String),
    Bool(bool),
    Text(Vec<TextPart>),
    Path(Path),
    Record(Box<Record>),
    List(Vec<Expr>),
    Tuple(Vec<Expr>),
    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
    },
    Field {
        value: Box<Expr>,
        name: Name,
    },
    Method {
        receiver: Box<Expr>,
        name: Name,
        arguments: Vec<Expr>,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<Expr>,
    },
    Binary {
        operator: BinaryOperator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Closure {
        parameters: Vec<Name>,
        body: Box<Expr>,
    },
    If(Box<If>),
    Match(Box<Match>),
    Block(Box<Block>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Not,
    Negate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Multiply,
    Add,
    Subtract,
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextPart {
    Chars(String),
    Expression(Expr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub ty: Path,
    pub fields: Vec<NamedValue>,
    pub base: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct If {
    pub condition: Expr,
    pub then: Block,
    pub otherwise: Expr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub value: Expr,
    pub cases: Vec<Case>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub pattern: Pattern,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub lines: Vec<Let>,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternKind {
    Any,
    Name(String),
    Int(i64),
    Text(String),
    Bool(bool),
    Variant {
        path: Path,
        patterns: Vec<Pattern>,
    },
    Tuple(Vec<Pattern>),
    List {
        patterns: Vec<Pattern>,
        rest: Option<Name>,
    },
}
