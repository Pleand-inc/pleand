use crate::migrations::{Migrations, SHIRT, TOPS};
use crate::setting::{sending, Fate, Setting};

const REQUEST: &str = "select kind || ' ' || address || ' ' || after || ' '
    || (written_at between clock_timestamp() - interval '1 minute' and clock_timestamp())::text
from pleand.request";

#[test]
fn a_run_that_stops_before_a_request_goes_out() {
    let mut setting = Setting::new("stops_before");
    let migrations = Migrations::of_the_example();

    setting.stopped_at(&migrations, ("create shop.tee_S", Fate::CutBefore));

    assert_eq!(
        setting.database.column(
            "select address || ' ' || assigned::text from pleand.things order by written_at"
        ),
        ["shop.tops {\"number\": 28}", "shop.shirt {\"number\": 29}"]
    );
    assert_eq!(
        setting.database.one(REQUEST),
        "create shop.tee_S 0002_tees true"
    );

    setting.carry_out(&migrations).unwrap();
    assert_eq!(setting.database.column(REQUEST), [""; 0]);
    let changed = migrations.then("price", &[TOPS, &SHIRT.replace("12000", "1")]);
    setting.stopped_at(&changed, ("update shop.shirt", Fate::CutBefore));
    assert_eq!(
        setting.database.one(REQUEST),
        "update shop.shirt 0003_price true"
    );
    setting.stopped_at(&changed, ("delete shop.tee_S", Fate::CutBefore));
    assert_eq!(
        setting.database.one(REQUEST),
        "delete shop.tee_S 0003_price true"
    );
}

#[test]
fn the_answer_of_one_request_and_the_next_request() {
    let mut setting = Setting::new("together");
    let first = sending(setting.begun(&Migrations::of_the_example()));
    let mut next = first;
    for _ in 0..2 {
        let answer = setting
            .service
            .carry_out(next.request_within_its_time().unwrap());
        next = sending(next.answered(answer));
    }

    let transaction_of = |row: &str| {
        let query = format!("select xmin::text from pleand.{row}");
        setting.database.one(&query)
    };
    assert_eq!(
        transaction_of("things where address = 'shop.shirt'"),
        transaction_of("request where address = 'shop.tee_S'")
    );
    assert_ne!(
        transaction_of("things where address = 'shop.tops'"),
        transaction_of("things where address = 'shop.shirt'")
    );
}
