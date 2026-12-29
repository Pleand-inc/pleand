use pleand_syntax::printed;

use crate::helpers::{found, product, MAIN};

#[test]
fn faults_of_two_files() {
    let holds = |name: &str| {
        product(
            name,
            &format!(", category: cafe24::Category {{ name: \"{name}\" }}"),
        )
    };
    let main = format!(
        r#"let tops = cafe24::Category {{ name: "A" }}
manage shop {{
  one: {},
  tops,
  more: tops,
  two: {},
}}
manage records {{ }}"#,
        holds("B"),
        holds("C")
    );
    let project = "environment develop { }";
    let places: Vec<String> = found(&main, project)
        .unwrap_err()
        .iter()
        .map(|fault| {
            let text = if fault.file == MAIN { &main } else { project };
            let printed = printed(fault, &fault.file, text.as_bytes());
            printed.lines().nth(1).unwrap().to_owned()
        })
        .collect();
    assert_eq!(
        places,
        [
            " --> main.pleand:3:3",
            " --> main.pleand:5:9",
            " --> main.pleand:6:3",
            " --> main.pleand:8:8",
            " --> project.pleand:1:13",
        ]
    );
}
