use std::fmt;

use pleand_state::Address;
use pleand_syntax::is_the_name_of_a_value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameOfAMigration(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotOfItsForm {
    Name(String),
    Address(String),
}

impl fmt::Display for NotOfItsForm {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(written) => write!(
                formatter,
                "`{written}` is no name of a migration: it starts with a lower-case letter or `_`, holds letters of ASCII, digits and `_` only, and is no keyword"
            ),
            Self::Address(written) => write!(
                formatter,
                "`{written}` is no address: it holds the name of a block and the name of a thing with `.` between them, such as `shop.tops`"
            ),
        }
    }
}

impl NameOfAMigration {
    pub fn read(written: &str) -> Result<Self, NotOfItsForm> {
        if is_the_name_of_a_value(written) {
            Ok(Self(written.to_owned()))
        } else {
            Err(NotOfItsForm::Name(written.to_owned()))
        }
    }

    pub(crate) fn text(&self) -> &str {
        &self.0
    }
}

pub fn address_of(written: &str) -> Result<Address, NotOfItsForm> {
    match written.split_once('.') {
        Some((target, name)) if is_the_name_of_a_value(target) && is_the_name_of_a_value(name) => {
            Ok(Address {
                target: target.to_owned(),
                name: name.to_owned(),
            })
        }
        Some(_) | None => Err(NotOfItsForm::Address(written.to_owned())),
    }
}
