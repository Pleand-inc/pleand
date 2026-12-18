use pleand_state::{Environment, FieldOfAThing, Target};

use crate::helpers::{found, TOPS};

const PROJECT: &str = r#"environment develop { records: postgres(secret("DEVELOP_URL")), on_drift: Fail, shop: cafe24::Shop { mall: "m" } }
environment main { shop: cafe24::Shop { mall: "n" }, old: naver::Store { store: "o", key: secret("KEY"), place: 3 }, records: postgres(secret("MAIN_URL")) }"#;

fn target(name: &str, (provider, ty): (&str, &str), fields: &[(&str, FieldOfAThing)]) -> Target {
    Target {
        name: name.to_owned(),
        provider: provider.to_owned(),
        ty: ty.to_owned(),
        fields: fields
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.clone()))
            .collect(),
    }
}

fn text(text: &str) -> FieldOfAThing {
    FieldOfAThing::Text(text.to_owned())
}

#[test]
fn two_environments() {
    let project = found(&format!("{TOPS}manage shop {{ tops }}"), PROJECT).unwrap();
    let shop = ("cafe24", "Shop");
    assert_eq!(
        project.environments,
        [
            Environment {
                name: "develop".to_owned(),
                variable_of_the_records: "DEVELOP_URL".to_owned(),
                targets: vec![target("shop", shop, &[("mall", text("m"))])],
            },
            Environment {
                name: "main".to_owned(),
                variable_of_the_records: "MAIN_URL".to_owned(),
                targets: vec![
                    target("shop", shop, &[("mall", text("n"))]),
                    target(
                        "old",
                        ("naver", "Store"),
                        &[
                            ("store", text("o")),
                            ("key", FieldOfAThing::Secret("KEY".to_owned())),
                            ("place", FieldOfAThing::Int(3)),
                        ]
                    ),
                ],
            },
        ]
    );
}
