use crate::helpers::{assert_values, assert_values_of, MAIN};

#[test]
fn two_functions_from_one_place() {
    assert_values(
        "fn adder(n: Int) -> fn(Int) -> Int { |x| x + n }
let two = adder(2)
let ten = adder(10)
let a = (two(1), ten(1))",
        &[("a", "(3, 11)")],
    );
}

#[test]
fn a_fn_a_variant_and_a_built_in_function_that_are_handed_on() {
    assert_values(
        "enum Shipping { Free, Fixed(Int) }
fn double(n: Int) -> Int { n * 2 }
let half = div
let a = [1, 2].map(double)
let b = [1, 2].map(Fixed)
let c = half(7, 2)",
        &[("a", "[2, 4]"), ("b", "[Fixed(1), Fixed(2)]"), ("c", "3")],
    );
}

#[test]
fn a_fn_of_another_file_that_reads_a_name_of_its_own_file() {
    assert_values_of(
        &[
            (
                "catalog/prices.pleand",
                "let base = 100\nfn more(n: Int) -> Int { base + n }",
            ),
            (MAIN, "let base = 1\nlet a = catalog::prices::more(5)"),
        ],
        &[("a", "105")],
    );
}
