use pleand_project::{address_of, things_in};
use pleand_state::{FieldOfAThing, Thing};

use crate::helpers::{example, texts, thing_at, PROJECT};

#[test]
fn the_example_project() {
    let things = things_in(&example()).unwrap();
    let mut addresses: Vec<String> = things
        .iter()
        .map(|thing| thing.address.to_string())
        .collect();
    addresses.sort();
    assert_eq!(
        addresses,
        [
            "shop.shirt",
            "shop.tee_L",
            "shop.tee_M",
            "shop.tee_S",
            "shop.tops",
        ]
    );
    let text = |text: &str| FieldOfAThing::Text(text.to_owned());
    let fields = [
        ("code", text("SHIRT")),
        ("name", text("기본 셔츠")),
        ("price", FieldOfAThing::Int(13000)),
        (
            "category",
            FieldOfAThing::Reference(address_of("shop.tops").unwrap()),
        ),
    ];
    assert_eq!(
        thing_at(&things, "shop.shirt"),
        Thing {
            address: address_of("shop.shirt").unwrap(),
            provider: "cafe24".to_owned(),
            ty: "Product".to_owned(),
            fields: fields.map(|(name, value)| (name.to_owned(), value)).into(),
        }
    );
}

#[test]
fn a_project_without_a_thing() {
    assert_eq!(
        things_in(&texts(&[("project.pleand", PROJECT)])),
        Ok(vec![])
    );
}
