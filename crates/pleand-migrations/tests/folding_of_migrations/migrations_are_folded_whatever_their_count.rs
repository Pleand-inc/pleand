use crate::histories::{folder_of, lines_of, plan_of};

const MANY: usize = 100_000;

fn each(line: impl Fn(usize) -> String) -> Vec<String> {
    (0..MANY).map(line).collect()
}

#[test]
fn things_100_000_in_ten_migrations() {
    let mut migrations = vec![each(|p| format!("create shop.p{p} Product {{ price: 0 }}"))];
    migrations.extend((0..10).map(|price| {
        let next = price + 1;
        each(|p| format!("update shop.p{p} {{ price: {price} => {next} }}"))
    }));
    let things = each(|p| format!("shop.p{p} cafe24::Product {{ price: 10 }}"));
    let plan = plan_of(&folder_of(&migrations, &things), Some("0001_m"));
    assert_eq!(plan.operations_one_by_one, 10 * MANY);
    let [step] = plan.steps.as_slice() else {
        panic!("{} steps", plan.steps.len());
    };
    assert_eq!(step.operations.len(), MANY);
    assert_eq!(
        step.operations[MANY - 1].operation.to_string(),
        "update shop.p99999 { price: 0 => 10 }"
    );
}

#[test]
fn migrations_10_000() {
    let last = 10_000;
    let mut migrations = vec![vec!["create shop.p Product { price: 0 }".to_owned()]];
    migrations.extend((0..last).map(|price| {
        let next = price + 1;
        vec![format!("update shop.p {{ price: {price} => {next} }}")]
    }));
    let things = [format!("shop.p cafe24::Product {{ price: {last} }}")];
    let plan = plan_of(&folder_of(&migrations, &things), Some("0001_m"));
    assert_eq!(plan.migrations.len(), last);
    let steps: Vec<Vec<String>> = plan.steps.iter().map(lines_of).collect();
    assert_eq!(steps, [["update shop.p { price: 0 => 10000 }"]]);
}

fn parent_of(c: usize) -> String {
    c.checked_sub(1)
        .map_or_else(String::new, |above| format!(", parent: shop.c{above}"))
}

#[test]
fn categories_100_000_each_in_the_one_before_it() {
    let migrations = [
        each(|c| {
            format!(
                "create shop.c{c} Category {{ name: \"A\"{} }}",
                parent_of(c)
            )
        }),
        each(|c| format!("update shop.c{c} {{ name: \"A\" => \"B\" }}")),
        each(|c| {
            let c = MANY - 1 - c;
            format!(
                "delete shop.c{c} Category {{ name: \"B\"{} }}",
                parent_of(c)
            )
        }),
    ];
    let things = each(|c| {
        format!(
            "shop.c{c} cafe24::Category {{ name: \"B\"{} }}",
            parent_of(c)
        )
    });
    let first_two = plan_of(&folder_of(&migrations[..2], &things), None);
    assert_eq!(first_two.steps.len(), 1);
    assert_eq!(first_two.steps[0].operations.len(), MANY);
    assert_eq!(
        first_two.steps[0].operations[1].operation.to_string(),
        "create shop.c1 Category { name: \"B\", parent: shop.c0 }"
    );
    let all = folder_of(&migrations, &[]);
    let last_two = plan_of(&all, Some("0001_m"));
    assert_eq!(last_two.steps.len(), 1);
    assert_eq!(last_two.steps[0].operations.len(), MANY);
    assert_eq!(
        last_two.steps[0].operations[0].operation.to_string(),
        "delete shop.c99999 Category { name: \"A\", parent: shop.c99998 }"
    );
    let whole = plan_of(&all, None);
    assert_eq!(whole.steps.len(), 1);
    assert_eq!(whole.operations().count(), 0);
}
