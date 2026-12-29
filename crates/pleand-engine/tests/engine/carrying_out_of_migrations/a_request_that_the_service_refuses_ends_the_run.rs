use crate::migrations::{Migrations, SHIRT, TOPS};
use crate::setting::{Fate, Setting, LIMITS};

const WORDS: &str = "the name is too long";
const MESSAGE: &str = "the service refused `create shop.tee_M`: the name is too long";

fn tee(size: &str, name: &str) -> String {
    format!("shop.tee_{size} cafe24::Product {{ code: \"TEE-{size}\", name: \"{name}\", price: 9000, category: shop.tops }}")
}

#[test]
fn a_name_that_the_service_does_not_take() {
    let mut setting = Setting::new("refused_name");
    let migrations = Migrations::of_the_example();
    let first = setting.stopped_at(&migrations, ("create shop.tee_M", Fate::Refused(WORDS)));

    assert_eq!(first.message(), MESSAGE);
    assert_eq!(
        setting
            .database
            .column("select address from pleand.things order by written_at"),
        ["shop.tops", "shop.shirt", "shop.tee_S"]
    );
    assert_eq!(
        setting
            .database
            .column("select address from pleand.request"),
        [""; 0]
    );

    setting.service.forget_what_was_received();
    let shirt = SHIRT.replace("12000", "13000");
    let corrected = migrations.then(
        "name",
        &[
            TOPS,
            &shirt,
            &tee("S", "티셔츠 S"),
            &tee("M", "중간"),
            &tee("L", "티셔츠 L"),
        ],
    );
    setting.carry_out(&corrected).unwrap();

    assert_eq!(
        setting.service.received_in_short(),
        ["create shop.tee_M", "create shop.tee_L"]
    );
    let named = format!("{:?}", setting.service.received()[0].body);
    assert!(named.contains("중간"), "{named}");
}

#[test]
fn a_refusal_that_stays() {
    let mut setting = Setting::new("refusal_stays");
    let migrations = Migrations::of_the_example();
    setting.stopped_at(&migrations, ("create shop.tee_M", Fate::Refused(WORDS)));

    let records = setting.read(&migrations).unwrap();
    assert_eq!(records.time_to_wait(LIMITS), None);
    let run = records.begin(LIMITS).unwrap();
    let mut requests = Vec::new();
    let again = setting.go_on(run, |request| {
        requests.push(request.address.to_string());
        Fate::Refused(WORDS)
    });

    assert_eq!(again.unwrap_err().message(), MESSAGE);
    assert_eq!(requests, ["shop.tee_M"]);
}
