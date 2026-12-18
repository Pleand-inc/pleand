use std::fs;

use crate::helpers::{
    copy_of_the_example, faults, folder_of_the_test, lines, make_the_sum_fit,
    not_as_it_was_written, replace, run, said,
};

const MIGRATIONS: [&str; 2] = ["0001_first", "0002_tees"];

#[test]
fn a_state_that_no_migration_holds() {
    let folder = folder_of_the_test("a_state_that_no_migration_holds_and_its_plan");
    copy_of_the_example(&folder.join("shop"));
    replace(&folder.join("shop/main.pleand"), "13000", "14000");
    let checked = run(&folder, &["check", "shop"]);
    assert_eq!(checked.status, Some(1));
    assert!(checked.err.contains("changes that no migration holds"));
    assert_eq!(
        run(&folder, &["plan", "shop", "--after", "nothing"]),
        checked
    );
}

#[test]
fn a_migration_that_was_changed() {
    let folder = folder_of_the_test("a_migration_that_was_changed");
    copy_of_the_example(&folder);
    replace(
        &folder.join("migrations/0001_first.migration"),
        "12000",
        "12001",
    );
    assert_eq!(
        run(&folder, &["plan", "--after", "0002_tees"]),
        faults(&not_as_it_was_written("0001_first.migration"))
    );
}

#[test]
fn a_migration_that_does_not_fit() {
    let folder = folder_of_the_test("a_migration_that_does_not_fit");
    copy_of_the_example(&folder);
    let migration = folder.join("migrations/0002_tees.migration");
    let line = "update shop.gone { price: 12000 => 13000 }";
    replace(
        &migration,
        "update shop.shirt { price: 12000 => 13000 }",
        line,
    );
    make_the_sum_fit(&folder, &MIGRATIONS);
    assert_eq!(
        run(&folder, &["plan", "--after", "0002_tees"]),
        faults(&lines(&[
            "error: the operation does not fit the ones before it: nothing is at `shop.gone`",
            " --> migrations/0002_tees.migration:7:1",
            line,
            "^^^^^^",
        ]))
    );
}

#[test]
fn a_migration_that_cannot_be_read_and_a_snapshot_that_the_migrations_do_not_give() {
    let folder = folder_of_the_test(
        "a_migration_that_cannot_be_read_and_a_snapshot_that_the_migrations_do_not_give",
    );
    let not_read = folder.join("not_read");
    copy_of_the_example(&not_read);
    let first = not_read.join("migrations/0001_first.migration");
    let text = fs::read_to_string(&first).unwrap();
    fs::write(&first, format!("{text}move shop.a\n")).unwrap();

    let not_given = folder.join("not_given");
    copy_of_the_example(&not_given);
    replace(
        &not_given.join("migrations/0002_tees.migration"),
        "name: \"티셔츠 S\", price: 9000",
        "name: \"티셔츠 S\", price: 9001",
    );

    let cases = [
        (
            not_read,
            lines(&[
                "error: expected `rename`, `create`, `update` or `delete`",
                " --> migrations/0001_first.migration:6:1",
                "move shop.a",
                "^^^^",
            ]),
        ),
        (
            not_given,
            lines(&[
                "error: the migrations give another state at `shop.tee_S`",
                " --> migrations/snapshot",
            ]),
        ),
    ];
    for (project, fault) in cases {
        make_the_sum_fit(&project, &MIGRATIONS);
        assert_eq!(
            run(&project, &["check"]),
            said("checked 2 files, which manage 5 things, and 2 migrations")
        );
        assert_eq!(
            run(&project, &["plan", "--after", "nothing"]),
            faults(&fault)
        );
    }
}
