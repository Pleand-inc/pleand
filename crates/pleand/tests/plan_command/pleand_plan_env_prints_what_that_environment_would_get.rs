#![cfg(test)]

use std::fs;
use std::path::Path;

use crate::helpers::{repository, run, said};
use crate::shop::{example, first_of_the_example, planned_at, Shop, Stop};

const FILES: [&str; 6] = [
    "main.pleand",
    "project.pleand",
    "migrations/0001_first.migration",
    "migrations/0002_tees.migration",
    "migrations/snapshot",
    "migrations/sum",
];

fn bytes_of_each_file(project: &Path) -> Vec<Vec<u8>> {
    let files = fs::read_dir(project.join("migrations")).unwrap();
    assert_eq!(files.count(), 4);
    FILES
        .map(|file| fs::read(project.join(file)).unwrap())
        .into()
}

fn after(migration: &str) -> String {
    let planned = run(
        &repository(),
        &["plan", "examples/shop", "--after", migration],
    );
    format!("develop: {}", planned.out.trim_end())
}

#[test]
fn a_new_environment_and_one_that_has_the_first_migration() {
    let project = example("a_new_environment_of_plan_env");
    let first = first_of_the_example("the_first_migration_of_plan_env");
    let mut shop = Shop::new("plan_env");

    let of_a_new_environment = shop.planned(&project);

    assert_eq!(of_a_new_environment, said(&after("nothing")));
    assert!(of_a_new_environment
        .out
        .starts_with("develop: 2 migrations to carry out (0001_first, 0002_tees)\n"));
    assert!(!shop.database.has_the_schema());

    shop.carry_out(&first);
    let with_the_first = shop.planned(&project);

    assert_eq!(with_the_first, said(&after("0001_first")));
    assert!(with_the_first
        .out
        .starts_with("develop: 1 migration to carry out (0002_tees)\n"));
}

#[test]
fn an_environment_that_has_every_migration() {
    let project = example("every_migration_of_plan_env");
    let mut shop = Shop::new("plan_env_every");
    shop.carry_out(&project);

    assert_eq!(
        shop.planned(&project),
        said("develop: nothing to carry out")
    );
}

#[test]
fn what_is_there_after_the_command() {
    let project = example("what_is_there_after_plan_env");
    let first = first_of_the_example("what_is_there_after_plan_env_first");
    let mut shop = Shop::new("plan_env_after");
    shop.carry_out(&first);
    let files = bytes_of_each_file(&project);
    for is_cut in [false, true] {
        if is_cut {
            shop.stop_at(&project, ("create shop.tee_M", Stop::Cut));
        }
        let rows = shop.database.every_row();

        let planned = planned_at(&project, &shop.database.address());

        assert_eq!(planned.status, Some(0));
        assert_eq!(shop.database.every_row(), rows);
        assert_eq!(bytes_of_each_file(&project), files);
    }
}
