#![cfg(test)]

use std::fs;
use std::thread;

use pleand_state::OnDrift;

use super::model::{folder, gone_through, quint, shown, simulated};
use super::replay::{End, Replay};
use super::trace::Trace;
use crate::migrations::Migrations;
use crate::setting::{Fate, Setting};

fn product(name: &str, fields: &str) -> String {
    format!("shop.{name} cafe24::Product {{ code: \"{name}\", {fields} }}")
}

fn category(name: &str, shown: &str) -> String {
    format!("shop.{name} cafe24::Category {{ name: \"{shown}\" }}")
}

fn first() -> Migrations {
    Migrations::default().then(
        "first",
        &[
            &category("tops", "상의"),
            &product("shirt", "price: 1, category: shop.tops"),
            "shop.old cafe24::Product { price: 1, stock: 5 }",
            "shop.sale cafe24::Product { price: 1 }",
        ],
    )
}

fn in_two_steps() -> Migrations {
    let second = first().then_renamed(
        "second",
        (
            &[("shop.old", "shop.kept")],
            &[
                &category("tops", "윗옷"),
                &product("shirt", "price: 2, category: shop.tops"),
                "shop.kept cafe24::Product { price: 2 }",
                &product("coat", "price: 1, category: shop.tops"),
            ],
        ),
    );
    second.then(
        "third",
        &[
            &category("sale", "할인"),
            &category("tops", "윗옷"),
            &product("shirt", "price: 2, category: shop.sale"),
            "shop.kept cafe24::Product { price: 3 }",
        ],
    )
}

fn in_order(mut requests: Vec<String>) -> Vec<String> {
    requests.sort();
    requests
}

#[test]
fn a_program_that_ends_at_each_place() {
    let migrations = in_two_steps();
    let mut setting = Setting::new("each_place");
    setting.carry_out(&first()).unwrap();
    setting.service.forget_what_was_received();
    let mut whole = setting.copy("whole");
    whole.carry_out(&migrations).unwrap();
    let requests = whole.service.received_in_short();
    let count = requests.len();
    assert!(count >= 8, "{requests:?}");
    assert_eq!(whole.read(&migrations).unwrap().plan().steps.len(), 0);

    for place in 0..=2 * count {
        let mut cut = setting.copy(&format!("cut_{place}"));
        let is_sent = place % 2 == 1;
        if place == 2 * count {
            drop(cut.begun(&migrations));
        } else {
            let mut sent = 0;
            let stopped = cut.carry_out_with(&migrations, |_| {
                sent += 1;
                match (sent > place / 2, is_sent) {
                    (true, true) => Fate::CutAfter,
                    (true, false) => Fate::CutBefore,
                    (false, _) => Fate::Answered,
                }
            });
            assert!(stopped.is_err());
        }

        cut.carry_out(&migrations).unwrap();

        assert_eq!(cut.service.shown(), whole.service.shown(), "{place}");
        assert_eq!(
            cut.database.rows_without_their_times(),
            whole.database.rows_without_their_times(),
            "{place}"
        );
        assert_eq!(
            in_order(cut.service.received_in_short()),
            in_order(requests.clone()),
            "{place}"
        );
    }
}

fn is_gone_through(module: &str) {
    let output = gone_through(module);
    assert!(output.status.success(), "{}", shown(&output));
    assert!(shown(&output).contains("No violation found"));
}

#[test]
fn every_state_of_the_model() {
    for module in ["fails", "reverts", "ignores"] {
        is_gone_through(module);
    }
}

#[test]
fn paths_of_the_model_with_more_faults_and_more_changes_by_a_person() {
    for module in ["failsAtMore", "revertsAtMore", "ignoresAtMore"] {
        let safe = simulated(module, "safe");
        assert!(safe.status.success(), "{}", shown(&safe));

        let good_ends = simulated(module, "noRunEndsWellAfterEachFault");
        assert!(
            shown(&good_ends).contains("Invariant violated"),
            "{}",
            shown(&good_ends)
        );
    }
}

#[test]
fn each_safeguard_taken_away_from_the_model() {
    let modules = [
        "withoutTheNote",
        "withoutTheLook",
        "withoutTheWait",
        "withoutTheTime",
        "withoutTheNumber",
        "withoutTheOrder",
        "withoutTheReading",
        "withoutTheReadingOfALostChange",
    ];
    for module in modules {
        let output = simulated(module, "safe");
        assert!(
            shown(&output).contains("Invariant violated"),
            "{module}: {}",
            shown(&output)
        );
    }
    let output = gone_through("withoutWhatMayHaveBeenThere");
    assert!(
        shown(&output).contains("found a counterexample"),
        "{}",
        shown(&output)
    );
}

const PATHS: usize = 300;

fn replayed((module, on_drift): (&str, OnDrift)) -> Replay {
    let folder = folder(module);
    let output = quint(
        &folder,
        "run",
        &[
            &format!("--main={module}"),
            "--mbt",
            "--max-samples=5000",
            "--max-steps=40",
            &format!("--n-traces={PATHS}"),
            "--seed=1",
            "--out-itf=path_{seq}.itf.json",
        ],
    );
    assert!(output.status.success(), "{}", shown(&output));
    let files: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|end| end == "json"))
        .collect();
    assert_eq!(files.len(), PATHS);
    let mut replay = Replay::new(&module.to_lowercase(), on_drift);
    for file in files {
        replay.go_through(&Trace::read(&file, module));
    }
    replay
}

#[test]
fn the_paths_of_the_model_in_the_code() {
    let modules = [
        ("failsOnFreshReadings", OnDrift::Fail),
        ("revertsOnFreshReadings", OnDrift::Revert),
        ("ignoresOnFreshReadings", OnDrift::Ignore),
    ];
    let replays = thread::scope(|scope| {
        let replays = modules.map(|module| scope.spawn(move || replayed(module)));
        replays.map(|replay| replay.join().unwrap())
    });

    for act in [
        "merge", "edit", "tick", "arrive", "vanish", "begin", "look", "compare", "read", "write",
        "answer", "refuse", "lose", "cut",
    ] {
        let count: usize = replays
            .iter()
            .filter_map(|replay| replay.acts.get(act))
            .sum();
        assert!(count > 20, "{act} happened {count} times");
    }
    for end in [
        End::Good,
        End::Refused,
        End::WithoutAnAnswer,
        End::Replaced,
        End::Differs,
    ] {
        let count: usize = replays
            .iter()
            .filter_map(|replay| replay.ends.get(&end))
            .sum();
        assert!(count > 5, "{end:?} happened {count} times");
    }
}
