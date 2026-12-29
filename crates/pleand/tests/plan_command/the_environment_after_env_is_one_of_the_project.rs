use crate::helpers::{faults, repository, run};

#[test]
fn an_environment_that_the_project_does_not_have() {
    assert_eq!(
        run(
            &repository(),
            &["plan", "examples/shop", "--env", "staging"]
        ),
        faults(
            "error: the project has no environment `staging`, and it has `develop` and `main`\n"
        )
    );
}
