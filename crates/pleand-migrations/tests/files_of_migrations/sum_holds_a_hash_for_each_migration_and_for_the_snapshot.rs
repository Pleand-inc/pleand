use pleand_migrations::{Folder, MigrationFile, SUM};

use crate::folders::{file_of_the_example, folder_of_the_example, history_of, text_of};

#[test]
fn the_sum_of_the_example_project() {
    let sum = text_of(folder_of_the_example().sum.as_ref());
    let names: Vec<&str> = sum
        .lines()
        .map(|line| line.split_once(' ').unwrap().0)
        .collect();
    assert_eq!(names, ["0001_first", "0002_tees", "snapshot"]);
    assert_eq!(sum, file_of_the_example(SUM));
    assert!(sum.starts_with(
        "0001_first b09cb40eba8700ca9607f6cfa1a87bea862976ef7aeb9f543b312dbe5176bb81\n"
    ));
}

fn with_carriage_returns(bytes: &[u8]) -> Vec<u8> {
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    text.replace('\n', "\r\n").into_bytes()
}

#[test]
fn a_folder_that_git_wrote_on_windows() {
    let folder = folder_of_the_example();
    let on_windows = Folder {
        migrations: folder
            .migrations
            .iter()
            .map(|file| MigrationFile {
                name: file.name.clone(),
                bytes: with_carriage_returns(&file.bytes),
            })
            .collect(),
        snapshot: folder.snapshot.as_deref().map(with_carriage_returns),
        sum: folder.sum.as_deref().map(with_carriage_returns),
    };
    assert_ne!(on_windows, folder);
    assert_eq!(history_of(&on_windows), history_of(&folder));
}
