use crate::helpers::{folder_of_the_test, generate, run, said};

#[test]
fn a_rename_and_a_field_that_is_no_longer_managed() {
    let folder = folder_of_the_test("a_rename_and_a_field_that_is_no_longer_managed");
    let coded = |name: &str, code: &str, fields: &str| {
        format!("{name}: cafe24::Product {{ code: \"{code}\", name: \"N\", category: tops, {fields} }},\n")
    };
    let tops = "tops,\n";
    let before = [
        tops.to_owned(),
        coded("a", "A", "price: 1"),
        coded("b", "B", "price: 1, stock: 4"),
        coded("c", "C", "price: 1"),
        coded("d", "D", "price: 1, stock: 4"),
    ];
    let after = [
        tops.to_owned(),
        coded("z", "A", "price: 1"),
        coded("b", "B", "price: 1"),
        coded("c", "C", "price: 2"),
        coded("d", "D", "price: 2"),
    ];
    generate(&folder, &before.concat(), &[]);
    generate(&folder, &after.concat(), &["--rename", "shop.a=shop.z"]);
    let plan = "1 migration to carry out (0002_next)
4 operations -> 2 to send
  rename shop.a => shop.z (not sent)
  update shop.b { stock: 4 => unmanaged } (not sent)
  update shop.c { price: 1 => 2 }
  update shop.d { price: 1 => 2, stock: 4 => unmanaged }";
    assert_eq!(run(&folder, &["plan", "--after", "0001_next"]), said(plan));
}
