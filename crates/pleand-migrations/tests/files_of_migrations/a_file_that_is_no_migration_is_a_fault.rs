use pleand_syntax::Placed;

use crate::folders::{
    example_with_the_second_migration, fault_of_going_through, folder_of_the_example, replaced,
    with_a_sum_that_fits,
};

const LINES: &str = "migration 0002_tees\nafter 0001_first\n\n";

#[test]
fn a_migration_that_the_tool_did_not_write() {
    let first_line = "expected `migration` and the name of this migration";
    let second_line =
        "expected `after` and the name of the migration before this one, or `nothing`";
    let plain_value =
        "expected a text, a number, `true`, `false`, `secret(\"NAME\")` or an address";
    let with = |operation: &str| format!("{LINES}{operation}\n");
    let cases = [
        ("after 0001_first\n".to_owned(), "after", first_line),
        (
            LINES.replace("0002_tees", "0002_shirts"),
            "0002_shirts",
            "`0002_shirts` is not the name of this file",
        ),
        (
            "migration 0002_tees\n\ndelete shop.shirt Product { }\n".to_owned(),
            "delete",
            second_line,
        ),
        (
            LINES.replace("0001_first", "0001_one"),
            "0001_one",
            "the migration before this one in the folder is `0001_first`",
        ),
        (
            LINES.replace("0001_first", "nothing"),
            "nothing",
            "the migration before this one in the folder is `0001_first`",
        ),
        (
            with("move shop.shirt => shop.top"),
            "move",
            "expected `rename`, `create`, `update` or `delete`",
        ),
        (
            with("update { price: 12000 => 13000 }"),
            "{",
            "expected an address, such as `shop.tops`",
        ),
        (
            with("update shop.shirt { price: 12000 }"),
            "}",
            "expected `=>`",
        ),
        (
            with("update shop.shirt { stock: unmanaged => unmanaged }"),
            "unmanaged",
            plain_value,
        ),
        (
            with("update shop.shirt { price: 12000 => 6000 + 7000 }"),
            "+",
            "expected `,` or `}`",
        ),
    ];
    for (text, part, message) in cases {
        let folder = example_with_the_second_migration(&text);
        let fault = fault_of_going_through(&folder);
        assert_eq!(fault.file, "0002_tees.migration");
        assert_eq!(folder.bytes_of(&fault.file), text.as_bytes());
        assert_eq!(fault.to_string(), message, "{text}");
        let span = fault.span().unwrap();
        assert_eq!(text.get(span.start..span.end), Some(part), "{text}");
        assert_eq!(span.start, text.rfind(part).unwrap(), "{text}");
    }
}

#[test]
fn a_first_migration_after_another_one() {
    let mut folder = folder_of_the_example();
    folder.migrations[0].bytes =
        replaced(&folder.migrations[0].bytes, "after nothing", "after 0000_a");
    let fault = fault_of_going_through(&with_a_sum_that_fits(folder));
    assert_eq!(fault.file, "0001_first.migration");
    assert_eq!(
        fault.to_string(),
        "the migration before this one in the folder is `nothing`"
    );
}
