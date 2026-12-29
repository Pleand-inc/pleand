use pleand_state::FieldOfAThing;

use crate::migrations::{Migrations, TOPS};
use crate::setting::{message_of_the_refusal, Setting};

#[test]
fn a_text_with_the_character_u_0000() {
    let in_a_field = TOPS.replace("상의", "상\0의");
    let in_a_secret = TOPS.replace(" }", ", key: secret(\"K\0EY\") }");
    let mut setting = Setting::new("null_character");
    for (line, field) in [(in_a_field, "name"), (in_a_secret, "key")] {
        let migrations = Migrations::default().then("first", &[&line]);
        assert_eq!(
            message_of_the_refusal(setting.read(&migrations)),
            format!("the field `{field}` of `shop.tops` holds the character U+0000, which the records cannot keep")
        );
    }

    setting.environment.targets[0].fields[0].1 = FieldOfAThing::Text("m\0all".to_owned());
    assert_eq!(
        message_of_the_refusal(setting.read(&Migrations::of_the_example())),
        "the field `mall` of `shop` holds the character U+0000, which the records cannot keep"
    );
    assert!(!setting.database.has_the_schema());
}
