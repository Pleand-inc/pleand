use crate::migrations::{Migrations, SHIRT, TOPS};
use crate::setting::{reading, sending, Fate, Setting};

const CARRIED_OUT: &str =
    "select name from pleand.migrations where carried_out_at is not null order by place";

const NOTHING: [&str; 0] = [];

#[test]
fn the_example_project_in_a_new_environment() {
    let mut setting = Setting::new("example");
    let migrations = Migrations::of_the_example();

    setting.carry_out(&migrations).unwrap();

    let makings = [
        "create shop.tops",
        "create shop.shirt",
        "create shop.tee_S",
        "create shop.tee_M",
        "create shop.tee_L",
    ];
    assert_eq!(setting.service.received_in_short(), makings);
    assert_eq!(
        setting.database.column(CARRIED_OUT),
        ["0001_first", "0002_tees"]
    );

    setting.carry_out(&migrations).unwrap();

    assert_eq!(setting.service.received_in_short(), makings);
}

#[test]
fn operations_that_the_service_does_not_see() {
    let product = |name: &str, fields: &str| format!("shop.{name} cafe24::Product {{ {fields} }}");
    let (other, with_stock) = ("code: \"A\"", "code: \"B\", stock: 5");
    let first = Migrations::default().then(
        "first",
        &[&product("old", other), &product("shirt", with_stock)],
    );
    let second = first.then_renamed(
        "second",
        (
            &[("shop.old", "shop.new")],
            &[&product("new", other), &product("shirt", "code: \"B\"")],
        ),
    );
    let mut setting = Setting::new("not_seen");
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();

    setting.carry_out(&second).unwrap();

    assert_eq!(setting.service.received_in_short(), NOTHING);
    assert_eq!(
        setting
            .database
            .column("select address || ' ' || fields::text from pleand.things order by 1"),
        ["shop.new {\"code\": \"A\"}", "shop.shirt {\"code\": \"B\"}"]
    );
    assert_eq!(
        setting.database.column(CARRIED_OUT),
        ["0001_first", "0002_second"]
    );
}

#[test]
fn a_step_without_an_operation() {
    let sale = SHIRT.replace("12000", "9000");
    let second = Migrations::first_of_the_example()
        .then("tees", &[TOPS, SHIRT, "shop.tee cafe24::Product { }"]);
    let fourth = second
        .then("sale", &[TOPS, &sale, "shop.tee cafe24::Product { }"])
        .then("back", &[TOPS, SHIRT, "shop.tee cafe24::Product { }"]);
    let mut setting = Setting::new("no_operation");
    setting.carry_out(&second).unwrap();
    setting.service.forget_what_was_received();

    setting.carry_out(&fourth).unwrap();

    assert_eq!(setting.service.received_in_short(), NOTHING);
    assert_eq!(
        setting.database.column(CARRIED_OUT),
        ["0001_first", "0002_tees", "0003_sale", "0004_back"]
    );
    assert_eq!(setting.read(&fourth).unwrap().plan().migrations, NOTHING);
}

#[test]
fn two_steps() {
    let first = Migrations::default().then("first", &["shop.sale cafe24::Product { }"]);
    let third = first
        .then("without", &[])
        .then("with", &["shop.sale cafe24::Category { }"]);
    let mut setting = Setting::new("two_steps");
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();

    let whole = reading(setting.begun(&third));
    let answer = setting.service.read(whole.what());
    let deletion = sending(whole.answered(answer));
    let answer = setting
        .service
        .carry_out(deletion.request_within_its_time().unwrap());
    let making = sending(deletion.answered(answer));

    assert_eq!(
        setting.database.column(CARRIED_OUT),
        ["0001_first", "0002_without"]
    );
    let answer = setting
        .service
        .carry_out(making.request_within_its_time().unwrap());
    setting
        .go_on(making.answered(answer), |_| Fate::Answered)
        .unwrap();
    assert_eq!(
        setting.service.received_in_short(),
        ["delete shop.sale", "create shop.sale"]
    );
    assert_eq!(
        setting.database.column(CARRIED_OUT),
        ["0001_first", "0002_without", "0003_with"]
    );
}
