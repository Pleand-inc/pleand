use crate::migrations::Migrations;
use crate::setting::Setting;

fn with_the_secret(secret: &str) -> String {
    format!("shop.c cafe24::Category {{ name: \"c\", key: secret(\"{secret}\") }}")
}

#[test]
fn a_secret_that_is_changed() {
    let first = Migrations::default().then("first", &[&with_the_secret("OLD")]);
    let second = first.then("second", &[&with_the_secret("NEW")]);
    let mut setting = Setting::new("secret_changed");
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();

    setting.carry_out(&second).unwrap();

    assert_eq!(
        setting.service.acts(),
        ["read shop.c 28(name)", "update shop.c"]
    );
    assert_eq!(setting.kept(), ["shop.c key was a secret 0002_second"]);
}
