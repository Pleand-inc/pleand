use pleand_migrations::{Answers, Difference, Folder, Migration, SNAPSHOT};
use pleand_state::{FieldOfAThing, Thing};
use pleand_syntax::{Placed, Span};
use sha2::{Digest, Sha256};

use crate::folders::{
    fault_of, file_of_the_example, folder_after, folder_of_the_example, folder_with, history_of,
    text_of,
};
use crate::helpers::{address, providers, things};

#[test]
fn the_snapshot_of_the_example_project() {
    let snapshot = text_of(folder_of_the_example().snapshot.as_ref());
    let lines: Vec<&str> = snapshot.lines().collect();
    assert_eq!(lines[..2], ["snapshot 0002_tees", ""]);
    assert_eq!(lines.len(), 7);
    assert!(lines[2].starts_with("shop.shirt cafe24::Product { "));
    assert_eq!(lines[6], "shop.tops cafe24::Category { name: \"상의\" }");
    assert_eq!(snapshot, file_of_the_example(SNAPSHOT));
}

fn category(name: &str, fields: Vec<(&str, FieldOfAThing)>) -> Thing {
    Thing {
        address: address(name),
        provider: "cafe24".to_owned(),
        ty: "Category".to_owned(),
        fields: fields
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    }
}

#[test]
fn a_snapshot_that_is_read_back() {
    let written = vec![
        category("shop.a", Vec::new()),
        category(
            "shop.b",
            vec![
                (
                    "name",
                    FieldOfAThing::Text("\"a\" {b} \\c\nd\te\rf 상의 // no comment".to_owned()),
                ),
                ("parent", FieldOfAThing::Reference(address("shop.a"))),
                ("key", FieldOfAThing::Secret("K {E} \"Y\"".to_owned())),
                ("place", FieldOfAThing::Int(i64::MIN)),
            ],
        ),
        category(
            "shop.secret",
            vec![
                ("name", FieldOfAThing::Text(String::new())),
                ("place", FieldOfAThing::Int(i64::MAX)),
            ],
        ),
        category(
            "shop.z",
            vec![
                ("parent", FieldOfAThing::Reference(address("shop.secret"))),
                ("place", FieldOfAThing::Int(0)),
            ],
        ),
    ];
    let history = history_of(&Folder::default());
    let difference = Difference::between(Vec::new(), written.clone(), &providers()).unwrap();
    let migration = Migration {
        name: history.name_of_the_next("first"),
        operations: difference.operations(&Answers::default()).unwrap(),
    };
    let folder = folder_with(
        &Folder::default(),
        history.files_with(&migration, &difference),
    );
    assert_eq!(history_of(&folder).things_after_the_last(), written);
}

