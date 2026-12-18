use crate::helpers::{assert_faults, assert_no_fault, first, part};

#[test]
fn two_files_that_use_each_other() {
    let hats = "use catalog::tees::tee\nlet hat = 1";
    assert_faults(
        &[
            ("catalog/hats.pleand", hats),
            (
                "catalog/tees.pleand",
                "let hats = catalog::hats::hat\nlet tee = 1",
            ),
        ],
        &[(
            "catalog/hats.pleand",
            Some(part(hats, "catalog::tees")),
            "the modules `catalog::hats` and `catalog::tees` use each other in a circle",
        )],
    );
}

#[test]
fn three_files_in_a_ring() {
    let a = "use b::x\nlet w = 1";
    assert_faults(
        &[
            ("c.pleand", "use a::w\nlet v = 1"),
            ("a.pleand", a),
            ("b.pleand", "use c::v\nlet x = 1"),
        ],
        &[(
            "a.pleand",
            Some(first(a, "b")),
            "the modules `a`, `b` and `c` use each other in a circle",
        )],
    );
}

#[test]
fn two_groups_and_a_file_that_names_two_files_of_its_group() {
    let a = "use main::m\nuse c::cv\nuse b::bv\nlet av = 1";
    let x = "use y::yv\nlet xv = 1";
    assert_faults(
        &[
            ("y.pleand", "use x::xv\nlet yv = 1"),
            ("x.pleand", x),
            ("main.pleand", "let m = 1"),
            ("c.pleand", "use b::bv\nlet cv = 1"),
            ("b.pleand", "use a::av\nlet bv = 1"),
            ("a.pleand", a),
        ],
        &[
            (
                "a.pleand",
                Some(first(a, "c")),
                "the modules `a`, `b` and `c` use each other in a circle",
            ),
            (
                "x.pleand",
                Some(first(x, "y")),
                "the modules `x` and `y` use each other in a circle",
            ),
        ],
    );
}

#[test]
fn a_file_that_two_files_use() {
    assert_no_fault(&[
        (
            "main.pleand",
            "use catalog::tees::t\nlet a = catalog::hats::h",
        ),
        ("catalog/hats.pleand", "use catalog::tees::t\nlet h = 1"),
        ("catalog/tees.pleand", "let t = 1"),
    ]);
}
