use pleand_engine::{Body, Value};

use crate::migrations::{Migrations, SHIRT, TOPS};
use crate::setting::{message_of_the_refusal, Fate, Setting};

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
        (
            "update pleand.things set after = '0001_first' where address = 'shop.tee_S'",
            "the records hold `shop.tee_S`, which none of their migrations makes",
        ),
        (
            "delete from pleand.migrations where name = '0002_tees';
             delete from pleand.things where address <> 'shop.shirt'",
            "the records hold `shop.shirt`, which none of their migrations makes",
        ),
    ];
    for (place, (change, message)) in changes.into_iter().enumerate() {
        let copy = setting.copy(&place.to_string());
        copy.database.execute(change);
        assert_eq!(message_of_the_refusal(copy.read(&migrations)), message);
    }

    let deleted = migrations.then("deleted", &[]);
    setting.carry_out(&deleted).unwrap();
    setting
        .database
        .execute("update pleand.things set is_there = true where address = 'shop.shirt'");
    assert_eq!(
        message_of_the_refusal(setting.read(&deleted)),
        "the records say that `shop.shirt` is there, and after `0003_deleted` it is gone"
    );
}

#[test]
fn a_row_that_the_tool_did_not_write_so() {
    let mut setting = Setting::new("not_written_so");
    let migrations = Migrations::of_the_example();
    setting.stopped_at(&migrations, ("create shop.tee_S", Fate::CutBefore));
    let changes = [
        (
            "update pleand.targets set fields = '[1]'",
            "shop",
            "invalid type: sequence, expected a map at line 1 column 0",
        ),
        (
            "update pleand.things set assigned = '[1]' where address = 'shop.shirt'",
            "shop.shirt",
            "invalid type: sequence, expected a map at line 1 column 0",
        ),
        (
            "update pleand.things set address = 'shirt' where address = 'shop.shirt'",
            "shirt",
            "it is no address",
        ),
        (
            "update pleand.request set kind = 'move'",
            "shop.tee_S",
            "`move` is no kind of a request",
        ),
        (
            "update pleand.request set kind = 'delete'",
            "shop.tee_S",
            "no migration gives the request without an answer",
        ),
    ];
    let priced = migrations.then("priced", &[TOPS, &SHIRT.replace("12000", "14000")]);
    let mut changing = Setting::new("change_not_written_so");
    changing.carry_out(&migrations).unwrap();
    changing.stopped_at(&priced, ("update shop.shirt", Fate::CutBefore));
    let no_request = "no migration gives the request without an answer";
    let of_a_change = [
        (
            "update pleand.request set there = '[]'",
            "shop.shirt",
            no_request,
        ),
        (
            "update pleand.request set there = jsonb_set(there, '{0,field}', '\"stock\"')",
            "shop.shirt",
            no_request,
        ),
    ];
    let settings = changes.map(|change| (&setting, &migrations, change));
    let changing = of_a_change.map(|change| (&changing, &priced, change));
    for (place, (setting, migrations, (change, row, reason))) in
        settings.into_iter().chain(changing).enumerate()
    {
        let copy = setting.copy(&place.to_string());
        copy.database.execute(change);
        assert_eq!(
            message_of_the_refusal(copy.read(migrations)),
            format!("the row of `{row}` in the records is not as this tool writes it: {reason}")
        );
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
