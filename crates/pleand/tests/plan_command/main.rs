#![cfg(test)]

mod helpers;
#[path = "../runs/mod.rs"]
mod runs;
#[path = "../../../pleand-migrations/tests/helpers/sum.rs"]
mod sum;

mod a_project_with_a_fault_gets_no_plan;
mod an_operation_that_the_service_does_not_see_is_told_apart;
mod another_command_line_of_plan_prints_the_usage_and_ends_with_2;
mod pleand_plan_after_prints_what_an_environment_would_get;
mod the_migration_after_after_is_one_of_the_folder;
mod with_nothing_to_carry_out_the_command_says_so;
