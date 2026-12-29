#![cfg(test)]

use std::fs;
use std::path::Path;

use pleand_migrations::{
    Answers, Difference, Folder, History, Migration, MigrationFile, Past, SNAPSHOT, SUM,
};

use crate::helpers::{agreed, providers, rename, things};

pub const FIRST: &str = "0001_first";
pub const TEES: &str = "0002_tees";

pub const TOPS: &str = "shop.tops cafe24::Category { name: \"상의\" }";
pub const SHIRT: &str =
    "shop.shirt cafe24::Product { code: \"SHIRT\", name: \"기본 셔츠\", price: 12000, category: shop.tops }";

pub fn product(name: &str, fields: &str) -> String {
    format!("shop.{name} cafe24::Product {{ {fields} }}")
}

#[derive(Clone, Default)]
pub struct Migrations {
    folder: Folder,
}

impl Migrations {
    pub fn of_the_example() -> Self {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/shop/migrations");
        let read = |file: &str| fs::read(folder.join(file)).unwrap();
        Self {
            folder: Folder {
                migrations: [FIRST, TEES]
                    .map(|name| MigrationFile {
                        name: name.to_owned(),
                        bytes: read(&format!("{name}.migration")),
                    })
                    .into(),
                snapshot: Some(read(SNAPSHOT)),
                sum: Some(read(SUM)),
            },
        }
    }

    pub fn first_of_the_example() -> Self {
        Self::default().then("first", &[TOPS, SHIRT])
    }

    pub fn then(&self, name: &str, lines: &[&str]) -> Self {
        self.then_renamed(name, (&[], lines))
    }

    pub fn then_renamed(&self, name: &str, (renames, lines): (&[(&str, &str)], &[&str])) -> Self {
        let history = History::of(&self.folder).unwrap();
        let difference =
            Difference::between(history.things_after_the_last(), things(lines), &providers())
                .unwrap();
        let answers = Answers {
            renames: renames.iter().map(|(from, to)| rename(from, to)).collect(),
            no_other_rename: true,
            ..agreed()
        };
        let migration = Migration {
            name: history.name_of_the_next(name),
            operations: difference.operations(&answers).unwrap(),
        };
        let [file, snapshot, sum] = history.files_with(&migration, &difference);
        let mut migrations = self.folder.migrations.clone();
        migrations.push(MigrationFile {
            name: migration.name,
            bytes: file.text.into_bytes(),
        });
        Self {
            folder: Folder {
                migrations,
                snapshot: Some(snapshot.text.into_bytes()),
                sum: Some(sum.text.into_bytes()),
            },
        }
    }

    pub fn past(&self) -> Past {
        let history = History::of(&self.folder).unwrap();
        Past::of(&self.folder, &history).unwrap_or_else(|fault| panic!("{fault}"))
    }
}
