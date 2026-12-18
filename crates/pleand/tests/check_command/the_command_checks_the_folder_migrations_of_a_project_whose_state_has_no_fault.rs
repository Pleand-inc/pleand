use crate::helpers::{
    checked, copy_of_the_example, faults, folder_of_the_test, lines, not_as_it_was_written,
    replace, run, said, write, PROJECT,
};

const FILE: &str = "migrations/0002_tees.migration";

#[test]
fn a_migration_that_was_changed_by_hand() {
    let folder = folder_of_the_test("a_migration_that_was_changed_by_hand");
    copy_of_the_example(&folder.join("shop"));
    replace(&folder.join("shop").join(FILE), "13000", "13001");
    assert_eq!(
        run(&folder, &["check", "shop"]),
        faults(&not_as_it_was_written("0002_tees.migration"))
    );
}

#[test]
fn a_fault_of_a_reference_or_of_an_environment_keeps_the_migrations_from_being_checked() {
    let folder = folder_of_the_test(
        "a_fault_of_a_reference_or_of_an_environment_keeps_the_migrations_from_being_checked",
    );
    copy_of_the_example(&folder);
    replace(&folder.join(FILE), "13000", "13001");
    let main = "let a = cafe24::Category { name: \"A\" }\nmanage shop { b: cafe24::Product { code: \"B\", name: \"B\", price: 1, category: a } }\n";
    write(&folder, &[("main.pleand", main)]);
    let of_the_reference = run(&folder, &["check"]);
    assert_eq!(of_the_reference.status, Some(1));
    assert_eq!(of_the_reference.err.matches("error: ").count(), 1);
    assert!(of_the_reference.err.contains(" --> main.pleand:2:"));
    let project = "environment develop { records: postgres(secret(\"A\")) }";
    write(
        &folder,
        &[
            (
                "main.pleand",
                "manage shop { a: cafe24::Category { name: \"A\" } }",
            ),
            ("project.pleand", project),
        ],
    );
    let of_the_environment = run(&folder, &["check"]);
    assert_eq!(of_the_environment.status, Some(1));
    assert_eq!(of_the_environment.err.matches("error: ").count(), 1);
    assert!(of_the_environment.err.contains(" --> project.pleand:1:"));
}

#[test]
fn a_snapshot_that_fits_its_sum_and_holds_a_value_that_is_computed() {
    let folder =
        folder_of_the_test("a_snapshot_that_fits_its_sum_and_holds_a_value_that_is_computed");
    copy_of_the_example(&folder);
    write(
        &folder,
        &[
            ("migrations/snapshot", "snapshot 0002_tees\n\nshop.a cafe24::Product { price: 1 + 1 }\n"),
            ("migrations/sum", "0001_first b09cb40eba8700ca9607f6cfa1a87bea862976ef7aeb9f543b312dbe5176bb81\n0002_tees b135e27599bbe73b334a729e6ebefdae2c45e2435042b9fa04368b99bb38ecc8\nsnapshot 9a1a5ce47bb7695c7863ca3d0a869bcd626298d208a8c745aabbfcad8392047e\n"),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: expected `,` or `}`",
            " --> migrations/snapshot:3:35",
            "shop.a cafe24::Product { price: 1 + 1 }",
            "                                  ^",
        ]))
    );
}

#[test]
fn a_file_beside_the_migrations() {
    let folder = folder_of_the_test("a_file_beside_the_migrations");
    write(
        &folder.join("new"),
        &[
            ("project.pleand", PROJECT),
            ("migrations/README.md", "a file"),
        ],
    );
    assert_eq!(
        run(&folder, &["check", "new"]),
        checked("1 file, which manages 0 things")
    );
    copy_of_the_example(&folder.join("shop"));
    write(
        &folder.join("shop/migrations"),
        &[
            ("README.md", "a file"),
            ("old/0001_first.migration", "a file"),
        ],
    );
    assert_eq!(
        run(&folder, &["check", "shop"]),
        said("checked 2 files, which manage 5 things, and 2 migrations")
    );
}
