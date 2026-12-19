#![cfg(test)]

use std::path::Path;

use crate::helpers::{replace, run, said};
use crate::shop::{example, first_of_the_example, Shop, Stop};

const OPERATIONS_LEFT: &str = r#"  create shop.tee_M Product { code: "TEE-M", name: "티셔츠 M", price: 9000, category: shop.tops }
  create shop.tee_L Product { code: "TEE-L", name: "티셔츠 L", price: 9000, category: shop.tops }
  update shop.shirt { price: 12000 => 13000 }"#;

const ONE_AHEAD: &str = "1 thing already has the state of a later migration";

#[test]
fn the_time_since_the_last_write() {
    let project = example("the_time_since_the_last_write");
    let mut shop = Shop::new("plan_env_since");
    shop.stop_at(&project, ("create shop.tops", Stop::Cut));
    for (time, words) in [
        ("30 seconds", " seconds ago\n"),
        ("1 minute 10 seconds", " was 1 minute ago\n"),
        ("59 minutes 10 seconds", " was 59 minutes ago\n"),
        ("1 hour", " was 1 hour ago\n"),
        ("23 hours 50 minutes", " was 23 hours ago\n"),
        ("24 hours", " was 1 day ago\n"),
        ("3 days 5 hours", " was 3 days ago\n"),
    ] {
        shop.database.execute(&format!(
            "update pleand.environment set written_at = clock_timestamp() - interval '{time}'"
        ));
        let out = shop.planned(&project).out;
        assert!(out.contains(words), "{time} gave {out}");
    }
}

#[test]
fn a_run_that_was_cut_with_nothing_to_carry_out() {
    let project = example("cut_with_nothing_to_carry_out");
    let mut shop = Shop::new("plan_env_nothing");
    shop.carry_out(&project);
    shop.database
        .execute("update pleand.environment set has_ended = false");

    let out = shop.planned(&project).out;

    assert!(
        out.starts_with(
            "develop: nothing to carry out\nthe last run did not write that it ended: "
        ),
        "{out}"
    );
}

#[test]
fn a_run_that_was_cut_in_the_second_migration() {
    let project = example("cut_in_the_second_migration");
    let mut shop = Shop::new("plan_env_cut");
    shop.carry_out(&first_of_the_example("cut_in_the_second_migration_first"));
    shop.stop_at(&project, ("create shop.tee_M", Stop::Cut));
    shop.database.execute(
        "update pleand.environment set written_at = written_at - interval '3 minutes 5 seconds'",
    );

    assert_eq!(
        shop.planned(&project),
        said(&format!(
            "develop: 1 migration to carry out (0002_tees)
4 operations -> 3 to send
the last run did not write that it ended: it is at work, or it was cut. Its last write was 3 minutes ago
{ONE_AHEAD}
the answer of `create shop.tee_M` is not known, and the next run looks at the service for what became of it first
{OPERATIONS_LEFT}"
        ))
    );
}

#[test]
fn a_refusal_in_the_second_migration() {
    let project = example("a_refusal_in_the_second_migration");
    let mut shop = Shop::new("plan_env_refusal");
    shop.carry_out(&first_of_the_example(
        "a_refusal_in_the_second_migration_first",
    ));
    shop.stop_at(&project, ("create shop.tee_M", Stop::Refused));

    assert_eq!(
        shop.planned(&project),
        said(&format!(
            "develop: 1 migration to carry out (0002_tees)
4 operations -> 3 to send
{ONE_AHEAD}
{OPERATIONS_LEFT}"
        ))
    );
}

fn priced(project: &Path, (from, to): (&str, &str)) {
    replace(&project.join("main.pleand"), from, to);
    let generated = run(project, &["generate", "--name", "price"]);
    assert_eq!(generated.err, "");
}

#[test]
fn a_change_without_an_answer_that_a_later_migration_takes_back() {
    let project = example("a_change_that_is_taken_back");
    let mut shop = Shop::new("plan_env_taken_back");
    shop.carry_out(&project);
    priced(&project, ("13000", "14000"));
    shop.stop_at(&project, ("update shop.shirt", Stop::WithoutAnAnswer));
    priced(&project, ("14000", "13000"));

    assert_eq!(
        shop.planned(&project),
        said(
            "develop: 2 migrations to carry out (0003_price, 0004_price)
2 operations -> 0 to send
the answer of `update shop.shirt` is not known, and the next run looks at the service for what became of it first"
        )
    );
}
