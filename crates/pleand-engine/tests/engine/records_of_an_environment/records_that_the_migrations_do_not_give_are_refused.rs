use pleand_engine::{Body, Value};

use crate::migrations::{Migrations, SHIRT, TOPS};
use crate::setting::{message_of_the_refusal, Setting};

#[test]
fn rows_that_a_person_changed() {
    let mut setting = Setting::new("rows");
    let migrations = Migrations::of_the_example();
    setting.carry_out(&migrations).unwrap();
    let changes = [
        (
            "delete from pleand.things where address = 'shop.shirt'",
            "the records lack `shop.shirt`, which their migrations make",
        ),
        (
            "insert into pleand.things select made_in, 'shop.ghost', 'shop.ghost', provider, type,
               fields, assigned, after, is_there, written_at
             from pleand.things where address = 'shop.tops'",
            "the records hold `shop.ghost`, which none of their migrations makes",
        ),
        (
            "update pleand.things set is_there = false where address = 'shop.shirt'",
            "the records say that `shop.shirt` is gone, and after `0002_tees` it is there",
        ),
    ];
    for (place, (change, message)) in changes.into_iter().enumerate() {
        let copy = setting.copy(&place.to_string());
        copy.database.execute(change);
        assert_eq!(message_of_the_refusal(copy.read(&migrations)), message);
    }
}

#[test]
fn a_field_that_a_person_changed_in_the_records() {
    let mut setting = Setting::new("field");
    let first = Migrations::first_of_the_example();
    setting.carry_out(&first).unwrap();
    setting.database.execute(
        "update pleand.things set fields = fields || '{\"price\": 1}' where address = 'shop.shirt'",
    );
    setting.service.forget_what_was_received();

    let named = SHIRT.replace("기본 셔츠", "셔츠");
    setting
        .carry_out(&first.then("name", &[TOPS, &named]))
        .unwrap();

    let [request] = setting.service.received() else {
        panic!("{:?}", setting.service.received());
    };
    let Body::Update { fields, .. } = &request.body else {
        panic!("{request:?}");
    };
    assert_eq!(
        *fields,
        [("name".to_owned(), Value::Text("셔츠".to_owned()))]
    );
    assert_eq!(
        setting.database.one(
            "select (fields ->> 'name') || ' ' || (fields ->> 'price')
             from pleand.things where address = 'shop.shirt'"
        ),
        "셔츠 12000"
    );
}
