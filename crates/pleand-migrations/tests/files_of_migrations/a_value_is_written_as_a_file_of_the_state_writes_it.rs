use pleand_migrations::{Answers, Difference};
use pleand_state::{FieldOfAThing, Thing};

use crate::helpers::{address, providers};

#[test]
fn a_value_of_each_kind() {
    let category = |name: &str, fields: Vec<(&str, FieldOfAThing)>| Thing {
        address: address(name),
        provider: "cafe24".to_owned(),
        ty: "Category".to_owned(),
        fields: fields
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    };
    let tops = category("shop.tops", Vec::new());
    let text = "\"quoted\" {braces} back\\slash\nnext\tline 상의";
    let part = category(
        "shop.part",
        vec![
            ("name", FieldOfAThing::Text(text.to_owned())),
            ("parent", FieldOfAThing::Reference(address("shop.tops"))),
            ("key", FieldOfAThing::Secret("KEY".to_owned())),
            ("place", FieldOfAThing::Int(-4)),
        ],
    );
    let operations = Difference::between(Vec::new(), vec![tops, part], &providers())
        .unwrap()
        .operations(&Answers::default())
        .unwrap();
    let lines: Vec<String> = operations.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "create shop.tops Category { }",
            "create shop.part Category { name: \"\\\"quoted\\\" \\{braces\\} back\\\\slash\\nnext\tline 상의\", parent: shop.tops, key: secret(\"KEY\"), place: -4 }",
        ]
    );
}
