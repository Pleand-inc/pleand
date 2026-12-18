use pleand_migrations::{Folder, Problem, SNAPSHOT};
use pleand_syntax::Placed;

use crate::folders::{
    fault_of_going_through, folder_of_the_example, replaced, text_of, with_a_sum_that_fits,
};
use crate::helpers::address;

fn example_with_the_snapshot(snapshot: Vec<u8>) -> Folder {
    with_a_sum_that_fits(Folder {
        snapshot: Some(snapshot),
        ..folder_of_the_example()
    })
}

#[test]
fn a_snapshot_that_the_migrations_do_not_give() {
    let example = folder_of_the_example().snapshot.unwrap();
    let text = text_of(Some(&example));
    let line_of = |name: &str| {
        let start = format!("shop.{name} ");
        let line = text.lines().find(|line| line.starts_with(&start)).unwrap();
        format!("{line}\n")
    };
    let another_price = |name: &str, bytes: &[u8]| {
        let line = line_of(name);
        replaced(bytes, &line, &line.replace("9000", "9001"))
    };
    let shirt = line_of("shirt");
    let tops = line_of("tops");
    let cases = [
        (
            another_price("tee_S", &another_price("tee_M", &example)),
            "shop.tee_M",
        ),
        (another_price("tee_S", &example), "shop.tee_S"),
        (replaced(&example, &line_of("tee_L"), ""), "shop.tee_L"),
        (
            replaced(
                &example,
                &shirt,
                &format!("{shirt}shop.z cafe24::Category {{ }}\n"),
            ),
            "shop.z",
        ),
        (
            replaced(&example, &shirt, &shirt.replace("price: 13000, ", "")),
            "shop.shirt",
        ),
        (
            replaced(&example, &tops, &tops.replace("Category", "Product")),
            "shop.tops",
        ),
    ];
    for (snapshot, named) in cases {
        let folder = example_with_the_snapshot(snapshot.clone());
        let fault = fault_of_going_through(&folder);
        assert_eq!(fault.file, SNAPSHOT);
        assert_eq!(folder.bytes_of(&fault.file), snapshot);
        assert_eq!(fault.span(), None);
        assert_eq!(
            fault.problem,
            Problem::NotWhatTheMigrationsGive {
                address: address(named)
            }
        );
        assert_eq!(
            fault.to_string(),
            format!("the migrations give another state at `{named}`")
        );
    }
}
