#![cfg(test)]

mod helpers;
#[path = "../runs/mod.rs"]
mod runs;

mod a_file_that_cannot_be_read_or_written_is_told;
mod a_project_with_a_fault_gets_no_migration;
mod a_run_that_was_cut_leaves_a_folder_that_is_told_or_no_change;
mod another_command_line_of_generate_prints_the_usage_and_ends_with_2;
mod pleand_generate_writes_the_next_migration_of_a_project;
mod the_command_asks_nothing_and_says_each_answer_that_it_lacks;
mod when_nothing_differs_the_command_writes_nothing;
