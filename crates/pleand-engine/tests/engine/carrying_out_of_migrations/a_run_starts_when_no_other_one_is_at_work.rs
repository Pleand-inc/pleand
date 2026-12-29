use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

use pleand_engine::{Act, Answer, Failure, Request, Run};

use crate::database::Database;
use crate::migrations::Migrations;
use crate::service::Service;
use crate::setting::{
    environment, message_of_the_refusal_to_begin, read_in, sending, Fate, Setting, LIMITS,
};

const AT_WORK: &str = "another run is at work in this environment";
const TAKEN_OVER: &str = "another run has taken over this environment";

type Received = (Request, Sender<Answer>);

#[test]
fn after_a_run_that_ended_and_after_one_that_was_cut() {
    let migrations = Migrations::of_the_example();
    let mut setting = Setting::new("after_a_run");
    setting
        .carry_out(&Migrations::first_of_the_example())
        .unwrap();
    let after_a_good_end = setting.read(&migrations).unwrap();
    assert_eq!(after_a_good_end.time_to_wait(LIMITS), None);
    drop(after_a_good_end);

    setting.stopped_at(&migrations, ("create shop.tee_S", Fate::Refused("no")));
    let after_a_refusal = setting.read(&migrations).unwrap();
    assert_eq!(after_a_refusal.time_to_wait(LIMITS), None);
    drop(after_a_refusal.begin(LIMITS).unwrap());

    let after_a_cut = setting.read(&migrations).unwrap();
    let time = after_a_cut.time_to_wait(LIMITS).unwrap();
    let whole = LIMITS.to_go_out + LIMITS.on_its_way;
    let rest = Duration::from_secs(30);
    let nearly = whole.checked_sub(rest).unwrap();
    assert!(time <= whole && time > nearly, "{time:?}");

    setting.database.let_time_pass(nearly);
    let before_its_time = setting.read(&migrations).unwrap();
    assert!(before_its_time.time_to_wait(LIMITS).is_some());
    assert_eq!(
        message_of_the_refusal_to_begin(before_its_time.begin(LIMITS)),
        AT_WORK
    );

    setting.database.let_time_pass(rest);
    let in_its_time = setting.read(&migrations).unwrap();
    assert_eq!(in_its_time.time_to_wait(LIMITS), None);
    let run = in_its_time.begin(LIMITS).unwrap();
    setting.go_on(run, |_| Fate::Answered).unwrap();
}

#[test]
fn beside_a_run_that_is_at_work() {
    let mut setting = Setting::new("at_work");
    let migrations = Migrations::of_the_example();
    let at_work = sending(setting.begun(&migrations));
    let beside = setting.read(&migrations).unwrap();
    let time = beside.time_to_wait(LIMITS).unwrap();

    let answer = setting
        .service
        .carry_out(at_work.request_within_its_time().unwrap());
    let at_work = sending(at_work.answered(answer));
    setting.database.let_time_pass(time);
    let rows = setting.database.every_row();

    assert_eq!(
        message_of_the_refusal_to_begin(beside.begin(LIMITS)),
        AT_WORK
    );
    assert_eq!(setting.database.every_row(), rows);
    let request = at_work.request_within_its_time().unwrap().clone();
    let answer = setting.service.carry_out(&request);
    setting
        .go_on(at_work.answered(answer), |_| Fate::Answered)
        .unwrap();
}

fn goes_to_its_end(mut run: Run, service: &Sender<Received>) -> Result<(), Failure> {
    loop {
        run = match run.next()? {
            Act::End => return Ok(()),
            Act::Wait(_) | Act::Look(_) | Act::Read(_) => {
                panic!("a new environment holds no request")
            }
            Act::Send(sending) => {
                let request = sending.request_within_its_time().unwrap().clone();
                let (answer, answers) = mpsc::channel();
                service.send((request, answer)).unwrap();
                let answer = answers.recv().unwrap();
                sending.answered(answer)
            }
        };
    }
}

fn runs_at_once(database: &Database) -> (Service, Vec<Result<(), Failure>>) {
    let migrations = Migrations::of_the_example();
    let (sender, receiver) = mpsc::channel::<Received>();
    thread::scope(|scope| {
        let runs = [0, 1].map(|_| {
            let records = read_in(database, environment("develop"), &migrations).unwrap();
            let service = sender.clone();
            scope.spawn(move || goes_to_its_end(records.begin(LIMITS)?, &service))
        });
        drop(sender);
        let mut service = Service::empty();
        for (request, answer) in receiver {
            answer.send(service.carry_out(&request)).unwrap();
        }
        let ends = runs.map(|run| run.join().unwrap());
        (service, ends.into())
    })
}

#[test]
fn two_runs_at_the_same_moment_in_a_new_environment() {
    for round in 0..20 {
        let setting = Setting::new(&format!("same_moment_{round}"));

        let (service, ends) = runs_at_once(&setting.database);

        let (good, other): (Vec<_>, Vec<_>) = ends.into_iter().partition(Result::is_ok);
        assert_eq!(good.len(), 1);
        for end in other {
            let message = end.unwrap_err().to_string();
            assert!(
                [AT_WORK, TAKEN_OVER].contains(&message.as_str()),
                "{message}"
            );
        }
        assert_eq!(service.received().len(), 5);
        assert_eq!(service.shown().len(), 5);
    }
}
