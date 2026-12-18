#![cfg(test)]

use std::thread;
use std::time::Duration;

use pleand_engine::{Run, Sending, Times};

use crate::migrations::Migrations;
use crate::setting::{message_of_the_end, sending, Setting};

type Sleep = fn((&mut Setting, Sending)) -> Run;

const SHORT: Times = Times {
    to_go_out: Duration::from_millis(50),
    on_its_way: Duration::from_mins(1),
};

fn sleeps_before_the_request_goes_out((setting, sending): (&mut Setting, Sending)) -> Run {
    thread::sleep(setting.times.to_go_out);
    assert!(sending.request_within_its_time().is_none());
    sending.did_not_go_out()
}

fn sleeps_after_the_answer((setting, sending): (&mut Setting, Sending)) -> Run {
    let request = sending.request_within_its_time().unwrap().clone();
    let answer = setting.service.carry_out(&request);
    sending.answered(answer)
}

#[test]
fn a_run_that_was_asleep() {
    let migrations = Migrations::of_the_example();
    let places: [(&str, Sleep); 2] = [
        ("asleep_before", sleeps_before_the_request_goes_out),
        ("asleep_after", sleeps_after_the_answer),
    ];
    for (name, sleeps) in places {
        let mut setting = Setting::new(name);
        let usual = setting.times;
        if name == "asleep_before" {
            setting.times = SHORT;
        }
        let first = sending(setting.begun(&migrations));
        let asleep = sleeps((&mut setting, first));
        setting.times = usual;
        setting.carry_out(&migrations).unwrap();
        let rows = setting.database.every_row();

        let message = message_of_the_end(asleep);

        assert_eq!(message, "another run has taken over this environment");
        assert_eq!(setting.database.every_row(), rows);
        assert_eq!(
            setting.service.received_in_short(),
            [
                "create shop.tops",
                "create shop.shirt",
                "create shop.tee_S",
                "create shop.tee_M",
                "create shop.tee_L"
            ]
        );
    }
}
