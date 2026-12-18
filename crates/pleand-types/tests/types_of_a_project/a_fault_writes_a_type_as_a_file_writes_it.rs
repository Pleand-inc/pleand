use crate::helpers::{assert_faults, only};

#[test]
fn a_type_of_each_form() {
    let text = r#"let a: Bool = ("a", [cafe24::Category { name: "A" }])
let b: Bool = div
let c: Bool = cuts::Cut { size: 1 }
let d: Bool = [None]"#;
    assert_faults(
        &[
            ("cuts.pleand", "struct Cut { size: Int }"),
            ("main.pleand", text),
        ],
        &[
            (
                "main.pleand",
                only(text, r#"("a", [cafe24::Category { name: "A" }])"#),
                &["`(Text, List<Category>)`"],
            ),
            ("main.pleand", only(text, "div"), &["`fn(Int, Int) -> Int`"]),
            (
                "main.pleand",
                only(text, "cuts::Cut { size: 1 }"),
                &["`Cut`"],
            ),
            ("main.pleand", only(text, "[None]"), &["`List<Option<_>>`"]),
        ],
    );
}
