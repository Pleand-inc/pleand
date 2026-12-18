#![cfg(test)]

use pleand_migrations::{
    Answers, Difference, Folder, History, Migration, MigrationFile, Operation, Past, Plan, Rename,
};
use pleand_state::Thing;

use crate::helpers::{agreed, providers, rename, things};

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
    let history = History::of(folder).unwrap();
    match Past::of(folder, &history) {
        Ok(past) => past.plan_after(Some("0001_m")).unwrap(),
        Err(fault) => panic!("{folder:?} gave {fault}"),
    }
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

    pub fn steps(&self) -> Vec<Vec<String>> {
        let steps = plan_after_the_first(&self.folder).steps;
        steps
            .iter()
            .map(|step| step.iter().map(ToString::to_string).collect())
            .collect()
    }

    pub fn only_step(&self) -> Vec<String> {
        let mut steps = self.steps();
        assert_eq!(steps.len(), 1, "{steps:?}");
        steps.remove(0)
    }
}
