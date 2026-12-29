use pleand_project::things_in;
use pleand_state::FieldOfAThing;

use crate::helpers::{example, example_with_the_price, price_of};

#[test]
fn a_price_that_was_changed() {
    let mut without_the_migrations = example();
    without_the_migrations.retain(|path, _| !path.starts_with("migrations/"));
    for (texts, price) in [
        (example_with_the_price("14000"), 14000),
        (without_the_migrations, 13000),
    ] {
        assert_eq!(
            price_of(&things_in(&texts).unwrap(), "shop.shirt"),
            Some(FieldOfAThing::Int(price))
        );
    }
}
