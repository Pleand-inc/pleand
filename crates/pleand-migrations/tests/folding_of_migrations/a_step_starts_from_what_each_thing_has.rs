#![cfg(test)]

use pleand_migrations::{MigrationOfTheRecords, Past, ThingOfTheRecords};

use crate::cuts::{End, Environment};
use crate::families::FAMILIES;
use crate::histories::{lines_of, product, Written};
use crate::short_histories::History;

const MOST_OPERATIONS_BEFORE_A_CUT: usize = 3;
const WITHOUT_A_CUT: usize = usize::MAX;

fn steps_after_a_cut(past: &Past, environment: &Environment) -> Vec<Vec<String>> {
    environment.steps_in(past).iter().map(lines_of).collect()
}

#[test]
fn a_step_of_which_a_part_was_carried_out() {
    let made = [
        product("a", "price: 1"),
        product("b", "price: 2"),
        product("c", "price: 3"),
    ];
    let old = [product("old", "price: 4")];
    let start = Written::with(&old);
    let mut environment = Environment::default();
    assert_eq!(environment.run(&start.past(), WITHOUT_A_CUT), End::Well);
    let past = start.then(&made).past();
    environment.carry_out_only(&past, &[0, 3]);
    assert_eq!(
        steps_after_a_cut(&past, &environment),
        [[
            "create shop.b Product { price: 2 }",
            "create shop.c Product { price: 3 }"
        ]]
    );
}

#[test]
fn a_migration_that_was_added_after_the_cut() {
    let with = |price: i64| {
        let price = format!("price: {price}");
        [product("a", &price), product("b", &price)]
    };
    let start = Written::with(&with(1));
    let mut environment = Environment::default();
    environment.run(&start.past(), WITHOUT_A_CUT);
    let first = start.then(&with(2));
    assert_eq!(environment.run(&first.past(), 1), End::Cut);
    let past = first.then(&with(3)).past();
    assert_eq!(
        steps_after_a_cut(&past, &environment),
        [[
            "update shop.a { price: 2 => 3 }",
            "update shop.b { price: 1 => 3 }"
        ]]
    );
}

#[test]
fn a_thing_that_is_ahead_of_where_folding_divides() {
    let start = Written::with(&[product("a", "price: 1")]);
    let mut environment = Environment::default();
    environment.run(&start.past(), WITHOUT_A_CUT);
    let past = start
        .then(&[product("a", "price: 1, stock: 40")])
        .then(&[product("a", "price: 1"), product("b", "price: 2")])
        .past();
    let divided = environment.steps_in(&past);
    assert_eq!(divided.len(), 2);
    let made = divided[1]
        .operations
        .iter()
        .find(|planned| planned.operation.to_string().starts_with("create shop.b"))
        .unwrap();
    let after = &divided[1].migrations[0];
    let mut records = environment.records();
    for name in divided.iter().flat_map(|step| &step.migrations) {
        records.migrations.push(MigrationOfTheRecords {
            name: name.clone(),
            hash: past.place_and_hash_of(name).unwrap().1.to_owned(),
            is_carried_out: false,
        });
    }
    records.things.push(ThingOfTheRecords {
        origin: made.thing.clone(),
        address: made.address.clone(),
        after: after.clone(),
        is_there: true,
    });

    let steps = past.plan_from(&past.standing_of(&records).unwrap()).steps;

    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].migrations.last(), Some(after));
    assert_eq!(lines_of(&steps[0]), Vec::<String>::new());
}

fn after_each_cut(environment: &Environment, past: &Past) -> Vec<Environment> {
    let mut after_the_cuts = Vec::new();
    for count in 0..=MOST_OPERATIONS_BEFORE_A_CUT {
        let mut environment = environment.clone();
        let end = environment.run(past, count);
        after_the_cuts.push(environment);
        if end == End::Well {
            break;
        }
    }
    after_the_cuts
}

fn assert_that_cuts_change_nothing(history: &History) {
    let pasts = history.pasts();
    let [first, later @ ..] = pasts.as_slice() else {
        panic!("a history without a migration");
    };
    let mut start = Environment::default();
    start.run(first, WITHOUT_A_CUT);
    let mut one_by_one = start.clone();
    for past in later {
        one_by_one.run(past, WITHOUT_A_CUT);
    }
    let assert_the_same_end = |mut environment: Environment| {
        environment.run(later.last().unwrap(), WITHOUT_A_CUT);
        assert_eq!(environment.shown(), one_by_one.shown());
    };
    for (place, past) in later.iter().enumerate() {
        for environment in after_each_cut(&start, past) {
            if later.len() == 2 {
                for past in &later[place..] {
                    let after_two_cuts = after_each_cut(&environment, past);
                    after_two_cuts.into_iter().for_each(assert_the_same_end);
                }
            }
            assert_the_same_end(environment);
        }
    }
}

#[test]
fn every_short_history_of_small_states_with_cuts() {
    for (family, count) in FAMILIES {
        let held = family.count_of_the_histories_that(assert_that_cuts_change_nothing);
        assert_eq!(held, count);
    }
}
