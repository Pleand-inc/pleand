#![cfg(test)]

use pleand_syntax::{
    read, read_snapshot, Expected, Fault, Problem, Sign, Snapshot, Span, WrittenAddress,
    WrittenField, WrittenThing, WrittenValue,
};

const FIRST_LINE: &str = "snapshot 0012_tees\n\n";

fn snapshot_of(text: &str) -> Snapshot {
    read_snapshot(text.as_bytes()).unwrap_or_else(|fault| panic!("{text:?} gave {fault}"))
}

fn values_in(text: &str) -> Vec<(String, WrittenValue)> {
    let snapshot = snapshot_of(&format!("{FIRST_LINE}shop.a cafe24::Product {{ {text} }}"));
    snapshot
        .things
        .into_iter()
        .flat_map(|thing| thing.fields)
        .map(|field| (field.name, field.value))
        .collect()
}

#[test]
fn the_first_line_names_the_migration() {
    let snapshot = snapshot_of(FIRST_LINE);
    assert_eq!(snapshot.migration.text, "0012_tees");
    assert_eq!(snapshot.migration.span, Span { start: 9, end: 18 });
    assert_eq!(snapshot.things, []);
}

#[test]
fn each_line_after_it_is_a_thing() {
    let text = format!(
        "{FIRST_LINE}shop.a cafe24::Category {{ }}\nshop.b naver::Item {{ above: shop.a }}\n"
    );
    let snapshot = snapshot_of(&text);
    let shown: Vec<String> = snapshot
        .things
        .iter()
        .map(
            |WrittenThing {
                 address,
                 provider,
                 ty,
                 fields,
             }| {
                let part = text.get(address.span.start..address.span.end).unwrap();
                assert_eq!(part, format!("{}.{}", address.target, address.name));
                format!("{part} {} {} {}", provider.text, ty.text, fields.len())
            },
        )
        .collect();
    assert_eq!(shown, ["shop.a cafe24 Category 0", "shop.b naver Item 1"]);
    let start = text.rfind("shop.a").unwrap();
    assert_eq!(
        snapshot.things[1].fields,
        [WrittenField {
            name: "above".to_owned(),
            value: WrittenValue::Reference(WrittenAddress {
                target: "shop".to_owned(),
                name: "a".to_owned(),
                span: Span {
                    start,
                    end: start + "shop.a".len()
                },
            }),
        }]
    );
}

#[test]
fn a_number_holds_its_sign() {
    let values = values_in("a: -9223372036854775808, b: 9223372036854775807, c: -4, d: 0");
    let numbers: Vec<WrittenValue> = values.into_iter().map(|(_, value)| value).collect();
    assert_eq!(numbers, [i64::MIN, i64::MAX, -4, 0].map(WrittenValue::Int));
}

#[test]
fn a_minus_in_a_file_of_the_state_is_an_operator() {
    assert_ne!(
        read(b"let a = 2-1").unwrap(),
        read(b"let a = 2 - 1").unwrap()
    );
    assert!(read(b"let a = 2 -1").is_ok());
    assert!(read(b"let a = -9223372036854775808").is_err());
}

#[test]
fn a_text_and_a_secret_hold_their_characters() {
    assert_eq!(
        values_in(r#"a: "", b: "\{1\} \"x\" \\ \n", c: secret("KEY")"#),
        [
            ("a".to_owned(), WrittenValue::Text(String::new())),
            (
                "b".to_owned(),
                WrittenValue::Text("{1} \"x\" \\ \n".to_owned())
            ),
            ("c".to_owned(), WrittenValue::Secret("KEY".to_owned())),
        ]
    );
}

#[test]
fn a_bool_is_one_of_two_words() {
    let values = values_in("a: true, b: false");
    let words: Vec<WrittenValue> = values.into_iter().map(|(_, value)| value).collect();
    assert_eq!(words, [true, false].map(WrittenValue::Bool));
}

#[test]
fn a_target_may_have_the_name_secret() {
    let values = values_in("a: secret.b");
    assert!(
        matches!(&values[0].1, WrittenValue::Reference(address) if address.target == "secret"),
        "{values:?}"
    );
}

#[test]
fn the_first_fault_is_given_with_its_place() {
    let expected = Problem::Expected;
    let cases = [
        ("", expected(Expected::FirstLineOfASnapshot), ""),
        ("shop.a", expected(Expected::FirstLineOfASnapshot), "shop"),
        (
            "snapshot tees",
            expected(Expected::FirstLineOfASnapshot),
            "tees",
        ),
        (
            "snapshot 0001 _tees",
            expected(Expected::FirstLineOfASnapshot),
            "_tees",
        ),
        (
            "snapshot 0001,b",
            expected(Expected::FirstLineOfASnapshot),
            ",",
        ),
        ("snapshot 0001_a 4", expected(Expected::Address), "4"),
        ("snapshot 0001_a shop a", expected(Expected::Address), "a"),
        (
            "snapshot 0001_a shop.4",
            expected(Expected::NameAfterPoint),
            "4",
        ),
        (
            "snapshot 0001_a shop.a 4",
            expected(Expected::TypeWithItsProvider),
            "4",
        ),
        (
            "snapshot 0001_a shop.a cafe24 {",
            expected(Expected::TypeWithItsProvider),
            "{",
        ),
        (
            "snapshot 0001_a shop.a cafe24::4",
            expected(Expected::TypeWithItsProvider),
            "4",
        ),
        ("snapshot 0001_a shop.a cafe24::a", Problem::UpperCase, "a"),
        (
            "snapshot 0001_a shop.a cafe24::A 4",
            expected(Expected::Sign(Sign::OpenBrace)),
            "4",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a 4",
            expected(Expected::Sign(Sign::Colon)),
            "4",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a: +",
            expected(Expected::PlainValue),
            "+",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a: True",
            Problem::LowerCase,
            "True",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a: yes }",
            expected(Expected::Address),
            "}",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a: secret(4",
            expected(Expected::PlainValue),
            "4",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a: secret(\"b\" 4",
            expected(Expected::Sign(Sign::CloseParen)),
            "4",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a: \"{b}\"",
            Problem::ExpressionInAPlainText,
            "{",
        ),
        (
            "snapshot 0001_a shop.a cafe24::A { a: shop b",
            expected(Expected::Address),
            "b",
        ),
    ];
    for (text, problem, part) in cases {
        let Fault::Text {
            problem: found,
            span,
        } = read_snapshot(text.as_bytes()).unwrap_err()
        else {
            panic!("{text:?} is UTF-8");
        };
        assert_eq!(found, problem, "{text:?}");
        assert_eq!(text.get(span.start..span.end), Some(part), "{text:?}");
    }
    assert!(matches!(read_snapshot(b"\xff"), Err(Fault::NotUtf8(_))));
}
