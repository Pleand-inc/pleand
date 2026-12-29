#![cfg(test)]

use std::fs;

use pleand_migrations::{
    Answers, Difference, FaultOfTheFolder, Folder, History, Migration, MigrationFile, NewFile,
    Past, Plan, SNAPSHOT, SUM,
};

use crate::helpers::{agreed, providers, things};
use crate::sum::sum_that_fits;

pub const TOPS: &str = "shop.tops cafe24::Category { name: \"상의\" }";

pub const SHIRT: &str = "shop.shirt cafe24::Product { code: \"SHIRT\", name: \"기본 셔츠\", price: 12000, category: shop.tops }";

pub const SHIRT_WITH_ANOTHER_PRICE: &str = "shop.shirt cafe24::Product { code: \"SHIRT\", name: \"기본 셔츠\", price: 13000, category: shop.tops }";

pub const TEES: [&str; 3] = [
    "shop.tee_S cafe24::Product { code: \"TEE-S\", name: \"티셔츠 S\", price: 9000, category: shop.tops }",
    "shop.tee_M cafe24::Product { code: \"TEE-M\", name: \"티셔츠 M\", price: 9000, category: shop.tops }",
    "shop.tee_L cafe24::Product { code: \"TEE-L\", name: \"티셔츠 L\", price: 9000, category: shop.tops }",
];

pub fn history_of(folder: &Folder) -> History {
    History::of(folder).unwrap_or_else(|fault| panic!("{folder:?} gave {fault}"))
}

pub fn fault_of(folder: &Folder) -> FaultOfTheFolder {
    match History::of(folder) {
        Ok(history) => panic!("{folder:?} gave {history:?}"),
        Err(fault) => fault,
    }
}

pub fn with_a_sum_that_fits(folder: Folder) -> Folder {
    let mut files: Vec<(&str, &[u8])> = folder
        .migrations
        .iter()
        .map(|file| (file.name.as_str(), file.bytes.as_slice()))
        .collect();
    files.push((SNAPSHOT, folder.snapshot.as_ref().unwrap()));
    Folder {
        sum: Some(sum_that_fits(&files).into_bytes()),
        ..folder
    }
}

pub fn example_with_the_second_migration(text: &str) -> Folder {
    let mut folder = folder_of_the_example();
    folder.migrations[1] = migration("0002_tees", text);
    with_a_sum_that_fits(folder)
}

pub fn plan_of(folder: &Folder, after: Option<&str>) -> Plan {
    match Past::of(folder, &history_of(folder)) {
        Ok(past) => past.plan_from(&past.standing_after(after).unwrap()),
        Err(fault) => panic!("{folder:?} gave {fault}"),
    }
}

pub fn fault_of_going_through(folder: &Folder) -> FaultOfTheFolder {
    match Past::of(folder, &history_of(folder)) {
        Ok(past) => panic!("{folder:?} gave {:?}", past.name_of_the_last()),
        Err(fault) => fault,
    }
}

pub fn files_after(folder: &Folder, name: &str, after: &[&str]) -> [NewFile; 3] {
    let history = history_of(folder);
    let before = history.things_after_the_last();
    let difference = Difference::between(before, things(after), &providers()).unwrap();
    let answers = Answers {
        no_other_rename: true,
        ..agreed()
    };
    let migration = Migration {
        name: history.name_of_the_next(name),
        operations: difference.operations(&answers).unwrap(),
    };
    history.files_with(&migration, &difference)
}

pub fn migration(name: &str, text: &str) -> MigrationFile {
    MigrationFile {
        name: name.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

pub fn folder_with(folder: &Folder, files: [NewFile; 3]) -> Folder {
    let [new, snapshot, sum] = files;
    assert_eq!((snapshot.name.as_str(), sum.name.as_str()), (SNAPSHOT, SUM));
    let name = new.name.strip_suffix(MigrationFile::ENDING).unwrap();
    let mut migrations = folder.migrations.clone();
    migrations.push(migration(name, &new.text));
    Folder {
        migrations,
        snapshot: Some(snapshot.text.into_bytes()),
        sum: Some(sum.text.into_bytes()),
    }
}

pub fn folder_after(states: &[(&str, &[&str])]) -> Folder {
    states
        .iter()
        .fold(Folder::default(), |folder, (name, after)| {
            let files = files_after(&folder, name, after);
            folder_with(&folder, files)
        })
}

pub fn folder_of_the_example() -> Folder {
    let mut tees = vec![TOPS, SHIRT_WITH_ANOTHER_PRICE];
    tees.extend(TEES);
    folder_after(&[("first", &[TOPS, SHIRT]), ("tees", &tees)])
}

pub fn file_of_the_example(name: &str) -> String {
    let folder = env!("CARGO_MANIFEST_DIR");
    let path = format!("{folder}/../../examples/shop/migrations/{name}");
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

pub fn text_of(bytes: Option<&Vec<u8>>) -> String {
    String::from_utf8(bytes.unwrap().clone()).unwrap()
}

pub fn replaced(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(text.contains(from));
    text.replacen(from, to, 1).into_bytes()
}
