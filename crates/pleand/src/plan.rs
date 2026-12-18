use std::env;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use pleand_engine::{
    authorities_of_the_web, AddressOfTheRecords, EnvironmentOfTheRecords, Kind, LastRun,
};
use pleand_migrations::{Operation, Past, Plan};
use pleand_state::{Address, Environment};
use pleand_types::Provider;

use crate::comparison::comparison_without_changes;
use crate::migrations::printed_fault;
use crate::stop::Stop;

const MOST_NAMES_IN_A_LINE: usize = 10;

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

const NOTHING_TO_CARRY_OUT: &str = "nothing to carry out";

pub enum Start {
    AfterAMigration(Option<String>),
    OfAnEnvironment(String),
}

pub struct PlanOf {
    pub folder: PathBuf,
    pub start: Start,
}

fn counted(count: &impl fmt::Display, one: &str) -> String {
    let count = count.to_string();
    let ending = if count == "1" { "" } else { "s" };
    format!("{count} {one}{ending}")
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

fn shown(plan: &Plan, what_the_records_tell: Vec<String>) -> String {
    if plan.migrations.is_empty() {
        return [vec![NOTHING_TO_CARRY_OUT.to_owned()], what_the_records_tell]
            .concat()
            .join("\n");
    }
    let operations: Vec<&Operation> = plan.operations().collect();
    let sent = operations.iter().filter(|one| one.is_sent()).count();
    let mut lines = vec![
        format!(
            "{} to carry out ({})",
            counted(&plan.migrations.len(), "migration"),
            in_short(&plan.migrations)
        ),
        format!(
            "{} -> {sent} to send",
            counted(&plan.operations_one_by_one, "operation")
        ),
    ];
    lines.extend(what_the_records_tell);
    lines.extend(operations.into_iter().map(line_of));
    lines.join("\n")
}

fn in_words(time: Duration) -> String {
    let seconds = time.as_secs();
    match seconds {
        0..MINUTE => counted(&seconds, "second"),
        MINUTE..HOUR => counted(&(seconds / MINUTE), "minute"),
        HOUR..DAY => counted(&(seconds / HOUR), "hour"),
        DAY.. => counted(&(seconds / DAY), "day"),
    }
}

fn line_of_the_last_run(last_run: LastRun) -> Option<String> {
    match last_run {
        LastRun::None | LastRun::Ended => None,
        LastRun::NotEnded {
            since_its_last_write,
        } => Some(format!(
            "the last run did not write that it ended: it is at work, or it was cut. Its last write was {} ago",
            in_words(since_its_last_write)
        )),
    }
}

fn line_of_the_things_ahead(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some(String::from(
            "1 thing already has the state of a later migration",
        )),
        count => Some(format!(
            "{count} things already have the state of a later migration"
        )),
    }
}

fn line_of_a_request((kind, address): (Kind, &Address)) -> String {
    let what_is_next = match kind {
        Kind::Create => "looks for the thing first",
        Kind::Update | Kind::Delete => "sends it again first",
    };
    format!("the answer of `{kind} {address}` is not known, and the next run {what_is_next}")
}

fn shown_records(records: &EnvironmentOfTheRecords) -> String {
    let lines = [
        line_of_the_last_run(records.last_run()),
        line_of_the_things_ahead(records.count_of_the_things_ahead()),
        records.request_without_an_answer().map(line_of_a_request),
    ];
    shown(records.plan(), lines.into_iter().flatten().collect())
}

fn told(failure: &impl fmt::Display) -> Stop {
    Stop::Faults(vec![format!("error: {failure}\n")])
}

fn no_such_environment(wanted: &str, environments: &[Environment]) -> Stop {
    let names: Vec<String> = environments
        .iter()
        .map(|environment| format!("`{}`", environment.name))
        .collect();
    let what_there_is = match names.split_last() {
        None => String::from("none"),
        Some((last, [])) => last.clone(),
        Some((last, others)) => format!("{} and {last}", others.join(", ")),
    };
    told(&format!(
        "the project has no environment `{wanted}`, and it has {what_there_is}"
    ))
}

fn records_of(environment: Environment, past: Past) -> Result<EnvironmentOfTheRecords, Stop> {
    let variable = &environment.variable_of_the_records;
    let store = AddressOfTheRecords::read(variable, env::var_os(variable))
        .and_then(|address| address.connected(authorities_of_the_web()))
        .map_err(|failure| told(&failure))?;
    EnvironmentOfTheRecords::read(store, environment, past).map_err(|failure| told(&failure))
}

fn no_such_migration(named: &str, last: Option<&str>) -> Stop {
    let what_there_is = match last {
        Some(last) => format!("the last one is `{last}`"),
        None => String::from("it has none"),
    };
    told(&format!(
        "the folder has no migration `{named}`, and {what_there_is}"
    ))
}

pub fn planned(command: &PlanOf, providers: &[Provider]) -> Result<String, Stop> {
    let comparison = comparison_without_changes(&command.folder, providers)?;
    let past = Past::of(&comparison.folder, &comparison.history)
        .map_err(|fault| printed_fault(&comparison.folder, &fault))?;
    match &command.start {
        Start::AfterAMigration(after) => {
            let after = after.as_deref();
            match past.standing_after(after) {
                Some(standing) => Ok(shown(&past.plan_from(&standing), Vec::new())),
                None => Err(no_such_migration(
                    after.unwrap_or_default(),
                    past.name_of_the_last(),
                )),
            }
        }
        Start::OfAnEnvironment(name) => {
            let mut environments = comparison.environments;
            match environments.iter().position(|one| one.name == *name) {
                Some(place) => {
                    let records = records_of(environments.swap_remove(place), past)?;
                    Ok(format!("{name}: {}", shown_records(&records)))
                }
                None => Err(no_such_environment(name, &environments)),
            }
        }
    }
}
