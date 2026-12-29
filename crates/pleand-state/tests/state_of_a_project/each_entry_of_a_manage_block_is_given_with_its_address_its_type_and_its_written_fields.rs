use crate::helpers::{product, things_in};

#[test]
fn the_things_of_a_project() {
    let shirt = product("S", ", category: cafe24::Category { name: \"A\" }");
    assert_eq!(
        things_in(&format!(
            "manage shop {{ tops: cafe24::Category {{ name: \"A\" }}, shirt: {shirt} }}"
        )),
        [
            r#"shop.tops cafe24::Category { name: "A" }"#,
            r#"shop.shirt cafe24::Product { code: "S", price: 1, category: shop.tops }"#,
        ]
    );
}

#[test]
fn two_blocks() {
    assert_eq!(
        things_in(
            r#"manage shop { b: cafe24::Category { name: "B" }, a: cafe24::Category { name: "A" } }
manage more { c: cafe24::Category { name: "C" } }"#
        ),
        [
            r#"shop.b cafe24::Category { name: "B" }"#,
            r#"shop.a cafe24::Category { name: "A" }"#,
            r#"more.c cafe24::Category { name: "C" }"#,
        ]
    );
}

#[test]
fn a_secret() {
    assert_eq!(
        things_in(
            r#"manage shop { top: cafe24::Banner { width: 4, key: secret("KEY"), title: "t", note: "n" } }"#
        ),
        [r#"shop.top cafe24::Banner { width: 4, key: secret("KEY"), title: "t", note: "n" }"#]
    );
}
