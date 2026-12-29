use crate::helpers::{assert_faults, PROJECT};

#[test]
fn no_environment() {
    assert_faults(
        "manage shop { }",
        "",
        &[(PROJECT, None, &["one `environment` block or more"])],
    );
}
