use pleand_migrations::{Answers, OperationOfAPlan, Plan};

use crate::helpers::{
    example, migrated, plan, rename, shop_with, with_the_files_of, with_the_state_of, written,
};

fn operations_of(plan: &Plan) -> Vec<&OperationOfAPlan> {
    plan.steps
        .iter()
        .flat_map(|step| &step.operations)
        .collect()
}

fn each_with_its_type_and_whether_it_is_sent(plan: &Plan) -> Vec<(String, String, bool)> {
    operations_of(plan)
        .into_iter()
        .map(|planned| {
            (
                planned.operation.to_string(),
                planned.ty.clone(),
                planned.operation.is_sent(),
            )
        })
        .collect()
}

fn sent(operation: &str, ty: &str) -> (String, String, bool) {
    (operation.to_owned(), ty.to_owned(), true)
}

fn not_sent(operation: &str, ty: &str) -> (String, String, bool) {
    (operation.to_owned(), ty.to_owned(), false)
}

fn tees() -> [(String, String, bool); 3] {
    ["S", "M", "L"].map(|size| {
        let made = format!(
            r#"create shop.tee_{size} Product {{ code: "TEE-{size}", name: "티셔츠 {size}", price: 9000, category: shop.tops }}"#
        );
        sent(&made, "Product")
    })
}

#[test]
fn an_environment_that_has_the_first_migration() {
    let plan = plan(&example(), Some("0001_first"));
    assert_eq!(plan.migrations, ["0002_tees"]);
    assert_eq!(plan.operations_one_by_one, 4);
    let change = sent("update shop.shirt { price: 12000 => 13000 }", "Product");
    let mut expected = tees().to_vec();
    expected.push(change);
    assert_eq!(each_with_its_type_and_whether_it_is_sent(&plan), expected);
}

#[test]
fn a_new_environment() {
    let plan = plan(&example(), None);
    assert_eq!(plan.migrations, ["0001_first", "0002_tees"]);
    assert_eq!(plan.operations_one_by_one, 6);
    let mut expected = vec![
        sent(r#"create shop.tops Category { name: "상의" }"#, "Category"),
        sent(
            r#"create shop.shirt Product { code: "SHIRT", name: "기본 셔츠", price: 13000, category: shop.tops }"#,
            "Product",
        ),
    ];
    expected.extend(tees());
    assert_eq!(each_with_its_type_and_whether_it_is_sent(&plan), expected);
}

#[test]
fn an_operation_of_each_kind() {
    let before = shop_with(
        r#"a: cafe24::Category { name: "A" },
d: cafe24::Product { code: "D", name: "D", price: 1, stock: 40 },
e: cafe24::Product { code: "E", name: "E", price: 2 },
f: cafe24::Category { name: "F" },"#,
    );
    let after = shop_with(
        r#"b: cafe24::Category { name: "A" },
c: cafe24::Product { code: "C", name: "C", price: 5 },
d: cafe24::Product { code: "D", name: "D", price: 1 },
e: cafe24::Product { code: "E", name: "E", price: 3, stock: 7 },"#,
    );
    let texts = with_the_state_of(&migrated(&before, "first"), &after);
    let answers = Answers {
        renames: vec![rename("shop.a", "shop.b")],
        deletions: true,
        ..Answers::default()
    };
    let texts = with_the_files_of(&texts, &written(&texts, "each", &answers));
    let plan = plan(&texts, Some("0001_first"));
    assert_eq!(
        each_with_its_type_and_whether_it_is_sent(&plan),
        [
            not_sent("rename shop.a => shop.b", "Category"),
            sent(
                r#"create shop.c Product { code: "C", name: "C", price: 5 }"#,
                "Product"
            ),
            not_sent("update shop.d { stock: 40 => unmanaged }", "Product"),
            sent(
                "update shop.e { price: 2 => 3, stock: unmanaged => 7 }",
                "Product"
            ),
            sent(r#"delete shop.f Category { name: "F" }"#, "Category"),
        ]
    );
    let addresses: Vec<String> = operations_of(&plan)
        .iter()
        .map(|planned| planned.address.to_string())
        .collect();
    assert_eq!(
        addresses,
        ["shop.b", "shop.c", "shop.d", "shop.e", "shop.f"]
    );
}

#[test]
fn nothing_after_the_last_migration() {
    assert_eq!(
        plan(&example(), Some("0002_tees")),
        Plan {
            migrations: Vec::new(),
            operations_one_by_one: 0,
            steps: Vec::new(),
        }
    );
}

#[test]
fn a_change_that_a_later_migration_takes_back() {
    let priced = |price: u8| {
        shop_with(&format!(
            "a: cafe24::Product {{ code: \"A\", name: \"A\", price: {price} }}"
        ))
    };
    let first = migrated(&priced(1), "first");
    let sale = migrated(&with_the_state_of(&first, &priced(2)), "sale");
    let back = migrated(&with_the_state_of(&sale, &priced(1)), "back");
    let plan = plan(&back, Some("0001_first"));
    assert_eq!(plan.migrations, ["0002_sale", "0003_back"]);
    assert_eq!(plan.operations_one_by_one, 2);
    assert_eq!(plan.operations().count(), 0);
}
