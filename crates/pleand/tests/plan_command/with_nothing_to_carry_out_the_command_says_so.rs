use crate::helpers::{folder_of_the_test, generate, repository, run, said, write, PROJECT};

const NOTHING: &str = "nothing to carry out";

#[test]
fn an_environment_that_has_every_migration() {
    let example = ["plan", "examples/shop", "--after", "0002_tees"];
    assert_eq!(run(&repository(), &example), said(NOTHING));
    let folder = folder_of_the_test("an_environment_that_has_every_migration");
    write(&folder, &[("project.pleand", PROJECT)]);
    assert_eq!(run(&folder, &["plan", "--after", "nothing"]), said(NOTHING));
}

#[test]
fn two_migrations_of_which_the_second_takes_the_first_back() {
    let folder = folder_of_the_test("two_migrations_of_which_the_second_takes_the_first_back");
    for name in ["A", "B", "A"] {
        let entry = format!("a: cafe24::Category {{ name: \"{name}\" }},");
        generate(&folder, &entry, &[]);
    }
    assert_eq!(
        run(&folder, &["plan", "--after", "0001_next"]),
        said("2 migrations to carry out (0002_next, 0003_next)\n2 operations -> 0 to send")
    );
}
