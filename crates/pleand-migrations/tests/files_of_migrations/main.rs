#![cfg(test)]

mod folders;
#[path = "../helpers/mod.rs"]
mod helpers;

mod a_folder_that_is_not_as_it_was_written_is_a_fault;
mod a_migration_file_holds_its_name_the_migration_before_it_and_its_operations;
mod a_value_is_written_as_a_file_of_the_state_writes_it;
mod sum_holds_a_hash_for_each_migration_and_for_the_snapshot;
mod the_number_of_a_migration_counts_up_from_0001;
mod the_snapshot_holds_the_state_after_the_last_migration;
