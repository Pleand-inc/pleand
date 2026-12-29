use pleand_project::{plan_in, PlanAfterAMigration};

use crate::helpers::{example, texts, PROJECT};

#[test]
fn a_name_that_no_migration_has() {
    assert_eq!(
        plan_in(&example(), Some("0003_price")),
        Ok(PlanAfterAMigration::NoSuchMigration {
            last: Some("0002_tees".to_owned())
        })
    );
    let without_a_thing = texts(&[("project.pleand", PROJECT)]);
    assert_eq!(
        plan_in(&without_a_thing, Some("0001_first")),
        Ok(PlanAfterAMigration::NoSuchMigration { last: None })
    );
}
