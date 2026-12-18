#![cfg(test)]

use std::thread;
use std::time::Duration;

use pleand_engine::{Sending, Times};

use crate::migrations::Migrations;
use crate::setting::{sending, Fate, Setting};

const TIMES: Times = Times {
    to_go_out: Duration::from_millis(400),
    on_its_way: Duration::from_mins(1),
};

const REQUEST: &str = "select kind || ' ' || address from pleand.request";
const TIME_OF_THE_REQUEST: &str = "select written_at::text from pleand.request";

fn after_its_time(sending: Sending) -> Sending {
    assert!(sending.request_within_its_time().is_some());
    thread::sleep(TIMES.to_go_out);
    assert!(sending.request_within_its_time().is_none());
    sending
}

#[test]
fn a_computer_that_slept_before_a_request_went_out() {
    let mut setting = Setting::new("slept");
    setting.times = TIMES;
    let migrations = Migrations::default().then("first", &["shop.shirt cafe24::Product { }"]);
    let slept = after_its_time(sending(setting.begun(&migrations)));
    let first_time = setting.database.one(TIME_OF_THE_REQUEST);

    let again = sending(slept.did_not_go_out());

    assert_eq!(setting.database.one(REQUEST), "create shop.shirt");
    assert!(setting.database.one(TIME_OF_THE_REQUEST) > first_time);
    setting
        .go_on(again.did_not_go_out(), |_| Fate::Answered)
        .unwrap();
    assert_eq!(setting.service.received_in_short(), ["create shop.shirt"]);
}
