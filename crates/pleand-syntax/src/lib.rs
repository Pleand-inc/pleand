mod fault;
mod lexer;
mod migration;
mod parser;
mod printed;
mod snapshot;
mod token;
mod tree;
mod written;

pub use fault::{Expected, Fault, Problem};
pub use migration::{
    read_migration, KindOfAnOperation, WrittenChange, WrittenContent, WrittenMigration,
    WrittenOperation,
};
pub use parser::is_the_name_of_a_value;
pub use printed::{line_and_column_of, printed, LineAndColumn, Placed};
pub use snapshot::{
    read_snapshot, Snapshot, WrittenAddress, WrittenField, WrittenThing, WrittenValue,
};
pub use token::{Keyword, Sign};
pub use tree::{
    BinaryOperator, Block, Case, Entry, EntryKind, Enum, Environment, Expr, ExprKind, Field, File,
    Function, If, Item, Let, Manage, Match, Name, NamedValue, Parameter, Path, Pattern,
    PatternKind, Record, Span, Struct, TextPart, Type, TypeKind, UnaryOperator, Use, Variant,
};
pub use written::written_text;

fn starts_of_lines(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(end, _)| end + 1))
        .collect()
}

pub fn read(bytes: &[u8]) -> Result<File, Fault> {
    let text = std::str::from_utf8(bytes).map_err(Fault::NotUtf8)?;
    parser::Parser::new(lexer::tokens_of(text)).file(starts_of_lines(text))
}
