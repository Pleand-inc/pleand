use crate::migrations::Migrations;
use crate::setting::{Fate, Setting};

#[test]
fn an_answer_that_does_not_come_and_one_that_says_nothing() {
    for (name, fate) in [
        ("does_not_come", Fate::LostOnItsWay),
        ("says_nothing", Fate::WithoutAnAnswer),
    ] {
        let mut setting = Setting::new(name);
        let mut requests = Vec::new();
        let run = setting.begun(&Migrations::of_the_example());
        let mut fate = Some(fate);

        let stopped = setting.go_on(run, |request| {
            requests.push(request.address.to_string());
            if requests.len() == 3 {
                fate.take().unwrap()
            } else {
                Fate::Answered
            }
        });

        assert_eq!(
            stopped.unwrap_err().message(),
            "`create shop.tee_S` got no answer, and it is not known what became of it. The next run finds out"
        );
        assert_eq!(requests, ["shop.tops", "shop.shirt", "shop.tee_S"]);
        assert_eq!(
            setting
                .database
                .column("select address from pleand.things order by 1"),
            ["shop.shirt", "shop.tops"]
        );
        assert_eq!(
            setting.database.one("select address from pleand.request"),
            "shop.tee_S"
        );
    }
}
