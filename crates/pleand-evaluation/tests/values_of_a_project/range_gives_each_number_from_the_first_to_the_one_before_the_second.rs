use crate::helpers::assert_values;

#[test]
fn four_ranges() {
    assert_values(
        "let a = [range(1, 4), range(-1, 1), range(2, 2), range(4, 1)]",
        &[("a", "[[1, 2, 3], [-1, 0], [], []]")],
    );
}
