use crate::helpers::{product, things_in, TOPS};

fn references_in(main: &str) -> Vec<String> {
    things_in(main)
        .iter()
        .filter_map(|thing| {
            let (_, reference) = thing
                .split_once("category: ")
                .or_else(|| thing.split_once("parent: "))?;
            let address = thing.split(' ').next()?;
            Some(format!("{address} {}", reference.trim_end_matches(" }")))
        })
        .collect()
}

#[test]
fn entries_before_and_after_by_name_and_written_again() {
    let shirt = product("S", ", category: tops");
    let tee = product("T", ", category: cafe24::Category { name: \"A\" }");
    assert_eq!(
        references_in(&format!(
            "{TOPS}manage shop {{ shirt: {shirt}, tops, tee: {tee} }}"
        )),
        ["shop.shirt shop.tops", "shop.tee shop.tops"]
    );
}

#[test]
fn an_entry_that_the_points_give() {
    let shirt = product("S", ", category: cafe24::Category { name: \"B\" }");
    assert_eq!(
        references_in(&format!(
            r#"manage shop {{ ..["A", "B"].map(|name| ("of_{{name}}", cafe24::Category {{ name: name }})), shirt: {shirt} }}"#
        )),
        ["shop.shirt shop.of_B"]
    );
}

#[test]
fn an_entry_that_refers_to_another() {
    let shirt = product("S", ", category: tops");
    assert_eq!(
        references_in(&format!(
            r#"let all = cafe24::Category {{ name: "all" }}
let tops = cafe24::Category {{ name: "A", parent: all }}
manage shop {{ all, tops, shirt: {shirt} }}"#
        )),
        ["shop.tops shop.all", "shop.shirt shop.tops"]
    );
}

#[test]
fn entries_that_are_nearly_equal_and_an_equal_one_of_another_block() {
    let shirt = product("S", ", category: tops");
    assert_eq!(
        references_in(&format!(
            r#"{TOPS}let all = cafe24::Category {{ name: "all" }}
manage more {{ tops }}
manage shop {{
  shirt: {shirt},
  label: cafe24::Label {{ name: "A" }},
  all,
  below: cafe24::Category {{ name: "A", parent: all }},
  tops,
}}"#
        )),
        ["shop.shirt shop.tops", "shop.below shop.all"]
    );
}

#[test]
fn two_fields_of_two_things_with_texts_that_change_places() {
    assert_eq!(
        things_in(
            r#"manage shop {
  one: cafe24::Banner { width: 1, key: secret("a"), title: "b", note: "c" },
  two: cafe24::Banner { width: 1, key: secret("b"), title: "a", note: "c" },
  three: cafe24::Banner { width: 1, key: secret("a"), title: "c", note: "b" },
  four: cafe24::Banner { width: 2, key: secret("a"), title: "b", note: "c" },
  shirt: cafe24::Product { code: "S", price: 1, banner: cafe24::Banner { width: 1, key: secret("a"), title: "c", note: "b" } },
}"#
        )
        .last()
        .unwrap(),
        r#"shop.shirt cafe24::Product { code: "S", price: 1, banner: shop.three }"#
    );
}
