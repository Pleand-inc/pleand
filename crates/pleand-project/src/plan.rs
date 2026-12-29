use pleand_migrations::{Past, Plan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanAfterAMigration {
    Plan(Plan),
    NoSuchMigration { last: Option<String> },
}

#[must_use]
pub fn plan_after(past: &Past, migration: Option<&str>) -> PlanAfterAMigration {
    match past.standing_after(migration) {
        Some(standing) => PlanAfterAMigration::Plan(past.plan_from(&standing)),
        None => PlanAfterAMigration::NoSuchMigration {
            last: past.name_of_the_last().map(ToOwned::to_owned),
        },
    }
}
