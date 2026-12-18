use crate::helpers::{faults, folder_of_the_test, repository, run, write, PROJECT};

#[test]
fn a_migration_that_the_folder_does_not_have() {
    assert_eq!(
        run(
            &repository(),
            &["plan", "examples/shop", "--after", "0003_price"]
        ),
        faults(
            "error: the folder has no migration `0003_price`, and the last one is `0002_tees`\n"
        )
    );
}

#[test]
fn a_folder_without_a_migration() {
    let folder = folder_of_the_test("a_folder_without_a_migration");
    write(&folder, &[("project.pleand", PROJECT)]);
    assert_eq!(
        run(&folder, &["plan", "--after", "0001_first"]),
        faults("error: the folder has no migration `0001_first`, and it has none\n")
    );
}
