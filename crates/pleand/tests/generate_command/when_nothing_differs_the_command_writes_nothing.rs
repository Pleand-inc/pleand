use crate::helpers::{
    files_of_the_migrations, folder_of_the_test, generate_the_first, run, said, write_the_state,
};

const NOTHING: &str = "nothing to write: the migrations hold the state of the project";

#[test]
fn a_second_run() {
    let folder = folder_of_the_test("a_second_run");
    generate_the_first(&folder, &[("a", "A")]);
    let files = files_of_the_migrations(&folder);
    let with_answers = ["generate", "--name", "again", "--delete", "--no-rename"];
    assert_eq!(run(&folder, &with_answers), said(NOTHING));
    assert_eq!(run(&folder, &["generate"]), said(NOTHING));
    assert_eq!(files_of_the_migrations(&folder), files);
}

#[test]
fn a_project_without_a_thing() {
    let folder = folder_of_the_test("a_project_without_a_thing");
    write_the_state(&folder, &[]);
    assert_eq!(
        run(&folder, &["generate", "--name", "first"]),
        said(NOTHING)
    );
    assert!(!folder.join("migrations").exists());
}
