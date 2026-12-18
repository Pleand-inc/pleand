use pleand_state::{FieldOfAThing, Target};

use crate::migrations::{Migrations, SHIRT, TOPS};
use crate::setting::{environment, message_of_the_refusal, shop, Setting};

#[test]
fn a_block_that_was_taken_out_and_an_environment_without_its_target() {
    let first = Migrations::default().then("first", &[TOPS, "old.coat cafe24::Product { }"]);
    let mut setting = Setting::new("taken_out");
    let old = Target {
        name: "old".to_owned(),
        ..shop()
    };
    setting.environment.targets.push(old);
    setting.carry_out(&first).unwrap();
    let (rows, things) = (setting.database.every_row(), setting.service.shown());

    setting.environment = environment("develop");
    let read = setting.read(&first.then("without", &[TOPS]));

    assert_eq!(
        message_of_the_refusal(read),
        "the environment `develop` names no target `old`, and the migrations to carry out change things there"
    );
    assert_eq!(setting.database.every_row(), rows);
    assert_eq!(setting.service.shown(), things);
}

#[test]
fn each_kind_of_records_that_are_refused() {
    let first = Migrations::first_of_the_example();
    let migrations = Migrations::of_the_example();
    let mut setting = Setting::new("each_kind");
    setting.carry_out(&first).unwrap();
    let changes = [
        "update pleand.environment set form = 2",
        "update pleand.environment set name = 'main'",
        "update pleand.migrations set hash = 'other'",
        "update pleand.targets set fields = '{\"mall\": \"other\"}'",
        "delete from pleand.things where address = 'shop.shirt'",
    ];
    for (place, change) in changes.into_iter().enumerate() {
        let copy = setting.copy(&place.to_string());
        copy.database.execute(change);
        let rows = copy.database.every_row();

        assert!(copy.read(&migrations).is_err(), "{change}");

        assert_eq!(copy.database.every_row(), rows);
    }
    setting.environment.targets[0].fields[0].1 = FieldOfAThing::Text("other".to_owned());
    assert!(setting
        .read(&migrations.then("price", &[TOPS, SHIRT]))
        .is_err());
}
