use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn each_form_of_an_entry() {
    let text = r#"let tops = cafe24::Category { name: "A" }
let more = ["a"].map(|key| (key, cafe24::Category { name: key }))
manage shop { tops, other: cafe24::Category { name: "B" }, ..more }"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_value_that_is_no_thing() {
    let given = r#"let count = 1
let place = cafe24::Shop { mall: "a", app: secret("A") }
let names = ["a"]
let pairs = [("a", 1)]
let numbers = [(1, cafe24::Category { name: "A" })]"#;
    for (item, lead, value, says) in [
        (
            "manage shop { count }",
            "shop { ",
            "count",
            ["`Int`", "takes a thing of a provider"],
        ),
        (
            "manage shop { a: 1 }",
            "shop { a: ",
            "1",
            ["`Int`", "takes a thing of a provider"],
        ),
        (
            "manage shop { place }",
            "shop { ",
            "place",
            ["`Shop`", "takes a thing of a provider"],
        ),
        (
            "manage shop { ..names }",
            "..",
            "names",
            ["`List<Text>`", "takes a list of pairs"],
        ),
        (
            "manage shop { ..pairs }",
            "..",
            "pairs",
            ["`List<(Text, Int)>`", "takes a list of pairs"],
        ),
        (
            "manage shop { ..numbers }",
            "..",
            "numbers",
            ["`List<(Int, Category)>`", "takes a list of pairs"],
        ),
    ] {
        let text = with(given, item);
        assert_one_fault(&text, following(&text, lead, value), &says);
    }
}
