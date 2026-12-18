use crate::helpers::{assert_values, entries_of, state_of, written, MAIN};

#[test]
fn a_field_that_is_left_out_of_a_struct_and_one_that_is_written_again() {
    assert_values(
        "struct Price { amount: Int, discount: Option<Int> }
let price = Price { amount: 9000 }
let a = price.discount
let sale = Price { discount: Some(500), ..price }
let b = (sale.amount, sale.discount)",
        &[("a", "None"), ("b", "(9000, Some(500))")],
    );
}

#[test]
fn a_thing_that_is_written_from_another() {
    let state = state_of(&[(
        MAIN,
        r#"let tee = cafe24::Product { code: "T", name: "T", price: 1 }
manage shop { tee, more: cafe24::Product { code: "M", stock: 4, ..tee } }"#,
    )]);
    assert_eq!(
        entries_of(&state, &state.blocks),
        written(&[(
            "shop",
            &[
                (
                    "tee",
                    r#"cafe24::Product { code: "T", name: "T", price: 1 }"#
                ),
                (
                    "more",
                    r#"cafe24::Product { code: "M", name: "T", price: 1, stock: 4 }"#
                ),
            ]
        )])
    );
}

#[test]
fn a_record_after_the_points_that_is_not_the_first_one() {
    assert_values(
        "struct Price { amount: Int, discount: Option<Int> }
let prices = [Price { amount: 1 }, Price { amount: 2, discount: Some(3) }]
let all = prices.map(|price| (7, Price { amount: 4, ..price }, Price { discount: Some(5), ..price }))
let a = all.map(|sale| match sale { (seven, one, other) => (seven, one.amount, one.discount, other.amount, other.discount) })",
        &[(
            "a",
            "[(7, 4, None, 1, Some(5)), (7, 4, Some(3), 2, Some(5))]",
        )],
    );
}
