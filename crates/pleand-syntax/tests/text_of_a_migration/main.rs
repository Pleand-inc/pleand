#![cfg(test)]

use pleand_syntax::{
    read_migration, Expected, Fault, KindOfAnOperation, Problem, Sign, WrittenAddress,
    WrittenMigration, WrittenValue,
};

const LINES: &str = "migration 0012_tees\nafter 0011_shirts\n\n";

fn migration_of(text: &str) -> WrittenMigration {
    read_migration(text.as_bytes()).unwrap_or_else(|fault| panic!("{text:?} gave {fault}"))
}

fn kinds_in(operations: &str) -> Vec<KindOfAnOperation> {
    let migration = migration_of(&format!("{LINES}{operations}"));
    migration
        .operations
        .into_iter()
        .map(|operation| operation.kind)
        .collect()
}

fn shown(address: &WrittenAddress) -> String {
    format!("{}.{}", address.target, address.name)
}

#[test]
fn the_first_two_lines_name_the_migration_and_the_one_before_it() {
    let migration = migration_of(LINES);
    assert_eq!(migration.name.text, "0012_tees");
    assert_eq!(migration.after.text, "0011_shirts");
    assert_eq!(
        LINES.get(migration.after.span.start..migration.after.span.end),
        Some("0011_shirts")
    );
    assert_eq!(migration.operations, []);
    let first = migration_of("migration 0001_first\nafter nothing\n");
    assert_eq!(first.after.text, "nothing");
}

#[test]
fn each_word_of_an_operation_is_told_with_its_place() {
    let text = format!("{LINES}rename shop.a => shop.b\ndelete shop.c Product {{ }}\n");
    let words: Vec<Option<&str>> = migration_of(&text)
        .operations
        .iter()
        .map(|operation| text.get(operation.word.start..operation.word.end))
        .collect();
    assert_eq!(words, [Some("rename"), Some("delete")]);
}

#[test]
fn each_kind_of_operation() {
    let kinds = kinds_in("rename shop.a => shop.b create shop.c Category { place: 4 } update shop.d { place: 4 => 5 } delete shop.e Product { }");
    let lines: Vec<String> = kinds
        .iter()
        .map(|kind| match kind {
            KindOfAnOperation::Rename { from, to } => {
                format!("rename {} {}", shown(from), shown(to))
            }
            KindOfAnOperation::Create(content) => format!(
                "create {} {} {}",
                shown(&content.address),
                content.ty.text,
                content.fields.len()
            ),
            KindOfAnOperation::Update { address, changes } => {
                format!("update {} {}", shown(address), changes.len())
            }
            KindOfAnOperation::Delete(content) => format!(
                "delete {} {} {}",
                shown(&content.address),
                content.ty.text,
                content.fields.len()
            ),
        })
        .collect();
    assert_eq!(
        lines,
        [
            "rename shop.a shop.b",
            "create shop.c Category 1",
            "update shop.d 1",
            "delete shop.e Product 0"
        ]
    );
}

#[test]
fn a_side_that_is_not_managed_and_a_target_of_that_name() {
    let kinds = kinds_in(
        "update shop.a { b: unmanaged => 1, c: \"x\" => unmanaged, d: unmanaged.e => unmanaged.f }",
    );
    let [KindOfAnOperation::Update { changes, .. }] = kinds.as_slice() else {
        panic!("{kinds:?}");
    };
    let is_a_reference_to = |side: &Option<WrittenValue>, name: &str| matches!(side, Some(WrittenValue::Reference(address)) if shown(address) == name);
    assert_eq!(changes[0].field, "b");
    assert_eq!(changes[0].before, None);
    assert_eq!(changes[0].after, Some(WrittenValue::Int(1)));
    assert_eq!(changes[1].before, Some(WrittenValue::Text("x".to_owned())));
    assert_eq!(changes[1].after, None);
    assert!(is_a_reference_to(&changes[2].before, "unmanaged.e"));
    assert!(is_a_reference_to(&changes[2].after, "unmanaged.f"));
}

#[test]
fn a_side_that_is_a_bool() {
    let kinds = kinds_in("update shop.a { b: true => false }");
    let [KindOfAnOperation::Update { changes, .. }] = kinds.as_slice() else {
        panic!("{kinds:?}");
    };
    assert_eq!(changes[0].before, Some(WrittenValue::Bool(true)));
    assert_eq!(changes[0].after, Some(WrittenValue::Bool(false)));
}

#[test]
fn the_first_fault_is_given_with_its_place() {
    let expected = Problem::Expected;
    let first_line = expected(Expected::FirstLineOfAMigration);
    let second_line = expected(Expected::SecondLineOfAMigration);
    let with = |operation: &str| format!("{LINES}{operation}");
    let cases = [
        (String::new(), first_line.clone(), ""),
        ("snapshot 0001_a".to_owned(), first_line.clone(), "snapshot"),
        ("migration tees".to_owned(), first_line.clone(), "tees"),
        ("migration 0001 a".to_owned(), first_line, "a"),
        ("migration 0001_a 4".to_owned(), second_line.clone(), "4"),
        (
            "migration 0001_a after b".to_owned(),
            second_line.clone(),
            "b",
        ),
        ("migration 0002_a after 0001 b".to_owned(), second_line, "b"),
        (with("4"), expected(Expected::Operation), "4"),
        (with("move shop.a"), expected(Expected::Operation), "move"),
        (
            with("let"),
            Problem::Keyword(pleand_syntax::Keyword::Let),
            "let",
        ),
        (
            with("rename shop.a shop.b"),
            expected(Expected::Sign(Sign::FatArrow)),
            "shop",
        ),
        (with("rename shop.a => 4"), expected(Expected::Address), "4"),
        (with("create 4"), expected(Expected::Address), "4"),
        (with("create shop.a 4"), expected(Expected::Type), "4"),
        (with("delete shop.a product"), Problem::UpperCase, "product"),
        (
            with("delete shop.a Product 4"),
            expected(Expected::Sign(Sign::OpenBrace)),
            "4",
        ),
        (
            with("update shop.a 4"),
            expected(Expected::Sign(Sign::OpenBrace)),
            "4",
        ),
        (
            with("update shop.a { b 4"),
            expected(Expected::Sign(Sign::Colon)),
            "4",
        ),
        (
            with("update shop.a { b: 4, }"),
            expected(Expected::Sign(Sign::FatArrow)),
            ",",
        ),
        (
            with("update shop.a { b: unmanaged => unmanaged }"),
            expected(Expected::PlainValue),
            "unmanaged",
        ),
        (
            with("update shop.a { b: 4 => +"),
            expected(Expected::PlainValue),
            "+",
        ),
    ];
    for (text, problem, part) in cases {
        let Fault::Text {
            problem: found,
            span,
        } = read_migration(text.as_bytes()).unwrap_err()
        else {
            panic!("{text:?} is UTF-8");
        };
        assert_eq!(found, problem, "{text:?}");
        assert_eq!(text.get(span.start..span.end), Some(part), "{text:?}");
        assert_eq!(span.start, text.rfind(part).unwrap(), "{text:?}");
    }
    assert!(matches!(read_migration(b"\xff"), Err(Fault::NotUtf8(_))));
}
