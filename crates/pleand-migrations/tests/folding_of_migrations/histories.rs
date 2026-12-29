#![cfg(test)]

use pleand_migrations::{
    Answers, Difference, Folder, History, Migration, MigrationFile, Operation, Past, Plan, Rename,
    StepOfAPlan, SNAPSHOT,
};
use pleand_state::Thing;

use crate::helpers::{agreed, providers, rename, things};
use crate::sum::sum_that_fits;

fn name_of(number: usize) -> String {
    format!("{number:04}_m")
}

pub fn folder_of(migrations: &[Vec<String>], things: &[String]) -> Folder {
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

pub fn past_of(folder: &Folder) -> Past {
    match Past::of(folder, &History::of(folder).unwrap()) {
        Ok(past) => past,
        Err(fault) => panic!("{folder:?} gave {fault}"),
    }
}

pub fn plan_of(folder: &Folder, after: Option<&str>) -> Plan {
    let past = past_of(folder);
    past.plan_from(&past.standing_after(after).unwrap())
}

pub fn lines_of(step: &StepOfAPlan) -> Vec<String> {
    step.operations
        .iter()
        .map(|planned| planned.operation.to_string())
        .collect()
}

pub fn operations_of(step: &StepOfAPlan) -> Vec<Operation> {
    step.operations
        .iter()
        .map(|planned| planned.operation.clone())
        .collect()
}

pub struct Next {
    pub folder: Folder,
    pub operations: Vec<Operation>,
}

pub fn next(folder: &Folder, after: Vec<Thing>, renames: Vec<Rename>) -> Next {
    let history = History::of(folder).unwrap();
    let before = history.things_after_the_last();
    let difference = Difference::between(before, after, &providers()).unwrap();
    let answers = Answers {
        renames,
        no_other_rename: true,
        ..agreed()
    };
    let migration = Migration {
        name: history.name_of_the_next("m"),
        operations: difference.operations(&answers).unwrap(),
    };
    let [file, snapshot, sum] = history.files_with(&migration, &difference);
    let mut migrations = folder.migrations.clone();
    migrations.push(MigrationFile {
        name: migration.name,
        bytes: file.text.into_bytes(),
    });
    Next {
        folder: Folder {
            migrations,
            snapshot: Some(snapshot.text.into_bytes()),
            sum: Some(sum.text.into_bytes()),
        },
        operations: migration.operations,
    }
}

pub fn plan_after_the_first(folder: &Folder) -> Plan {
    plan_of(folder, Some("0001_m"))
}

pub fn category(name: &str, fields: &str) -> String {
    format!("shop.{name} cafe24::Category {{ {fields} }}")
}

pub fn product(name: &str, fields: &str) -> String {
    format!("shop.{name} cafe24::Product {{ {fields} }}")
}

pub struct Written {
    folder: Folder,
}

impl Written {
    pub fn with(lines: &[String]) -> Self {
        Self {
            folder: Folder::default(),
        }
        .then(lines)
    }

    pub fn then(self, lines: &[String]) -> Self {
        self.then_renamed(&[], lines)
    }

    pub fn then_renamed(self, renames: &[(&str, &str)], lines: &[String]) -> Self {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let renames = renames.iter().map(|(from, to)| rename(from, to)).collect();
        Self {
            folder: next(&self.folder, things(&lines), renames).folder,
        }
    }

    pub fn past(&self) -> Past {
        past_of(&self.folder)
    }

    pub fn steps(&self) -> Vec<Vec<String>> {
        let steps = plan_after_the_first(&self.folder).steps;
        steps.iter().map(lines_of).collect()
    }

    pub fn only_step(&self) -> Vec<String> {
        let mut steps = self.steps();
        assert_eq!(steps.len(), 1, "{steps:?}");
        steps.remove(0)
    }
}
