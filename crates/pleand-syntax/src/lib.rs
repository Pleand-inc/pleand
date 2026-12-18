mod fault;
mod lexer;
mod parser;
mod printed;
mod token;
mod tree;

pub use fault::{Expected, Fault, Problem};
pub use printed::{printed, Placed};
pub use token::{Keyword, Sign};
pub use tree::{
    BinaryOperator, Block, Case, Entry, EntryKind, Enum, Environment, Expr, ExprKind, Field, File,
    Function, If, Item, Let, Manage, Match, Name, NamedValue, Parameter, Path, Pattern,
    PatternKind, Record, Span, Struct, TextPart, Type, TypeKind, UnaryOperator, Use, Variant,
};

pub fn read(bytes: &[u8]) -> Result<File, Fault> {
    let text = std::str::from_utf8(bytes).map_err(Fault::NotUtf8)?;
    parser::Parser::new(lexer::tokens_of(text)).file()
}
