use pleand_state::{FieldOfAThing, Target};

use crate::migrations::{Migrations, TOPS};
use crate::setting::{message_of_the_refusal, Setting};

fn mall(name: &str) -> (String, FieldOfAThing) {
    ("mall".to_owned(), FieldOfAThing::Text(name.to_owned()))
}

fn app(name: &str) -> (String, FieldOfAThing) {
    ("app".to_owned(), FieldOfAThing::Secret(name.to_owned()))
}

fn account(provider: &str, ty: &str, fields: Vec<(String, FieldOfAThing)>) -> Target {
    Target {
        name: "shop".to_owned(),
        provider: provider.to_owned(),
        ty: ty.to_owned(),
        fields,
    }
}

#[test]
fn another_account_under_the_same_name() {
    let mut setting = Setting::new("account");
    setting.environment.targets = vec![account("one", "Shop", vec![mall("first")])];
    let migrations = Migrations::of_the_example();
    setting.carry_out(&migrations).unwrap();
    let number = ("number".to_owned(), FieldOfAThing::Int(7));
    let others = [
        (
            account("two", "Shop", vec![mall("first")]),
            "the provider `one`, and the environment names `two`",
        ),
        (
            account("one", "Store", vec![mall("first")]),
            "the type `Shop`, and the environment names `Store`",
        ),
        (
            account("one", "Shop", vec![mall("second")]),
            "`first` as its `mall`, and the environment names `second`",
        ),
        (
            account("one", "Shop", vec![mall("first"), number]),
            "nothing as its `number`, and the environment names `7`",
        ),
        (
            account("one", "Shop", Vec::new()),
            "`first` as its `mall`, and the environment names nothing",
        ),
    ];
    for (other, difference) in others {
        setting.environment.targets = vec![other];
        assert_eq!(
            message_of_the_refusal(setting.read(&migrations)),
            format!("the target `shop` is another account: the records hold {difference}")
        );
    }
}

#[test]
fn a_secret_with_another_name() {
    let mut setting = Setting::new("another_secret");
    let with = |name| vec![account("one", "Shop", vec![mall("first"), app(name)])];
    setting.environment.targets = with("APP");
    setting
        .carry_out(&Migrations::first_of_the_example())
        .unwrap();

    setting.environment.targets = with("NEW_APP");
    setting.carry_out(&Migrations::of_the_example()).unwrap();

    assert_eq!(
        setting
            .database
            .one("select fields ->> 'app' from pleand.targets"),
        "{\"secret\": \"NEW_APP\"}"
    );
}

#[test]
fn a_secret_with_another_name_and_a_run_without_a_step_of_its_target() {
    let of_the_shop = Migrations::default().then("first", &[TOPS]);
    let tops_of_another = TOPS.replace("shop.", "other.");
    let of_another = of_the_shop.then("other", &[TOPS, &tops_of_another]);
    let mut setting = Setting::new("secret_not_used");
    let with = |name| {
        let other = Target {
            name: "other".to_owned(),
            ..account("one", "Shop", vec![mall("second"), app("OTHER_APP")])
        };
        vec![
            account("one", "Shop", vec![mall("first"), app(name)]),
            other,
        ]
    };
    setting.environment.targets = with("APP");
    setting.carry_out(&of_the_shop).unwrap();

    setting.environment.targets = with("NEW_APP");
    setting.carry_out(&of_another).unwrap();

    assert_eq!(
        setting.database.column(
            "select name || ' ' || (fields -> 'app' ->> 'secret') from pleand.targets order by name"
        ),
        ["other OTHER_APP", "shop APP"]
    );
}

#[test]
fn a_bool_in_a_target() {
    let mut setting = Setting::new("bool_in_a_target");
    let with = |is_test| {
        let is_test = ("is_test".to_owned(), FieldOfAThing::Bool(is_test));
        vec![account("one", "Shop", vec![mall("first"), is_test])]
    };
    let migrations = Migrations::first_of_the_example();
    setting.environment.targets = with(false);
    setting.carry_out(&migrations).unwrap();

    setting.environment.targets = with(true);
    let refusal = message_of_the_refusal(setting.read(&migrations));
    setting.environment.targets = with(false);

    assert_eq!(
        refusal,
        "the target `shop` is another account: the records hold `false` as its `is_test`, and the environment names `true`"
    );
    assert!(setting.read(&migrations).is_ok());
}
