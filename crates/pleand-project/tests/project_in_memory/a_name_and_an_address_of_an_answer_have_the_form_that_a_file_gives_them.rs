use pleand_migrations::{Answers, Rename};
use pleand_project::{
    address_of, next_migration_in, Fault, NameOfAMigration, NextMigration, NotOfItsForm, Texts,
};

use crate::helpers::{example_with_the_price, with};

type AnswerOrFaults = Result<NextMigration, Vec<Fault>>;

fn next_as_written(
    texts: &Texts,
    name: &str,
    [from, to]: [&str; 2],
) -> Result<AnswerOrFaults, NotOfItsForm> {
    let name = NameOfAMigration::read(name)?;
    let answers = Answers {
        renames: vec![Rename {
            from: address_of(from)?,
            to: address_of(to)?,
        }],
        ..Answers::default()
    };
    Ok(next_migration_in(texts, Some(&name), &answers))
}

#[test]
fn names_and_addresses_of_another_form() {
    let changed = example_with_the_price("14000");
    let with_a_fault = with(&changed, &[("a.pleand", "let a = @")]);
    let shirt = ["shop.shirt", "shop.hat"];
    for texts in [&changed, &with_a_fault] {
        assert!(next_as_written(texts, "price", shirt).is_ok());
        for name in ["Tees", "my-tees", "match", "../tees", ""] {
            let refusal = next_as_written(texts, name, shirt).unwrap_err();
            assert_eq!(refusal, NotOfItsForm::Name(name.to_owned()));
            assert!(refusal.to_string().starts_with(&format!("`{name}` ")));
        }
        for address in ["shop", "shop.Tops", "shop.a.b"] {
            for pair in [[address, "shop.hat"], ["shop.shirt", address]] {
                let refusal = next_as_written(texts, "price", pair).unwrap_err();
                assert_eq!(refusal, NotOfItsForm::Address(address.to_owned()));
                assert!(refusal.to_string().starts_with(&format!("`{address}` ")));
            }
        }
    }
}