fn folder_with_the_snapshot(snapshot: &str) -> Folder {
    let mut folder = folder_after(&[("first", &[r#"shop.a cafe24::Category { name: "A" }"#])]);
    folder.snapshot = Some(snapshot.as_bytes().to_vec());
    folder.sum = Some(sum_that_fits(&folder).into_bytes());
    folder
}

fn sum_that_fits(folder: &Folder) -> String {
    let mut last = String::new();
    let mut lines = Vec::new();
    let migrations = folder
        .migrations
        .iter()
        .map(|file| (file.name.as_str(), &file.bytes));
    let snapshot = folder.snapshot.as_ref().unwrap();
    for (name, bytes) in migrations.chain([(SNAPSHOT, snapshot)]) {
        let mut hash = Sha256::new();
        hash.update(format!("{last}\n{name}\n"));
        hash.update(bytes);
        let digits: Vec<String> = hash
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        last = digits.concat();
        lines.push(format!("{name} {last}\n"));
    }
    lines.concat()
}

const FIRST_LINE: &str = "snapshot 0001_first\n\n";
const A: &str = "shop.a cafe24::Category { name: \"A\" }\n";

fn first_lines_with_a_fault() -> Vec<(String, &'static str, &'static str)> {
    vec![
        (
            A.to_owned(),
            "shop",
            "expected `snapshot` and the name of the last migration",
        ),
        (
            "snapshot first\n".to_owned(),
            "first",
            "expected `snapshot` and the name of the last migration",
        ),
        (
            "snapshot 0001 first\n".to_owned(),
            "first",
            "expected `snapshot` and the name of the last migration",
        ),
        (
            "snapshot 0001\n".to_owned(),
            "",
            "expected `snapshot` and the name of the last migration",
        ),
        (
            format!("snapshot 0002_tees\n\n{A}"),
            "0002_tees",
            "`0002_tees` is not the last migration",
        ),
    ]
}

fn things_with_a_fault() -> Vec<(String, &'static str, &'static str)> {
    let cases = [
        (
            "cafe24::Category { name: \"A\" }\n".to_owned(),
            "::",
            "expected an address, such as `shop.tops`",
        ),
        (
            ": cafe24::Category { name: \"A\" }\n".to_owned(),
            ":",
            "expected an address, such as `shop.tops`",
        ),
        (
            "shop.a Category { name: \"A\" }\n".to_owned(),
            "Category",
            "such a name starts with a lower-case letter or `_`",
        ),
        (
            "shop.a cafe24 { name: \"A\" }\n".to_owned(),
            "{",
            "expected a type with its provider, such as `cafe24::Product`",
        ),
        (
            "shop.a cafe24::Category { place: 1 + 1 }\n".to_owned(),
            "+",
            "expected `,` or `}`",
        ),
        (
            "shop.a cafe24::Category { place: 1-1 }\n".to_owned(),
            "-1",
            "expected `,` or `}`",
        ),
        (
            "shop.a cafe24::Category { place: - 1 }\n".to_owned(),
            "-",
            "expected a text, a number, `secret(\"NAME\")` or an address",
        ),
        (
            "shop.a cafe24::Category { name: \"A {1}\" }\n".to_owned(),
            "{",
            "a text of this file holds no expression",
        ),
        (
            "shop.a cafe24::Category { key: secret(1) }\n".to_owned(),
            "1",
            "expected a text, a number, `secret(\"NAME\")` or an address",
        ),
        (
            "shop.a cafe24::Category { key: secret(\"A\" }\n".to_owned(),
            "}",
            "expected `)`",
        ),
        (
            format!("{A}shop.b cafe24::Category {{ parent: shop.gone }}\n"),
            "shop.gone",
            "the file holds nothing at `shop.gone`",
        ),
        (format!("{A}{A}"), "shop.a", "the file holds `shop.a` twice"),
    ];
    cases
        .into_iter()
        .map(|(things, part, message)| (format!("{FIRST_LINE}{things}"), part, message))
        .collect()
}

#[test]
fn a_snapshot_that_the_tool_did_not_write() {
    let cases = [first_lines_with_a_fault(), things_with_a_fault()].concat();
    for (snapshot, part, message) in cases {
        let fault = fault_of(&folder_with_the_snapshot(&snapshot));
        assert_eq!(fault.file, SNAPSHOT);
        assert_eq!(fault.to_string(), message, "{snapshot}");
        let span = fault.span().unwrap();
        assert_eq!(snapshot.get(span.start..span.end), Some(part), "{snapshot}");
    }
    let twice = format!("{FIRST_LINE}{A}{A}");
    let second = twice.rfind("shop.a").unwrap();
    assert_eq!(
        fault_of(&folder_with_the_snapshot(&twice)).span(),
        Some(Span {
            start: second,
            end: second + "shop.a".len(),
        })
    );
}

#[test]
fn a_field_that_the_provider_has_no_more() {
    let before =
        "snapshot 0001_first\n\nshop.a cafe24::Product { color: \"red\", code: \"S\", price: 1 }\n";
    let history = history_of(&folder_with_the_snapshot(before));
    let after = things(&[r#"shop.a cafe24::Product { code: "S", price: 1 }"#]);
    let operations = Difference::between(history.things_after_the_last(), after, &providers())
        .unwrap()
        .operations(&Answers::default())
        .unwrap();
    let lines: Vec<String> = operations.iter().map(ToString::to_string).collect();
    assert_eq!(lines, ["update shop.a { color: \"red\" => unmanaged }"]);
}
