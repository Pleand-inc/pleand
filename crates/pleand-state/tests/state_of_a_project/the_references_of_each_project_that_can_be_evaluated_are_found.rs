use pleand_state::FieldOfAThing;

use crate::helpers::{assert_faults, following, found, ENVIRONMENT, MAIN, TOPS};

const MANY: usize = 100_000;

fn names_referred_to(main: &str) -> Vec<String> {
    found(main, ENVIRONMENT)
        .unwrap()
        .things
        .iter()
        .flat_map(|thing| &thing.fields)
        .filter_map(|(_, value)| match value {
            FieldOfAThing::Reference(address) => Some(address.name.clone()),
            FieldOfAThing::Text(_)
            | FieldOfAThing::Int(_)
            | FieldOfAThing::Bool(_)
            | FieldOfAThing::Secret(_) => None,
        })
        .collect()
}

#[test]
fn many_things_that_refer_to_one() {
    let names = names_referred_to(&format!(
        r#"{TOPS}manage shop {{ tops, ..range(0, {MANY}).map(|n| ("tee_{{n}}", cafe24::Product {{ code: "T{{n}}", price: 1, category: tops }})) }}"#
    ));
    assert_eq!(names.len(), MANY);
    assert!(names.iter().all(|name| name == "tops"));
}

#[test]
fn many_things_that_each_refer_to_another_one() {
    let names = names_referred_to(&format!(
        r#"manage shop {{
  ..range(0, {MANY}).map(|n| ("p_{{n}}", cafe24::Product {{ code: "P{{n}}", price: 1, category: cafe24::Category {{ name: "{{n}}" }} }})),
  ..range(0, {MANY}).map(|n| ("c_{{n}}", cafe24::Category {{ name: "{{n}}" }})),
}}"#
    ));
    let wanted: Vec<String> = (0..MANY).map(|n| format!("c_{n}")).collect();
    assert_eq!(names, wanted);
}

#[test]
fn a_thing_that_holds_others_100_000_levels_deep() {
    let main = format!(
        r#"let last = range(0, {MANY}).fold(cafe24::Category {{ name: "first" }}, |all, n| cafe24::Category {{ name: "{{n}}", parent: all }})
manage shop {{ last }}"#
    );
    assert_faults(
        &main,
        ENVIRONMENT,
        &[(
            MAIN,
            following(&main, "manage shop { ", "last"),
            &["`parent` of `shop.last`", r#"name: "99998""#],
        )],
    );
}
