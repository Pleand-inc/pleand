use crate::migrations::{Migrations, FIRST, SHIRT, TEES, TOPS};
use crate::setting::{message_of_the_refusal, Fate, Setting};

fn environment_with(name: &str, migrations: &Migrations) -> Setting {
    let mut setting = Setting::new(name);
    setting.carry_out(migrations).unwrap();
    setting
}

fn other_shirt() -> String {
    SHIRT.replace("12000", "11000")
}

#[test]
fn a_migration_that_was_carried_out() {
    let mut setting = environment_with("carried_out", &Migrations::first_of_the_example());
    let migrations = Migrations::of_the_example();

    setting.stopped_at(&migrations, ("create shop.tee_S", Fate::CutBefore));

    let rows = setting.database.column(
        "select name || ' ' || hash || ' ' || (carried_out_at is not null)::text
         from pleand.migrations order by place",
    );
    let past = migrations.past();
    let hash_of = |name| past.place_and_hash_of(name).unwrap().1.to_owned();
    assert_eq!(
        rows,
        [
            format!("{FIRST} {} true", hash_of(FIRST)),
            format!("{TEES} {} false", hash_of(TEES)),
        ]
    );
}

#[test]
fn migrations_that_were_changed_after_they_were_carried_out() {
    let setting = environment_with("changed", &Migrations::of_the_example());
    let second_changed = Migrations::first_of_the_example().then("tees", &[TOPS, &other_shirt()]);
    let both_changed = Migrations::default()
        .then("first", &[TOPS, &other_shirt()])
        .then("tees", &[TOPS, SHIRT]);

    for (migrations, name) in [(second_changed, TEES), (both_changed, FIRST)] {
        assert_eq!(
            message_of_the_refusal(setting.read(&migrations)),
            format!("`{name}` was carried out with other text than the folder has")
        );
    }
}

#[test]
fn a_checkout_that_lacks_a_migration() {
    let setting = environment_with("lacks", &Migrations::of_the_example());

    assert_eq!(
        message_of_the_refusal(setting.read(&Migrations::first_of_the_example())),
        "the environment has `0002_tees` and the folder does not"
    );
}

#[test]
fn a_migration_of_another_branch_that_was_carried_out_first() {
    let setting = environment_with("branch", &Migrations::of_the_example());
    let of_both_branches = Migrations::first_of_the_example()
        .then("price", &[TOPS, &other_shirt()])
        .then("tees", &[TOPS, SHIRT]);

    assert_eq!(
        message_of_the_refusal(setting.read(&of_both_branches)),
        "the environment has `0002_tees` and the folder does not"
    );
}

#[test]
fn records_that_lack_an_earlier_migration() {
    let setting = environment_with("earlier", &Migrations::of_the_example());
    setting
        .database
        .execute("delete from pleand.migrations where name = '0001_first'");

    assert_eq!(
        message_of_the_refusal(setting.read(&Migrations::of_the_example())),
        "the environment has `0002_tees` and lacks `0001_first`, which stands before it in the folder"
    );
}

#[test]
fn a_migration_that_a_cut_run_had_begun() {
    let mut setting = environment_with("begun", &Migrations::first_of_the_example());
    setting.stopped_at(
        &Migrations::of_the_example(),
        ("create shop.tee_S", Fate::CutBefore),
    );
    let with_other_text = Migrations::first_of_the_example().then("tees", &[TOPS, &other_shirt()]);

    assert_eq!(
        message_of_the_refusal(setting.read(&with_other_text)),
        "`0002_tees` was carried out with other text than the folder has"
    );
}
