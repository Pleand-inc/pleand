use pleand_engine::Value;
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::service::text;
use crate::setting::{Fate, Setting};

const THERE: &str = "select there::text from pleand.request";

fn priced(price: i64) -> Migrations {
    Migrations::default().then("first", &[&product("a", &format!("price: {price}"))])
}

#[test]
fn a_price_of_the_tool_and_a_name_of_a_person() {
    let first = Migrations::default().then("first", &[&product("a", "name: \"old\"")]);
    let second = first.then("second", &[&product("a", "name: \"old\", price: 12000")]);
    let both = second.then("both", &[&product("a", "name: \"new\", price: 13000")]);
    let mut setting = Setting::with("tool_and_person", OnDrift::Ignore);
    setting.carry_out(&second).unwrap();
    setting.a_person_sets("shop.a", ("name", text("by hand")));

    let sending = setting.begun(&both);
    let sending = setting.read_before_a_request(sending);
    let time = setting
        .database
        .one("select written_at::text from pleand.request");
    let answer = setting
        .service
        .carry_out(sending.request_within_its_time().unwrap());
    setting
        .go_on(sending.answered(answer), |_| Fate::Answered)
        .unwrap();

    assert_eq!(
        setting.kept(),
        [
            "shop.a name \"by hand\" of a person 0003_both",
            "shop.a price 12000 of the tool 0003_both",
        ]
    );
    assert_eq!(
        setting
            .database
            .column("select written_at::text from pleand.kept"),
        [time.clone(), time]
    );
}

#[test]
fn a_field_that_the_migrations_begin_to_manage() {
    let first = priced(1);
    let with_stock = first.then("stock", &[&product("a", "price: 1, stock: 10")]);
    for (name, there, kept) in [
        ("with_stock", Some(Value::Int(7)), "7"),
        ("without_stock", None, "null"),
    ] {
        let mut setting = Setting::with(name, OnDrift::Ignore);
        setting.carry_out(&first).unwrap();
        if let Some(stock) = there {
            setting.a_person_sets("shop.a", ("stock", stock));
        }

        setting.carry_out(&with_stock).unwrap();

        assert_eq!(
            setting.kept(),
            [format!("shop.a stock {kept} of a person 0002_stock")]
        );
    }
}

#[test]
fn a_run_that_stops_before_its_change_goes_out() {
    let second = priced(1).then("second", &[&product("a", "price: 2")]);
    let mut setting = Setting::with("stops_before", OnDrift::Ignore);
    setting.carry_out(&priced(1)).unwrap();

    setting.stopped_at(&second, ("update shop.a", Fate::CutBefore));

    assert_eq!(
        setting.database.one(THERE),
        "[{\"field\": \"price\", \"value\": 1, \"is_secret\": false, \"is_of_the_tool\": true}]"
    );
    assert_eq!(setting.kept(), [""; 0]);
    setting.carry_out(&second).unwrap();
    assert_eq!(setting.kept(), ["shop.a price 1 of the tool 0002_second"]);
}

#[test]
fn a_value_that_the_tool_had_written_earlier() {
    let second = priced(1).then("second", &[&product("a", "price: 2")]);
    let third = second.then("third", &[&product("a", "price: 3")]);
    let mut setting = Setting::with("written_earlier", OnDrift::Ignore);
    setting.carry_out(&priced(1)).unwrap();
    setting.carry_out(&second).unwrap();
    setting.a_person_sets("shop.a", ("price", Value::Int(1)));

    setting.carry_out(&third).unwrap();

    assert_eq!(
        setting.kept().last().unwrap(),
        "shop.a price 1 of a person 0003_third"
    );
}

#[test]
fn a_value_that_is_there_already() {
    let first = Migrations::default().then("first", &[&product("a", "name: \"old\", price: 1")]);
    let second = first.then("second", &[&product("a", "name: \"new\", price: 2")]);
    let mut setting = Setting::with("there_already", OnDrift::Ignore);
    setting.carry_out(&first).unwrap();
    setting.a_person_sets("shop.a", ("price", Value::Int(2)));

    setting.carry_out(&second).unwrap();

    assert_eq!(
        setting.kept(),
        ["shop.a name \"old\" of the tool 0002_second"]
    );
}

#[test]
fn a_change_that_the_service_refuses() {
    let second = priced(1).then("second", &[&product("a", "price: 2")]);
    let mut setting = Setting::new("change_refused");
    setting.carry_out(&priced(1)).unwrap();

    setting.stopped_at(&second, ("update shop.a", Fate::Refused("no")));

    assert_eq!(setting.kept(), [""; 0]);
    assert_eq!(setting.database.column(THERE), [""; 0]);
}
