use std::path::PathBuf;

use pleand_migrations::{Operation, Past, Plan};
use pleand_types::Provider;

use crate::comparison::comparison_without_changes;
use crate::migrations::printed_fault;
use crate::stop::Stop;

const MOST_NAMES_IN_A_LINE: usize = 10;

const NOTHING_TO_CARRY_OUT: &str = "nothing to carry out";

pub struct PlanAfter {
    pub folder: PathBuf,
    pub migration: Option<String>,
}

fn counted(count: usize, one: &str) -> String {
    if count == 1 {
        format!("1 {one}")
    } else {
        format!("{count} {one}s")
    }
}

fn in_short(migrations: &[String]) -> String {
    match migrations.split_at_checked(MOST_NAMES_IN_A_LINE) {
        Some((first, others)) if !others.is_empty() => {
            format!("{} and {} more", first.join(", "), others.len())
        }
        Some(_) | None => migrations.join(", "),
    }
}

fn line_of(operation: &Operation) -> String {
    let mark = if operation.is_sent() {
        ""
    } else {
        " (not sent)"
    };
    format!("  {operation}{mark}")
}

fn shown(plan: &Plan) -> String {
    if plan.migrations.is_empty() {
        return NOTHING_TO_CARRY_OUT.to_owned();
    }
    let operations: Vec<&Operation> = plan.operations().collect();
    let sent = operations.iter().filter(|one| one.is_sent()).count();
    let mut lines = vec![
        format!(
            "{} to carry out ({})",
            counted(plan.migrations.len(), "migration"),
            in_short(&plan.migrations)
        ),
        format!(
            "{} -> {sent} to send",
            counted(plan.operations_one_by_one, "operation")
        ),
    ];
    lines.extend(operations.into_iter().map(line_of));
    lines.join("\n")
}

fn no_such_migration(named: &str, last: Option<&str>) -> Stop {
    let what_there_is = match last {
        Some(last) => format!("the last one is `{last}`"),
        None => String::from("it has none"),
    };
    Stop::Faults(vec![format!(
        "error: the folder has no migration `{named}`, and {what_there_is}\n"
    )])
}

pub fn planned(command: &PlanAfter, providers: &[Provider]) -> Result<String, Stop> {
    let comparison = comparison_without_changes(&command.folder, providers)?;
    let past = Past::of(&comparison.folder, &comparison.history)
        .map_err(|fault| printed_fault(&comparison.folder, &fault))?;
    let after = command.migration.as_deref();
    match past.standing_after(after) {
        Some(standing) => Ok(shown(&past.plan_from(&standing))),
        None => Err(no_such_migration(
            after.unwrap_or_default(),
            past.name_of_the_last(),
        )),
    }
}
