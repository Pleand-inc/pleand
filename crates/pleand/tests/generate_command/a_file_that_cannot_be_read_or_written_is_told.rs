#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_written() {
    use std::fs::{set_permissions, Permissions};
    use std::os::unix::fs::PermissionsExt;

    use crate::helpers::{faults, folder_of_the_test, lines, run, write_the_state};

    let folder = folder_of_the_test("a_folder_that_cannot_be_written").join("shop");
    write_the_state(&folder, &[("a", "A")]);
    set_permissions(&folder, Permissions::from_mode(0o555)).unwrap();
    let run = run(&folder, &["generate", "--name", "first"]);
    set_permissions(&folder, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        run,
        faults(&lines(&[
            "error: the folder could not be made: Permission denied (os error 13)",
            " --> migrations",
        ]))
    );
}

#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read() {
    use std::fs;

    use crate::helpers::{faults, folder_of_the_test, generate_the_first, lines, run, write};

    let folder = folder_of_the_test("a_file_that_cannot_be_read");
    for name in ["snapshot", "sum", "0002_more.migration"] {
        let folder = folder.join(name);
        generate_the_first(&folder, &[("a", "A")]);
        let file = folder.join("migrations").join(name);
        if file.exists() {
            fs::remove_file(&file).unwrap();
        }
        fs::create_dir(&file).unwrap();
        let told = faults(&lines(&[
            "error: the file could not be read: Is a directory (os error 21)",
            &format!(" --> migrations/{name}"),
        ]));
        assert_eq!(run(&folder, &["generate", "--name", "next"]), told);
        assert_eq!(run(&folder, &["check"]), told);
    }
    let folder = folder.join("folder");
    generate_the_first(&folder, &[("a", "A")]);
    fs::remove_dir_all(folder.join("migrations")).unwrap();
    write(&folder, &[("migrations", "a file")]);
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: the folder could not be read: Not a directory (os error 20)",
            " --> migrations",
        ]))
    );
}
