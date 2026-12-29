#![cfg(test)]

#[path = "../../../pleand-engine/tests/engine/database.rs"]
mod database;
mod helpers;
#[path = "../runs/mod.rs"]
mod runs;
mod shop;
#[path = "../../../pleand-migrations/tests/helpers/sum.rs"]
mod sum;

mod a_project_with_a_fault_gets_no_plan;
mod an_operation_that_the_service_does_not_see_is_told_apart;
mod another_command_line_of_plan_prints_the_usage_and_ends_with_2;
mod pleand_plan_after_prints_what_an_environment_would_get;
mod pleand_plan_env_prints_what_that_environment_would_get;
mod records_that_cannot_be_read_or_are_refused_end_the_command_with_1;
mod the_environment_after_env_is_one_of_the_project;
mod the_migration_after_after_is_one_of_the_folder;
mod what_a_run_that_did_not_carry_out_everything_left_is_told;
mod with_nothing_to_carry_out_the_command_says_so;
