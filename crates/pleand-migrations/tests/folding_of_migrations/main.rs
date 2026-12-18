#![cfg(test)]

#[path = "../helpers/fields.rs"]
mod fields;
#[path = "../helpers/mod.rs"]
mod helpers;
#[path = "../helpers/sum.rs"]
mod sum;

mod a_folded_row_of_migrations_gives_the_state_that_they_give_one_by_one;
mod a_step_starts_from_what_each_thing_has;
mod a_thing_gets_one_operation_in_a_step;
mod cuts;
mod families;
mod histories;
mod migrations_are_divided_into_steps_where_folding_would_give_another_state;
mod migrations_are_folded_whatever_their_count;
mod service;
mod short_histories;
mod the_operations_of_a_step_stand_in_the_order_of_one_migration;
mod the_renames_of_a_step_are_carried_out_at_once;
