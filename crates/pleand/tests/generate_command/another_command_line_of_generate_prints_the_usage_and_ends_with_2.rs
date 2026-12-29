use crate::helpers::{folder_of_the_test, refused, run, write_the_state, USAGE};

#[test]
fn each_of_these_command_lines() {
    let folder = folder_of_the_test("each_of_these_command_lines");
    write_the_state(&folder, &[("a", "A")]);
    let no_name = |name: &str| {
        format!("`{name}` is no name of a migration: it starts with a lower-case letter or `_`, holds letters of ASCII, digits and `_` only, and is no keyword")
    };
    let no_addresses =
        |value: &str| format!("`{value}` is not two addresses, such as `shop.old=shop.new`");
    let cases: [(&[&str], String); 18] = [
        (
            &["--names", "first"],
            "`generate` has no option `--names`".to_owned(),
        ),
        (
            &["--name=first"],
            "`generate` has no option `--name=first`".to_owned(),
        ),
        (&["--name"], "`--name` needs a value".to_owned()),
        (
            &["--name", "a", "--name", "b"],
            "`--name` is given twice".to_owned(),
        ),
        (
            &["--delete", "--delete"],
            "`--delete` is given twice".to_owned(),
        ),
        (
            &["--no-rename", "--no-rename"],
            "`--no-rename` is given twice".to_owned(),
        ),
        (
            &["one", "two"],
            "`generate` takes one folder, and `two` is the second".to_owned(),
        ),
        (&["--name", "Tees"], no_name("Tees")),
        (&["--name", "my-tees"], no_name("my-tees")),
        (&["--name", "let"], no_name("let")),
        (&["--name", ""], no_name("")),
        (&["--rename"], "`--rename` needs a value".to_owned()),
        (&["--rename", "shop.a"], no_addresses("shop.a")),
        (&["--rename", "shop=shop.b"], no_addresses("shop=shop.b")),
        (&["--rename", "shop.a=shop"], no_addresses("shop.a=shop")),
        (
            &["--rename", "Shop.a=shop.b"],
            no_addresses("Shop.a=shop.b"),
        ),
        (
            &["--rename", "shop.A=shop.b"],
            no_addresses("shop.A=shop.b"),
        ),
        (
            &["--rename", "shop.a=shop.b=shop.c"],
            no_addresses("shop.a=shop.b=shop.c"),
        ),
    ];
    for (arguments, message) in cases {
        let arguments: Vec<&str> = ["generate"].iter().chain(arguments).copied().collect();
        assert_eq!(
            run(&folder, &arguments),
            refused(&format!("error: {message}\n{USAGE}"))
        );
    }
    assert!(!folder.join("migrations").exists());
}

#[test]
fn a_folder_that_is_no_project() {
    let folder = folder_of_the_test("a_folder_that_is_no_project");
    let generate = ["generate", "nothing", "--name", "first"];
    assert_eq!(
        run(&folder, &generate),
        refused("error: `nothing` is no folder\n")
    );
    std::fs::create_dir(folder.join("nothing")).unwrap();
    assert_eq!(
        run(&folder, &generate),
        refused("error: the folder `nothing` holds no `project.pleand`\n")
    );
    assert_eq!(run(&folder, &generate), run(&folder, &["check", "nothing"]));
}
