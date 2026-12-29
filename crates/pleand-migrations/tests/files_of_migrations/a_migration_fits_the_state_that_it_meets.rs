use pleand_syntax::Placed;

use crate::folders::{
    example_with_the_second_migration, fault_of_going_through, folder_after, folder_of_the_example,
    plan_of, text_of, SHIRT, TOPS,
};

#[test]
fn the_migrations_of_the_example_project() {
    let after_the_first = folder_after(&[("first", &[TOPS, SHIRT])]);
    let example = folder_of_the_example();
    assert_eq!(after_the_first.migrations[0], example.migrations[0]);
    assert!(text_of(after_the_first.snapshot.as_ref()).contains("price: 12000"));
    for (folder, last) in [(after_the_first, "0001_first"), (example, "0002_tees")] {
        assert_eq!(plan_of(&folder, Some(last)).migrations, [""; 0]);
    }
}

#[test]
fn an_operation_that_does_not_fit() {
    let shirt_that_costs = |price: i64| {
        format!(
            "delete shop.shirt Product {{ code: \"SHIRT\", name: \"기본 셔츠\", price: {price}, category: shop.tops }}"
        )
    };
    let cases = [
        (
            "create shop.shirt Category { }".to_owned(),
            "`shop.shirt` is taken by another thing",
        ),
        (
            "rename shop.tops => shop.shirt".to_owned(),
            "`shop.shirt` is taken by another thing",
        ),
        (
            "rename shop.gone => shop.b".to_owned(),
            "nothing is at `shop.gone`",
        ),
        (
            "update shop.gone { price: 1 => 2 }".to_owned(),
            "nothing is at `shop.gone`",
        ),
        (
            "delete shop.gone Product { }".to_owned(),
            "nothing is at `shop.gone`",
        ),
        (
            "update shop.shirt { price: 12001 => 13000 }".to_owned(),
            "the field `price` of `shop.shirt` is `12000`, and not `12001`",
        ),
        (
            "update shop.shirt { price: unmanaged => 13000 }".to_owned(),
            "the field `price` of `shop.shirt` is `12000`, and not `unmanaged`",
        ),
        (
            "update shop.shirt { stock: 1 => 2 }".to_owned(),
            "the field `stock` of `shop.shirt` is `unmanaged`, and not `1`",
        ),
        (
            "update shop.shirt { category: shop.shirt => shop.tops }".to_owned(),
            "the field `category` of `shop.shirt` is `shop.tops`, and not `shop.shirt`",
        ),
        (
            shirt_that_costs(12001),
            "the field `price` of `shop.shirt` is `12000`, and not `12001`",
        ),
        (
            shirt_that_costs(12000).replace(", category: shop.tops", ""),
            "the field `category` of `shop.shirt` is `shop.tops`, and not `unmanaged`",
        ),
        (
            shirt_that_costs(12000).replace("price", "stock: 4, price"),
            "the field `stock` of `shop.shirt` is `unmanaged`, and not `4`",
        ),
        (
            shirt_that_costs(12000).replace("Product", "Category"),
            "`shop.shirt` is a `Product`, and not a `Category`",
        ),
        (
            "create shop.b Product { category: shop.gone }".to_owned(),
            "a field refers to `shop.gone`, where nothing is",
        ),
        (
            "update shop.shirt { category: shop.tops => shop.gone }".to_owned(),
            "a field refers to `shop.gone`, where nothing is",
        ),
        (
            "delete shop.tops Category { name: \"상의\" }".to_owned(),
            "`shop.shirt` still refers to `shop.tops`",
        ),
    ];
    for (operation, message) in cases {
        let text = format!(
            "migration 0002_tees\nafter 0001_first\n\ncreate shop.other Category {{ }}\n{operation}\ncreate shop.last Category {{ }}\n"
        );
        let fault = fault_of_going_through(&example_with_the_second_migration(&text));
        assert_eq!(fault.file, "0002_tees.migration");
        assert_eq!(
            fault.to_string(),
            format!("the operation does not fit the ones before it: {message}")
        );
        let span = fault.span().unwrap();
        assert_eq!(span.start, text.find(&operation).unwrap(), "{operation}");
        assert_eq!(
            text.get(span.start..span.end),
            operation.split(' ').next(),
            "{operation}"
        );
    }
}

#[test]
fn a_thing_that_two_others_refer_to_is_deleted_after_both_left_it() {
    let two_leave_it = "create shop.new Category { }\ncreate shop.b Product { category: shop.tops }\nupdate shop.shirt { category: shop.tops => shop.new }\nupdate shop.b { category: shop.tops => unmanaged }\ndelete shop.tops Category { name: \"상의\" }\n";
    let with = |operations: &str| {
        let text = format!("migration 0002_tees\nafter 0001_first\n\n{operations}");
        fault_of_going_through(&example_with_the_second_migration(&text))
    };
    assert_eq!(with(two_leave_it).file, "snapshot");
    let one_stays =
        two_leave_it.replace("update shop.b { category: shop.tops => unmanaged }\n", "");
    assert!(with(&one_stays)
        .to_string()
        .ends_with("`shop.b` still refers to `shop.tops`"));
}
