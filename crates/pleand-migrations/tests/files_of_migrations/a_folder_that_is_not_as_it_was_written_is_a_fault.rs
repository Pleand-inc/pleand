use pleand_migrations::{Folder, History, Problem, SNAPSHOT, SUM};

use crate::folders::{
    fault_of, folder_after, folder_of_the_example, history_of, migration, replaced, text_of,
};

const FIRST: &str = "0001_first.migration";
const TEES: &str = "0002_tees.migration";

const WHAT_A_PERSON_DOES: &str = "Give the folder `migrations` the files that git has, take out of it the files that git does not have, and run `pleand generate` again";

fn changed(change: impl FnOnce(&mut Folder)) -> Folder {
    let mut folder = folder_of_the_example();
    change(&mut folder);
    folder
}

#[test]
fn one_change_of_each_kind() {
    let sum = text_of(folder_of_the_example().sum.as_ref());
    let (first_line, lines_after_it) = sum.split_once('\n').unwrap();
    let first_line_twice = format!("{first_line}\n{first_line}\n{lines_after_it}");
    let another_hash = format!("0001_first {}\n{lines_after_it}", "0".repeat(64));
    let cases = [
        (
            changed(|folder| {
                folder.migrations[0].bytes =
                    replaced(&folder.migrations[0].bytes, "12000", "12001");
            }),
            FIRST,
            Problem::NotAsItWasWritten,
        ),
        (
            changed(|folder| {
                folder.snapshot = Some(replaced(folder.snapshot.as_ref().unwrap(), "9000", "9001"));
            }),
            SNAPSHOT,
            Problem::NotAsItWasWritten,
        ),
        (
            changed(|folder| {
                folder.migrations.pop();
            }),
            TEES,
            Problem::Missing,
        ),
        (
            changed(|folder| {
                folder
                    .migrations
                    .push(migration("0003_more", "migration 0003_more\n"));
            }),
            "0003_more.migration",
            Problem::NotInTheSum,
        ),
        (
            changed(|folder| folder.migrations.push(migration("draft", "a draft\n"))),
            "draft.migration",
            Problem::NotInTheSum,
        ),
        (
            changed(|folder| folder.migrations.push(migration("snapshot", "a draft\n"))),
            "snapshot.migration",
            Problem::NotInTheSum,
        ),
        (changed(|folder| folder.sum = None), SUM, Problem::Missing),
        (
            changed(|folder| folder.snapshot = None),
            SNAPSHOT,
            Problem::Missing,
        ),
        (
            changed(|folder| {
                folder.sum = Some(another_hash.into_bytes());
            }),
            FIRST,
            Problem::NotAsItWasWritten,
        ),
        (
            changed(|folder| {
                folder.sum = Some(first_line_twice.into_bytes());
            }),
            SUM,
            Problem::NotAsItWasWritten,
        ),
        (
            changed(|folder| folder.sum = Some(Vec::new())),
            SUM,
            Problem::NotAsItWasWritten,
        ),
        (
            changed(|folder| folder.sum = Some(b"<<<<<<< HEAD\n".to_vec())),
            SUM,
            Problem::NotAsItWasWritten,
        ),
    ];
    for (folder, file, problem) in cases {
        let fault = fault_of(&folder);
        assert_eq!((fault.file.as_str(), &fault.problem), (file, &problem));
        let message = fault.to_string();
        assert!(message.ends_with(WHAT_A_PERSON_DOES), "{message}");
        let says = if problem == Problem::Missing {
            "the file is missing, and the other files of the folder need it. "
        } else if problem == Problem::NotInTheSum {
            "`sum` does not name this migration. "
        } else {
            "the file is not as `pleand generate` wrote it. "
        };
        assert!(message.starts_with(says), "{message}");
    }
}

#[test]
fn one_file_alone() {
    let whole = folder_of_the_example();
    let alone = [
        (
            Folder {
                migrations: whole.migrations[..1].to_vec(),
                ..Folder::default()
            },
            SUM,
        ),
        (
            Folder {
                snapshot: whole.snapshot.clone(),
                ..Folder::default()
            },
            SUM,
        ),
        (
            Folder {
                sum: whole.sum.clone(),
                ..Folder::default()
            },
            FIRST,
        ),
    ];
    for (folder, file) in alone {
        let fault = fault_of(&folder);
        assert_eq!(
            (fault.file.as_str(), fault.problem),
            (file, Problem::Missing)
        );
    }
}

#[test]
fn two_branches_that_each_wrote_a_migration() {
    let first: &[&str] = &[r#"shop.a cafe24::Category { name: "A" }"#];
    let tees: &[&str] = &[r#"shop.a cafe24::Category { name: "T" }"#];
    let sale: &[&str] = &[r#"shop.a cafe24::Category { name: "S" }"#];
    let winter: &[&str] = &[r#"shop.a cafe24::Category { name: "W" }"#];
    let one = folder_after(&[("first", first), ("tees", tees), ("sale", sale)]);
    let other = folder_after(&[("first", first), ("tees", tees), ("winter", winter)]);
    let line_of = |folder: &Folder, name: &str| {
        let sum = text_of(folder.sum.as_ref());
        let line = sum.lines().find(|line| line.starts_with(name)).unwrap();
        format!("{line}\n")
    };
    let sale = line_of(&one, "0003_sale");
    let winter = line_of(&other, "0003_winter");
    for both in [format!("{sale}{winter}"), format!("{winter}{sale}")] {
        let mut folder = one.clone();
        folder.migrations.push(other.migrations[2].clone());
        let sum = format!(
            "{}{}{both}{}",
            line_of(&one, "0001_first"),
            line_of(&one, "0002_tees"),
            line_of(&one, SNAPSHOT)
        );
        folder.sum = Some(sum.into_bytes());
        let fault = fault_of(&folder);
        assert_eq!(fault.file, "0003_winter.migration");
        assert_eq!(fault.problem, Problem::NotAsItWasWritten);
    }
}

#[test]
fn an_empty_folder() {
    let history = history_of(&Folder::default());
    assert_eq!(history, History::default());
    assert_eq!(history.count_of_the_migrations(), 0);
    assert_eq!(
        history_of(&folder_of_the_example()).count_of_the_migrations(),
        2
    );
}
