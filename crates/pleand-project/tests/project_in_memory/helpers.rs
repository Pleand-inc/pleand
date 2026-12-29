#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use pleand_migrations::{Answers, Plan, Rename};
use pleand_project::{
    address_of, next_migration_in, plan_in, things_in, Fault, NameOfAMigration, NewMigration,
    NextMigration, PlanAfterAMigration, Texts,
};
use pleand_state::{FieldOfAThing, Thing};
use pleand_syntax::line_and_column_of;

pub const PROJECT: &str = "environment develop { records: postgres(secret(\"A\")), shop: cafe24::Shop { mall: \"m\", app: secret(\"B\") } }\n";

const STATE_OF_THE_FIRST_MIGRATION: &str = r#"let tops = cafe24::Category { name: "상의" }
manage shop {
  tops,
  shirt: cafe24::Product { code: "SHIRT", name: "기본 셔츠", price: 12000, category: tops },
}
"#;

#[derive(Debug, PartialEq, Eq)]
pub struct EachAnswer {
    pub things: Result<Vec<Thing>, Vec<Fault>>,
    pub next_migration: Result<NextMigration, Vec<Fault>>,
    pub plan: Result<PlanAfterAMigration, Vec<Fault>>,
}

pub fn folder_of_the_example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/shop")
}

pub fn texts(files: &[(&str, &str)]) -> Texts {
    files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
        .collect()
}

pub fn example() -> Texts {
    [
        "main.pleand",
        "project.pleand",
        "migrations/0001_first.migration",
        "migrations/0002_tees.migration",
        "migrations/snapshot",
        "migrations/sum",
    ]
    .into_iter()
    .map(|path| {
        let bytes = fs::read(folder_of_the_example().join(path)).unwrap();
        (path.to_owned(), bytes)
    })
    .collect()
}

pub fn with(texts: &Texts, files: &[(&str, &str)]) -> Texts {
    let mut texts = texts.clone();
    texts.extend(self::texts(files));
    texts
}

pub fn with_another(texts: &Texts, file: &str, (from, to): (&str, &str)) -> Texts {
    let text = String::from_utf8(texts[file].clone()).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from} in {text}");
    with(texts, &[(file, &text.replace(from, to))])
}

pub fn example_with_the_price(price: &str) -> Texts {
    with_another(&example(), "main.pleand", ("13000", price))
}

pub fn shop_with(entries: &str) -> Texts {
    texts(&[
        ("project.pleand", PROJECT),
        ("main.pleand", &format!("manage shop {{\n{entries}\n}}\n")),
    ])
}

pub fn categories(entries: &[(&str, &str)]) -> String {
    let entries: Vec<String> = entries
        .iter()
        .map(|(entry, name)| format!("  {entry}: cafe24::Category {{ name: \"{name}\" }},\n"))
        .collect();
    entries.concat()
}

pub fn name(written: &str) -> NameOfAMigration {
    NameOfAMigration::read(written).unwrap()
}

pub fn rename(from: &str, to: &str) -> Rename {
    Rename {
        from: address_of(from).unwrap(),
        to: address_of(to).unwrap(),
    }
}

pub fn next(texts: &Texts, name: Option<&str>, answers: &Answers) -> NextMigration {
    next_migration_in(texts, name.map(self::name).as_ref(), answers).unwrap()
}

pub fn written(texts: &Texts, name: &str, answers: &Answers) -> NewMigration {
    match next(texts, Some(name), answers) {
        NextMigration::Written(migration) => migration,
        other @ (NextMigration::Refused(_)
        | NextMigration::NothingDiffers
        | NextMigration::AnswersMissing(_)) => panic!("{other:?}"),
    }
}

pub fn with_the_files_of(texts: &Texts, migration: &NewMigration) -> Texts {
    let mut texts = texts.clone();
    for file in &migration.files {
        texts.insert(file.name.clone(), file.text.clone().into_bytes());
    }
    texts
}

pub fn migrated(texts: &Texts, name: &str) -> Texts {
    with_the_files_of(texts, &written(texts, name, &Answers::default()))
}

pub fn with_the_state_of(texts: &Texts, state: &Texts) -> Texts {
    let mut texts = texts.clone();
    texts.insert("main.pleand".to_owned(), state["main.pleand"].clone());
    texts
}

pub fn changed_after_the_first_migration(before: &[(&str, &str)], after: &[(&str, &str)]) -> Texts {
    let before = migrated(&shop_with(&categories(before)), "first");
    with_the_state_of(&before, &shop_with(&categories(after)))
}

pub fn example_before_its_second_migration() -> Texts {
    let example = example();
    let first = texts(&[
        (
            "project.pleand",
            std::str::from_utf8(&example["project.pleand"]).unwrap(),
        ),
        ("main.pleand", STATE_OF_THE_FIRST_MIGRATION),
    ]);
    let first = migrated(&first, "first");
    let migration = "migrations/0001_first.migration";
    assert_eq!(first[migration], example[migration]);
    with_the_state_of(&first, &example)
}

pub fn plan(texts: &Texts, after: Option<&str>) -> Plan {
    match plan_in(texts, after).unwrap() {
        PlanAfterAMigration::Plan(plan) => plan,
        PlanAfterAMigration::NoSuchMigration { last } => panic!("the last one is {last:?}"),
    }
}

pub fn each_answer(texts: &Texts) -> EachAnswer {
    EachAnswer {
        things: things_in(texts),
        next_migration: next_migration_in(texts, Some(&name("next")), &Answers::default()),
        plan: plan_in(texts, None),
    }
}

pub fn files_of(faults: &[Fault]) -> Vec<&str> {
    faults.iter().map(|fault| fault.file.as_str()).collect()
}

pub fn places_of(faults: &[Fault], texts: &Texts) -> Vec<String> {
    faults
        .iter()
        .map(|fault| {
            let place = line_and_column_of(fault, &texts[&fault.file]).unwrap();
            format!("{}:{}:{}", fault.file, place.line, place.column)
        })
        .collect()
}

pub fn thing_at(things: &[Thing], address: &str) -> Thing {
    things
        .iter()
        .find(|thing| thing.address.to_string() == address)
        .unwrap()
        .clone()
}

pub fn price_of(things: &[Thing], address: &str) -> Option<FieldOfAThing> {
    thing_at(things, address)
        .fields
        .into_iter()
        .find_map(|(name, value)| (name == "price").then_some(value))
}
