use crate::helpers::{assert_faults, following};

#[test]
fn a_type_of_four_levels_and_one_of_more() {
    let text = "let a: Bool = [[[1]]]\nlet b: Bool = [[[[1]]]]";
    assert_faults(
        &[("main.pleand", text)],
        &[
            (
                "main.pleand",
                following(text, "let a: Bool = ", "[[[1]]]"),
                &["`List<List<List<Int>>>`"],
            ),
            (
                "main.pleand",
                following(text, "let b: Bool = ", "[[[[1]]]]"),
                &["`List<List<List<List<…>>>>`"],
            ),
        ],
    );
}

#[test]
fn more_than_eight_parts() {
    let text = "\
fn f(p1: Int, p2: Int, p3: Int, p4: Int, p5: Int, p6: Int, p7: Int, p8: Int, p9: Int) -> Int { p1 }
let a: Bool = (1, 2, 3, 4, 5, 6, 7, 8)
let b: Bool = (1, 2, 3, 4, 5, 6, 7, 8, 9)
let c: Bool = f";
    assert_faults(
        &[("main.pleand", text)],
        &[
            (
                "main.pleand",
                following(text, "let a: Bool = ", "(1, 2, 3, 4, 5, 6, 7, 8)"),
                &["`(Int, Int, Int, Int, Int, Int, Int, Int)`"],
            ),
            (
                "main.pleand",
                following(text, "let b: Bool = ", "(1, 2, 3, 4, 5, 6, 7, 8, 9)"),
                &["`(Int, Int, Int, Int, Int, Int, Int, Int, …)`"],
            ),
            (
                "main.pleand",
                following(text, "let c: Bool = ", "f"),
                &["`fn(Int, Int, Int, Int, Int, Int, Int, Int, …) -> Int`"],
            ),
        ],
    );
}

#[test]
fn tuples_and_functions_of_more_levels() {
    let text = "\
fn f(p1: fn(fn(fn(fn(Int) -> Int) -> Int) -> Int) -> Int) -> Int { 1 }
let a: Bool = (1, (2, (3, (4, (5, 6)))))
let b: Bool = f";
    assert_faults(
        &[("main.pleand", text)],
        &[
            (
                "main.pleand",
                following(text, "let a: Bool = ", "(1, (2, (3, (4, (5, 6)))))"),
                &["`(Int, (Int, (Int, (…, …))))`"],
            ),
            (
                "main.pleand",
                following(text, "let b: Bool = ", "f"),
                &["`fn(fn(fn(fn(…) -> …) -> Int) -> Int) -> Int`"],
            ),
        ],
    );
}
