#![cfg(test)]

mod helpers;
#[path = "../runs/in_a_folder.rs"]
mod runs;
#[path = "../../../pleand-migrations/tests/helpers/sum.rs"]
mod sum;

mod the_faults_are_those_of_the_command_as_data;
mod the_files_stand_in_the_order_of_their_paths_however_they_are_given;
mod what_keeps_a_migration_from_being_made_is_told_as_data;
