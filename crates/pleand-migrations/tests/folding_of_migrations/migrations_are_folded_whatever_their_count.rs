use pleand_migrations::{Folder, History, MigrationFile, Past, Plan, SNAPSHOT};

use crate::sum::sum_that_fits;

const MANY: usize = 100_000;

fn name_of(number: usize) -> String {
    format!("{number:04}_m")
}

fn folder_of(migrations: &[Vec<String>], things: &[String]) -> Folder {
    let mut last = "nothing".to_owned();
    let mut files = Vec::new();
    for (place, operations) in migrations.iter().enumerate() {
        let name = name_of(place + 1);
        let text = format!(
            "migration {name}\nafter {last}\n\n{}\n",
            operations.join("\n")
        );
        files.push((name.clone(), text.into_bytes()));
        last = name;
    }
    let snapshot = format!("snapshot {last}\n\n{}\n", things.join("\n"));
    files.push((SNAPSHOT.to_owned(), snapshot.into_bytes()));
    let named: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let sum = sum_that_fits(&named).into_bytes();
    let snapshot = files.pop().map(|(_, bytes)| bytes);
    Folder {
        migrations: files
            .into_iter()
            .map(|(name, bytes)| MigrationFile { name, bytes })
            .collect(),
        snapshot,
        sum: Some(sum),
    }
}

fn plan_of(folder: &Folder, after: Option<&str>) -> Plan {
    let past = Past::of(folder, &History::of(folder).unwrap()).unwrap();
    past.plan_after(after).unwrap()
}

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
    assert_eq!(step.len(), MANY);
    assert_eq!(
        step[MANY - 1].to_string(),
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
    let steps: Vec<Vec<String>> = plan
        .steps
        .iter()
        .map(|step| step.iter().map(ToString::to_string).collect())
        .collect();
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
    assert_eq!(first_two.steps[0].len(), MANY);
    assert_eq!(
        first_two.steps[0][1].to_string(),
        "create shop.c1 Category { name: \"B\", parent: shop.c0 }"
    );
    let all = folder_of(&migrations, &[]);
    let last_two = plan_of(&all, Some("0001_m"));
    assert_eq!(last_two.steps.len(), 1);
    assert_eq!(last_two.steps[0].len(), MANY);
    assert_eq!(
        last_two.steps[0][0].to_string(),
        "delete shop.c99999 Category { name: \"A\", parent: shop.c99998 }"
    );
    assert_eq!(plan_of(&all, None).steps, [[]]);
}
